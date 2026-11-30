//! **The map read** (2026-11-30, the bot review's first hole: "No map
//! reading at all, so walls and turrets come from a template",
//! `research/bot-review-2026-11-30/strategy.md`). Until this the bot knew
//! the ground only pointwise (`Game::ground` for a line of fire,
//! `build_blocked` for a site), so its walls were an arc round one crystal
//! facing the slime's middle (`defences`, `wallin`). The owner's opening is
//! different: in the first seconds he walls the choke between his crystals
//! and the slime, cuts a door in it, then builds his pumps behind it (50 of
//! his 293 walls before any pump, 47 to 108 cells from the nearest pump,
//! 155 doors).
//!
//! What it reads, once a planet and again when a wall stands or falls
//! (`Game::walls` counts it), on a coarse grid of [`CELL_DISH`] dish cells:
//! - the **walking ground** (a coarse cell is ground if any fine cell in it
//!   is open or a door: a one-cell gap between rocks must show, or the cut
//!   would leave it open for the slime);
//! - **walking distances** (4-way BFS) from the slime's mass (the squares
//!   holding its heaviest half, and its home crystal, crystal 0) and from
//!   home (the landing and the squad);
//! - **our crystals**: those home reaches in fewer steps than the slime;
//! - **lanes**: how many of the slime's shortest walks to our crystals and
//!   home cross each cell;
//! - **the choke** (`plan`): the fewest cells whose wall cuts every walk
//!   from the slime to home and a set of our crystals, by max-flow on the
//!   grid with each open cell a vertex of capacity 1 (Menger: the max flow
//!   is the min vertex cut). Of the min cuts it takes the one nearest home
//!   (the cells that still reach the sink in the residual graph), so the
//!   wall stands where the squad can reach it. The cut cells are then
//!   turned into straight wall pieces (a walk along each chain, simplified
//!   to within half a cell) and the door goes where the lanes cross it.
//!
//! Rejected: placing walls by shortest-path lanes alone (a wall across a
//! lane leaves the next lane open, and there is no measure of "enough");
//! a cut on the fine grid (a 6x planet is 3,000 cells across: 9 million
//! vertices a flow, against 20 to 70 thousand here).

use super::*;
use std::collections::VecDeque;
use std::time::Instant;

/// A coarse cell's side in dish cells: the wall's width
/// (`Rules::wall_width`, 2), so one coarse cell of cut is one wall width of
/// wall and a wall through a cell's middle covers it.
const CELL_DISH: f32 = 2.0;
/// The most coarse cells across: a grid past this coarsens instead, so a
/// read stays a few ms on the biggest planets.
const MOST_ACROSS: usize = 320;
/// Unreached.
pub(super) const FAR: u32 = u32::MAX;

/// What the map read holds (coarse cells, row by row).
#[derive(Clone, Debug, Default)]
pub(super) struct MapRead {
    /// Fine cells a coarse cell, and the grid's size.
    pub cell: usize,
    pub cw: usize,
    pub ch: usize,
    /// Walking ground.
    pub open: Vec<bool>,
    /// Walking distance from the slime's mass and from home (`FAR`: none).
    pub d_slime: Vec<u32>,
    pub d_home: Vec<u32>,
    /// The slime's sources and the cells it covers now (no wall goes on
    /// slime: the builders would be bitten).
    pub slime: Vec<bool>,
    pub covered: Vec<bool>,
    /// Home's cells: the landing and the squad.
    pub home: Vec<bool>,
    /// Our crystals, nearest home first, with their walk from home and
    /// from the slime (coarse cells).
    pub ours: Vec<(usize, u32, u32)>,
    /// Each cell's count of the slime's shortest walks to our crystals and
    /// home through it.
    pub lane: Vec<u16>,
    /// `Game::walls` when read.
    pub walls_seen: u32,
    /// The read's cost, ms.
    pub ms: f32,
}

