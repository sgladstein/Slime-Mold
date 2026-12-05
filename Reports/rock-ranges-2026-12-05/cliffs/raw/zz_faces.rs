//! Scratch (not committed): the scarps' faces a planet: how many, how long, how close.
use slime_mould::mould::levelgen::{build, check, planet, ATTEMPTS};
use slime_mould::mould::map::SCARP_FACE;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seeds: Vec<u64> = a[1].split(',').map(|s| s.parse().unwrap()).collect();
    let deps: Vec<u32> = a[2].split(',').map(|s| s.parse().unwrap()).collect();
    let gap: f32 = a.get(3).map_or(40.0, |s| s.parse().unwrap());
    for &seed in &seeds {
        for &d in &deps {
            let p = planet(seed, d);
            let at = (0..ATTEMPTS).find(|&k| check(&p, &build(&p, k)).is_empty()).unwrap_or(0);
            let m = build(&p, at);
            let (w, h) = (m.w, m.h);
            if m.scarp.is_empty() { println!("s{seed} p{d} {:?} att{at} no scarps", p.biome); continue; }
            let face: Vec<bool> = (0..w * h).map(|i| m.scarp[i] & SCARP_FACE != 0).collect();
            let mut comp = vec![u32::MAX; w * h];
            let mut comps: Vec<(usize, f32)> = Vec::new(); // cells, extent
            for s in 0..w * h {
                if !face[s] || comp[s] != u32::MAX { continue; }
                let id = comps.len() as u32;
                let mut st = vec![s]; comp[s] = id;
                let (mut n, mut x0, mut x1, mut y0, mut y1) = (0usize, usize::MAX, 0, usize::MAX, 0);
                while let Some(c) = st.pop() {
                    n += 1; let (x, y) = (c % w, c / w);
                    x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y);
                    for dy in -1i64..=1 { for dx in -1i64..=1 {
                        let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                        if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 { continue; }
                        let j = ny as usize * w + nx as usize;
                        if face[j] && comp[j] == u32::MAX { comp[j] = id; st.push(j); }
                    }}
                }
                comps.push((n, (((x1 - x0) as f32).powi(2) + ((y1 - y0) as f32).powi(2)).sqrt()));
            }
            // Nearest other component within `gap` (BFS from each component's cells, 8-conn, chamfer-ish).
            let g = gap as i64;
            let mut close = vec![false; comps.len()];
            // grid hash of face cells by 16-cell bins
            let b = 16usize; let (bw, bh) = (w.div_ceil(b), h.div_ceil(b));
            let mut bins: Vec<Vec<usize>> = vec![Vec::new(); bw * bh];
            for i in 0..w * h { if face[i] { bins[(i / w / b) * bw + (i % w) / b].push(i); } }
            for i in (0..w * h).step_by(3) {
                if !face[i] { continue; }
                let me = comp[i] as usize; if close[me] { continue; }
                let (x, y) = ((i % w) as i64, (i / w) as i64);
                'o: for by in ((y - g).max(0) / b as i64)..=((y + g).min(h as i64 - 1) / b as i64) {
                    for bx in ((x - g).max(0) / b as i64)..=((x + g).min(w as i64 - 1) / b as i64) {
                        for &j in &bins[by as usize * bw + bx as usize] {
                            if comp[j] as usize != me { let (dx, dy) = ((j % w) as i64 - x, (j / w) as i64 - y); if dx * dx + dy * dy <= g * g { close[me] = true; break 'o; } }
                        }
                    }
                }
            }
            let total: usize = comps.iter().map(|c| c.0).sum();
            let short = comps.iter().filter(|c| c.1 < 40.0).count();
            let mid = comps.iter().filter(|c| c.1 >= 40.0 && c.1 < 100.0).count();
            let long = comps.iter().filter(|c| c.1 >= 100.0).count();
            let nclose = close.iter().filter(|&&c| c).count();
            let mut ext: Vec<f32> = comps.iter().map(|c| c.1).collect(); ext.sort_by(|a, b| b.total_cmp(a));
            println!("s{seed} p{d} {:?} att{at} {w}x{h} faces={} cells={} ({:.2}%) short<40={} mid={} long>=100={} close<{gap}={} top5={:?}", p.biome, comps.len(), total, 100.0 * total as f32 / (w * h) as f32, short, mid, long, nclose, ext[..ext.len().min(5)].iter().map(|v| *v as i32).collect::<Vec<_>>());
        }
    }
}