/// A chosen choke: its wall pieces, its door and what it closes off.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Choke {
    /// Wall pieces, fine cells, nearest home first.
    pub pieces: Vec<((f32, f32), (f32, f32))>,
    /// Where the door is cut (fine cells, on a piece), and its piece.
    pub door: Option<((f32, f32), usize)>,
    /// Cut cells and the food it all costs (pieces and door).
    pub cells: usize,
    pub cost: f32,
    /// The crystals it was cut to close off, and every crystal behind it
    /// (home's side once the pieces stand).
    pub closes: Vec<usize>,
    pub behind: Vec<usize>,
    /// The pieces, laid on the grid, cut the slime from home.
    pub sealed: bool,
    /// The plan's cost, ms.
    pub ms: f32,
}

impl MapRead {
    fn idx(&self, p: (f32, f32)) -> Option<usize> {
        let (x, y) = (p.0 / self.cell as f32, p.1 / self.cell as f32);
        (x >= 0.0 && y >= 0.0 && (x as usize) < self.cw && (y as usize) < self.ch).then(|| y as usize * self.cw + x as usize)
    }

    /// The walk from home to the cell holding `p` (`FAR`: off the map or
    /// unreached).
    pub fn walk_home(&self, p: (f32, f32)) -> u32 {
        self.idx(p).map_or(FAR, |i| self.d_home[i])
    }

    fn centre(&self, i: usize) -> (f32, f32) {
        let c = self.cell as f32;
        (((i % self.cw) as f32 + 0.5) * c, ((i / self.cw) as f32 + 0.5) * c)
    }

    /// Open cells within `r` fine cells of `p`.
    fn disc(&self, p: (f32, f32), r: f32) -> Vec<usize> {
        let c = self.cell as f32;
        let n = (r / c).ceil() as i64 + 1;
        let (cx, cy) = ((p.0 / c) as i64, (p.1 / c) as i64);
        let mut v = Vec::new();
        for y in (cy - n).max(0)..=(cy + n).min(self.ch as i64 - 1) {
            for x in (cx - n).max(0)..=(cx + n).min(self.cw as i64 - 1) {
                let i = y as usize * self.cw + x as usize;
                if self.open[i] && dist(self.centre(i), p) <= r {
                    v.push(i);
                }
            }
        }
        v
    }

    /// Crystal `c`'s rim cells: open cells within its radius and a cell
    /// and a half (a crystal's own cells are not ground).
    fn rim(&self, g: &Game<GpuWorld>, c: usize) -> Vec<usize> {
        self.disc(g.world.crystals()[c].0, g.world.crystal_r(c) + 1.5 * self.cell as f32)
    }
}

/// Read the map (see the module's head). `sense` gives the slime.
pub(super) fn read(g: &Game<GpuWorld>, sense: &Sense) -> MapRead {
    let t0 = Instant::now();
    let sc = g.world.scale();
    let (w, h) = g.world.size();
    let cell = ((CELL_DISH * sc).round().max(1.0) as usize).max(w.div_ceil(MOST_ACROSS)).max(h.div_ceil(MOST_ACROSS));
    let (cw, ch) = (w.div_ceil(cell), h.div_ceil(cell));
    // Fine ground: open or a door (the slime's bulwark is left out: it
    // comes and goes, and the walls are read once).
    let fine = g.world.open_cells();
    let mut open = vec![false; cw * ch];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if fine[i] || (!g.doors.is_empty() && g.doors[i]) {
                open[(y / cell) * cw + x / cell] = true;
            }
        }
    }
    let mut m = MapRead { cell, cw, ch, open, walls_seen: g.walls, ..MapRead::default() };
    let n = cw * ch;
    // The slime: the squares holding its heaviest half, and its home
    // crystal; every square with any slime is covered.
    let mut slime = vec![false; n];
    let mut covered = vec![false; n];
    let mut sq: Vec<(usize, u32)> = sense.grid.iter().copied().enumerate().filter(|&(_, c)| c > 0).collect();
    sq.sort_by_key(|a| std::cmp::Reverse(a.1));
    let total: u64 = sq.iter().map(|s| u64::from(s.1)).sum();
    let mut run = 0u64;
    let half = sense.bin as f32 * std::f32::consts::FRAC_1_SQRT_2;
    for &(i, c) in &sq {
        let core = run * 2 < total;
        run += u64::from(c);
        if c < sense.floor && !core {
            continue;
        }
        for j in m.disc(sense.centre(i), half) {
            covered[j] = true;
            if core {
                slime[j] = true;
            }
        }
    }
    if !g.world.crystals().is_empty() {
        for j in m.rim(g, 0) {
            slime[j] = true;
            covered[j] = true;
        }
    }
    // Home: the landing and every soldier, so no cut runs under the squad.
    let mut home = vec![false; n];
    for j in m.disc(g.larder, 3.0 * cell as f32) {
        home[j] = true;
    }
    for s in g.soldiers.iter().filter(|s| s.alive) {
        if let Some(j) = m.idx((s.x, s.y)).filter(|&j| m.open[j]) {
            home[j] = true;
        }
    }
    for j in 0..n {
        if home[j] {
            slime[j] = false;
            covered[j] = false;
        }
    }
    m.d_slime = bfs(&m.open, cw, ch, &slime, None);
    m.d_home = bfs(&m.open, cw, ch, &home, None);
    let cs = g.world.crystals();
    let mut ours = Vec::new();
    for (c, cr) in cs.iter().enumerate().skip(1) {
        if cr.1 <= 0.0 {
            continue;
        }
        let rim = m.rim(g, c);
        let dh = rim.iter().map(|&j| m.d_home[j]).min().unwrap_or(FAR);
        let ds = rim.iter().map(|&j| m.d_slime[j]).min().unwrap_or(FAR);
        if dh != FAR && dh < ds && !rim.iter().any(|&j| covered[j]) {
            ours.push((c, dh, ds));
        }
    }
    ours.sort_by_key(|o| o.1);
    // Lanes: from each of our crystals and from home, down the slime's
    // walking distance to its source.
    let mut lane = vec![0u16; n];
    let starts: Vec<usize> = ours
        .iter()
        .filter_map(|&(c, _, _)| m.rim(g, c).into_iter().filter(|&j| m.d_slime[j] != FAR).min_by_key(|&j| m.d_slime[j]))
        .chain((0..n).filter(|&j| home[j] && m.d_slime[j] != FAR).min_by_key(|&j| m.d_slime[j]))
        .collect();
    for s in starts {
        let mut i = s;
        while m.d_slime[i] > 0 && m.d_slime[i] != FAR {
            lane[i] = lane[i].saturating_add(1);
            let Some(j) = nbrs(i, cw, ch).into_iter().flatten().filter(|&j| m.d_slime[j] < m.d_slime[i]).min_by_key(|&j| m.d_slime[j]) else { break };
            i = j;
        }
    }
    m.slime = slime;
    m.covered = covered;
    m.home = home;
    m.ours = ours;
    m.lane = lane;
    m.ms = t0.elapsed().as_secs_f32() * 1000.0;
    m
}

/// The 4 neighbours of `i`.
fn nbrs(i: usize, cw: usize, ch: usize) -> [Option<usize>; 4] {
    let (x, y) = (i % cw, i / cw);
    [(x > 0).then(|| i - 1), (x + 1 < cw).then(|| i + 1), (y > 0).then(|| i - cw), (y + 1 < ch).then(|| i + cw)]
}

/// Walking distance over `open` (less `shut`) from every `from` cell.
fn bfs(open: &[bool], cw: usize, ch: usize, from: &[bool], shut: Option<&[bool]>) -> Vec<u32> {
    let mut d = vec![FAR; open.len()];
    let mut q = VecDeque::new();
    for i in 0..open.len() {
        if from[i] && open[i] {
            d[i] = 0;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        for j in nbrs(i, cw, ch).into_iter().flatten() {
            if open[j] && d[j] == FAR && !shut.is_some_and(|s| s[j]) {
                d[j] = d[i] + 1;
                q.push_back(j);
            }
        }
    }
    d
}

/// **The min vertex cut** between `src` and `snk` over `open` (4-way),
/// every open cell a vertex of capacity 1 bar the `keep` cells (and the
/// ends), which cannot be cut. Unit augmenting paths (Edmonds-Karp) on the
/// split graph held implicitly: `vf` the flow through a cell, `ef` the flow
/// out of a cell to each neighbour. Gives up (None) past `most` cells, or
/// when an uncuttable path joins the two. The cut returned is the one
/// nearest `snk`: the cells whose out-node still reaches the sink in the
/// residual graph and whose in-node does not.
pub(super) fn min_cut(open: &[bool], cw: usize, ch: usize, src: &[bool], snk: &[bool], keep: &[bool], most: usize) -> Option<Vec<usize>> {
    let n = open.len();
    let inf = |v: usize| src[v] || snk[v] || keep[v];
    let mut vf = vec![0u32; n];
    let mut ef = vec![[0u32; 4]; n];
    // The neighbour in direction d, and the direction back.
    // 4-way: a cut cell's diagonal neighbour may be a cut cell too, the
    // walls joining them (`runs` chains cut cells 8-way, and the pieces run
    // through their middles) closing the corner. Tried 8-way, which makes
    // the cut a 4-way chain: straighter on paper, but a diagonal cut became
    // a staircase of twice the cells, and step 3 seed 1's choke went from
    // 17 cells (1,105 food) to 31 (1,417).
    let step = |i: usize, d: usize| nbrs(i, cw, ch)[d];
    const BACK: [usize; 4] = [1, 0, 3, 2];
    // Node: 2v (in) and 2v+1 (out).
    let mut parent = vec![usize::MAX; 2 * n];
    let mut flow = 0usize;
    loop {
        parent.fill(usize::MAX);
        let mut q = VecDeque::new();
        for v in 0..n {
            if src[v] && open[v] {
                parent[2 * v + 1] = 2 * v + 1;
                q.push_back(2 * v + 1);
            }
        }
        let mut end = None;
        'search: while let Some(x) = q.pop_front() {
            let v = x / 2;
            let mut go = |y: usize, q: &mut VecDeque<usize>| {
                if parent[y] == usize::MAX {
                    parent[y] = x;
                    q.push_back(y);
                }
            };
            if x % 2 == 1 {
                // out(v) -> in(w), uncapped; out(v) -> in(v) back along a
                // used cell.
                for d in 0..4 {
                    if let Some(w) = step(v, d).filter(|&w| open[w]) {
                        go(2 * w, &mut q);
                        if snk[w] {
                            end = Some(2 * w);
                            break 'search;
                        }
                    }
                }
                if vf[v] > 0 {
                    go(2 * v, &mut q);
                }
            } else {
                // in(v) -> out(v) while the cell has room; in(v) -> out(u)
                // back along flow u -> v.
                if inf(v) || vf[v] == 0 {
                    go(2 * v + 1, &mut q);
                }
                for d in 0..4 {
                    if let Some(u) = step(v, d) {
                        if ef[u][BACK[d]] > 0 {
                            go(2 * u + 1, &mut q);
                        }
                    }
                }
            }
        }
        let Some(mut y) = end else { break };
        // Walk back, pushing a unit; a path through no cuttable cell is
        // uncapped: no cut.
        let mut capped = false;
        while parent[y] != y {
            let x = parent[y];
            let (u, v) = (x / 2, y / 2);
            match (x % 2, y % 2) {
                (0, 1) if u == v => {
                    vf[u] += 1;
                    capped |= !inf(u);
                }
                (1, 0) if u == v => {
                    vf[u] -= 1;
                }
                (1, 0) => {
                    let d = (0..4).find(|&d| step(u, d) == Some(v)).expect("neighbour");
                    ef[u][d] += 1;
                }
                (0, 1) => {
                    // in(u) -> out(v): back along v -> u.
                    let d = (0..4).find(|&d| step(v, d) == Some(u)).expect("neighbour");
                    ef[v][d] -= 1;
                }
                _ => unreachable!(),
            }
            y = x;
        }
        if !capped {
            return None;
        }
        flow += 1;
        if flow > most {
            return None;
        }
    }
    // The sink's side: nodes that reach a sink cell's in-node.
    let mut reach = vec![false; 2 * n];
    let mut q = VecDeque::new();
    for v in 0..n {
        if snk[v] && open[v] {
            reach[2 * v] = true;
            q.push_back(2 * v);
        }
    }
    while let Some(y) = q.pop_front() {
        let v = y / 2;
        let mut add = |x: usize, q: &mut VecDeque<usize>| {
            if !reach[x] {
                reach[x] = true;
                q.push_back(x);
            }
        };
        if y % 2 == 0 {
            // Into in(v): from out(u) of a neighbour (uncapped), from out(v)
            // back along a used cell.
            for u in nbrs(v, cw, ch).into_iter().flatten().filter(|&u| open[u]) {
                add(2 * u + 1, &mut q);
            }
            if vf[v] > 0 {
                add(2 * v + 1, &mut q);
            }
        } else {
            // Into out(v): from in(v) with room, from in(w) back along v -> w.
            if inf(v) || vf[v] == 0 {
                add(2 * v, &mut q);
            }
            for (d, &f) in ef[v].iter().enumerate() {
                if let Some(w) = step(v, d).filter(|_| f > 0) {
                    add(2 * w, &mut q);
                }
            }
        }
    }
    Some((0..n).filter(|&v| open[v] && !inf(v) && reach[2 * v + 1] && !reach[2 * v]).collect())
}

/// Cut cells to straight runs (coarse cell coordinates): each 8-way chain
/// walked end to end (its two farthest cells, by a walk inside it), cells
/// off that walk by more than one taken as chains of their own, and each
/// walk simplified to within half a cell (Douglas-Peucker).
pub(super) fn runs(cut: &[usize], cw: usize) -> Vec<Vec<(f32, f32)>> {
    let pt = |i: usize| ((i % cw) as f32, (i / cw) as f32);
    let mut left: Vec<usize> = cut.to_vec();
    let mut out = Vec::new();
    let near8 = |a: usize, b: usize| {
        let (pa, pb) = (pt(a), pt(b));
        (pa.0 - pb.0).abs() <= 1.0 && (pa.1 - pb.1).abs() <= 1.0
    };
    while let Some(&seed) = left.first() {
        // The chain holding `seed`, and a walk from one end to the other.
        let walk = |from: usize, set: &[usize]| -> (usize, Vec<usize>) {
            let mut prev = vec![usize::MAX; set.len()];
            let at = set.iter().position(|&c| c == from).expect("in set");
            let mut seen = vec![false; set.len()];
            seen[at] = true;
            let mut q = VecDeque::from([at]);
            let mut last = at;
            while let Some(k) = q.pop_front() {
                last = k;
                for j in 0..set.len() {
                    if !seen[j] && near8(set[k], set[j]) {
                        seen[j] = true;
                        prev[j] = k;
                        q.push_back(j);
                    }
                }
            }
            let mut path = vec![set[last]];
            let mut k = last;
            while prev[k] != usize::MAX {
                k = prev[k];
                path.push(set[k]);
            }
            (set[last], path)
        };
        let (a, _) = walk(seed, &left);
        let (_, path) = walk(a, &left);
        let mut chain = Vec::new();
        {
            // The whole chain, to know which cells it covers.
            let mut seen = vec![false; left.len()];
            let at = left.iter().position(|&c| c == a).expect("in set");
            seen[at] = true;
            let mut q = VecDeque::from([at]);
            while let Some(k) = q.pop_front() {
                chain.push(left[k]);
                for j in 0..left.len() {
                    if !seen[j] && near8(left[k], left[j]) {
                        seen[j] = true;
                        q.push_back(j);
                    }
                }
            }
        }
        // Off the walk by more than a cell: a chain of its own next time.
        left.retain(|&c| !chain.contains(&c) || !path.iter().any(|&p| near8(p, c)));
        let pts: Vec<(f32, f32)> = path.iter().map(|&i| pt(i)).collect();
        out.push(simplify(&pts, 0.5));
    }
    out
}

/// Douglas-Peucker to within `tol`.
fn simplify(p: &[(f32, f32)], tol: f32) -> Vec<(f32, f32)> {
    if p.len() <= 2 {
        return p.to_vec();
    }
    let (a, b) = (p[0], p[p.len() - 1]);
    let off = |q: (f32, f32)| {
        let n = dist(a, b);
        if n < 1e-3 {
            dist(a, q)
        } else {
            ((b.0 - a.0) * (a.1 - q.1) - (a.0 - q.0) * (b.1 - a.1)).abs() / n
        }
    };
    let (k, d) = (1..p.len() - 1).map(|k| (k, off(p[k]))).fold((0, 0.0f32), |m, x| if x.1 > m.1 { x } else { m });
    if d <= tol {
        return vec![a, b];
    }
    let mut l = simplify(&p[..=k], tol);
    l.pop();
    l.extend(simplify(&p[k..], tol));
    l
}

/// Plan the choke (see the module's head): of home and our crystals
/// nearest home first, the most it can close off whose wall and door cost
/// at most `budget`; the whole set tried first, then one crystal, two,
/// and so on while they stay affordable. None when even one crystal (or
/// home alone, when there is none of ours) cannot be closed off.
pub(super) fn plan(g: &Game<GpuWorld>, m: &MapRead, budget: f32) -> Option<Choke> {
    let t0 = Instant::now();
    let sc = g.world.scale();
    let n = m.open.len();
    let c = m.cell as f32;
    let cell_price = g.rules.wall_cost * c / sc;
    // A clicked door's length (`doors::DOOR_WIDTHS`, 3 wall widths; the
    // module keeps it private, and `Game::door_from_click` cuts it).
    let door_len = 3.0 * g.rules.wall_width * sc;
    let door_price = g.wall_price((0.0, 0.0), (door_len, 0.0));
    // Cells to give up past: a diagonal run holds about 1.4 cells per cell
    // of length, and the pieces are priced by length, so the cells may run
    // past what the budget buys straight; the pieces' price decides.
    let most = (1.5 * (budget - door_price) / cell_price).max(0.0) as usize;
    let reach = g.rules.range * sc;
    let k_max = m.ours.len();
    let dbg = std::env::var_os("MAP_DBG").is_some();
    let try_k = |k: usize| -> Option<Choke> {
        let mut snk = m.home.clone();
        for &(cr, _, _) in &m.ours[..k] {
            for j in m.rim(g, cr) {
                snk[j] = true;
            }
        }
        let src: Vec<bool> = (0..n).map(|j| m.slime[j] && !snk[j]).collect();
        // No cut on slime, nor right by home.
        let keep: Vec<bool> = (0..n).map(|j| m.covered[j] || (m.d_home[j] != FAR && m.d_home[j] < 2)).collect();
        let Some(cut) = min_cut(&m.open, m.cw, m.ch, &src, &snk, &keep, most) else {
            if dbg {
                // Why: past the budget (and by how much), or no cut at all.
                let all = min_cut(&m.open, m.cw, m.ch, &src, &snk, &keep, 4 * n.min(4000));
                eprintln!("MAP try {k} crystals: {}", all.map_or("no cut (slime or home in the way)".into(), |c| format!("{} cells, over {most}", c.len())));
            }
            return None;
        };
        let mut ch = pieces(m, &cut, reach);
        ch.cells = cut.len();
        ch.cost = ch.pieces.iter().map(|&(a, b)| g.wall_price(a, b)).sum::<f32>() + if ch.pieces.is_empty() { 0.0 } else { door_price };
        ch.closes = m.ours[..k].iter().map(|o| o.0).collect();
        if dbg {
            eprintln!("MAP try {k} crystals: {} cells, {} pieces, cost {:.0} of {budget:.0}", ch.cells, ch.pieces.len(), ch.cost);
        }
        Some(ch).filter(|ch| ch.cost <= budget)
    };
    let mut best = try_k(k_max);
    if best.is_none() {
        for k in 1..k_max {
            match try_k(k) {
                Some(ch) => best = Some(ch),
                None => break,
            }
        }
    }
    let mut ch = best.filter(|ch| !ch.pieces.is_empty())?;
    // Laid on the grid, do the pieces (the door shut, as it is to the
    // slime) cut the slime from home? And which crystals lie behind?
    let mut shut = vec![false; n];
    for &(a, b) in &ch.pieces {
        for j in m.disc(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), dist(a, b) / 2.0 + c) {
            let q = m.centre(j);
            if dist(q, nearest(a, b, q)) <= 0.5 * c + 0.01 {
                shut[j] = true;
            }
        }
    }
    let from_home = bfs(&m.open, m.cw, m.ch, &m.home, Some(&shut));
    ch.sealed = (0..n).all(|j| !(m.slime[j] && from_home[j] != FAR));
    let cs = g.world.crystals();
    ch.behind = (1..cs.len()).filter(|&cr| cs[cr].1 > 0.0 && m.rim(g, cr).iter().any(|&j| from_home[j] != FAR && !shut[j])).collect();
    if !ch.sealed {
        // A leak: behind is everything home walks to, which says little.
        ch.behind.retain(|cr| ch.closes.contains(cr));
    }
    ch.ms = t0.elapsed().as_secs_f32() * 1000.0;
    Some(ch)
}

fn nearest(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-6 {
        return a;
    }
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
    (a.0 + t * dx, a.1 + t * dy)
}

/// The cut's wall pieces in fine cells: each run's ends pushed a cell out
/// (into the rock it meets), split so a squad by a piece's middle reaches
/// both ends (`Game::reachable`: under 1.5 of `reach` long), nearest home
/// first; the door on the cut cell the most lanes cross.
fn pieces(m: &MapRead, cut: &[usize], reach: f32) -> Choke {
    let c = m.cell as f32;
    let fine = |p: (f32, f32)| ((p.0 + 0.5) * c, (p.1 + 0.5) * c);
    let mut out = Vec::new();
    for run in runs(cut, m.cw) {
        let mut pts: Vec<(f32, f32)> = run.iter().map(|&p| fine(p)).collect();
        if pts.len() == 1 {
            // One cell: a piece across the walk through it.
            let i = m.idx(pts[0]).unwrap_or(0);
            let across = if nbrs(i, m.cw, m.ch)[0].zip(nbrs(i, m.cw, m.ch)[1]).is_some_and(|(l, r)| m.open[l] && m.open[r]) { (0.0, 1.0) } else { (1.0, 0.0) };
            let p = pts[0];
            pts = vec![(p.0 - across.0 * 0.5 * c, p.1 - across.1 * 0.5 * c), (p.0 + across.0 * 0.5 * c, p.1 + across.1 * 0.5 * c)];
        }
        let k = pts.len();
        let push = |a: (f32, f32), b: (f32, f32)| {
            let d = dist(a, b).max(1e-3);
            (a.0 + (a.0 - b.0) / d * c, a.1 + (a.1 - b.1) / d * c)
        };
        pts[0] = push(pts[0], pts[1]);
        pts[k - 1] = push(pts[k - 1], pts[k - 2]);
        for s in pts.windows(2) {
            let (a, b) = (s[0], s[1]);
            let parts = (dist(a, b) / (1.5 * reach)).ceil().max(1.0) as usize;
            for i in 0..parts {
                let f0 = i as f32 / parts as f32;
                let f1 = (i + 1) as f32 / parts as f32;
                out.push(((a.0 + (b.0 - a.0) * f0, a.1 + (b.1 - a.1) * f0), (a.0 + (b.0 - a.0) * f1, a.1 + (b.1 - a.1) * f1)));
            }
        }
    }
    let home_d = |p: (f32, f32)| m.idx(p).map_or(FAR, |i| m.d_home[i]);
    out.sort_by_key(|&(a, b)| home_d(a).min(home_d(b)));
    // The door: on the cut cell the most lanes cross (ties: the nearest
    // home), on the piece nearest it.
    let door = cut
        .iter()
        .copied()
        .max_by_key(|&i| (m.lane[i], std::cmp::Reverse(m.d_home[i])))
        .map(|i| m.centre(i))
        .and_then(|p| {
            out.iter()
                .enumerate()
                .map(|(k, &(a, b))| (k, nearest(a, b, p)))
                .min_by(|x, y| dist(x.1, p).total_cmp(&dist(y.1, p)))
                .map(|(k, q)| (q, k))
        });
    Choke { pieces: out, door, ..Choke::default() }
}

/// The debug lines (`MAP_DBG=1`).
pub(super) fn report(g: &Game<GpuWorld>, m: &MapRead, ch: Option<&Choke>, budget: f32) {
    let sc = g.world.scale();
    eprintln!(
        "MAP t {:.1} grid {}x{} cell {} fine ({:.1} dish) read {:.1} ms; ours {:?}; slime cells {}, home cells {}, lanes max {}",
        g.time(),
        m.cw,
        m.ch,
        m.cell,
        m.cell as f32 / sc,
        m.ms,
        m.ours.iter().map(|o| (o.0, o.1, if o.2 == FAR { -1 } else { o.2 as i64 })).collect::<Vec<_>>(),
        m.slime.iter().filter(|&&s| s).count(),
        m.home.iter().filter(|&&s| s).count(),
        m.lane.iter().max().copied().unwrap_or(0),
    );
    match ch {
        None => eprintln!("MAP choke none within {budget:.0}"),
        Some(ch) => {
            let len: f32 = ch.pieces.iter().map(|&(a, b)| dist(a, b) / sc).sum();
            eprintln!(
                "MAP choke {} cells, {} pieces, {len:.1} dish cells long, cost {:.0} of {budget:.0}, sealed {}, closes {:?}, behind {:?}, door {:?}, plan {:.1} ms",
                ch.cells,
                ch.pieces.len(),
                ch.cost,
                ch.sealed,
                ch.closes,
                ch.behind,
                ch.door.map(|d| (d.0 .0.round(), d.0 .1.round(), d.1)),
                ch.ms
            );
            for (k, &(a, b)) in ch.pieces.iter().enumerate() {
                eprintln!("MAP piece {k}: ({:.0},{:.0}) to ({:.0},{:.0}), {:.1} dish cells", a.0, a.1, b.0, b.1, dist(a, b) / sc);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `src` still walks to `snk` with the `cut` cells shut.
    fn leaks(open: &[bool], cw: usize, ch: usize, src: &[bool], snk: &[bool], cut: &[usize]) -> bool {
        let mut shut = vec![false; open.len()];
        for &c in cut {
            shut[c] = true;
        }
        let d = bfs(open, cw, ch, src, Some(&shut));
        (0..open.len()).any(|i| snk[i] && d[i] != FAR)
    }

    /// A grid with a rock band across it and one gap of 3: the cut is 3
    /// cells by the gap and closes it, in one run; a second gap far off
    /// makes it 4 cells in two runs.
    #[test]
    fn the_cut_is_the_gap_in_the_rock() {
        let (cw, ch) = (20, 20);
        let mut open = vec![true; cw * ch];
        for x in 0..cw {
            if !(8..11).contains(&x) {
                open[10 * cw + x] = false;
            }
        }
        let src: Vec<bool> = (0..cw * ch).map(|i| i / cw == 1).collect();
        let snk: Vec<bool> = (0..cw * ch).map(|i| i / cw == 18).collect();
        let keep = vec![false; cw * ch];
        let cut = min_cut(&open, cw, ch, &src, &snk, &keep, 50).expect("a cut");
        assert_eq!(cut.len(), 3);
        assert!(!leaks(&open, cw, ch, &src, &snk, &cut));
        assert!(cut.iter().all(|&i| (10..13).contains(&(i / cw))), "{cut:?}");
        assert_eq!(runs(&cut, cw).len(), 1);
        // Past the limit: none.
        assert!(min_cut(&open, cw, ch, &src, &snk, &keep, 2).is_none());
        // Nothing cuttable (all slime or home): none.
        let keep2 = vec![true; cw * ch];
        assert!(min_cut(&open, cw, ch, &src, &snk, &keep2, 50).is_none());
        // A second gap far off: both, in two runs.
        open[10 * cw + 2] = true;
        let cut = min_cut(&open, cw, ch, &src, &snk, &keep, 50).expect("a cut");
        assert_eq!(cut.len(), 4);
        assert!(!leaks(&open, cw, ch, &src, &snk, &cut));
        assert_eq!(runs(&cut, cw).len(), 2);
    }

    /// Of two equal gaps in a row, the cut goes by the one nearer the sink
    /// (home): the wall stands where the squad is.
    #[test]
    fn the_cut_nearest_home() {
        let (cw, ch) = (20, 30);
        let mut open = vec![true; cw * ch];
        for y in [10usize, 20] {
            for x in 0..cw {
                if !(8..10).contains(&x) {
                    open[y * cw + x] = false;
                }
            }
        }
        let src: Vec<bool> = (0..cw * ch).map(|i| i / cw == 1).collect();
        let snk: Vec<bool> = (0..cw * ch).map(|i| i / cw == 28).collect();
        let cut = min_cut(&open, cw, ch, &src, &snk, &vec![false; cw * ch], 50).expect("a cut");
        assert_eq!(cut.len(), 2);
        assert!(!leaks(&open, cw, ch, &src, &snk, &cut));
        assert!(cut.iter().all(|&i| i / cw >= 20), "{cut:?}");
    }
}
