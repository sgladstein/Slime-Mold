// The camera's view pass (src/world/view.rs): a world-sized RGBA frame
// (any producer; the GPU engine's `frame`) drawn onto a screen-sized
// buffer through the camera, with the minimap, the game's marks and the
// screen-space overlay (HUD text) on top. Passes: `prep` (each shown cell once), `base` (a thread a
// screen pixel), `draw_marks` (a workgroup a mark, claiming pixels), and
// `compose` (a thread a pixel: the marks' colours and the overlay).

struct V {
    sw: u32, sh: u32, stride: u32, ww: u32,
    wh: u32, n_marks: u32, mask: u32, overlay: u32,
    // n_lights: the point lights this frame (`lights`, `View::set_lights`).
    cx: f32, cy: f32, zoom: f32, n_lights: u32,
    // The minimap's rectangle on screen (mw 0: none).
    mx: u32, my: u32, mw: u32, mh: u32,
    // The look (`View::set_look`): 1 shades the world from the engine's
    // look and ground fields, with every walker a speck; 0 the frame only.
    // lives 1: `alive` holds each walker's energy, and a slot below 0 (empty
    // or dead) draws no speck (`View::set_alive`).
    shade: u32, n_walk: u32, lives: u32, body_density: f32,
    // The rectangle of cells `prep` works out (origin ox, oy; rw x rh):
    // the cells the screen shows and a margin of 4 for the slope, shadow
    // and blend samples.
    ox: i32, oy: i32, rw: u32, rh: u32,
    // Food's news (`View::set_news`): 1 when the engine's news and step are
    // bound; a walker whose news is more than `lag` steps old is cut off
    // from food (it withers and, with panic on, runs).
    news_on: u32, lag: u32, lean: u32,
    // The crystals drawn as hexagons (`View::set_crystals`), 0 for none.
    n_gems: u32,
    // Fine cells a cell each way (`prep`'s grid; 1 or 2 by the zoom).
    fine: u32,
    // The crystals' live charge (`View::set_charge`): crystal cells listed,
    // the game seconds since the last frame, and 0 off, 1 on, 2 a first
    // frame that only reads the charge.
    n_list: u32, dt: f32, live: u32,
    // Dense slime condenses (`View::set_dense`, 11-14): the word in `news`
    // where each walker's condensing word starts (0 off); `DENSE_BIT` marks
    // a condensed walker (the engine's `dense_word`); `ripe_at` the steps
    // a walker must be ripe to condense (`condense`); `fhalf` where the
    // fine grid's second half (the condensing weights) starts.
    // `shalf` where the specks' second half (the streaks) starts.
    dense_at: u32, ripe_at: u32, fhalf: u32, shalf: u32,
    // The engine's alarm field (`View::set_alarm`, 11-14): which germ field
    // is current (0 or 1), and the alarm that reads full (0: not shown).
    alarm_side: u32, alarm_full: f32,
    // The plants (`View::set_plants`, 11-14): the word in `news` where the
    // engine's plant blocks start (0 off; `mould::plants`).
    plant_at: u32,
    // The map's flora (`View::set_plants`, `map::Items::flora`): which
    // forms its plants take up close (`plant_layer`).
    flora: u32,
    // The Mind statuses (`View::set_minds`, Look A5, 2026-11-18): the word
    // in `news` where each walker's Mind word starts (0 off) and the engine
    // steps over which one fades as it runs out. To 2026-11-17 these two
    // words scaled the alarm's pale haze (`flush_at` replaced it).
    mind_at: u32, mind_fade: u32,
    // The scent view (`View::scent`, F2 in Larder World, 11-15): 1 dims the
    // world and washes over it the two fields a walker's sensor adds up
    // (the engine's `sense_at`): the food scent (the look's byte 3) in
    // blue with its contour lines, and the mould's trail (byte 0) in pink.
    scent_view: u32,
    // The mini-bosses' bodies (`View::set_lumps`, 2026-11-16): how many
    // lumps have a look, and each lump's centre in cells (x, y), its look
    // (`LumpLook`, 0 plain) and its strength 0-1; then each lump's look
    // left as it fades (1 whole, 0 gone: `LumpBody::remain`) and what it
    // has drunk (0-1, a leech's take: `LumpBody::fill`).
    n_lumps: u32,
    lumps: array<vec4<f32>, 4>,
    lump_fade: vec4<f32>,
    lump_fill: vec4<f32>,
    // How far each lump's members' own density sets where its look shows
    // (`LumpBody::held`: 1 out on its errand, 0 gathering).
    lump_held: vec4<f32>,
    // The crust (`View::set_crust`, 2026-11-17): the word in `news` where
    // the engine's crust block starts (0 off); the set walkers a cell's
    // block (`View::set_setting`, E2b; 0 off); a spare word (set slime's
    // look to 2026-11-18).
    // The Lure's steering field (`View::set_steer`, 2026-11-18): the word
    // in `news` where its blocks start, 0 hidden; and how far it reaches in
    // cells (`View::set_steer_reach`), 0 unknown.
    crust_at: u32, setc_at: u32, steer_reach: f32, steer_at: u32,
    // The slime's own look (`View::set_slime_look`, Look B, 2026-11-19):
    // 0 plain, 1 the Sprawler's threads (`LOOK_THREADS`); and how far
    // behind a walker its streak runs, cells (0 none). Two spare words.
    slime_look: u32, streak: f32, look_spare0: u32, look_spare1: u32,
    // The zoom the world's detail fades read (`View::set_percent`, 4K
    // thread, 2026-11-24): the screen's own pixels a cell, which `zoom`
    // is only at 100%. At a lower World detail `zoom` is the small
    // picture's pixels a cell (half at 50%), and a fade on it took the
    // ground's plates, cracks, grain and the plants' crowns away at zooms
    // where full detail shows them. Pixel sizes (a line's width, an edge's
    // blend, a speck) stay on `zoom`. Then where the squads' energy
    // shields' block starts in `news` (`View::set_shield`, 12-03; 0 none).
    look_zoom: f32, veins: f32, prey_fresh: f32, shield_at: u32,
    // Each mini-boss's tell, 0-1 (`View::set_lumps`, `LumpBody::tell`,
    // 2026-12-02): the seconds before it commits to an attack.
    lump_tell: vec4<f32>,
    // Each one's height off the ground, 0-1, and its radius in cells
    // (`LumpBody::lift`, `radius`): its shadow (`lump_cast`).
    lump_lift: vec4<f32>,
    lump_radius: vec4<f32>,
    // How far under the slime each one is, 0-1 (`LumpBody::bury`): a
    // burrower's seed diving through the sheet (`lump_mat`).
    lump_bury: vec4<f32>,
    // The way each one rushes, a unit vector (`LumpBody::dir`: a roller
    // in its roll), x then y; 0 at rest (`lump_here`'s `front`).
    lump_dir_x: vec4<f32>,
    lump_dir_y: vec4<f32>,
    // How thinly each one's members may stand and still show its look,
    // 0-1 (`LumpBody::thin`: a boss's thrown or sent slime).
    lump_thin: vec4<f32>,
    // How far each one has turned over in its roll, radians, wrapped to a
    // turn (`LumpBody::roll`): a roller's tread bands (`lump_here`).
    lump_roll: vec4<f32>,
    // `sky` 1: the planet's own light (`planet_sun`, `View::set_plants`,
    // 2026-12-03); 0 the one white sun of before (the view's tests).
    // `water_t`: the game's time in seconds (`View::set_time`), wrapped to
    // an hour, for the water's moving surface (`water_surface`).
    // `ripple`: the soldiers in water (bits 0-15), the ripples' newest
    // half (bit 16) and whether they are on (bit 17); `ripple_c2` this
    // frame's step's (wave speed x step)², 0 for no step (`ripple`).
    sky: u32, water_t: f32, ripple: u32, ripple_c2: f32,
};

@group(0) @binding(0) var<uniform> P: V;
@group(0) @binding(1) var<storage, read> world: array<u32>;
@group(0) @binding(2) var<storage, read> overlay: array<u32>;
@group(0) @binding(3) var<storage, read> marks: array<u32>;
@group(0) @binding(4) var<storage, read_write> out: array<u32>;
// The visibility hook (fog of war, not decided): a world-sized 0-1 field
// the view darkens by when `mask` is 1. Nothing fills it yet.
@group(0) @binding(5) var<storage, read> vis: array<f32>;
// Which mark each pixel shows (index + 1, 0 none); `compose` clears it.
@group(0) @binding(6) var<storage, read_write> top: array<atomic<u32>>;
// The look: a u32 a cell from the engine (mould thickness, walkers on it,
// wound, scent; a byte each), the ground a cell from the game (kind, value
// such as a wall's health or a crystal's charge), the walkers themselves
// (x, y, heading, _ in cells), and walkers a screen pixel (`specks`, which
// `base` clears as it reads).
@group(0) @binding(7) var<storage, read> look: array<u32>;
@group(0) @binding(8) var<storage, read> ground: array<u32>;
@group(0) @binding(9) var<storage, read> walkers: array<vec4<f32>>;
@group(0) @binding(10) var<storage, read_write> specks: array<atomic<u32>>;
// The sprites (`src/world/sprites/`): 3200 x 160 RGBA, twenty-five 128 px
// tiles (sprite A's body, helmet, flash, dead; six buildings, each body then
// lamp; the turret's head; the three Armour looks, each body then helmet;
// the fallen in slate and dark camo) above the same at 32 px.
@group(0) @binding(11) var<storage, read> atlas: array<u32>;
// Each shown cell's height and material, worked out once a frame by `prep`
// (rows `rw` apart from cell ox, oy). `base` reads these: a pixel needs 24
// heights (bilinear at six points) and four materials, and before this it
// worked each one out from the fields itself, which made the look cost
// 1.8-2.0 ms against 0.3 ms plain on the GTX 1070 at 1080p.
@group(0) @binding(12) var<storage, read_write> hcell: array<f32>;
@group(0) @binding(13) var<storage, read_write> mcell: array<vec4<u32>>;
@group(0) @binding(14) var<storage, read> alive: array<f32>;
// Food's news (`View::set_news`): the engine's binding 48 (the step each
// walker last heard of food, its first `n_walk` words) and its state (the
// step now, word 0); `cut` counts the cut-off walkers a world cell each
// frame (`draw_specks`), for `prep`.
@group(0) @binding(15) var<storage, read> news: array<u32>;
@group(0) @binding(16) var<storage, read> state: array<u32>;
@group(0) @binding(17) var<storage, read_write> fgrid: array<atomic<u32>>;
// The crystals (`View::set_crystals`): each one's centre and circumradius
// in cells (x, y, r, _), and a world cell's crystal (index + 1, 0 none)
// for the cells within one of a crystal's footprint, so a pixel finds the
// hexagon its edge cuts through.
@group(0) @binding(18) var<storage, read> gems: array<vec4<f32>>;
@group(0) @binding(19) var<storage, read> gem_cell: array<u32>;
// Point lights (`View::set_lights`, 2026-11-14; binding 20, after the
// graphics thread's 15-19): two vec4s each, (x, y,
// reach, lift) in world cells and (r, g, b, strength) in colour units.
// They are things that give off light in the game (a bullet in flight,
// a burst for its first tenth of a second, a muzzle as it fires), and
// they light the world's own relief in `shaded`: the mould's height and
// gloss catch them, bare agar dimly, as Noita lights its world from a
// spell's light (Reports/noita-spell-look-2026-11-14.md).
@group(0) @binding(20) var<storage, read> lights: array<vec4<f32>>;
// The crystals' live charge (`View::set_charge`): the engine's charge a
// cell; each listed crystal cell's charge last frame and how fast it is
// being taken (`drain`); the crystal cells listed.
@group(0) @binding(21) var<storage, read> charge: array<f32>;
@group(0) @binding(22) var<storage, read_write> heat: array<vec2<f32>>;
@group(0) @binding(24) var<storage, read> gem_list: array<u32>;
// Each shown cell's hard terrain (rock, wall, rubble), worked out by `prep`
// for `terrain_over` (whole cells, rows `rw / fine` apart from cell ox, oy; `tidx`): byte 0 the cells'
// occupancy smoothed over 3 x 3 (1 2 1), byte 1 the height (0-4 cells),
// byte 2 the kind, byte 3 its value (a wall's health; rock's elevation).
// Binding 23 (20 is the lights, 21, 22 and 24 the live charge).
@group(0) @binding(23) var<storage, read_write> tcell: array<u32>;
// The engine's two germ fields (`View::set_alarm`, 11-14; bindings agreed
// with the slime-look thread): three blocks of cells each, germ, alarm,
// gas; `alarm_side` says which is current.
@group(0) @binding(25) var<storage, read> germ0: array<f32>;
@group(0) @binding(26) var<storage, read> germ1: array<f32>;
// Each walker's life word, the engine's `spec` (`View::set_life`, Look B
// 2026-11-20): bits 9-10 its state (0 walker, 1 spore, 2 dormant, 3 dead,
// the engine's `state`); `look_spare0` is 1 when it is bound. Read only by
// the Sleeper's look.
@group(0) @binding(27) var<storage, read> life_words: array<u32>;
// The engine's damage memory (`View::set_scar`, Look B 2026-11-20): its
// `crater` buffer, the crater's countdown a cell and then the Grudge's scar
// a cell, f32 bits; `look_spare1` is 1 when it is bound. Read only by the
// Grudge's look.
@group(0) @binding(28) var<storage, read> scar_words: array<u32>;
// The water's ripples (`View::set_waders`, 12-04): two halves of a wave
// height a world cell, then the soldiers in water (x, y, radius, _).
@group(0) @binding(29) var<storage, read_write> ripple_words: array<f32>;
// The trees at each drawn pixel, five words a pixel (`trees` writes them,
// `base` reads them; `tree_cached`).
@group(0) @binding(30) var<storage, read_write> tcache: array<u32>;

fn unpack(c: u32) -> vec3<f32> {
    return vec3<f32>(f32(c & 255u), f32((c >> 8u) & 255u), f32((c >> 16u) & 255u));
}

fn pack(c: vec3<f32>) -> u32 {
    let q = vec3<u32>(clamp(c, vec3<f32>(0.0), vec3<f32>(255.0)) + vec3<f32>(0.5));
    return q.x | (q.y << 8u) | (q.z << 16u) | (255u << 24u);
}

fn cell(x: f32, y: f32) -> vec3<f32> {
    let ix = min(u32(max(x, 0.0)), P.ww - 1u);
    let iy = min(u32(max(y, 0.0)), P.wh - 1u);
    var c = unpack(world[iy * P.ww + ix]);
    if (P.mask == 1u) { c *= 0.3 + 0.7 * clamp(vis[iy * P.ww + ix], 0.0, 1.0); }
    return c;
}

// The mean of k x k samples spread over a box `size` cells wide from (x, y).
fn boxed(x: f32, y: f32, size: f32, k: u32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    let d = size / f32(k);
    for (var j = 0u; j < k; j++) {
        for (var i = 0u; i < k; i++) {
            let sx = x + (f32(i) + 0.5) * d; let sy = y + (f32(j) + 0.5) * d;
            if (P.shade == 1u) { sum += far_cell(sx, sy); } else { sum += cell(sx, sy); }
        }
    }
    return sum / f32(k * k);
}

// The far view's colour of the cell at (x, y), with the look on: the
// shaded view's own materials a cell at a time, under flat light, for the
// whole map below zoom 1 and the minimap at every zoom. Before 11-15 both
// drew the engine's raw colour (navy ground, brown rock, crystals brighter
// than the slime), a different picture from the game's (the planet review,
// item 1).
fn far_cell(x: f32, y: f32) -> vec3<f32> {
    if (x < 0.0 || y < 0.0 || x >= f32(P.ww) || y >= f32(P.wh)) { return BACK; }
    let ix = i32(x); let iy = i32(y);
    let i = cidx(ix, iy);
    let g = ground[i];
    let kind = g & 15u;
    let th = byte(look[i], 0u);
    // The far view has no walker count: the level's colour in full.
    mk_near = 1.0;
    var m = cell_mat(ix, iy, th, 0.0, 0.0);
    var c = m.albedo;
    // Deep water's darkness, drawn at the pixel in the shaded view.
    if (kind == WET && ((g >> 4u) & 7u) == SOIL_DEEP) { c = mix(c, deep_rgb(), 0.7 * m.vis); }
    // The plants over the ground, by their cover, as `plant_layer` lays them.
    let pd = plant_d(i);
    if (pd > 0.0) { c = mix(c, plant_rgb(plant_k(i)), plant_cover(pd) * m.vis); }
    // Hard terrain and crystals are drawn over the material in the shaded
    // view; here their own colours.
    if (kind == ROCK || kind == WALL || kind == DOOR) { c = ter_cell(ter_pack(ix, iy)).xyz; }
    if (kind == CRYSTAL && P.n_gems > 0u) {
        let v = byte(g, 1u);
        c = mix(c, mix(vec3<f32>(50.0, 50.0, 48.0), vec3<f32>(38.0, 142.0, 165.0) + vec3<f32>(10.0, 70.0, 75.0) * 0.6, v), 1.0 - 0.8 * (1.0 - m.vis));
    }
    if (P.mask == 1u) { c *= 0.3 + 0.7 * clamp(vis[i], 0.0, 1.0); }
    return c;
}

fn in_minimap(x: u32, y: u32) -> bool {
    return P.mw > 0u && x + 1u >= P.mx && x <= P.mx + P.mw && y + 1u >= P.my && y <= P.my + P.mh;
}


// ---- The look: the world shaded from the simulation's own fields ----
//
// Height is what is there: mould thickness (the trail's brightness, the
// same number the colour ramp uses), rock, a wall's health, a crystal's
// charge, rubble. Light comes from the top left; slopes of that height
// field catch it or turn away, thick mould is glossy, tall things cast a
// short shadow. Nothing is drawn that is not a field: no outlines, no
// textures, no thresholds on graded quantities (owner, 2026-11-09/10).

const AGAR: u32 = 0u;
const WET: u32 = 1u;
const ROCK: u32 = 2u;
const WALL: u32 = 3u;
const RUBBLE: u32 = 4u;
// Rubble (a wall cell the slime ate to 0) is ground in the simulation, so
// it is drawn as ground (`cell_mat_c`, `ground_cell`): gravel, a fine cell
// a stone, each lighter or darker, in the worn wall's warm grey, with the
// slime drawn over it as over any ground. Until 2026-11-16 it was hard
// terrain, a low wall with the wall's own outline drawn over the slime: a
// ring three-quarters eaten still looked whole while slime crossed it, so
// the slime seemed to climb over walls (Reports/walls-2026-11-16).
const RUBBLE_RGB: vec3<f32> = vec3<f32>(52.0, 47.0, 41.0);
fn rubble_rgb(ix: i32, iy: i32) -> vec3<f32> {
    return RUBBLE_RGB * (0.75 + 0.5 * hash2(vec2<f32>(f32(ix), f32(iy))));
}
const CRYSTAL: u32 = 5u;
// A door (`look::Ground::Door`): a wall's cells the soldiers walk through
// and the slime still has to eat. Hard terrain like a wall, lower, a
// timber brown that darkens with its health as a wall's does, with the
// plain bevel of rock rather than the hedge's grain and a grate of bars a
// cell apart (`terrain_top`), so it reads as a built gate in the wall
// (walls thread, 2026-11-16). A slate blue first read as water in a ring
// standing in a lake.
const DOOR: u32 = 6u;
const LIGHT: vec3<f32> = vec3<f32>(-0.42, -0.58, 0.70);

fn cidx(ix: i32, iy: i32) -> u32 {
    let x = u32(clamp(ix, 0, i32(P.ww) - 1));
    let y = u32(clamp(iy, 0, i32(P.wh) - 1));
    return y * P.ww + x;
}

fn byte(v: u32, k: u32) -> f32 { return f32((v >> (8u * k)) & 255u) / 255.0; }

// **Plants** (11-14, the plants thread to the graphics lead's spec): a
// ground layer between the soil and the slime, all from the engine's
// fields (`news` from `plant_at`: blocks of cells, the engine's
// `PB_KIND` 1, plants 2, fire's heat 4, char 6). Each kind's colour is
// desaturated, cool and darker than the slime, so the slime stays the most
// saturated warm thing on screen; the cover is 1 - exp(-k density), so no
// edge is drawn where plants thin out.
fn pblock(b: u32, i: u32) -> u32 { return news[P.plant_at + b * P.ww * P.wh + i]; }
fn plant_d(i: u32) -> f32 { if (P.plant_at == 0u) { return 0.0; } return bitcast<f32>(pblock(2u, i)); }
fn plant_k(i: u32) -> u32 { return pblock(1u, i) & 3u; }
fn plant_heat(i: u32) -> f32 { if (P.plant_at == 0u) { return 0.0; } return bitcast<f32>(pblock(4u, i)); }
fn plant_char(i: u32) -> f32 { if (P.plant_at == 0u) { return 0.0; } return bitcast<f32>(pblock(6u, i)); }
// How fresh a cell's fire is (the engine's `PB_FRESH`, 1 as it catches).
fn plant_fresh(i: u32) -> f32 { return bitcast<f32>(pblock(8u, i)); }
// The ground's moisture in cell (ix, iy) (`plants::moisture`, block 7):
// 1 at water and up to 0.4 wetter within 8 cells of it.
fn plant_moist(ix: i32, iy: i32) -> f32 { if (P.plant_at == 0u) { return 0.0; } return bitcast<f32>(pblock(7u, cidx(ix, iy))); }
// Heat and freshness at world point (x, y), bilinear: a crown's flame
// takes them at its centre (`plant_kind_layer`).
fn heat_lin(x: f32, y: f32) -> vec2<f32> {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    let a = cidx(ix, iy); let b = cidx(ix + 1, iy); let c = cidx(ix, iy + 1); let d = cidx(ix + 1, iy + 1);
    let h = mix(mix(plant_heat(a), plant_heat(b), tx), mix(plant_heat(c), plant_heat(d), tx), ty);
    let f = mix(mix(plant_fresh(a), plant_fresh(b), tx), mix(plant_fresh(c), plant_fresh(d), tx), ty);
    return vec2<f32>(h, f);
}
// Muted dark blue-green, each kind told apart by value (graphics lead,
// 11-14: below the slime's thin film in value, darker and bluer than the
// team olive, no gold): jungle darkest (a raised mass whose lit crowns
// read), reeds teal, meadow a little lighter, scrub dusty. Before
// (18:20Z to 21:30Z) meadow was (68, 76, 48), an olive that the owner
// called "mostly just green blobs" (19:26Z). Green, hue about 130-150
// (graphics lead 21:56Z): the first per-pixel cut, jungle (18,42,40) and
// reeds (32,56,54), sat at hue ~175 by the crystals' cyan, which is
// theirs alone (art rule 3), and took their pop on the thumbnails.
fn plant_rgb(k: u32) -> vec3<f32> {
    if (k == 1u) { return vec3<f32>(20.0, 42.0, 28.0); }
    if (k == 2u) { return vec3<f32>(34.0, 56.0, 40.0); }
    if (k == 3u) { return vec3<f32>(54.0, 54.0, 42.0); }
    return vec3<f32>(40.0, 60.0, 40.0);
}
// Each kind's height at full density (jungle tall, meadow low).
// (Graphics lead's review 11-14 18:20Z: the first heights, 0.6, 0.4, 0.2
// and 0.15, read flat; at these the jungle gets a canopy texture.)
fn plant_h(k: u32) -> f32 {
    if (k == 1u) { return 1.2; }
    if (k == 2u) { return 0.8; }
    if (k == 3u) { return 0.4; }
    return 0.25;
}
fn plant_cover(d: f32) -> f32 { return 1.0 - exp(-3.0 * d); }
// Burnt ground: the soil toward a dark warm grey-brown by the char (the
// plants that burnt there, so jungle leaves darker ground than meadow).
// The first cut mixed toward (11, 11, 12) and read as holes, next to the
// black spots the owner already asked about in the mould.
// Graphics lead 11-14 21:26Z: the brown read as a muddy blur; char is a
// near-black grey with a crisp edge (`shaded`), lighter than the first
// cut's (11, 11, 12), which read as holes.
const CHAR_RGB: vec3<f32> = vec3<f32>(25.0, 24.0, 23.0);
// The plants' fields at world point (`x`, `y`) in cells: the cubic
// B-spline of the 4 x 4 cells round it (as `cells_height` samples the
// height), per pixel, so nothing is stair-stepped at the owner's zoom 24
// (11-14 20:21Z: "the graphics quality should match that"). `d` is each
// kind's density (meadow, jungle, reeds, scrub), with the fire's heat
// and the char in the same 16 reads. Before (18:20Z to 21:30Z) the plants
// were mixed into each cell's material through a 3 x 3 Gaussian and
// blended between cells: soft blobs with no texture.
// `young` (2026-12-12, burns heal in stages) is the density-weighted sum
// of the kind word's pioneer bit (a burn growing back, engine.wgsl
// `PK_PIONEER`), read from the same word as the kind: no extra read.
struct PlantPx { d: vec4<f32>, heat: f32, char: f32, fresh: f32, young: f32 }
fn plant_px(x: f32, y: f32) -> PlantPx {
    var o: PlantPx;
    o.d = vec4<f32>(0.0); o.heat = 0.0; o.char = 0.0; o.fresh = 0.0; o.young = 0.0;
    if (P.plant_at == 0u) { return o; }
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let wx = bspline(fx - floor(fx)); let wy = bspline(fy - floor(fy));
    for (var j = 0; j < 4; j++) {
        for (var q = 0; q < 4; q++) {
            let w = wx[q] * wy[j];
            let c = cidx(ix - 1 + q, iy - 1 + j);
            let d = plant_d(c);
            if (d > 0.0) {
                let kw = pblock(1u, c);
                let k = kw & 3u;
                o.d += w * d * vec4<f32>(f32(k == 0u), f32(k == 1u), f32(k == 2u), f32(k == 3u));
                o.young += w * d * f32((kw >> 10u) & 1u);
            }
            let hc = plant_heat(c);
            o.heat += w * hc;
            if (hc > 0.0) { o.fresh += w * plant_fresh(c); }
            o.char += w * plant_char(c);
        }
    }
    return o;
}

// **Crust** (the simulation-use plan's E1a, 2026-11-17; `BigDish::crust`):
// ground that remembers the slime, 0 to 1 a cell. Drawn as satin patches
// on the bare ground (the readability review's pick: value, hue and the
// gold are all taken, gloss is free): a two-octave value noise about a
// cell across, and a pixel is in a patch where the noise is under the
// crust's level, so the crust sets the share of ground glazed, each patch
// edge is a pixel wide at any zoom, and no line is drawn at any crust
// level. Inside, the ground lifts a little and cools; the patch's rim
// toward the light catches a thin highlight and the far rim a shadow, as
// a varnish would. Zoomed out past the patches' size it fades to their
// mean, a faint cool lift by the crust.
const CRUST_FREQ: f32 = 0.8;
fn crust_c(ix: i32, iy: i32) -> f32 { return bitcast<f32>(news[P.crust_at + cidx(ix, iy)]); }
fn crust_lin(x: f32, y: f32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    return mix(mix(crust_c(ix, iy), crust_c(ix + 1, iy), tx), mix(crust_c(ix, iy + 1), crust_c(ix + 1, iy + 1), tx), ty);
}
fn crust_noise(p: vec2<f32>) -> f32 { return 0.65 * vnoise(p) + 0.35 * vnoise(p * 2.7 + vec2<f32>(17.0, 5.0)); }
// The ground's albedo `a` with the crust at (x, y) laid over it, `gv` how
// much of the bare ground shows (1 bare, 0 under the slime).
fn crust_over(a: vec3<f32>, x: f32, y: f32, gv: f32) -> vec3<f32> {
    if (P.crust_at == 0u || gv <= 0.0) { return a; }
    let cv = crust_lin(x, y);
    if (cv <= 0.01) { return a; }
    let satin = a * 1.12 + vec3<f32>(3.0, 5.0, 8.0);
    // Cells a pixel, against the patches' size: past about half a patch
    // a pixel, the mean cover only.
    let px = 1.0 / P.zoom;
    let far = smoothstep(0.25, 0.6, px * CRUST_FREQ);
    // The noise's spread is about 0.2-0.8 (mean 0.5): the crust maps onto
    // it, so a full crust glazes nearly all the ground and a thin one a few
    // flecks (from 0.15 up, the first try's floor, a crust under 0.2 drew
    // nothing).
    let t = 0.3 + 0.5 * cv;
    var o = a;
    if (far < 1.0) {
        let p = vec2<f32>(x, y) * CRUST_FREQ;
        let nz = crust_noise(p);
        let w = max(px * CRUST_FREQ * 0.6, 0.004);
        let inside = smoothstep(-w, w, t - nz);
        if (inside > 0.0) {
            // The rim: the band inside the edge some 3 pixels deep (at
            // most a fifth of a cell), lit where the patch's outward normal
            // (up the noise) faces the light.
            let d = 0.35;
            let g = vec2<f32>(crust_noise(p + vec2<f32>(d, 0.0)) - crust_noise(p - vec2<f32>(d, 0.0)), crust_noise(p + vec2<f32>(0.0, d)) - crust_noise(p - vec2<f32>(0.0, d)));
            let gn = g / max(length(g), 1e-5);
            let band = 1.0 - smoothstep(w, w + min(3.0 * px, 0.2) * CRUST_FREQ * 0.6, t - nz);
            let lit = dot(gn, normalize(LIGHT.xy));
            var c = satin;
            c += vec3<f32>(34.0, 34.0, 36.0) * band * max(lit, 0.0);
            c *= 1.0 - 0.18 * band * max(-lit, 0.0);
            o = mix(a, c, inside);
        }
    }
    let mean = mix(a, satin, clamp(1.1 * cv, 0.0, 1.0));
    return mix(mix(o, mean, far), a, 1.0 - gv);
}

// One kind's plants at (x, y) as round crowns on a jittered grid `s`
// cells apart (squashed `stretch` times along y for reeds), each crown's
// radius `r0` of the spacing times the square root of the kind's density
// there, so the share of ground a kind covers follows its density: a
// thin stand is scattered tufts with ground between, a full one closes
// up, and as fire eats the plants each crown shrinks and goes. The
// crown's own dome lights it (`lit`), so a canopy reads as a raised mass
// of lit crowns and shaded gaps. `a` is the crown's cover, antialiased
// over about a pixel; `tone` is the crown's own hash (a little value and
// hue each). No stamp or sprite: a crown's size is the field's value.
struct Crown { a: f32, lit: f32, tone: f32, dome: f32, at: vec2<f32>, sh: f32 }
// One kind's form on one flora (`flora_form`): the grid's spacing `s`,
// the crown's radius `r0` of it, `stretch` along y, the outline's `lobe`
// and the dome's `relief`, its `shape` (0 a lobed dome, 1 a blade, 2 a
// thorny star, 3 a cap with a dark eye, 4 a ring), `clump` (how much
// the crowns gather into patches, by a slow noise at their centres, the
// cover staying with the density) and its colour; `wet` gathers the
// patches onto the wettest ground (the moisture field, so along the
// water) instead of the noise alone, and `tip` (when not zero) is the
// colour each crown's top turns toward. `fall` (when not zero) is how far
// each crown's shadow falls from it, away from the light, in its own
// radius: a plant that stands up off the ground (`sh` in `Crown`, the
// share of the point in a crown's shadow).
struct Form { s: f32, r0: f32, stretch: f32, lobe: f32, relief: f32, shape: u32, clump: f32, col: vec3<f32>, wet: f32, tip: vec3<f32>, fall: f32, dense: f32 }
// `lobe` ruffles each crown's outline (five to eight lobes, so a grass tuft is
// spiky and a tree's crown leafy, not a pebble: the first cut's round
// domes read as cobbles, and seven deep lobes on every tuft as stars);
// `relief` is how strongly its dome is lit. `dense` (0-1) is how much the
// clumps follow the kind's own density instead of their noise.
// sin(n theta + phi) for the unit vector u = (cos theta, sin theta).
fn lobe_wave(u: vec2<f32>, n: u32, phi: f32) -> f32 {
    let u2 = vec2<f32>(u.x * u.x - u.y * u.y, 2.0 * u.x * u.y);
    let u4 = vec2<f32>(u2.x * u2.x - u2.y * u2.y, 2.0 * u2.x * u2.y);
    var z = vec2<f32>(u4.x * u.x - u4.y * u.y, u4.x * u.y + u4.y * u.x);
    if (n >= 6u) { z = vec2<f32>(u4.x * u2.x - u4.y * u2.y, u4.x * u2.y + u4.y * u2.x); }
    if (n >= 7u) { let z6 = z; z = vec2<f32>(z6.x * u.x - z6.y * u.y, z6.x * u.y + z6.y * u.x); }
    if (n >= 8u) { z = vec2<f32>(u4.x * u4.x - u4.y * u4.y, 2.0 * u4.x * u4.y); }
    return z.y * cos(phi) + z.x * sin(phi);
}

fn crowns(x: f32, y: f32, fm: Form, dk: f32, seed: f32) -> Crown {
    var o: Crown;
    o.a = 0.0; o.lit = 1.0; o.tone = 0.5; o.dome = 0.0; o.at = vec2<f32>(x, y); o.sh = 0.0;
    let s = fm.s;
    let q = vec2<f32>(x, y / fm.stretch) / s;
    let qi = floor(q);
    let rr = fm.r0 * sqrt(min(dk, 1.0));
    let aa = 1.2 / (P.zoom * s);
    let l = normalize(LIGHT);
    // Toward the light in the grid's own units (y squashed by `stretch`).
    let toward = normalize(vec2<f32>(l.x, l.y / fm.stretch));
    var top = -1.0;
    // The seen crown's normal, how far inside its edge this point lies and
    // its radius and middle (grid units), and the most shade any other
    // crown casts here (team C, below).
    var topn = vec3<f32>(0.0, 0.0, 1.0);
    var topin = 0.0;
    var topr = 1.0;
    var topc = vec2<f32>(0.0);
    var shv: array<f32, 9>;
    var shc: array<vec2<f32>, 9>;
    var nsh = 0u;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = qi + vec2<f32>(f32(i), f32(j));
            let h1 = hash2(c + seed);
            let h2 = hash2(c + seed + 17.3);
            let h3 = hash2(c + seed + 41.9);
            // Jittered over 0.8 of the cell (0.7 before; team C: the jungle
            // floor's crowns stood in visible rows).
            let ctr = c + 0.1 + 0.8 * vec2<f32>(h1, h2);
            var r = rr * select(0.6 + 0.4 * h3, 0.4 + 0.8 * h3 * h3, fm.shape == 5u);
            // A crown too far to touch this point, or to shade it, is
            // passed over before its clump's noise and moisture reads
            // (frame cost pass, 11-21: those were most of a clumped kind's
            // cost, paid for all nine neighbours). Its radius is at most
            // `r` x (1 + 0.45 clump); a blade's squeeze shortens a
            // distance at most to 0.45 of itself; the shadow's point lies
            // `fall` radii toward the light and touches within r + aa / 2.
            // Only crowns that add nothing are skipped: the same picture.
            let rmax = r * (1.0 + 0.45 * fm.clump);
            let d0 = length(q - ctr) * select(1.0, 0.45, fm.shape == 1u);
            let far = d0 > rmax * select(1.0 + fm.lobe, 2.4, fm.shape == 1u) + aa;
            let unshaded = fm.fall <= 0.0 || d0 - select(1.0, 0.45, fm.shape == 1u) * fm.fall * rmax > rmax + 0.5 * aa;
            if (far && unshaded) { continue; }
            if (fm.clump > 0.0) {
                // Patches: big where a slow noise is high, none where low;
                // a denser stand fills more of the ground between.
                var g = vnoise(ctr * s / 5.0 + seed);
                if (fm.wet > 0.0) {
                    let mo = plant_moist(i32(floor(ctr.x * s)), i32(floor(ctr.y * s * fm.stretch)));
                    g = mix(g, smoothstep(0.55, 0.95, mo) + 0.3 * (g - 0.5), fm.wet);
                }
                // Clumps where the stand is thick (the Barrens' scrub bands,
                // 12-12): scrub is held to half the soil (`plants::KIND`),
                // so 0.2-0.45 is its range.
                if (fm.dense > 0.0) {
                    g = mix(g, smoothstep(0.2, 0.45, dk) + 0.3 * (g - 0.5), fm.dense);
                }
                r *= mix(1.0, 1.45 * smoothstep(0.3, 0.7, g + 0.5 * (dk - 0.5)), fm.clump);
            }
            if (r <= 0.0) { continue; }
            var rel = q - ctr;
            var reach = r * (1.0 + fm.lobe);
            // The crown's shadow (planets 2 and 3's plants, Look C
            // 2026-11-20): this point moved toward the light by `fall`
            // radii lands in the crown, drawn as the crown's plain outline
            // (no lobes or thorns: a shadow on dust is soft), a little
            // smaller, with a soft edge. Within the 3 x 3 cells looked at
            // while fall x r stays under about 0.6 of the spacing.
            var srel = rel + toward * (fm.fall * r);
            if (fm.shape == 1u) {
                // A blade: a thin ellipse leaning up to 35 degrees.
                let t = (h1 - 0.5) * 1.2;
                let cs = cos(t); let sn = sin(t);
                rel = vec2<f32>(cs * rel.x - sn * rel.y, sn * rel.x + cs * rel.y) * vec2<f32>(2.2, 0.45);
                srel = vec2<f32>(cs * srel.x - sn * srel.y, sn * srel.x + cs * srel.y) * vec2<f32>(2.2, 0.45);
                reach = r * 2.4;
            }
            if (fm.fall > 0.0) {
                let shj = clamp((0.85 * r - length(srel)) / (aa + 0.3 * r) + 0.5, 0.0, 1.0);
                o.sh = max(o.sh, shj);
                // Whose shade: another crown's falls on this one's flank
                // (sorted out once the seen crown is known, below).
                if (shj > 0.0 && nsh < 9u) { shv[nsh] = shj; shc[nsh] = ctr; nsh++; }
            }
            let dd = length(rel);
            if (dd > reach + aa) { continue; }
            var re = r;
            if (fm.shape == 2u) {
                // Thorns: nine to twelve sharp points (atan2 and sin only
                // here, on the planets that grow thorns).
                let ang = atan2(rel.y, rel.x);
                let w = pow(0.5 + 0.5 * sin((9.0 + floor(4.0 * h2)) * ang + 6.2831853 * h1), 3.0);
                re = r * (1.0 - 0.5 * fm.lobe + 1.5 * fm.lobe * w);
            } else if (fm.shape == 5u) {
                // A bush's outline: lumpy, by a noise round its rim, not a
                // star of even lobes (team A, 12-04).
                re = r * (0.78 + 0.44 * vnoise(rel / max(r, 1e-4) * 1.6 + vec2<f32>(h1, h2) * 40.0));
            } else if (fm.lobe > 0.0) {
                // sin(n theta + phi) without the angle: (cos theta, sin theta)
                // to the n-th power as a complex number (`lobe_wave`); atan2 and
                // sin cost the 1070 0.03 ms at zoom 6 and 24 (performance
                // thread, 11-15), and the pixels match to 1/255.
                // Two sets of lobes, of different counts and phase (team C:
                // one set of five to eight even lobes on every crown read as
                // a stamped star across the jungle floor).
                let uu = rel / max(dd, 1e-20);
                re = r * (1.0 + fm.lobe * (0.65 * lobe_wave(uu, 5u + u32(floor(4.0 * h2)), 6.2831853 * h1) + 0.45 * lobe_wave(uu, 5u + u32(floor(4.0 * h3)), 6.2831853 * h2 + 1.7)));
            }
            var a = clamp((re - dd) / aa + 0.5, 0.0, 1.0);
            if (fm.shape == 4u) { a = min(a, clamp((dd - 0.5 * re) / aa + 0.5, 0.0, 1.0)); }
            if (a <= 0.0) { continue; }
            let u = min(dd / max(re, 1e-4), 1.0);
            var dome = sqrt(1.0 - u * u);
            if (fm.shape == 4u) { dome = sqrt(max(1.0 - pow((u - 0.75) / 0.25, 2.0), 0.0)); }
            o.a = max(o.a, a);
            // The highest dome over this point is the crown seen.
            if (dome > top) {
                top = dome;
                var n = normalize(vec3<f32>(rel / max(r, 1e-4), max(dome, 0.05)));
                if (fm.shape == 5u) {
                    // A leafy bush (team A's ecosystem, 12-04: a wood's
                    // mantle): its dome broken into leaf clumps by a fine
                    // noise's slope, as a tree's crown is, so a thicket
                    // reads as foliage and not as smooth beads.
                    let lq = vec2<f32>(x, y) * 1.8 + seed;
                    let e = 0.3;
                    let gx = vnoise(lq + vec2<f32>(e, 0.0)) - vnoise(lq - vec2<f32>(e, 0.0));
                    let gy = vnoise(lq + vec2<f32>(0.0, e)) - vnoise(lq - vec2<f32>(0.0, e));
                    n = normalize(n + vec3<f32>(-gx, -gy, 0.0) * 1.8 * smoothstep(3.0, 8.0, P.zoom));
                }
                o.lit = (1.0 + fm.relief * (dot(n, l) - l.z)) * (1.0 - 0.35 * fm.relief * (1.0 - dome));
                // A cap's dark eye (fungi, lichen rosettes).
                if (fm.shape == 3u) { o.lit *= 0.55 + 0.45 * smoothstep(0.12, 0.42, u); }
                o.tone = h3;
                o.dome = dome;
                o.at = vec2<f32>(ctr.x * s, ctr.y * s * fm.stretch);
                topn = n; topin = re - dd; topr = r; topc = ctr;
            }
        }
    }
    // **Team C's leafy crowns** (2026-12-04): a canopy kind's crown up close
    // (the jungle's floor, a fen's or a highland's thicket) as leaf clusters
    // (`leaf_cells`), each a little dome lit by the sun, holes into the shade
    // between them, its edge ragged by the clusters, and the shade its
    // neighbours cast on its flank. Before, each crown was one smooth
    // lobed dome, all alike: a stamped carpet of green stars.
    if (fm.shape == 0u && fm.relief >= 0.5 && o.a > 0.0 && top >= 0.0) {
        let lsz = 0.3 * topr;
        let zf = smoothstep(4.0, 8.0, lsz * s * P.zoom);
        if (zf > 0.0) {
            let lc = leaf_cells(q / lsz, seed * 1.3 + o.tone * 17.0);
            let rc = 0.5 + 0.4 * lc.w;
            let u1 = min(length(lc.xy) / rc, 1.0);
            let hcl = sqrt(1.0 - u1 * u1);
            let n2 = normalize(topn + vec3<f32>(lc.xy / rc * 0.8, 0.0) * zf);
            o.lit = (1.0 + 1.25 * fm.relief * (dot(n2, l) - l.z)) * (1.0 - 0.35 * fm.relief * (1.0 - o.dome));
            o.lit *= 1.0 - 0.5 * zf * (1.0 - smoothstep(0.0, 0.45, hcl));
            o.lit *= 0.94 + 0.12 * lc.w;
            // The edge in clusters: past the last whole one, ground.
            o.a *= 1.0 - zf * (1.0 - smoothstep(0.15 * lsz, 1.1 * lsz, topin)) * (1.0 - smoothstep(0.1, 0.55, hcl));
        }
        // The taller neighbours' shade on this crown's lower flank.
        if (fm.fall > 0.0) {
            var other = 0.0;
            for (var k = 0u; k < nsh; k++) {
                let dc = shc[k] - topc;
                if (dot(dc, dc) > 1e-6) { other = max(other, shv[k]); }
            }
            o.lit *= 1.0 - 0.45 * other * (1.0 - 0.6 * o.dome);
        }
    }
    return o;
}

// **Trees** (2026-12-04, the trees thread; the owner 06:55Z on the
// mock-up drawn by this shader alone: "Your tree/plants look like floating
// green clouds"). Trees are map things now: the planet generator stands
// them (`levelgen::plant_trees`), the engine holds them a word a site in
// plant block 9 (`big::tree_word`) and burns them (`treeburn`). Each is
// drawn from its word: a crown of leaf clusters with height, lit by the
// sun and dark in its folds and at its foot, over the dark ring it casts
// on the ground at its foot and its shadow down the sun, which starts at
// the trunk (the mock-up's shadow floated a crown's width off), on the
// land's height where it falls (`land_at`). Forms by
// biome (`map::tree_form`); burning, the leaves go to char and embers and
// the bare branches show, then a charred snag. Under the slime as the plants are.
// Tried first (the mock-up, `planet-polish-mock-view.patch`): a soft
// four-lobed disc a hash per block with a shadow offset off it, nothing in
// the map or the game.
struct TreePx {
    // The crowns' cover, their colour (premultiplied), the shadow and
    // the dark ring on the ground, the burning crowns' light.
    cover: f32, rgb: vec3<f32>, sh: f32, ao: f32, glow: vec3<f32>,
    // The seen surface's height (cells) and the seen tree's sort key.
    top: f32, key: f32,
    // How deep in a wood's floor this point lies (team C, 12-05: the
    // ground under and round the crowns, 0 open to 1 at a trunk).
    fl: f32,
}
// A wilting crown (slime thick on its trunk): the slime's depth at the
// trunk (`film_th`) from which it starts and is full, how much of the
// leaves it takes at full, and the leaves' brown.
const TREE_WILT_TH: vec2<f32> = vec2<f32>(0.25, 0.55);
const TREE_WILT_LEAF: f32 = 0.55;
const TREE_WILT_RGB: vec3<f32> = vec3<f32>(78.0, 62.0, 30.0);
// How dark a crown's shadow is on the ground, and a trunk's.
const TREE_SHADE: f32 = 0.5;
const TREE_TRUNK_SHADE: f32 = 0.55;
// The dark ring at a tree's foot.
const TREE_AO: f32 = 0.45;
// Trees turning (team A, 12-05): how far a turning crown goes, and its
// yellow-olive and rust (times its own green's value). Gold and copper
// were tried first: team C's review found them too close to the slime's
// amber and to fire, where a player must find slime at a glance.
const TREE_TURN: f32 = 0.65;
const TREE_GOLD: vec3<f32> = vec3<f32>(1.08, 1.0, 0.46);
const TREE_COPPER: vec3<f32> = vec3<f32>(1.0, 0.68, 0.44);
// Whether `tree_px` is wanted for the ground (shadows, the dark at a
// tree's foot) as well as the crowns: not under the slime, nor for a
// soldier's canopy (`canopy_on`).
var<private> tree_ground: bool = true;
// Whether the crown's own shadow is wanted on the slime (the owner 12-04
// 20:39Z: "Slime under the trees looks weird"; a crown lay flat on the
// goo with no shadow, a sticker): only the leaf clumps' shadow, without
// the land's slope or the dark at the foot, to keep the cost down.
var<private> tree_slime: bool = false;
// How far inside its edge the crown being laid lies, in its leaf
// clusters (team C, crown shyness below).
var<private> tree_rim: f32 = 9.0;
fn tree_site() -> u32 { if (P.plant_at < 64u) { return 0u; } return news[P.plant_at - 64u + 32u]; }
// The trunk's colour, a burnt tree's char and a living crown's colours
// (shade, lit) by form.
const TREE_BARK: vec3<f32> = vec3<f32>(50.0, 40.0, 32.0);
const TREE_CHAR: vec3<f32> = vec3<f32>(22.0, 20.0, 19.0);
// A cap's spots glow a little, a pale mauve (12-04 pm: in the caves'
// dark the caps went near black; a glow keeps them read without the
// crystals' cyan or the slime's gold).
const CAP_GLOW = vec3<f32>(26.0, 16.0, 30.0);
// A cap's spots: round dots scattered a cell `g` apart (a noise's blobs
// read as camouflage, 12-04 pm).
fn cap_spots(q: vec2<f32>, g: f32, v: f32) -> f32 {
    let u = q / max(g, 1e-3) + v * 17.0;
    let cell = floor(u);
    var m = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let cc = cell + vec2<f32>(f32(i), f32(j));
            let h = hash2(cc);
            if (h < 0.45) { continue; }
            let o = vec2<f32>(hash2(cc + 3.1), hash2(cc + 7.7));
            let rd = 0.2 + 0.16 * fract(h * 7.3);
            m = max(m, smoothstep(rd, rd * 0.6, length(u - cc - o)));
        }
    }
    return m;
}
// **Leaf clusters** (team C's crowns, 2026-12-04): seen from above, a
// real crown is a cauliflower of small leaf masses, each lit on its sun
// side with a dark gap round it (aerial photos; the pre-rendered trees of
// top-down games such as Factorio). A jittered cell grid, one cluster a
// unit: the vector from the nearest cluster's middle (its dome's slope),
// the gap to the second nearest (0 on a seam) and the cluster's own hash.
// Before, a value noise's slope tipped the normal: a fine even grain that
// read as felt or a shiny ball, not leaves.
fn leaf_cells(p: vec2<f32>, seed: f32) -> vec4<f32> {
    let i = floor(p);
    var d1 = 9.0; var d2 = 9.0;
    var v1 = vec2<f32>(0.0); var h1 = 0.0;
    for (var jj = -1; jj <= 1; jj++) {
        for (var ii = -1; ii <= 1; ii++) {
            let c = i + vec2<f32>(f32(ii), f32(jj));
            let h = hash2(c + seed);
            let rp = p - (c + 0.1 + 0.8 * vec2<f32>(h, hash2(c + seed + 5.3)));
            let dd = dot(rp, rp);
            if (dd < d1) { d2 = d1; d1 = dd; v1 = rp; h1 = h; } else if (dd < d2) { d2 = dd; }
        }
    }
    return vec4<f32>(v1, sqrt(d2) - sqrt(d1), h1);
}
fn tree_cols(form: u32) -> array<vec3<f32>, 2> {
    // The biomes' other kinds (12-04 pm). A birch pale and yellow-green, a
    // palm bright, a bush dark and dense, a cypress near black-green;
    // the caves' caps and the core's growth keep their mauve and purple
    // (never the crystals' cyan, the slime's gold or the fire's orange).
    if (form == 8u) { return array<vec3<f32>, 2>(vec3<f32>(24.0, 34.0, 18.0), vec3<f32>(86.0, 104.0, 60.0)); }
    if (form == 9u) { return array<vec3<f32>, 2>(vec3<f32>(16.0, 32.0, 16.0), vec3<f32>(70.0, 104.0, 52.0)); }
    if (form == 10u) {
        if (P.flora == 7u) { return array<vec3<f32>, 2>(vec3<f32>(20.0, 10.0, 22.0), vec3<f32>(62.0, 36.0, 60.0)); }
        if (P.flora == 1u) { return array<vec3<f32>, 2>(vec3<f32>(24.0, 24.0, 14.0), vec3<f32>(72.0, 72.0, 42.0)); }
        return array<vec3<f32>, 2>(vec3<f32>(10.0, 22.0, 12.0), vec3<f32>(44.0, 70.0, 38.0));
    }
    if (form == 11u) { return array<vec3<f32>, 2>(vec3<f32>(8.0, 18.0, 14.0), vec3<f32>(34.0, 58.0, 42.0)); }
    if (form == 12u) { return array<vec3<f32>, 2>(vec3<f32>(44.0, 28.0, 38.0), vec3<f32>(136.0, 100.0, 114.0)); }
    if (form == 1u) { return array<vec3<f32>, 2>(vec3<f32>(12.0, 26.0, 22.0), vec3<f32>(50.0, 76.0, 58.0)); }
    if (form == 2u) { return array<vec3<f32>, 2>(vec3<f32>(20.0, 30.0, 18.0), vec3<f32>(70.0, 86.0, 50.0)); }
    if (form == 3u) { return array<vec3<f32>, 2>(vec3<f32>(8.0, 22.0, 14.0), vec3<f32>(36.0, 66.0, 38.0)); }
    if (form == 4u) { return array<vec3<f32>, 2>(vec3<f32>(26.0, 28.0, 14.0), vec3<f32>(84.0, 88.0, 44.0)); }
    if (form == 5u) { return array<vec3<f32>, 2>(vec3<f32>(30.0, 26.0, 22.0), vec3<f32>(88.0, 80.0, 70.0)); }
    if (form == 6u) { return array<vec3<f32>, 2>(vec3<f32>(38.0, 30.0, 42.0), vec3<f32>(124.0, 104.0, 128.0)); }
    if (form == 7u) { return array<vec3<f32>, 2>(vec3<f32>(24.0, 12.0, 24.0), vec3<f32>(70.0, 42.0, 66.0)); }
    return array<vec3<f32>, 2>(vec3<f32>(14.0, 28.0, 16.0), vec3<f32>(62.0, 88.0, 46.0));
}
// A leafy crown's clump `k` of `n` round its middle `c` (radius `rr`):
// its middle and radius. Clump 0 is the middle one; the rest a spray of
// uneven size and reach on a golden-angle spiral (the airy crown, the
// owner's pick 12-04 17:29Z; seven near-equal masses in a ring read as a
// rosette). Shared by the crown and its shadow, so the shadow is the
// crown's own shape.
fn tree_clump(k: u32, n: u32, c: vec2<f32>, rr: f32, spread: f32, sub: f32, v: f32) -> vec3<f32> {
    if (k == 0u) { return vec3<f32>(c, rr * 0.42); }
    let h1 = hash2(vec2<f32>(v * 13.0 + f32(k), 7.0));
    let ang = 2.39996 * f32(k) + 6.2831853 * 0.4 * h1 + v * 6.0;
    let cc = c + vec2<f32>(cos(ang), sin(ang)) * rr * spread * sqrt((f32(k) - 0.5 + 0.6 * h1) / f32(n));
    return vec3<f32>(cc, rr * sub * (0.7 + 0.6 * hash2(vec2<f32>(f32(k), v * 9.0))));
}
// A palm's frond `k` of `n` (12-04 pm, the jungle's and an oasis's
// palm): a leaf from the crown's middle out to its rim, widest at its
// middle and toothed along both edges by its leaflets. How far `p` lies
// inside it (its edge's distance less the point's, cells), how far along
// (0-1), and the frond's way out.
fn tree_frond(p: vec2<f32>, c: vec2<f32>, rr: f32, k: u32, n: u32, v: f32) -> vec4<f32> {
    let h = hash2(vec2<f32>(v * 11.0 + f32(k), 3.0));
    let ang = 6.2831853 * (f32(k) + 0.3 * h) / f32(n) + v * 6.0;
    let dir = vec2<f32>(cos(ang), sin(ang));
    let s = tree_seg(p, c, c + dir * rr * (0.85 + 0.25 * h));
    let teeth = 0.65 + 0.35 * abs(sin(s.y * 22.0 + v * 9.0));
    let w = rr * 0.17 * pow(sin(3.1415927 * clamp(s.y, 0.0, 1.0)), 0.6) * teeth + 0.02 * rr;
    return vec4<f32>(w - s.x, s.y, dir);
}
// A leafy crown's clump layout by form: count, spread, clump size.
fn tree_layout(form: u32) -> vec3<f32> {
    // An acacia: an umbrella, wide and flat, of many small clumps (nine
    // big ones read as a broadleaf in the barrens, 12-04 pm).
    if (form == 4u) { return vec3<f32>(14.0, 0.98, 0.25); }
    // Birch: small, many and loose. Bush: tight and round. Cypress: a few
    // big masses close in, a narrow crown. Caps: four on stalks. Palm:
    // its fronds (`tree_frond`), as many as its clumps.
    if (form == 8u) { return vec3<f32>(11.0, 0.84, 0.27); }
    if (form == 9u) { return vec3<f32>(8.0, 0.0, 0.0); }
    if (form == 10u) { return vec3<f32>(11.0, 0.7, 0.36); }
    if (form == 11u) { return vec3<f32>(6.0, 0.34, 0.5); }
    if (form == 12u) { return vec3<f32>(4.0, 0.62, 0.44); }
    if (form == 2u) { return vec3<f32>(14.0, 0.7, 0.32); }
    if (form == 3u) { return vec3<f32>(16.0, 0.8, 0.28); }
    if (form == 1u || form == 6u) { return vec3<f32>(0.0, 0.0, 1.0); }
    return vec3<f32>(14.0, 0.78, 0.3);
}
// The distance from `p` to the segment a-b, and how far along it (0-1).
fn tree_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    return vec2<f32>(length(p - a - ab * t), t);
}
// A bare tree's branches round `c` (a dead snag's, or a burnt crown's):
// the distance to the nearest and how far out along it (0 at the trunk).
fn tree_branches(p: vec2<f32>, c: vec2<f32>, r: f32, v: f32) -> vec2<f32> {
    var best = vec2<f32>(1e9, 0.0);
    let n = 5u + u32(v * 3.0);
    for (var k = 0u; k < n; k++) {
        let a = 6.2831853 * (f32(k) + 0.3 * hash2(vec2<f32>(v * 31.0, f32(k)))) / f32(n);
        let dir = vec2<f32>(cos(a), sin(a));
        let len = r * (0.6 + 0.3 * hash2(vec2<f32>(f32(k), v * 17.0)));
        let mid = c + dir * len * 0.5;
        var s = tree_seg(p, c, c + dir * len);
        s.y *= 0.8;
        if (s.x < best.x) { best = s; }
        // A fork at its middle each side.
        for (var f = -1; f <= 1; f += 2) {
            let fa = a + 0.55 * f32(f);
            let fd = vec2<f32>(cos(fa), sin(fa));
            var sf = tree_seg(p, mid, mid + fd * len * 0.45);
            sf.y = 0.4 + 0.6 * sf.y;
            if (sf.x < best.x) { best = sf; }
        }
    }
    return best;
}
// A tree the slime ate (`engine.wgsl`'s `treeburn`, form 13, 12-05): a
// low broken stump, the trunk snapped a little over a trunk's width up,
// its top torn in splinters, a few roots flared at its foot, the wood
// stained by the goo that took it. The owner (12-05 01:53Z) on the bare
// snag it left until then (the barrens' dead tree, bare limbs a crown
// wide): "looks pretty bad ... either improve that or once the tree gets
// eaten it should just be fully gone or maybe left as a stump". A stump
// keeps the wood's place readable (where the slime has fed) and its
// trunk still stands for the soldiers' steering, as it does in the game.
// No rings on its top: a stump with rings read as a target mark at zoom
// 12 (the burnt tree's, 12-04).
const STUMP_WOOD: vec3<f32> = vec3<f32>(168.0, 118.0, 66.0);
const STUMP_STAIN: vec3<f32> = vec3<f32>(124.0, 88.0, 38.0);
fn tree_stump(o: ptr<function, TreePx>, p: vec2<f32>, tr: vec2<f32>, r: f32, v: f32, aa: f32) {
    let l = normalize(LIGHT);
    let away = -normalize(l.xy);
    // Its radius a little over the trunk's (`tree_one`'s 0.1 r + 0.06),
    // flared at the foot; its height about its own width.
    let sr = 0.11 * r + 0.12;
    let hs = 2.2 * sr;
    let q = p - tr;
    let dt = length(q);
    if (dt > 0.5 * r + 3.0 * hs + aa) { return; }
    let ang = atan2(q.y, q.x);
    if (tree_ground || tree_slime) {
        // Its shadow: the stump's width down the sun, as long as it is
        // tall over the ground's slope, flat ground only (it is short).
        let sl = clamp(0.24 / planet_rise(P.flora), 0.75, 1.5) * length(l.xy) / l.z;
        let sd = tree_seg(p, tr, tr + away * hs * min(sl, 2.0));
        var sh = TREE_TRUNK_SHADE * clamp((sr * (1.0 - 0.3 * sd.y) - sd.x) / (aa + 0.05) + 0.5, 0.0, 1.0);
        if (P.sky != 0u && P.flora == FLORA_CAVES) { sh = 0.0; }
        (*o).sh = max((*o).sh, sh);
        if (tree_ground) {
            (*o).ao = max((*o).ao, TREE_AO * 0.6 * (1.0 - smoothstep(0.6 * sr, 3.0 * sr, dt)));
        }
    }
    var a = 0.0;
    var z = -1.0;
    var col = vec3<f32>(0.0);
    let side = 0.7 + 0.3 * dot(normalize(q + 1e-4), l.xy / max(length(l.xy), 1e-4));
    // The roots: four to six, from under the stump out along the ground,
    // broad at the stump and soon gone under the goo or the soil (thin
    // pointed ones read as a caltrop at zoom 24), each a little bent.
    let nr = 4u + u32(v * 2.99);
    for (var k = 0u; k < nr; k++) {
        let ra = 6.2831853 * (f32(k) + 0.4 * hash2(vec2<f32>(v * 41.0, f32(k)))) / f32(nr);
        let dir = vec2<f32>(cos(ra), sin(ra));
        let len = sr * (1.35 + 0.6 * hash2(vec2<f32>(f32(k) * 3.3, v * 19.0)));
        let bend = vec2<f32>(-dir.y, dir.x) * sr * 0.5 * (hash2(vec2<f32>(f32(k), v * 7.0)) - 0.5);
        let s = tree_seg(p, tr, tr + dir * len + bend);
        let w = sr * 0.5 * (1.0 - s.y * s.y);
        let ka = clamp((w - s.x) / aa + 0.5, 0.0, 1.0) * (1.0 - smoothstep(0.55, 1.0, s.y));
        if (ka > 0.0) {
            let rz = 0.3 * hs * (1.0 - s.y);
            if (rz > z) { z = rz; }
            if (ka > a) { col = TREE_BARK * 1.5 * side * (0.8 + 0.2 * (1.0 - s.y)); }
            a = max(a, ka);
        }
    }
    // The stump: its bark rim, and its top broken in splinters, paler wood
    // at the break, lit on the side toward the sun. The edge torn (a
    // noise of the angle), not a sawn circle; the break's grain a noise
    // of the place, not of the angle (spokes from the middle read as a
    // wheel at zoom 24).
    let tear = 0.85 + 0.3 * vnoise(vec2<f32>(ang * 2.2 + v * 37.0, v * 11.0));
    let er = sr * tear;
    let ka = clamp((er - dt) / aa + 0.5, 0.0, 1.0);
    if (ka > 0.0) {
        let u = dt / max(er, 1e-4);
        let gp = q / sr * 2.4 + v * 9.0;
        let spl = vnoise(gp);
        let tilt = dot(q / sr, vec2<f32>(cos(v * 6.28), sin(v * 6.28)));
        let zt = hs * (0.85 + 0.25 * spl + 0.15 * tilt);
        let bark_rim = smoothstep(0.68, 0.86, u);
        // The break lit as a rough face, and toward the sun a little.
        let gx = vnoise(gp + vec2<f32>(0.3, 0.0)) - spl;
        let gy = vnoise(gp + vec2<f32>(0.0, 0.3)) - spl;
        let lit = clamp(0.85 + 1.6 * dot(vec2<f32>(-gx, -gy), l.xy) - 0.12 * tilt, 0.55, 1.15);
        let wood = mix(STUMP_WOOD, STUMP_STAIN, 0.3 + 0.4 * vnoise(p * 3.1 + v * 21.0)) * lit;
        var top = wood * (1.0 - 0.3 * smoothstep(0.6, 0.8, spl));
        top = mix(top, TREE_BARK * 1.2 * side, bark_rim);
        col = select(top, mix(col, top, ka), a > 0.0);
        z = max(z, zt);
        a = max(a, ka);
    }
    if (a <= 0.0) { return; }
    let key = z + land_c(i32(floor(tr.x)), i32(floor(tr.y)));
    if (key > (*o).key) {
        (*o).rgb = col * a + (*o).rgb * (1.0 - a);
        (*o).glow = (*o).glow * (1.0 - a);
        (*o).cover = a + (*o).cover * (1.0 - a);
        (*o).top = z; (*o).key = key;
    } else {
        let k2 = a * (1.0 - (*o).cover);
        (*o).rgb += col * k2;
        (*o).cover += k2;
    }
}
// One tree's share of this pixel: its trunk `tr` and radius `r` (cells),
// how far it has burnt (0-1, 1 a stump), its form and variant.
fn tree_one(o: ptr<function, TreePx>, p: vec2<f32>, tr: vec2<f32>, r: f32, burn: f32, form: u32, var_: u32, aa: f32) {
    let l = normalize(LIGHT);
    let away = -normalize(l.xy);
    // The word's variant (eighths since the kinds took a bit, 12-04 pm)
    // and a hash of the trunk's place: no two trees alike.
    let v = fract(f32(var_) / 8.0 + 0.5 * hash2(floor(tr * 2.0) * 0.173));
    // What the slime left of a tree it ate: a stump (`tree_stump`).
    if (form == 13u) { tree_stump(o, p, tr, r, v, aa); return; }
    // The crown sits off its trunk a little, each tree its own way (a
    // crown centred on every trunk read as stamped; the owner 12-04 pm:
    // "a uniform shiny floating canopy on a stick").
    let lean = 0.25 * r * vec2<f32>(hash2(vec2<f32>(v * 3.0, 1.0)) - 0.5, hash2(vec2<f32>(v * 3.0, 2.0)) - 0.5);
    // The crown's middle stands this high (cells). It stood twice the
    // crown's width (12-04 am), so the shadow fell clear of the crown with
    // the trunk's shadow as a line between: the owner read that as a
    // canopy floating on a stick (12-04 pm, look A of the trees page). Now
    // a little over its radius: the shadow touches the foot and the trunk's
    // line hides under the crown's. A fir taller, an acacia lower, a cap a
    // short stalk.
    var hc = 1.15 * r;
    if (form == 1u) { hc = 1.45 * r; }
    if (form == 4u) { hc = 1.0 * r; }
    if (form == 6u) { hc = 1.0 * r; }
    // The biomes' other kinds (12-04 pm): a bush low, a cypress tall, a
    // palm's fronds on a bare stem, a clump of caps on short stalks.
    if (form == 8u) { hc = 1.1 * r; }
    if (form == 9u) { hc = 1.3 * r; }
    if (form == 10u) { hc = 0.45 * r; }
    if (form == 11u) { hc = 1.7 * r; }
    if (form == 12u) { hc = 0.6 * r; }
    // Wilting while the slime lies thick on its trunk (the owner's card
    // 12-04 21:25Z, option C: thick slime eats trees). The slime's depth at
    // the trunk browns the leaves and thins them; held there, the engine
    // kills the tree to a snag (`engine.wgsl`'s `treeburn`, `TREE_EAT_N`
    // walkers round the trunk). The slime moving off, the leaves come back.
    var wilt = 0.0;
    // The slime's depth at the trunk from its nearest fine cell: one read,
    // not four, for every tree near every pixel (the 1070, 12-05: about
    // 5 ms of the valley's trees were each call's own work, not its clumps).
    if (form != 5u && burn <= 0.0) { wilt = smoothstep(TREE_WILT_TH.x, TREE_WILT_TH.y, film_th1(tr.x, tr.y)); }
    let leaf = min(select(1.0 - smoothstep(0.0, 0.75, burn), 0.0, form == 5u), 1.0 - TREE_WILT_LEAF * wilt);
    // Burnt out, a charred snag stands: the trunk a little over half its
    // height and the limbs' first half (a stump with rings read as a
    // target mark at zoom 12).
    let stump = burn >= 1.0;
    let br = select(0.95 * r, 0.5 * r, stump);
    if (stump) { hc *= 0.55; }
    // The shadow: down the sun, longer as the planet's sun is lower; the
    // crown's from its middle, the trunk's from its foot to there.
    // (At most `tree_px`'s reach toward the sun, three sites, less the
    // shadow's own length.)
    // On the hills (the relief, 2026-12-04): the tree stands on the land
    // at its trunk, and its shadow falls on the land down the sun, longer
    // where the land falls away from the sun and shorter where it climbs.
    // The land's slope along the shadow, from the trunk to where the
    // shadow would lie on flat ground, sets where the sun's ray meets it
    // (`s = hc sl / (1 + g sl)` for land rising `g` a cell), and the whole
    // shadow, crown and trunk, stretches by that share.
    // One cell each (12-05, as the wilt above): the land is smooth over a
    // cell, and a crown's height and its shadow's slope over some ten
    // cells don't need the bilinear's four reads.
    let lt = land_c(i32(floor(tr.x)), i32(floor(tr.y)));
    // Off this tree's shadow (a leafy crown's shadow lies within 1.15 r of
    // the line from the crown 0.85 r down the sun, as `tree_px` culls; no
    // trunk or limbs show under full leaves; a fir's wedge and a snag
    // always go the full way): no land read for it and no shadow work.
    let sq = p - tr - lean;
    let sa = clamp(dot(sq, away) / (0.85 * r), 0.0, 1.0);
    let no_sh = form != 1u && form != 5u && leaf >= 1.0 && length(sq - away * (0.85 * r * sa)) > 1.15 * r + aa + 0.05;
    // The shadow and the dark at the foot only where the ground shows
    // (`tree_ground`): under the slime and for a soldier's canopy only the
    // crown is wanted (the 1070 at 4K, 12-04: the trees cost 4 ms of the
    // view under a sheet of slime that hid all of it but the crowns).
    if (tree_ground || tree_slime) {
    let sl0 = clamp(0.24 / planet_rise(P.flora), 0.75, 1.5) * length(l.xy) / l.z;
    let s0 = hc * sl0;
    var gs = 0.0;
    if (tree_ground && !no_sh) { gs = (land_c(i32(floor(tr.x + away.x * s0)), i32(floor(tr.y + away.y * s0))) - lt) / max(s0, 1e-3); }
    let sl = sl0 * clamp(1.0 / max(1.0 + gs * sl0, 1e-3), 0.4, 2.2);
    // How far the crown's shadow lies off the crown: at most 0.85 of its
    // radius (the owner 12-04 17:29Z: the shadows "seem to often be at an
    // extreme angle and placed on top of the tree"; a low sun and a slope
    // had thrown them up to four radii off, across the next crowns). So a
    // shadow overlaps its crown and shows down the sun past it.
    let off = away * min(hc * sl, 0.85 * r);
    let cs = tr + lean + off;
    var sh = 0.0;
    if (!no_sh) {
        if (form == 1u && leaf > 0.0) {
            // A fir's is its cone's: a wedge from where its lowest boughs
            // stand to the point's shadow, tier edges jagged (a disc on a
            // stick read as a lollipop).
            let za = hc + 0.7 * r;
            // At most 0.6 of its height long (it ran its whole height at a
            // slant, still the owner's "extreme angle", 12-04 pm).
            let k = min(min(sl, 0.6), (3.0 * f32(tree_site()) - 0.3) / za);
            let q = p - tr;
            let ax = dot(q, away);
            let px = abs(q.x * away.y - q.y * away.x);
            let b0 = 0.4 * hc * k; let b1 = za * k;
            let t = (ax - b0) / max(b1 - b0, 1e-3);
            if (t > -0.1 && t < 1.0) {
                let tier = 0.75 + 0.25 * fract(t * 4.0 + 0.2 * v);
                let wdt = 0.92 * r * (1.0 - clamp(t, 0.0, 1.0)) * tier * smoothstep(-0.1, 0.12, t);
                let dapple = 1.0 - 0.3 * smoothstep(0.6, 0.8, vnoise(p * 2.2 + v * 9.0)) * smoothstep(2.0, 6.0, P.zoom);
                sh = TREE_SHADE * 1.1 * clamp((wdt - px) / (aa + 0.08 * r) + 0.5, 0.0, 1.0) * (0.4 + 0.6 * leaf) * dapple;
            }
        } else if (leaf > 0.0 && length(p - cs) < 1.15 * r + aa) {
            // The crown's own clumps, moved down the sun and softened at
            // the edge (an oval under an airy crown read as a separate
            // dark thing): the ground shows between the clumps' shadows as
            // between the clumps.
            let q = p - off;
            let lay = tree_layout(form);
            let n = u32(lay.x);
            let rr = r * (0.7 + 0.3 * leaf);
            let soft = aa + 0.1 * r;
            var m = 0.0;
            var sin_ = 0.0;
            if (form == 9u) {
                for (var k = 0u; k < n; k++) {
                    m = max(m, clamp(tree_frond(q, tr + lean, rr, k, n, v).x / soft + 0.5, 0.0, 1.0));
                }
            } else {
                for (var k = 0u; k <= n; k++) {
                    let cl = tree_clump(k, n, tr + lean, rr, lay.y, lay.z, v);
                    let cr = select(cl.z * 1.05, rr * 0.92, n == 0u);
                    m = max(m, clamp((cr - length(q - cl.xy)) / soft + 0.5, 0.0, 1.0));
                    sin_ = max(sin_, cr - length(q - cl.xy));
                }
                // Team C: the shadow's edge broken by the same leaf
                // clusters as the crown's (round shadow discs read as
                // cut paper), and sun flecks through it near its edge.
                let lsz = 0.07 * r + 0.35;
                let zf = smoothstep(3.0, 7.0, P.zoom * lsz);
                if (zf > 0.0 && m > 0.0) {
                    let lc = leaf_cells(q / lsz, v * 37.0 + f32(form));
                    let u1 = min(length(lc.xy) / (0.5 + 0.4 * lc.w), 1.0);
                    let edge = 1.0 - smoothstep(0.1 * lsz, 1.6 * lsz, sin_);
                    m *= 1.0 - zf * edge * (1.0 - smoothstep(0.0, 0.6, sqrt(1.0 - u1 * u1)));
                }
            }
            sh = TREE_SHADE * m * (0.4 + 0.6 * leaf);
        }
        // The trunk's, only where no leaves hide it (a burning or bare
        // tree; a fir's up to its boughs): a trunk's line from a leafy
        // crown's shadow to its foot was the owner's "stick" (12-04).
        let td = tree_seg(p, tr, select(cs, tr + away * 0.45 * hc * min(sl, 1.0), form == 1u && leaf > 0.0));
        let tw = 0.07 * r + 0.08;
        let bare = select(1.0 - leaf, 1.0, form == 1u || form == 5u);
        sh = max(sh, TREE_TRUNK_SHADE * bare * clamp((tw - td.x) / (aa + 0.05) + 0.5, 0.0, 1.0));
        if (leaf < 1.0 && form != 6u) {
            let bd = tree_branches(p - away * hc * sl * 0.15, cs, br, v);
            let bw = mix(0.06 * r, 0.02 * r, bd.y) + 0.03;
            sh = max(sh, TREE_TRUNK_SHADE * 0.8 * (1.0 - leaf) * clamp((bw - bd.x) / (aa + 0.05) + 0.5, 0.0, 1.0));
        }
    }
    // No sun in the caves: no cast shadow there, only the dark at its foot.
    if (P.sky != 0u && P.flora == FLORA_CAVES) { sh = 0.0; }
    (*o).sh = max((*o).sh, sh);
    // The dark ring at its foot: the ground under a crown gets little sky.
    let dt = length(p - tr);
    if (!tree_ground) {
    } else if (!stump) {
        (*o).ao = max((*o).ao, TREE_AO * (0.3 + 0.7 * leaf) * (1.0 - smoothstep(0.25 * r, 1.15 * r, dt)));
        // Its floor reaches past its crown (fallen leaves, the shade).
        // Summed, so a wood's floor is deep and a lone tree's slight.
        if (form != 5u && form != 6u && form != 12u) { (*o).fl += leaf * (1.0 - smoothstep(0.4 * r, 1.9 * r, dt)); }
    } else {
        // A stump's ash.
        (*o).ao = max((*o).ao, 0.5 * (1.0 - smoothstep(0.1 * r, 0.75 * r, dt)));
    }
    }
    // What stands: the crown seen from straight above, as the world is.
    let c = tr + lean;
    let cols = tree_cols(form);
    var hit = false;
    var z = -1.0;
    var nrm = vec3<f32>(0.0, 0.0, 1.0);
    var a = 0.0;
    var col = vec3<f32>(0.0);
    var glow = vec3<f32>(0.0);
    {
        let d = p - c;
        let dd = length(d);
        let reach = r * 1.2 + aa;
        if (dd < reach) {
            // The leaves: clusters round a middle one, each a dome; the
            // highest over this pixel is what is seen.
            if (leaf > 0.0) {
                // Clusters (a middle one and a ring), each a dome; their
                // heights joined smoothly (a soft max), so the crown is one
                // body with lumps, not a bunch of balls with dark seams.
                // An airy crown (the owner's pick of three, 12-04 17:29Z,
                // look C): a spray of small leaf clumps with the ground and
                // its shadow between them (seven big masses in a ring read
                // as a rosette, a smooth dome as a shiny canopy).
                let lay = tree_layout(form);
                let n = u32(lay.x);
                let spread = lay.y; let sub = lay.z;
                var flat = select(0.75, 0.3, form == 4u);
                if (form == 10u) { flat = 0.5; }
                if (form == 12u) { flat = 0.9; }
                let rr = r * (0.7 + 0.3 * leaf);
                var zmax = -1.0;
                var wsum = 0.0;
                var nsum = vec3<f32>(0.0);
                var ba = 0.0;
                // The second highest surface (the crevices between clumps),
                // the highest clump and how far out on it.
                var z2 = -1.0;
                var topk = 0u;
                var topu = 0.0;
                let soft = 0.12 * r;
                if (form == 9u) {
                    // A palm: its fronds, highest at the middle and
                    // drooping to their tips, each tilted out along its
                    // length and across to its edges.
                    for (var k = 0u; k < n; k++) {
                        let fr = tree_frond(p, c, rr, k, n, v);
                        let ka = clamp(fr.x / aa + 0.5, 0.0, 1.0);
                        if (ka <= 0.0) { continue; }
                        let t = fr.y;
                        let dir = fr.zw;
                        let side = sign(dot(p - c, vec2<f32>(-dir.y, dir.x)));
                        let zz = hc + 0.3 * r * (1.0 - t * t) + 0.02 * r * f32(k % 3u);
                        let nn = normalize(vec3<f32>(dir * (0.2 + 1.1 * t) + vec2<f32>(-dir.y, dir.x) * side * 0.95, 1.0));
                        ba = max(ba, ka);
                        if (zz > zmax) { z2 = zmax; zmax = zz; wsum = ka; nsum = nn * ka; topk = k; topu = t; } else { z2 = max(z2, zz); }
                    }
                }
                let nc = select(n, 0u, form == 9u);
                // How far inside the crown's edge this point lies (cells).
                var inside = 0.0;
                for (var k = 0u; k <= nc; k++) {
                    if (form == 9u) { break; }
                    let cl = tree_clump(k, n, c, rr, spread, sub, v);
                    var cc = cl.xy; var cr = cl.z; var cz = select(hc + 0.22 * r, hc, k > 0u);
                    if (form == 1u) { cr = rr * 0.92; cz = hc - 0.3 * r; }
                    if (form == 6u) { cr = rr; cz = hc; }
                    let q = p - cc;
                    let qd = length(q);
                    // Past its widest edge: none of it here (and no noise
                    // read for its edge).
                    if (qd > cr * 1.12 + aa) { continue; }
                    var er = cr;
                    if (form == 1u) {
                        // A fir: a star of boughs.
                        let ang = atan2(q.y, q.x);
                        let tierr = fract(min(qd / cr, 1.0) * 3.4 + 0.2 * v);
                        er = cr * (0.7 + 0.3 * pow(0.5 + 0.5 * sin((9.0 + floor(3.0 * v)) * ang + v * 20.0 + 1.3 * floor(min(qd / cr, 1.0) * 3.4)), 1.5)) * (0.9 + 0.1 * tierr);
                    } else if (form != 6u && form != 12u) {
                        // A cluster's edge in leaf clumps.
                        er = cr * (0.88 + 0.24 * vnoise(p * 2.2 + v * 50.0 + f32(k) * 3.1));
                    }
                    let ka = clamp((er - qd) / aa + 0.5, 0.0, 1.0);
                    if (ka <= 0.0) { continue; }
                    inside = max(inside, er - qd);
                    let u = min(qd / er, 1.0);
                    var zz: f32;
                    var nn: vec3<f32>;
                    if (form == 1u) {
                        // A cone, its point at the top; each tier of boughs
                        // tilts out, darker under the one above.
                        let tier = fract(u * 3.4 + 0.2 * v);
                        zz = cz + 1.0 * r * (1.0 - u) - 0.12 * r * tier;
                        nn = normalize(vec3<f32>(q / max(qd, 1e-4) * (0.7 + 1.2 * smoothstep(0.35, 1.0, tier)), 1.0));
                        // Team C (team A's review, 12-04: firs were left as
                        // today's dark stars): each bough a ridge, so one
                        // flank faces the sun and the other is in shade,
                        // the same star as its outline (`er` above).
                        let ang = atan2(q.y, q.x);
                        let ph = (9.0 + floor(3.0 * v)) * ang + v * 20.0 + 1.3 * floor(u * 3.4);
                        let tang = vec2<f32>(-q.y, q.x) / max(qd, 1e-4);
                        nn = normalize(nn + vec3<f32>(tang * cos(ph) * 0.75 * smoothstep(0.1, 0.4, u), 0.0));
                    } else {
                        let dome = sqrt(max(1.0 - u * u, 0.0));
                        zz = cz + flat * cr * dome;
                        nn = normalize(vec3<f32>(q / max(cr, 1e-4) * flat, max(dome, 0.08)));
                    }
                    ba = max(ba, ka);
                    if (zz > zmax) {
                        let f = exp((zmax - zz) / soft);
                        wsum = wsum * f + ka; nsum = nsum * f + nn * ka; z2 = zmax; zmax = zz;
                        topk = k; topu = u;
                    } else {
                        let f = exp((zz - zmax) / soft) * ka;
                        wsum += f; nsum += nn * f;
                        z2 = max(z2, zz);
                    }
                }
                // Burning, the leaves go in holes.
                if (leaf < 1.0) {
                    let hole = smoothstep(leaf - 0.1, leaf + 0.1, vnoise(p * 1.7 + v * 70.0) * 0.9 + 0.05);
                    ba *= 1.0 - hole;
                }
                // Under a crown already drawn whole and higher (a closed
                // wood's overlaps): this one adds at most half a percent,
                // so none of its lighting is worked out (12-05, the 1070).
                // Its shadow, dark and floor are summed above.
                if (ba > 0.0 && leaf >= 1.0 && form != 5u && (*o).cover >= 0.995 && zmax + lt <= (*o).key) { return; }
                if (ba > 0.0) {
                    hit = true; a = ba; z = zmax;
                    nrm = normalize(nsum / max(wsum, 1e-4));
                    // Team C (2026-12-04, "most realistic trees"): lit as
                    // an aerial photo lights a crown. Before, each clump
                    // was its own evenly lit ball under a fine noise, so a
                    // crown read as a bunch of broccoli balls.
                    // 1. The whole crown is one body too: its own dome's
                    // slope joins each clump's, so a crown has a sun side
                    // and a shade side as a tree does, with its clumps as
                    // lumps on it.
                    let cw = rr * (0.45 + 0.65 * spread);
                    let cu = min(length(p - c) / max(cw, 1e-3), 1.0);
                    let nb = normalize(vec3<f32>((p - c) / max(cw, 1e-3) * 0.85, sqrt(max(1.0 - cu * cu, 0.0)) + 0.12));
                    let whole = select(0.55, 0.2, form == 1u || form == 9u || form == 6u || form == 12u);
                    nrm = normalize(nrm * (1.0 - whole) + nb * whole);
                    // 2. Leaf clusters (`leaf_cells`): each a small dome
                    // with a dark seam round it, a size by the tree (a
                    // fir's needles finer), shown once a cluster is some 4
                    // pixels across. A cap smooth.
                    // Each tree its own leaf size (team A's review: one size
                    // evenly packed read as bubble wrap).
                    // Capped at 1.1 cells (team B's review: a giant's clusters, 1.75
                    // cells, read as hammered metal).
                    let lsz = min(select(0.07 * r + 0.35, 0.045 * r + 0.25, form == 1u || form == 11u), 1.1) * (0.8 + 0.45 * hash2(vec2<f32>(v * 19.0, 4.0)));
                    // Shown from some 5 pixels a cluster (from 3 they
                    // speckled on the lit side at zoom 6).
                    let zfade = smoothstep(5.0, 10.0, P.zoom * lsz) * select(1.0, 0.15, form == 6u || form == 12u) * select(1.0, 0.0, form == 9u);
                    var seam = 0.0;
                    var ltone = 0.5;
                    // Two scales (team A's review): lumps of a branch's
                    // leaves some three clusters across, the clusters on
                    // them; each a dome, holes where none reaches, deeper
                    // between the lumps.
                    let bsz = 3.2 * lsz;
                    let bfade = smoothstep(4.0, 9.0, P.zoom * bsz) * select(1.0, 0.0, form == 9u || form == 6u || form == 12u || form == 1u);
                    if (bfade > 0.0) {
                        let lb = leaf_cells(p / bsz, v * 71.0 + 3.0);
                        let rb = 0.6 + 0.35 * lb.w;
                        let ub = min(length(lb.xy) / rb, 1.0);
                        let hb = sqrt(1.0 - ub * ub);
                        nrm = normalize(nrm + vec3<f32>(lb.xy / rb, 0.0) * 0.6 * bfade * smoothstep(1.0, 0.6, ub));
                        seam = (1.0 - smoothstep(0.0, 0.5, hb)) * 0.7 * bfade;
                        ltone = lb.w;
                    }
                    tree_rim = select(inside / max(lsz, 1e-3), 9.0, form == 9u);
                    if (zfade > 0.0) {
                        let lc = leaf_cells(p / lsz, v * 37.0 + f32(form));
                        let rc = 0.5 + 0.4 * lc.w;
                        let u1 = min(length(lc.xy) / rc, 1.0);
                        let h1 = sqrt(1.0 - u1 * u1);
                        // Its slope eased to nothing at its rim (team B: the
                        // cells' slope jumping at each seam read as facets),
                        // with a fine grain of leaves on it.
                        let soft1 = smoothstep(1.0, 0.55, u1);
                        let gq = p / (0.3 * lsz) + v * 41.0;
                        let fg = vec2<f32>(vnoise(gq + vec2<f32>(0.3, 0.0)) - vnoise(gq - vec2<f32>(0.3, 0.0)), vnoise(gq + vec2<f32>(0.0, 0.3)) - vnoise(gq - vec2<f32>(0.0, 0.3)));
                        nrm = normalize(nrm + vec3<f32>(lc.xy / rc * 0.6 * soft1 - fg * 0.85, 0.0) * zfade);
                        seam = max(seam, (1.0 - smoothstep(0.0, 0.45, h1)) * 0.45 * zfade);
                        ltone = mix(ltone, lc.w, 0.4);
                        // The crown's edge in whole clusters: past the
                        // last, the ground (a clump's round rim read as a
                        // ball's).
                        a *= 1.0 - zfade * (1.0 - smoothstep(0.15 * lsz, 1.1 * lsz, inside)) * (1.0 - smoothstep(0.1, 0.55, h1));
                    }
                    // Far off, the same clusters as a fine grain (as before).
                    if (zfade < 1.0) {
                        let lf = select(3.2, 5.5, form == 1u) / max(1.0, 0.4 + 0.12 * r);
                        let e = 0.35;
                        let q0 = p * lf + v * 23.0;
                        let gx = vnoise(q0 + vec2<f32>(e, 0.0)) - vnoise(q0 - vec2<f32>(e, 0.0));
                        let gy = vnoise(q0 + vec2<f32>(0.0, e)) - vnoise(q0 - vec2<f32>(0.0, e));
                        let zf0 = smoothstep(2.0, 6.0, P.zoom * r * 0.3) * select(1.0, 0.2, form == 6u || form == 12u);
                        nrm = normalize(nrm + vec3<f32>(-gx, -gy, 0.0) * 1.1 * zf0 * (1.0 - zfade));
                    }
                    // 3. The clumps nearer the sun shade the rest: a ray
                    // from this point up the sun past each other clump
                    // (its dome as an ellipsoid), softened at the edge.
                    // The crown's far side and its lower clumps go into
                    // the crown's own shade; no shadow of another tree
                    // lies on a crown (the owner 12-04 17:29Z).
                    var sun = 1.0;
                    // Only where a clump is some 15 pixels across or more:
                    // below, it can't be told from the whole crown's shade.
                    let sgate = smoothstep(10.0, 18.0, P.zoom * r * 0.3);
                    if (nc >= 2u && form != 1u && sgate > 0.0) {
                        for (var k2 = 0u; k2 <= nc; k2++) {
                            if (k2 == topk) { continue; }
                            // Each clump again (middle, radius, base height)
                            // as the loop above makes it. They were kept in an
                            // array of 17 for every crown pixel, shaded or not,
                            // which a GPU keeps in slow local memory (12-05).
                            let cl2 = tree_clump(k2, n, c, rr, spread, sub, v);
                            let cq = select(vec4<f32>(cl2.xy, cl2.z, select(hc + 0.22 * r, hc, k2 > 0u)), vec4<f32>(cl2.xy, rr, hc), form == 6u);
                            let fz = max(flat, 0.3);
                            let q3 = vec3<f32>((p - cq.xy) / cq.z, (z - cq.w) / (fz * cq.z));
                            let d3 = normalize(vec3<f32>(l.xy, l.z / fz));
                            let bq = dot(q3, d3);
                            if (bq >= 0.0) { continue; }
                            let m2 = dot(q3, q3) - bq * bq;
                            sun *= 1.0 - 0.8 * sgate * (1.0 - smoothstep(0.45, 1.0, m2));
                        }
                    }
                    let lit = max(dot(nrm, l), 0.0) * sun;
                    // The crown's lower rim and the gaps between clumps get
                    // less sky.
                    let sky = smoothstep(hc - 0.35 * r, hc + 0.6 * r, z);
                    let k = clamp(0.06 + 1.05 * lit * (0.6 + 0.4 * sky), 0.0, 1.0);
                    // Each tree its own tone: more spread in value than in
                    // hue, as a wood seen from the air.
                    let tone = 0.82 + 0.36 * hash2(vec2<f32>(v * 5.0, 3.0));
                    // Matte (12-04 pm): no paler highlight on the sunlit
                    // tips (it read as shiny). Each clump its own shade a
                    // little, the crevice where two clumps meet darker.
                    let ctone = 0.9 + 0.2 * hash2(vec2<f32>(f32(topk) * 1.7 + v * 13.0, 9.0));
                    let crev = select(0.0, 1.0 - smoothstep(0.0, 0.16 * r, zmax - z2), z2 > 0.0);
                    // 4. Two lights: the sun warm, the sky's fill cool,
                    // so the shade is blue-green, never a darker copy of
                    // the lit green, and the sunlit leaves a touch yellow.
                    let shade = cols[0] * vec3<f32>(0.86, 1.0, 1.16);
                    let litc = cols[1] * vec3<f32>(1.0, 1.01, 0.97) * 1.04;
                    col = mix(shade, litc, k) * (0.5 + 0.5 * sky) * tone * ctone * (0.92 + 0.16 * ltone) * (1.0 - 0.3 * crev) * (1.0 - 0.45 * seam);
                    // 5. Light through the leaves: the thin rims of the
                    // clusters on the side away from the sun glow a
                    // little yellow-green where the sun reaches them.
                    let back = max(dot(normalize(nrm.xy + vec2<f32>(1e-4)), away), 0.0) * (1.0 - nrm.z) * sun * select(1.0, 0.0, form == 9u);
                    col += cols[1] * vec3<f32>(0.2, 0.24, 0.1) * back * (1.0 - seam) * select(select(1.0, 0.2, form == 1u || form == 11u), 0.0, form == 6u || form == 12u);
                    // The green, from yellowish to bluish: mostly the
                    // grove's (a slow noise of the place: a wood's trees of
                    // a kind share a cast), a little the tree's own.
                    let tint = clamp(0.65 * vnoise(tr * 0.022 + 7.0) + 0.35 * hash2(vec2<f32>(v * 7.0 + tr.x, 5.0 + tr.y)), 0.0, 1.0);
                    col *= mix(vec3<f32>(1.0), mix(vec3<f32>(1.14, 1.06, 0.78), vec3<f32>(0.84, 0.98, 1.14), tint), 0.7);
                    // Trees turning (team A, 12-05): broadleaf, birch and
                    // willow on dry ground (the plants' moisture at the
                    // trunk) turn gold or copper in patches of a grove,
                    // a few on damp ground too, so a wood is not one green.
                    if (form == 0u || form == 8u || form == 2u) {
                        let tmo = clamp(plant_moist(i32(floor(tr.x)), i32(floor(tr.y))), 0.0, 1.0);
                        let pt = vnoise(tr * 0.03 + 91.0);
                        let turn = smoothstep(0.84, 0.97, pt + 0.15 * (1.0 - smoothstep(0.15, 0.5, tmo)) + 0.15 * hash2(vec2<f32>(v * 3.7, tr.y)));
                        let gold = select(TREE_COPPER, TREE_GOLD, hash2(vec2<f32>(tr.x, v * 5.3)) < select(0.75, 0.95, form == 8u));
                        col = mix(col, (col.g + 0.5 * col.r) * gold, TREE_TURN * turn);
                    }
                    // 6. A few trees of a broadleaf wood stand out, as in
                    // any wood from the air: one in twelve paler and
                    // yellower (a different kind, or older leaves), one in
                    // twenty darker and redder (a copper-leaved one).
                    if (form == 0u || form == 2u || form == 3u || form == 8u || form == 10u) {
                        let odd = hash2(vec2<f32>(tr.x * 0.37 + 3.0, tr.y * 0.53 + v));
                        if (odd < 0.085) { col *= vec3<f32>(1.15, 1.1, 0.86); }
                        else if (odd > 0.95) { col *= vec3<f32>(1.05, 0.8, 0.82); }
                    }
                    if (form == 2u) {
                        // A willow's fronds hang in streaks.
                        let ang = atan2(d.y, d.x);
                        col *= 0.82 + 0.3 * hash2(vec2<f32>(floor(ang * 11.0 + v * 4.0), v));
                    }
                    if (form == 6u) {
                        // A cap's pale spots and its dark gills at the rim.
                        let spot = cap_spots(p - c, rr * 0.32, v);
                        col = mix(col, cols[1] * 1.35, 0.6 * spot) * (0.55 + 0.45 * smoothstep(1.0, 0.85, length(d) / rr));
                        glow = CAP_GLOW * spot;
                    }
                    if (form == 12u) {
                        // A clump of caps: each its spots and its dark rim,
                        // one paler or darker than the next.
                        let spot = cap_spots(p - c, rr * 0.2, v + f32(topk) * 0.37);
                        col = mix(col, cols[1] * 1.35, 0.6 * spot) * (0.5 + 0.5 * smoothstep(1.0, 0.8, topu));
                        glow = CAP_GLOW * spot;
                    }
                    if (form == 9u) {
                        // A palm's midribs, paler, and its middle darker.
                        col *= 0.75 + 0.25 * smoothstep(0.0, 0.25, topu);
                        // Team B's review: palms read pasted on, flat and
                        // bright. Leaflets in stripes across each frond, and
                        // the frond's shade side darker.
                        let fr = tree_frond(p, c, r * (0.7 + 0.3 * leaf), topk, u32(tree_layout(form).x), v);
                        col *= 0.78 + 0.22 * abs(sin(fr.y * 44.0 + v * 9.0));
                    }
                    if (leaf < 1.0) {
                        // Scorched, then embers.
                        let sc = 1.0 - leaf;
                        col = mix(col, select(TREE_CHAR * 1.4, TREE_WILT_RGB, wilt > 0.0), smoothstep(0.0, 0.7, sc));
                        if (burn > 0.0) {
                            let ember = smoothstep(0.55, 0.85, vnoise(p * 2.2 + burn * 30.0));
                            glow = flame_body(clamp(0.5 + 0.5 * ember, 0.0, 1.0)) * ember * (0.4 + 0.6 * sc) * 0.9;
                        }
                    }
                }
            }
            // The limbs where no leaves cover them (a snag; a burning tree).
            if (form != 6u && a < 1.0 && (leaf < 1.0)) {
                let bd = tree_branches(p, c, br, v);
                let bw = mix(0.07 * r, 0.025 * r, bd.y) + 0.03;
                let ba = clamp((bw - bd.x) / aa + 0.5, 0.0, 1.0) * (1.0 - leaf * 0.7);
                if (ba > 0.0) {
                    let bz = hc * (0.6 + 0.4 * bd.y);
                    let bark = select(cols[1], mix(TREE_BARK, TREE_CHAR, smoothstep(0.0, 0.5, burn)), form != 5u);
                    let side = 0.75 + 0.25 * sign(dot(normalize(p - c + 1e-4), l.xy));
                    col = mix(bark * side, col, a);
                    if (!hit || bz > z) { z = bz; }
                    a = max(a, ba);
                    hit = true;
                }
            }
            // A snag's trunk top (or a fir's, burnt), seen end on.
            if (form == 5u || leaf <= 0.0) {
                let tw = 0.1 * r + 0.06;
                let ta = clamp((tw - length(p - c)) / aa + 0.5, 0.0, 1.0);
                if (ta > 0.0) {
                    col = mix(col, select(cols[1] * 0.8, TREE_CHAR, burn > 0.0), ta);
                    a = max(a, ta); z = max(z, hc); hit = true;
                }
            }
        }
    }
    if (!hit || a <= 0.0) { return; }
    // The higher surface is seen: a crown on the hill over one below it.
    let key = z + lt;
    // Crown shyness (team B's review): where a crown's rim lies over
    // another's, a dark gap between them, as a closed wood shows from the
    // air (the two melted into one green sheet).
    if ((*o).cover > 0.2 && key > (*o).key) { col *= 1.0 - 0.5 * (1.0 - smoothstep(0.2, 1.5, tree_rim)); }
    tree_rim = 9.0;
    if (key > (*o).key) {
        (*o).rgb = col * a + (*o).rgb * (1.0 - a);
        (*o).glow = glow * a + (*o).glow * (1.0 - a);
        (*o).cover = a + (*o).cover * (1.0 - a);
        (*o).top = z; (*o).key = key;
    } else {
        // Behind another crown: only where that one is thin.
        let k2 = a * (1.0 - (*o).cover);
        (*o).rgb += col * k2; (*o).glow += glow * k2;
        (*o).cover += k2;
    }
}
// The trees at each pixel `base` shades, in a pass of their own (12-05,
// the 1070 at 4K: with `tree_one` compiled into `base` and never run, the
// valley at zoom 6 took 2.1 ms more than with no trees, the registers it
// holds slowing every pixel). Under the slime too: `base` weights the
// ground's part by how much ground shows, as it did when it asked
// `tree_px` for only the crowns there.
@compute @workgroup_size(16, 16)
fn trees(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    if (x >= P.sw || y >= P.sh) { return; }
    let b = (y * P.stride + x) * 5u;
    if (in_minimap(x, y) || P.plant_at == 0u || P.shade != 1u || P.look_zoom < 1.0) { tcache[b] = 0u; tcache[b + 1u] = 0u; return; }
    tree_ground = true;
    tree_slime = true;
    let tp = tree_px(P.cx + (f32(x) + 0.5) / P.zoom, P.cy + (f32(y) + 0.5) / P.zoom);
    tcache[b] = pack2x16float(vec2<f32>(tp.cover, tp.sh));
    tcache[b + 1u] = pack2x16float(vec2<f32>(tp.ao, tp.fl));
    if (tp.cover > 0.0) {
        tcache[b + 2u] = pack2x16float(tp.rgb.xy);
        tcache[b + 3u] = pack2x16float(vec2<f32>(tp.rgb.z, tp.glow.x));
        tcache[b + 4u] = pack2x16float(tp.glow.yz);
    }
}
// The pixel `base` is shading, for `tree_cached` (none outside `base`).
var<private> tree_i: u32 = 0xFFFFFFFFu;
fn tree_cached() -> TreePx {
    var o: TreePx;
    o.cover = 0.0; o.rgb = vec3<f32>(0.0); o.sh = 0.0; o.ao = 0.0; o.glow = vec3<f32>(0.0); o.top = -1.0; o.key = -1e9; o.fl = 0.0;
    if (tree_i == 0xFFFFFFFFu) { return o; }
    let b = tree_i * 5u;
    let w0 = unpack2x16float(tcache[b]);
    let w1 = unpack2x16float(tcache[b + 1u]);
    o.cover = w0.x; o.sh = w0.y; o.ao = w1.x; o.fl = w1.y;
    if (o.cover > 0.0) {
        let w2 = unpack2x16float(tcache[b + 2u]);
        let w3 = unpack2x16float(tcache[b + 3u]);
        let w4 = unpack2x16float(tcache[b + 4u]);
        o.rgb = vec3<f32>(w2, w3.x);
        o.glow = vec3<f32>(w3.y, w4);
    }
    return o;
}
// The trees at world point (x, y), cells: the 5 x 5 tree sites round it,
// two more toward the sun, whose trees' shadows reach here, each a word.
fn tree_px(x: f32, y: f32) -> TreePx {
    var o: TreePx;
    o.cover = 0.0; o.rgb = vec3<f32>(0.0); o.sh = 0.0; o.ao = 0.0; o.glow = vec3<f32>(0.0); o.top = -1.0; o.key = -1e9; o.fl = 0.0;
    let site = tree_site();
    if (site == 0u) { return o; }
    let sf = f32(site);
    let sx = i32(floor(x / sf)); let sy = i32(floor(y / sf));
    let nx = i32((P.ww + site - 1u) / site); let ny = i32((P.wh + site - 1u) / site);
    if (sx < 0 || sy < 0 || sx >= nx || sy >= ny) { return o; }
    if ((pblock(9u, u32(sy) * site * P.ww + u32(sx) * site) & 0x80000000u) == 0u) { return o; }
    let ld = LIGHT.xy;
    let bx = select(-1, -3, ld.x < 0.0); let by = select(-1, -3, ld.y < 0.0);
    let away = -normalize(normalize(LIGHT).xy);
    let aa = 1.0 / P.zoom;
    let p = vec2<f32>(x, y);
    // The trees that reach this pixel, gathered first and drawn after
    // (12-05, the 1070: running `tree_one` inside the 5 x 5 walk cost the
    // valley 6 ms at 4K though early-outs in it and half the clumps saved
    // next to nothing; a warp's pixels met their trees at different steps
    // of the walk, each on a site boundary its own, and ran the whole tree
    // once for each step any of them drew at. Drawn from a list, every
    // pixel's k-th tree runs together.) A word and its site, in walk
    // order, so the crowns stack as before.
    var cand: array<vec2<u32>, TREE_CANDS>;
    var nc = 0u;
    for (var j = 0; j < 5; j++) {
        for (var i = 0; i < 5; i++) {
            let qx = sx + bx + i; let qy = sy + by + j;
            if (qx < 0 || qy < 0 || qx >= nx || qy >= ny) { continue; }
            let t = pblock(9u, u32(qy) * site * P.ww + u32(qx) * site);
            let r8 = t & 0xFFu;
            if (r8 == 0u) { continue; }
            let r = f32(r8) / 255.0 * sf;
            let tr = vec2<f32>(f32(qx) * sf + (f32((t >> 8u) & 15u) + 0.5) * sf / 16.0, f32(qy) * sf + (f32((t >> 12u) & 15u) + 0.5) * sf / 16.0);
            // Too far to touch this pixel, or shade it: the crown reaches
            // 1.33 r from the trunk (1.2 r and its lean), the shadow 2.13 r
            // (lean, 0.85 r off, 1.15 r), a fir's 2.15 r. It was 5.5 r
            // when shadows ran up to four radii (the 1070 at 4K, 12-04:
            // trees 3.3 to 6 ms of the view; each tree let through reads
            // the land twice). Only the crown under the slime.
            let reach = select(1.4 * r, 2.2 * r, tree_ground || tree_slime) + 1.0;
            let dd = length(p - tr);
            if (dd > reach) { continue; }
            let form = (t >> 24u) & 15u;
            let burn = f32((t >> 16u) & 255u) / 255.0;
            // Past its crown and off its shadow's side (12-05, the
            // ecosystem's twice as many trees cost the 1070 up to 7 ms a
            // frame at 4K): the shadow lies within 1.35 r of the line from
            // the trunk 0.85 r down the sun (its 1.15 r, the lean, the
            // fir's wedge), so on the sun's side the 2.2 r circle let
            // through trees that only add their forest floor here, each a
            // full `tree_one` with two land reads. Only the floor is summed
            // for those, as `tree_one` sums it (less the wilt under slime).
            if (dd > 1.4 * r + 1.0) {
                let ta = clamp(dot(p - tr, away) / (0.85 * r), 0.0, 1.0);
                if (length(p - tr - away * (0.85 * r * ta)) > 1.35 * r + 1.0) {
                    if (tree_ground && form != 5u && form != 6u && form != 12u && form != 13u) {
                        o.fl += (1.0 - smoothstep(0.0, 0.75, burn)) * (1.0 - smoothstep(0.4 * r, 1.9 * r, dd));
                    }
                    continue;
                }
            }
            if (nc < TREE_CANDS) { cand[nc] = vec2<u32>(t, u32(qy) * u32(nx) + u32(qx)); nc++; }
        }
    }
    for (var k = 0u; k < nc; k++) {
        let t = cand[k].x;
        let qx = i32(cand[k].y % u32(nx)); let qy = i32(cand[k].y / u32(nx));
        let r = f32(t & 0xFFu) / 255.0 * sf;
        let tr = vec2<f32>(f32(qx) * sf + (f32((t >> 8u) & 15u) + 0.5) * sf / 16.0, f32(qy) * sf + (f32((t >> 12u) & 15u) + 0.5) * sf / 16.0);
        tree_one(&o, p, tr, r, f32((t >> 16u) & 255u) / 255.0, (t >> 24u) & 15u, (t >> 28u) & 7u, aa);
    }
    return o;
}
// At most this many trees drawn at one pixel (a crown or its shadow
// reaching it; lavapipe frames of the valley, fen and jungle at zoom 6
// and 12 are the same to the pixel with a cap of 6, 12 or 25, 12-05).
const TREE_CANDS: u32 = 8u;

// Each biome's plants have their own forms up close (art lead 11-15,
// planet review #3: only 4 of 8 biomes could be named at zoom 12; the
// plants are the biome's signature). The kinds and amounts are the
// simulation's; the flora (the map's `flora` line, from the level
// generator's biome) picks how each kind grows and its colour, all
// green except the caves' fungi and the core's alien growth, which are
// dark mauve and purple (never cyan: the crystals' alone, nor gold or
// red-orange: the slime's and the fire's).
fn flora_form(fl: u32, k: u32) -> Form {
    // Flora 0 (meadow), and every kind a flora leaves alone.
    var f: Form;
    f.stretch = 1.0; f.shape = 0u; f.clump = 0.0; f.col = plant_rgb(k); f.wet = 0.0; f.tip = vec3<f32>(0.0); f.fall = 0.0; f.dense = 0.0;
    // Meadow (planet 1's own trait, Look C 2026-11-20: at zoom 6 its even
    // tufts read as green felt, one tone from shore to shore): the tufts
    // gather into patches, thickest along the water (the moisture field),
    // and each tuft's top turns a paler spring green.
    if (k == 0u) { f.s = 0.45; f.r0 = 0.8; f.lobe = 0.2; f.relief = 0.35; if (fl == 0u) { f.clump = 0.6; f.wet = 0.4; f.tip = vec3<f32>(72.0, 88.0, 50.0); } }
    else if (k == 3u) {
        f.s = 1.1; f.r0 = 0.5; f.lobe = 0.25; f.relief = 0.6;
        // Team A's ecosystem (12-04): on the green worlds the scrub is
        // the bushes of a wood's mantle (`levelgen::ecology`), dark green
        // domes that stand up off the grass with their shadow, gathered in
        // thickets (they were dusty olive lumps, the barrens' look).
        if (fl == 0u || fl == 2u || fl == 3u) { f.shape = 5u; f.s = 2.1; f.r0 = 0.85; f.lobe = 0.25; f.relief = 0.65; f.clump = 0.9; f.col = vec3<f32>(42.0, 60.0, 34.0); f.fall = 0.5; }
    }
    else if (k == 2u) { f.s = 0.4; f.r0 = 0.6; f.stretch = 2.4; f.lobe = 0.15; f.relief = 0.4; }
    else { f.s = 1.7; f.r0 = 0.85; f.lobe = 0.12; f.relief = 0.9; }
    // Reeds on the meadow, valley and jungle (team C, 12-05): standing
    // blades in tussocks along the water with brown cattail heads, each
    // with its shadow (they were the default green ovals stretched up the
    // screen, which read as rain or dots on the shore).
    if (k == 2u && (fl == 0u || fl == 3u || fl == 4u)) { f.shape = 1u; f.s = 0.55; f.r0 = 0.9; f.stretch = 1.0; f.relief = 0.45; f.clump = 0.55; f.col = vec3<f32>(44.0, 62.0, 36.0); f.tip = select(vec3<f32>(96.0, 66.0, 40.0), vec3<f32>(70.0, 96.0, 44.0), fl == 4u); f.fall = 0.6; }
    if (fl == 1u) {
        // Barrens: dry grass blades; thorn bushes in patches; oasis palms.
        // Look C 2026-11-20 (planet 2's pass, as planet 1's meadow): the
        // thorn scrub was (58,56,40) on a hardpan of about the same value
        // and could not be found at zoom 6. Now each bush is a dark dry
        // olive with sun-bleached straw tips and a shadow down-light, so
        // it stands up off the dust; the oasis grass's blades bleach at
        // their tops, and palms cast a shadow too.
        // The scrub's clumps follow its density (`dense`, 12-12): the
        // world's generator lays the Barrens' scrub in bands along the land
        // (`levelgen::ecology::banded`), and the clump noise alone broke
        // each band into dotted beads (a looser clump, 0.3, kept the bands
        // but drew them as a scatter of small bushes at zoom 12).
        if (k == 0u) { f.shape = 1u; f.s = 0.55; f.r0 = 0.7; f.relief = 0.3; f.col = vec3<f32>(52.0, 58.0, 38.0); f.tip = vec3<f32>(96.0, 92.0, 60.0); f.clump = 0.4; f.fall = 0.5; }
        else if (k == 3u) { f.shape = 2u; f.s = 1.3; f.r0 = 0.68; f.lobe = 0.45; f.relief = 0.8; f.clump = 0.8; f.dense = 0.75; f.col = vec3<f32>(46.0, 44.0, 30.0); f.tip = vec3<f32>(112.0, 98.0, 62.0); f.fall = 0.55; }
        else if (k == 1u) { f.shape = 2u; f.s = 1.6; f.lobe = 0.35; f.col = vec3<f32>(30.0, 48.0, 30.0); f.fall = 0.6; }
    } else if (fl == 2u) {
        // Fen: wet moss hummocks, dark olive-brown with yellow-green tips,
        // gathered along the water (art lead 11-15: the fen's green round
        // clumps were the closest pair with the meadow's; in grey it is a
        // coarser, darker grain). Before: even green cushions 0.6 apart,
        // (34,58,36), clumped by noise alone.
        if (k == 0u) { f.s = 0.85; f.r0 = 0.95; f.lobe = 0.16; f.relief = 0.75; f.clump = 0.9; f.wet = 0.6; f.col = vec3<f32>(30.0, 29.0, 16.0); f.tip = vec3<f32>(62.0, 74.0, 28.0); f.fall = 0.45; }
        else if (k == 1u) { f.s = 1.1; f.r0 = 0.8; f.lobe = 0.15; f.col = vec3<f32>(24.0, 44.0, 30.0); f.fall = 0.6; }
        // Reed beds (Look C 2026-11-20, planet 3's pass): the reeds round
        // every pool were the default small green ovals and read as dots
        // on the shore. Now standing blades in tussocks, straw-green with
        // pale tops, each with its shadow, thickest at the water's edge
        // (the reeds' own density).
        else if (k == 2u) { f.shape = 1u; f.s = 0.55; f.r0 = 0.9; f.stretch = 1.0; f.relief = 0.45; f.clump = 0.55; f.col = vec3<f32>(46.0, 58.0, 34.0); f.tip = vec3<f32>(104.0, 106.0, 64.0); f.fall = 0.6; }
    } else if (fl == 3u) {
        // River valley: long grass, blade by blade.
        if (k == 0u) { f.shape = 1u; f.s = 0.6; f.r0 = 0.95; f.relief = 0.3; f.col = vec3<f32>(46.0, 68.0, 42.0); }
    } else if (fl == 4u) {
        // Jungle: a broadleaf canopy of big crowns over ferns.
        if (k == 1u) { f.s = 2.3; f.r0 = 0.9; f.lobe = 0.18; f.relief = 1.0; f.col = vec3<f32>(22.0, 52.0, 30.0); f.fall = 0.3; }
        else if (k == 0u) { f.shape = 2u; f.s = 0.7; f.r0 = 0.7; f.lobe = 0.4; f.relief = 0.5; f.col = vec3<f32>(30.0, 58.0, 34.0); }
    } else if (fl == 5u) {
        // Highlands: lichen rosettes and cushion plants in patches; firs.
        if (k == 0u) { f.shape = 3u; f.s = 0.6; f.r0 = 0.6; f.lobe = 0.0; f.relief = 0.4; f.clump = 0.7; f.col = vec3<f32>(62.0, 64.0, 48.0); }
        else if (k == 3u) { f.s = 0.9; f.r0 = 0.55; f.lobe = 0.06; f.relief = 0.8; f.clump = 0.5; f.col = vec3<f32>(52.0, 58.0, 40.0); }
        else if (k == 1u) { f.shape = 2u; f.s = 1.4; f.r0 = 0.7; f.lobe = 0.3; f.col = vec3<f32>(20.0, 40.0, 30.0); }
    } else if (fl == 6u) {
        // Caves: fungi. Caps with a dark eye, giant ones for the jungle
        // kind, stalks for reeds; a dark mauve-grey.
        f.shape = 3u; f.lobe = 0.0;
        if (k == 0u) { f.s = 0.55; f.r0 = 0.65; f.relief = 0.6; f.col = vec3<f32>(70.0, 62.0, 72.0); }
        else if (k == 1u) { f.s = 1.9; f.r0 = 0.85; f.relief = 1.0; f.col = vec3<f32>(78.0, 66.0, 82.0); }
        else if (k == 3u) { f.s = 1.0; f.col = vec3<f32>(66.0, 60.0, 62.0); }
        // Reeds as pale stalks in tussocks, as the fen's (Look C 11-28):
        // they kept the default reeds' stretch (2.4), so every blade stood
        // up the screen and a pond's edge read as falling rain at zoom 12
        // (planet 10).
        else { f.shape = 1u; f.s = 0.55; f.r0 = 0.9; f.stretch = 1.0; f.relief = 0.45; f.clump = 0.55; f.col = vec3<f32>(48.0, 45.0, 54.0); f.tip = vec3<f32>(80.0, 74.0, 88.0); f.fall = 0.6; }
    } else if (fl == 7u) {
        // The core: alien growth. Coral rings, thorned crowns; purple-
        // magenta, hue 290-320, the only purple on the map (art lead
        // 11-15: red is danger's; before, wine at hue 315-340).
        if (k == 0u) { f.shape = 4u; f.s = 0.6; f.r0 = 0.7; f.lobe = 0.1; f.col = vec3<f32>(68.0, 40.0, 60.0); }
        else if (k == 1u) { f.shape = 2u; f.s = 1.8; f.r0 = 0.8; f.lobe = 0.4; f.relief = 0.9; f.col = vec3<f32>(52.0, 28.0, 48.0); }
        else if (k == 3u) { f.shape = 4u; f.s = 1.0; f.col = vec3<f32>(64.0, 44.0, 58.0); }
        else { f.shape = 1u; f.col = vec3<f32>(58.0, 38.0, 54.0); }
    }
    return f;
}

// **The ground layer** (team C, 2026-12-05; Scott 01:52Z on the trees
// contest: "I asked to build a whole ecosystem and all I can really tell
// is a slight change in lighting"). What grows on the ground, drawn from
// what the game already holds: the grass's density (`plant_px`), the
// moisture (`plant_moist`) and the trees' words (`tree_px`'s floor).
// Wildflowers bloom in drifts of one kind in the open grass, kinds by
// biome; under and round a wood the grass gives way to its floor, fallen
// leaves with moss in the deep shade and ferns at its edge, where light
// comes in from the side.
// The pioneer flush on a burn growing back (2026-12-12): how thick its
// flowers stand against a drift's, and its two colours.
const FLUSH_FLOWERS: f32 = 0.85;
const FLUSH_WHITE: vec3<f32> = vec3<f32>(214.0, 210.0, 194.0);
const FLUSH_YELLOW: vec3<f32> = vec3<f32>(204.0, 184.0, 74.0);
// Burnt ground growing back is a fresher, lighter green, by its share of
// the plants here (the albedo of the plants is multiplied by this).
const YOUNG_TINT: vec3<f32> = vec3<f32>(1.22, 1.42, 0.92);
// A wildflower kind's petals by biome and drift (`k` 0-3): never the
// crystals' cyan, the slime's gold or the fire's orange-red.
fn flower_rgb(fl: u32, k: u32) -> vec3<f32> {
    if (fl == 4u) {
        // Jungle: magenta and white orchids, pale pink.
        if (k == 0u) { return vec3<f32>(176.0, 70.0, 140.0); }
        if (k == 1u) { return vec3<f32>(214.0, 208.0, 196.0); }
        return vec3<f32>(196.0, 128.0, 168.0);
    }
    if (fl == 5u) {
        // Highlands: heather and white.
        if (k == 0u || k == 2u) { return vec3<f32>(142.0, 88.0, 138.0); }
        return vec3<f32>(206.0, 202.0, 196.0);
    }
    if (fl == 2u) {
        // Fen: cotton grass white, marsh marigold pale yellow, lilac.
        if (k == 0u || k == 3u) { return vec3<f32>(200.0, 198.0, 184.0); }
        if (k == 1u) { return vec3<f32>(200.0, 186.0, 92.0); }
        return vec3<f32>(150.0, 126.0, 180.0);
    }
    if (fl == 1u) {
        // Barrens: few, pale yellow and white.
        if (k == 0u) { return vec3<f32>(196.0, 176.0, 96.0); }
        return vec3<f32>(206.0, 200.0, 182.0);
    }
    // Meadow and valley: daisies, buttercups, cornflower lilac, clover pink.
    if (k == 0u) { return vec3<f32>(220.0, 216.0, 200.0); }
    if (k == 1u) { return vec3<f32>(206.0, 182.0, 70.0); }
    if (k == 2u) { return vec3<f32>(144.0, 120.0, 190.0); }
    return vec3<f32>(196.0, 116.0, 156.0);
}
// The flowers at (x, y): their colour and cover. `grass` is the meadow
// kind's density there, `open` how far from any wood's floor.
// `young` (0-1) is the share of the grass here that is a burn growing
// back (2026-12-12): it flowers as a pioneer flush, white and yellow (not
// pink: the core planet's hue), denser than a drift, whatever the drifts'
// noise says, so a burn's age reads from the map.
fn flowers_at(x: f32, y: f32, grass: f32, open: f32, young: f32) -> vec4<f32> {
    if (P.flora == 6u || P.flora == 7u || grass < 0.05) { return vec4<f32>(0.0); }
    let p = vec2<f32>(x, y);
    // Drifts: a slow noise, each drift of one kind (a second, slower one).
    let drift = smoothstep(0.52, 0.66, vnoise(p * 0.055 + 31.0) + 0.15 * (plant_moist(i32(x), i32(y)) - 0.5));
    let drifts = drift * smoothstep(0.1, 0.45, grass) * open * select(1.0, 0.35, P.flora == 1u);
    let flush = young * smoothstep(0.15, 0.5, grass) * open * FLUSH_FLOWERS;
    let want = max(drifts, flush);
    if (want <= 0.01) { return vec4<f32>(0.0); }
    let kind = u32(clamp(floor(vnoise(p * 0.021 + 91.0) * 5.0 - 0.5), 0.0, 3.0));
    var col = flower_rgb(P.flora, kind);
    if (flush > drifts) { col = select(FLUSH_WHITE, FLUSH_YELLOW, vnoise(p * 0.13 + 57.0) > 0.55); }
    // On dry grass (straw, from team A's grass by moisture) white and
    // yellow heads vanish, so dry meadow and valley grow poppy red and
    // cornflower blue instead, as dry field edges do.
    if ((P.flora == 0u || P.flora == 3u) && kind <= 1u) {
        let dry = 1.0 - smoothstep(0.3, 0.5, plant_moist(i32(x), i32(y)));
        col = mix(col, select(vec3<f32>(170.0, 58.0, 46.0), vec3<f32>(84.0, 104.0, 176.0), kind == 1u), dry);
    }
    // Clumps of heads on a jittered grid 0.9 cells apart, each 0.22-0.38
    // cells across and never under about 0.7 of a pixel, so a drift reads
    // as specks of colour at zoom 6 (a wash of its mean colour read as
    // paint); up close each clump shows its heads.
    let gs = 0.9;
    let g = p / gs;
    let ci = floor(g);
    let near = smoothstep(8.0, 14.0, P.zoom);
    var a = 0.0;
    var c = col;
    for (var j = 0; j <= 1; j++) {
        for (var i = 0; i <= 1; i++) {
            let cc = ci + vec2<f32>(f32(i), f32(j)) - select(vec2<f32>(0.0), vec2<f32>(1.0), fract(g) < vec2<f32>(0.5));
            let h = hash2(cc + 5.7);
            if (h > want * 0.7) { continue; }
            let ctr = (cc + 0.15 + 0.7 * vec2<f32>(hash2(cc + 1.3), hash2(cc + 8.1))) * gs;
            let rr = max(0.11 + 0.08 * hash2(cc + 3.3), 0.35 / P.zoom);
            // A clump is three heads of its own sizes round its centre, not
            // one round dot (even discs on dark ground read as fireflies).
            var k = 0.0;
            // Below zoom 7 a clump's three heads lie within a pixel of each
            // other: one, its first (12-23, the 1070 at 4K, planet 8, zoom
            // 6: the wildflowers cost base 0.30 ms, Engine's g7).
            let heads = select(1, 3, P.zoom >= 7.0);
            for (var m = 0; m < heads; m++) {
                let hm = hash2(cc + f32(m) * 2.9 + 0.4);
                let an = hm * 6.283 + f32(m) * 2.1;
                let off = vec2<f32>(cos(an), sin(an)) * rr * 0.55 * f32(min(m, 1) + m) * 0.5;
                let hr = max(rr * (0.75 - 0.18 * f32(m)) * (0.7 + 0.5 * hm), 0.3 / P.zoom);
                k = max(k, clamp((hr - length(p - ctr - off)) * P.zoom + 0.5, 0.0, 1.0));
            }
            // Up close, the clump's heads: a fine grid of dots in it.
            if (near > 0.0 && k > 0.0) {
                let q = (p - ctr) / 0.09;
                let hd = length(fract(q + 0.5 * hash2(cc)) - 0.5);
                k *= mix(1.0, clamp((0.42 - hd) * 0.09 * P.zoom * 2.0 + 0.5, 0.0, 1.0), near);
            }
            // The plant's own leaves round its heads, and its shadow down
            // the sun (bare heads read as fireflies over the grass).
            let lv = clamp((1.7 * rr - length(p - ctr + normalize(LIGHT.xy) * 0.25 * rr)) * P.zoom + 0.5, 0.0, 1.0) * near;
            if (k > a) {
                a = k;
                let side = dot(p - ctr, normalize(LIGHT.xy)) / rr;
                c = col * (0.58 + 0.36 * hash2(cc + 9.9)) * (1.0 + 0.15 * side);
            } else if (lv > a) {
                a = lv * 0.9;
                c = vec3<f32>(40.0, 60.0, 30.0) * (0.8 + 0.2 * step(0.0, dot(p - ctr, normalize(LIGHT.xy))));
            }
        }
    }
    // Far off, a faint share of the drift's colour as well.
    a = max(a, 0.1 * want * (1.0 - smoothstep(4.0, 8.0, P.zoom)));
    return vec4<f32>(c, a);
}
// A wood's floor at (x, y), `fl` deep (`TreePx::fl`): fallen leaves, moss
// in patches where it is deepest, and ferns toward its edge. Its colour
// and cover.
fn wood_floor(x: f32, y: f32, fl: f32) -> vec4<f32> {
    if (fl <= 0.02 || P.flora == 6u || P.flora == 7u) { return vec4<f32>(0.0); }
    let p = vec2<f32>(x, y);
    // `fl` is the trees' summed reach: one tree's alone stays under its
    // crown (a ring of leaves round every lone tree read as a dirt
    // donut); where crowns crowd, a floor, its edge ragged.
    let deep = smoothstep(0.75, 1.7, fl + 0.5 * (vnoise(p * 0.3 + 13.0) - 0.5));
    // Leaves: brown, a fleck a fifth of a cell, each its own tone.
    var litter = select(vec3<f32>(66.0, 52.0, 34.0), vec3<f32>(58.0, 46.0, 40.0), P.flora == 5u);
    if (P.flora == 4u) { litter = vec3<f32>(52.0, 44.0, 30.0); }
    let fz = smoothstep(4.0, 8.0, 0.2 * P.zoom);
    let fleck = hash2(floor(p * 5.0));
    litter *= 1.0 - 0.25 * fz + 0.5 * fz * fleck;
    // Moss where the floor is deepest and damp, in patches.
    let moss = smoothstep(0.5, 0.9, deep) * smoothstep(0.4, 0.62, vnoise(p * 0.35 + 5.0));
    litter = mix(litter, vec3<f32>(46.0, 64.0, 30.0) * (0.85 + 0.3 * fleck * fz), moss);
    var col = litter;
    var a = deep * 0.9;
    // Ferns: rosettes of fronds at the floor's edge (the side light), in
    // clumps.
    let fd = smoothstep(0.05, 0.3, deep) * (1.0 - smoothstep(0.55, 0.9, deep)) * smoothstep(0.35, 0.55, vnoise(p * 0.18 + 71.0));
    if (fd > 0.02) {
        var ff: Form;
        ff.s = 1.1; ff.r0 = 0.62; ff.stretch = 1.0; ff.lobe = 0.55; ff.relief = 0.7; ff.shape = 2u; ff.clump = 0.0;
        ff.col = vec3<f32>(0.0); ff.wet = 0.0; ff.tip = vec3<f32>(0.0); ff.fall = 0.4; ff.dense = 0.0;
        let cr = crowns(x, y, ff, fd * 1.6, 433.0);
        let fern = select(vec3<f32>(52.0, 84.0, 40.0), vec3<f32>(40.0, 74.0, 46.0), P.flora == 4u) * cr.lit * (0.85 + 0.3 * cr.tone);
        col = mix(col * (1.0 - 0.4 * cr.sh), fern, cr.a);
        a = max(a, cr.a);
    }
    return vec4<f32>(col, a);
}
// The plant layer at (x, y): each kind's crowns, lower kinds first
// (meadow, scrub, reeds, jungle by `plant_h`), so a canopy stands over
// the grass. `rgb` is premultiplied by `cover`. Where a kind's crowns
// would be under 2-3 pixels (they would alias), they fade to the
// kind's mean cover and colour (the far view).
// `fl` and `fc` are the crowns' own flames (premultiplied, and their
// cover), `fw` how much of the cover is drawn as crowns (not the far
// view's mean), for `shaded`'s mix with the smooth flame.
// `dark` is what the crowns' shadows leave of the light on the ground
// under them (1 where none falls).
// How dark a plant's shadow is on what lies under it (`Form::fall`).
const PLANT_SHADOW: f32 = 0.45;
struct PlantLayer { rgb: vec3<f32>, cover: f32, fl: vec3<f32>, fc: f32, fw: f32, dark: f32 }
// Grass by the land (`plant_kind_layer`): the moisture (0-1) under which
// the meadow is straw-dry, over which green, and over which lush; their
// colours, and their tips'.
const GRASS_DRY_AT: f32 = 0.14;
const GRASS_WET_AT: f32 = 0.42;
const GRASS_LUSH_AT: f32 = 0.7;
const GRASS_DRY: vec3<f32> = vec3<f32>(94.0, 90.0, 62.0);
const SCRUB_DRY: vec3<f32> = vec3<f32>(70.0, 72.0, 52.0);
const GRASS_DRY_TIP: vec3<f32> = vec3<f32>(146.0, 138.0, 100.0);
const GRASS_LUSH: vec3<f32> = vec3<f32>(30.0, 70.0, 30.0);
const GRASS_LUSH_TIP: vec3<f32> = vec3<f32>(72.0, 118.0, 46.0);
fn plant_kind_layer(o: ptr<function, PlantLayer>, x: f32, y: f32, k: u32, dk_in: f32, hot: bool) {
    var dk = dk_in;
    // The jungle's low herbs (team C, 2026-12-05): an even density drew an
    // even field of bright green rosettes between the stands (team A's
    // review). Herbs grow in patches with bare litter between, so the
    // density is gathered into patches by a slow noise (mean about kept).
    if (P.flora == 4u && k == 0u) {
        dk *= 1.7 * smoothstep(0.38, 0.62, vnoise(vec2<f32>(x, y) * 0.11 + 57.0));
    }
    if (dk <= 0.003) { return; }
    var fm = flora_form(P.flora, k);
    // Grass by the land (team A, 12-05; the owner 01:52Z on the contest:
    // "I asked to build a whole ecosystem and all I can really tell is a
    // slight change in lighting"): the meadow is lush deep green where the
    // ground is damp (by water, in the hollows: the plants' own moisture
    // field) and dries to pale straw on the dry rises, as any grassland
    // does in summer, so a planet reads wet and dry at a glance.
    if (k == 0u && (P.flora == 0u || P.flora == 2u || P.flora == 3u || P.flora == 4u)) {
        let mo = clamp(plant_moist(i32(floor(x)), i32(floor(y))), 0.0, 1.0);
        let nz = vnoise(vec2<f32>(x, y) * 0.07 + 31.0);
        let dry = smoothstep(GRASS_WET_AT, GRASS_DRY_AT, mo + 0.25 * (nz - 0.5)) * select(select(select(1.0, 0.65, P.flora == 0u), 0.5, P.flora == 4u), 0.0, P.flora == 2u);
        let lush = 1.0 - smoothstep(GRASS_LUSH_AT, GRASS_WET_AT, mo);
        fm.col = mix(mix(fm.col, GRASS_LUSH, 0.6 * lush), GRASS_DRY, dry);
        let tip = select(fm.col * 1.5, fm.tip, fm.tip.x > 0.0);
        fm.tip = mix(mix(tip, GRASS_LUSH_TIP, 0.6 * lush), GRASS_DRY_TIP, dry);
    }
    // Bushes on the dry rises grey-olive, as dry-country scrub is (team
    // C's review, 12-05: deep green beads on the bare rises read as pepper).
    if (k == 3u && (P.flora == 0u || P.flora == 3u || P.flora == 4u)) {
        let mo = clamp(plant_moist(i32(floor(x)), i32(floor(y))), 0.0, 1.0);
        fm.col = mix(fm.col, SCRUB_DRY, 0.8 * smoothstep(GRASS_WET_AT, GRASS_DRY_AT, mo));
    }
    let f = smoothstep(1.6, 3.2, fm.s * P.look_zoom);
    var a = plant_cover(dk);
    var col = fm.col;
    var fa = 0.0;
    var fl = vec3<f32>(0.0);
    var sh = 0.0;
    if (f > 0.0) {
        let cr = crowns(x, y, fm, dk, f32(k) * 101.0 + 7.0);
        sh = PLANT_SHADOW * cr.sh * f;
        var tint = mix(vec3<f32>(1.06, 1.0, 0.9), vec3<f32>(0.92, 1.0, 1.08), cr.tone);
        // A canopy kind (team C, 2026-12-04): each crown its own green, and
        // the greens in patches of a kind as a forest seen from the air,
        // yellow-green to blue-green and lighter to darker; one alike all
        // over read as a printed pattern.
        if (fm.shape == 0u && fm.relief >= 0.5) {
            let pnz = vnoise(cr.at * 0.035 + f32(k) * 13.0);
            let hue = clamp(0.55 * cr.tone + 0.45 * pnz, 0.0, 1.0);
            tint = mix(vec3<f32>(1.2, 1.1, 0.74), vec3<f32>(0.84, 0.98, 1.12), hue) * (0.86 + 0.34 * fract(cr.tone * 7.13));
        }
        a = mix(a, cr.a, f);
        var cc = col;
        if (fm.tip.x > 0.0) { cc = mix(col, fm.tip, smoothstep(0.8, 1.0, cr.dome)); }
        col = mix(col, cc * tint * cr.lit * (0.85 + 0.3 * cr.tone), f);
        // A burning crown: its flame from the heat at its centre, so each
        // crown flares, shrinks and goes out on its own and a front has
        // the plants' own tongues and gaps (graphics lead 21:26Z). A fresh
        // fire burns a step hotter (toward yellow), the crown's top
        // hottest.
        // A freshly caught crown burns white-hot at its top (`FLAME_CORE`,
        // luma ~240), above the thick slime's highlight (art lead 11-15,
        // planet review #11, rule 2: light is the top of the value
        // order; before, the front's luma p99 was 155 against the slime's
        // 240), and the core fades as the fire ages (`PB_FRESH`).
        if (hot && cr.a > 0.0) {
            let hf = heat_lin(cr.at.x, cr.at.y);
            // Burning, the stalks and leaves blacken (the owner 12-05
            // 06:26Z: "burning undergrowth or small plants is very fake";
            // each crown had been drawn whole in flame colour, so a burn
            // read as orange grass). The flames are the sheet over them in
            // `shaded`; here only the tips glow while the fire is fresh.
            let burnt = smoothstep(0.04, 0.3, hf.x);
            col = mix(col, FIRE_STALK * (0.7 + 0.5 * cr.dome), burnt);
            let fresh = sqrt(clamp(hf.y, 0.0, 1.0)) * step(0.01, hf.x);
            let tip = smoothstep(0.65, 1.0, cr.dome) * smoothstep(0.08, 0.35, hf.x);
            fa = cr.a * f * tip * (0.25 + 0.75 * fresh);
            fl = mix(flame_body(0.45 + 0.4 * hf.x), FLAME_CORE, 0.6 * fresh) * fa;
        }
    }
    // This kind's shadows fall on the ground and the lower kinds under it.
    (*o).rgb *= 1.0 - sh;
    (*o).dark *= 1.0 - sh;
    (*o).rgb = (*o).rgb * (1.0 - a) + col * a;
    (*o).cover = (*o).cover + a * (1.0 - (*o).cover);
    (*o).fl = (*o).fl * (1.0 - a) + fl;
    (*o).fc = (*o).fc * (1.0 - a) + fa;
    (*o).fw = (*o).fw * (1.0 - a) + a * f;
}
fn plant_layer(x: f32, y: f32, d: vec4<f32>, hot: bool) -> PlantLayer {
    var o: PlantLayer;
    o.rgb = vec3<f32>(0.0); o.cover = 0.0; o.fl = vec3<f32>(0.0); o.fc = 0.0; o.fw = 0.0; o.dark = 1.0;
    // Meadow, scrub, reeds, jungle, each in its flora's form
    // (`flora_form`; on flora 0: fine spiky tufts half a cell apart,
    // bushes a cell apart with sand between, narrow stems long along y,
    // crowns 1.7 cells apart closing into a canopy).
    plant_kind_layer(&o, x, y, 0u, d.x, hot);
    plant_kind_layer(&o, x, y, 3u, d.w, hot);
    plant_kind_layer(&o, x, y, 2u, d.z, hot);
    plant_kind_layer(&o, x, y, 1u, d.y, hot);
    return o;
}

// The flames as light: one continuous blackbody ramp of the heat, so
// every pixel has its own value. Graphics lead 11-14 21:01Z: three layers
// with 0.03-wide steps (the deep-zoom cut of 20:40Z) read as lava or flat
// paint, and a step on a field is a thresholded edge (owner, 2026-11-09/10).
// The engine's heat follows the fuel left (flicker takes up to 35% off
// each step), so the fresh front is hottest. Smoothed, a burning band's
// heat sits mostly at 0.5-0.7 and maps to orange (luminance 100-140 with
// the ground under it, below the slime's highlight); yellow toward 0.85,
// near white only near 1, and the fading embers behind (heat * 0.95 a
// step) fall to dull red. With orange at 0.75 the bulk read red and dim
// (median luminance 82, 21:20Z cut).
// Before: `flame` mapped heat^1.5 ember-orange-yellow with yellow from
// 0.85, and the bulk read near white in grey (20:10Z review).
// The white-hot core of a freshly caught fire (luma about 240).
const FLAME_CORE: vec3<f32> = vec3<f32>(255.0, 242.0, 205.0);
// A burning plant's blackened stalks; the pale ash a burnt stand leaves in
// streaks on the char; the way the flames lean (the water's wind, so the
// planet has one).
const FIRE_STALK: vec3<f32> = vec3<f32>(28.0, 22.0, 18.0);
const BURN_ASH_RGB: vec3<f32> = vec3<f32>(118.0, 114.0, 106.0);
const FIRE_WIND: vec2<f32> = vec2<f32>(0.22, -0.12);
fn flame_body(h: f32) -> vec3<f32> {
    let t = clamp(h, 0.0, 1.0);
    let ember = vec3<f32>(60.0, 12.0, 3.0);
    let red = vec3<f32>(160.0, 36.0, 8.0);
    let orange = vec3<f32>(222.0, 96.0, 20.0);
    let yellow = vec3<f32>(248.0, 172.0, 68.0);
    let white = vec3<f32>(255.0, 232.0, 190.0);
    if (t < 0.4) { return mix(ember, red, t / 0.4); }
    if (t < 0.62) { return mix(red, orange, (t - 0.4) / 0.22); }
    if (t < 0.85) { return mix(orange, yellow, (t - 0.62) / 0.23); }
    return mix(yellow, white, smoothstep(0.85, 1.0, t));
}

// How much the flame's body covers a pixel: a steep but continuous rise
// over heat 0.12-0.2, so at the owner's deep zoom (24 px a cell; 11-14
// 20:21Z: "the fire is blurry. The assumption should be that I am
// playing zoomed in") the flames' edge is a few pixels wide and the
// B-spline's lumps read as tongues. The cover from 0.08 to 0.38 (21:10Z
// cut) read soft and blobby at zoom 12.
fn flame_cover(h: f32) -> f32 { return smoothstep(0.12, 0.2, h); }

// The warm light a fire spills on the ground and slime around it: the
// same heat field's faint tail (the B-spline reaches about 2 cells past a
// burning cell), added as light, never as a drawn halo. From heat 0.04,
// so the dying embers behind a front (graphics lead 21:26Z: "a muddy
// brown blur") add next to none.
fn flame_spill(h: f32) -> vec3<f32> {
    return vec3<f32>(120.0, 44.0, 10.0) * (0.4 * smoothstep(0.04, 0.3, h));
}

// The land's height (`look::land_bits`): bytes 3 (high) and 2 (low) of a
// cell's ground word, 0-65535 for 0 to `ELEV_FULL` fine cells
// (`look::ELEV_FULL`), the low byte left out on a crystal's, wall's,
// door's or water's cell (byte 2 is theirs). The level generator lays it since the
// planet review (2026-12-04; the owner's card at 07:00Z chose height that
// changes play: slower uphill, sight from high ground, slime that runs
// downhill), so the height drawn is the height the rules read. A
// highland ridge stands about 24 fine cells; designed maps stay flat (0).
// Before, byte 3 alone stood for 0 to 5 cells (`ELEV`), and no map set
// it: 8 bits over a highland's range left a gentle slope in steps a tenth
// of a cell tall, which the normals would draw as bands.
const ELEV_FULL: f32 = 64.0;
fn land_of(g: u32) -> f32 {
    let k = g & 15u;
    let lo = select((g >> 16u) & 255u, 128u, k == WALL || k == CRYSTAL || k == DOOR || k == WET);
    return f32(((g >> 24u) << 8u) | lo) * (ELEV_FULL / 65535.0);
}
// The plain soil's elevation share (`plain_soil`'s `e`) at land height `l`
// (fine cells): flat land (0) the middle of the soil's range, as every
// map was before height, and the soil drier and lighter up the hills to
// 0.6 of the range's top half at 17 cells (so high ground stays in the
// ground's value band, under rock's). At 12 cells every plateau over the
// scarps' steps was as light as the next (2026-12-04).
fn land_e(l: f32) -> f32 { return clamp(l / 28.0, 0.0, 0.6); }
// The land's height at a cell, clamped to the world (the edge's rock
// stands on the land at the edge).
fn land_c(ix: i32, iy: i32) -> f32 {
    return land_of(ground[cidx(clamp(ix, 0, i32(P.ww) - 1), clamp(iy, 0, i32(P.wh) - 1))]);
}
// And bilinear at world point (x, y).
fn land_at(x: f32, y: f32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    return mix(mix(land_c(ix, iy), land_c(ix + 1, iy), tx), mix(land_c(ix, iy + 1), land_c(ix + 1, iy + 1), tx), ty);
}
// A rock cell's own rise over the land, fine cells: its byte 1, which rock
// used for nothing, `look::RISE_STEP` a fine cell (`levelgen::crags`, the
// owner 2026-12-04 16:03Z: rocks "mostly uniform height and sharp faces on
// all sides"). A map with no crags gives every rock the old 3-cell slab.
const RISE_STEP: f32 = 8.0;
fn rise_of(g: u32) -> f32 { return select(0.0, byte(g, 1u) * 255.0 / RISE_STEP, (g & 15u) == ROCK && !is_face(g)); }
// A cliff's face: rock whose rise byte is 255 (no crag stands that tall),
// the land stepping up through it from the foot to the rim.
fn is_face(g: u32) -> bool { return (g & 15u) == ROCK && ((g >> 8u) & 255u) == 255u; }
// Bare ground: damp low loam to dry high soil, by elevation. Dark, cool
// and low in saturation since 2026-11-14 (art direction rules 2 and 3:
// the ground is the darkest thing and slate, so the gold slime and the
// cyan crystals are the only colour); before, (30,34,28) to (84,74,58),
// an olive-brown whose middle (57,54,43) read as sand beside the slime.
const SOIL_LOW: vec3<f32> = vec3<f32>(18.0, 22.0, 27.0);
const SOIL_HIGH: vec3<f32> = vec3<f32>(52.0, 55.0, 58.0);
// Plain soil at elevation `e` (-1 to 1), in its planet's own hue (`P.flora`,
// `levelgen::Biome as u8`): art lead 11-15, the biomes' plain soils were one
// slate grey and read apart by their plants alone. Each tint keeps the
// value about where it was (grey 34-41 at the middle elevation, inside the
// ground's 20-45 band) and moves the hue: barrens a sun-baked tan (about
// 30 degrees), caves a cold blue-grey (about 220), meadow a little brown,
// jungle a dark red-brown humus, fen olive mud, valley a warm silt;
// highlands keep the neutral stone grey.
// Look C, 11-21 (Direction: a planet recognisable from a still): the
// meadow's and the fen's tints only cancelled the base's cool blue, so
// both read as the same slate (grey 44 at saturation 0.02 and grey 40 at
// 0.14, hue 160, at zoom 12 on run 1), and planets 1 and 3 were told
// apart by their plants alone. The meadow is now a dark umber loam (hue
// 26, saturation 0.3) under its green grass and the fen an olive mud (hue
// 75, 0.35), both at the value they had; the barrens' tan stays the
// lighter, yellower brown.
fn biome_tint(fl: u32) -> vec3<f32> {
    if (fl == 1u) { return vec3<f32>(1.31, 1.04, 0.75); }
    if (fl == 2u) { return vec3<f32>(1.06, 1.06, 0.62); }
    if (fl == 3u) { return vec3<f32>(1.08, 1.0, 0.92); }
    if (fl == 4u) { return vec3<f32>(1.33, 0.88, 0.7); }
    if (fl == 5u) { return vec3<f32>(1.0, 1.0, 1.0); }
    if (fl == 6u) { return vec3<f32>(0.91, 0.99, 1.18); }
    return vec3<f32>(1.25, 0.93, 0.7);
}
fn plain_soil(e: f32) -> vec3<f32> {
    return mix(SOIL_LOW, SOIL_HIGH, 0.5 + 0.5 * e) * biome_tint(P.flora);
}
// Soil kinds (byte 0's high nibble, `look::Fields::soil`; the mould's
// `BigDish::soil`, Larder World maps): each changes the mould (sand: its
// trail fades, and it spreads further; clay: its trail lasts, and it is
// trapped; barren: no births, upkeep x 3; Reports/larder-maps-2026-11-11.md,
// *Which ground the mould feels*), so each reads as its own ground.
// Each still dark and muted beside plain ground (35,38,42 flat), told
// apart by value and its own texture (`soil_detail`), so a planet's
// biome reads from a grey thumbnail (art lead, 11-14): sand just above
// the ground with wind ripples, clay darker with crack lines, barren a
// lighter ash grey (still a clear step under rock) with clumped grains,
// water darker still. Before
// 2026-11-14 sand was (150,134,92), brighter than thin slime, and clay a
// saturated brick; #247's flat (70,68,60)/(56,38,34)/(50,50,50) read as
// one grey on the planets (Reports/soil-materials-2026-11-14).
const SAND_RGB: vec3<f32> = vec3<f32>(50.0, 48.0, 42.0);
const CLAY_RGB: vec3<f32> = vec3<f32>(38.0, 28.0, 26.0);
const BARREN_RGB: vec3<f32> = vec3<f32>(55.0, 55.0, 53.0);
// On the barrens (planet 2) the barren ground is a salt pan (Look C
// 2026-11-20, planet 2's pass): the barren bands across its route were the
// ash grey of every planet, mottled, and read as concrete beside the rock.
// A warm pale crust instead, its value where the ash's was (a step under
// rock), with raised crust ridges (`soil_detail`). The slime cannot be
// born on it, which a salt flat says on sight.
const SALT_RGB: vec3<f32> = vec3<f32>(60.0, 56.0, 47.0);
fn barren_rgb() -> vec3<f32> { return select(BARREN_RGB, SALT_RGB, P.flora == 1u); }
// Standing water: a clear step darker than any ground, so it reads as a
// hollow in a grey thumbnail (art lead 11-14 18:56Z: wet was the ground's
// value at (10,24,34), and Fen read as one flat field); its lit shore and
// gloss say it is wet (`cell_mat_c`, `soil_detail`).
// Shallow water is a clear step lighter than deep (at least 20 in grey;
// the planet review 11-15: fords were 6-7 off deep water and could not be
// seen at zoom 1). It was (5, 14, 22).
// Look C 2026-11-28: at (14, 33, 41) open shallow water, lit by its gloss,
// came out at the ground's own value or above it (grey 40 against 41 on
// planet 10's lake, 44 against 34 on planet 8's river, zoom 6, 1536x864),
// so a pond read as a blue patch of ground, not a hollow. Darker by a
// quarter: shallow 27-31, a clear step under every planet's ground, and
// still about 20 over deep water (29 against 8 on planet 5's river).
const WET_RGB: vec3<f32> = vec3<f32>(9.0, 25.0, 32.0);
// Deep water (soil 4 with the wet bit, #285): darker still at its middle;
// a bridge (soil 5) is a plank deck. The owner (11-14 18:01Z) on the
// first river: "just a blue curved line on the map. It doesn't look
// professional."
const SOIL_DEEP: u32 = 4u;
const SOIL_BRIDGE: u32 = 5u;
const DEEP_RGB: vec3<f32> = vec3<f32>(1.0, 6.0, 14.0);
// The fen's water (planet 3, Look C 2026-11-20): bog water, green-black
// with peat, where every other planet's is navy; the lakes were the
// largest flat thing on the planet and, navy with the walkers' specks in
// them, read as night sky. The same values as the navy (shallow a clear
// step under any ground, deep near black), only the hue moved.
// Darker by the same quarter as the navy on 11-28 (it was (20, 33, 27)).
const FEN_WET_RGB: vec3<f32> = vec3<f32>(15.0, 25.0, 20.0);
const FEN_DEEP_RGB: vec3<f32> = vec3<f32>(4.0, 9.0, 6.0);
// The fen's shallow margin, the bed through peaty water (else (30,52,56)).
const FEN_SHALLOW: vec3<f32> = vec3<f32>(36.0, 50.0, 38.0);
// The bed through the water at the bank (planet review 12-04, `water_cell`),
// the sky's colour on the water with the planet's light off, and how much
// a ripple's crest takes of it.
const WATER_BED: vec3<f32> = vec3<f32>(24.0, 46.0, 50.0);
const WATER_SKY: vec3<f32> = vec3<f32>(0.6, 0.75, 1.1);
const WATER_RIPPLE: f32 = 10.0;
fn wet_rgb() -> vec3<f32> { return select(WET_RGB, FEN_WET_RGB, P.flora == 2u); }
fn deep_rgb() -> vec3<f32> { return select(DEEP_RGB, FEN_DEEP_RGB, P.flora == 2u); }
// Weathered grey-brown, its value between rock and soft rock: gold is
// the slime's hue (rule 3), and the first orange planks read as slime
// beside its front at zoom 6 (art lead, 11-14 19:23Z).
const WOOD_RGB: vec3<f32> = vec3<f32>(98.0, 90.0, 80.0);
// Mould cut off from food fades towards this (`cell_mat`'s `cut`).
const ASH_RGB: vec3<f32> = vec3<f32>(120.0, 112.0, 104.0);
// Condensed mould's colour (`cell_mat_c`'s `dense`): a deep bronze-brown,
// the gold body gone darker and denser, told from the panic's amber and
// the bolt's red by value and shine, not hue (art director, 11-14: the
// first copper, 215,88,30, sat between the two and read as panic at zoom
// 6). Its gloss is near full, so the highlight is tight and bright. A
// condensed walker's mark in its word (the engine's `DENSE_BIT`), an
// absorbed one's (`ABSORB_BIT`, its steps since in the low bits, for
// `ABSORB_STEPS`), and the light of fresh absorptions (`prep`).
const DENSE_RGB: vec3<f32> = vec3<f32>(92.0, 58.0, 34.0);
const DENSE_BIT: u32 = 0x10000u;
const ABSORB_BIT: u32 = 0x20000u;
const ABSORB_STEPS: f32 = 15.0;
const ABSORB_RGB: vec3<f32> = vec3<f32>(255.0, 232.0, 190.0);
// The fine grid's second half, a word a fine cell (`draw_specks`, read by
// `prep`): the condensed weights in bits 0-12 (15 a condensed walker, so
// 546 of them a fine cell; the engine's crowd cap keeps a cell to 255), a
// mini-boss's members in bits 13-21 (one each, 511), a flag a lump in bits
// 22-25 (set with `atomicOr`: which lumps have members there), fresh
// absorptions from bit 26 (63). Before the mini-bosses (2026-11-16) the
// absorptions sat at bit 16.
const FG_DENSE: u32 = 0x1FFFu;
const FG_LUMP: u32 = 13u;
const FG_LUMP_MASK: u32 = 0x1FFu;
const FG_FLAGS: u32 = 22u;
const FG_ABSORB: u32 = 26u;
// A mini-boss's member: its lump + 1 in its dense word's bits 25-27 (the
// engine's `lump_of`), the hits it has taken in bits 28-31.
const LUMP_SHIFT: u32 = 25u;
// The engine's colour for bare agar; what it adds above this (scent,
// species, germ, grass tints) is laid over the soil.
const AGAR_RGB: vec3<f32> = vec3<f32>(12.0, 22.0, 26.0);
// The slime's colour: the mould's gold (`draw`'s (255, 190, 90) over agar)
// as a hue at 240. Every slime's colour is the engine's, scaled channel by
// channel by this over the gold, so the slime viewer's colour bar recolours
// the slime (the owner, 11-21: "changing the hue doesn't change the color
// of the slime?"; until then it was only the fallback where the engine's
// colour carried no mould, a few cells in a crater).
const MOULD_HUE: vec3<f32> = vec3<f32>(240.0, 165.9, 63.2);
// The gold the engine paints, which MOULD_HUE is measured against (a worked
// value, so the viewer leaves it out).
const MOULD_GOLD: vec3<f32> = vec3<f32>(240.0, 165.9, 63.2) * 1.0;
// **The slime's levels' colours** (2026-11-26, the owner's "change slime
// color so there are 3-8 levels of slime"): a hue for each level 1 to 7
// past the gold (0), deepening and cooling as the slime gets stronger, each
// saturated enough for `cell_mat_c`'s push to keep it the brightest warm
// thing in its patch; read between the two nearest by the mean level.
fn level_rgb(l: f32) -> vec3<f32> {
    var c = array<vec3<f32>, 8>(
        MOULD_GOLD,
        vec3<f32>(238.0, 112.0, 36.0),
        vec3<f32>(220.0, 58.0, 32.0),
        vec3<f32>(178.0, 26.0, 38.0),
        vec3<f32>(140.0, 20.0, 58.0),
        vec3<f32>(112.0, 26.0, 96.0),
        vec3<f32>(80.0, 30.0, 120.0),
        vec3<f32>(52.0, 22.0, 92.0),
    );
    let x = clamp(l, 0.0, 7.0);
    let i = u32(floor(x));
    let j = min(i + 1u, 7u);
    return mix(c[i], c[j], x - floor(x));
}
// Each species its own hue (art direction rule 3; Look and interface,
// 11-24, for Direction's "planets 4 to 8 each read differently at zoom
// 6"). Filmed at rest on planets 4 to 8 (seed 1, idle hand, zoom 6), the
// Swarmer, the Sporer and the Grudge were the same bumpy gold: their own
// looks (swell, spores, scars) wake only once they are struck, so a
// planet opened on a slime you could not tell from the last. Each now
// takes a slime mould's own colour, all kept warm and in the slime's value
// band: the Swarmer a pale lemon (Fuligo), so the alarm's orange flush
// reads on it at once; the Sporer coral (Lycogala), its gold spores
// flying off it; the Grudge copper (Stemonitis), so its pale scar tissue
// stands out. Tried for the Grudge: a brighter rust (220, 112, 46) came
// out as the alarm's own orange once the saturation push below took it;
// a darker copper (168, 92, 58) sank the body's median a quarter in grey
// (124 to 93). This one is 107 (seed 1, idle, 60 s). The Sleeper keeps
// the gold (its crust is its own), and so do the first three. The
// engine's colour still carries its tints (germ, species) over these, as
// it did over the gold. A mini-boss of the plain kind takes it too.
const SWARM_HUE: vec3<f32> = vec3<f32>(246.0, 212.0, 74.0);
const SPORE_HUE: vec3<f32> = vec3<f32>(238.0, 132.0, 108.0);
const GRUDGE_HUE: vec3<f32> = vec3<f32>(196.0, 118.0, 74.0);
fn species_hue() -> vec3<f32> {
    switch P.slime_look {
        case 4u, 10u: { return SWARM_HUE; }
        case 6u: { return GRUDGE_HUE; }
        case 7u: { return SPORE_HUE; }
        default: { return MOULD_HUE; }
    }
}

// The mould's thickness as drawn: the trail's brightness (the look's byte
// 0) times how many living walkers are near (byte 1 summed over the 5 x 5
// cells round it). The trail alone saturates (`bright` is 1 - exp(-v/knee))
// and diffuses back over a cut within a frame or two, so before 2026-11-12
// the body looked the same after shots killed 30% of its walkers (owner's
// playtest, 04:13Z: "visually it didn't impact much"); with the walkers in
// it, a patch they died in is thin until living ones come back. `BODY_N`
// is the walkers in that window that make a body two-thirds thick: in a
// rush on the fork map (5000 walkers on 512 x 320 cells, `BODY_DENSITY`
// walkers a cell) the median cell with trail of 0.5 or more had 14 near
// it, the tenth percentile 4. It scales with the world's living walkers a
// cell (`View::set_body_density`; 0 keeps the calibration), so a world
// with ten times the walkers does not saturate to the trail again and a
// sparse one does not read thin (tech lead review of #93, 04:48Z).
// Whole walkers against a window scaled by living density (linear, as
// `Rules::mass` is), so C's body reads as thick as the 5,000-walker one's.
const BODY_N: f32 = 6.0;
const BODY_DENSITY: f32 = 5000.0 / (512.0 * 320.0);

// The body from `n`, the walkers on the 5 x 5 cells round (ix, iy).
fn body(ix: i32, iy: i32, n: u32) -> f32 {
    var n0 = BODY_N;
    if (P.body_density > 0.0) { n0 = BODY_N * max(P.body_density / BODY_DENSITY, 0.05); }
    return byte(look[cidx(ix, iy)], 0u) * (1.0 - exp(-f32(n) / n0));
}

// A cell's height in cells: off the world is rock.
// The cell's height (x) and the mould's own share of it (y: no land, no
// plants), which `shaded` reads as the film's thickness. Before 11-14 the
// thickness was read back from the whole height, so high land or a plant
// patch (jungle stands 1.2) read as a thick film: the soil's material and
// the crisp edges were switched off over every plant patch and faded on
// high ground.
fn cell_height(ix: i32, iy: i32, th: f32) -> vec2<f32> {
    // Off the world, rock, walls and rubble stand at the land's height
    // here: `terrain_over` draws them, edges and shadows, at the pixel
    // (see *Hard terrain*). Their cell heights used to stand here, and the
    // slope between a tall cell and the ground made a stepped bevel and a
    // dark band a cell wide round every rock and wall at high zoom.
    // Off the world: the land at its edge (0 cut a cliff round a raised
    // edge).
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return vec2<f32>(land_c(ix, iy), 0.0); }
    let i = cidx(ix, iy);
    let g = ground[i];
    let kind = g & 15u;
    let v = byte(g, 1u);
    // The land (the map's elevation) under everything on it.
    let land = land_of(g);
    // Thick veins stand higher than before (4 th^0.65) so they read as
    // raised tubes with a lit and a shaded flank (2026-11-14, material).
    // Tried 5 th^0.75: the dense body's trail swings showed as mottling.
    // A saturating curve, so the dense body's small swings of trail read
    // as a calm surface, not as sand grains (2026-11-14).
    var h = 5.0 * (1.0 - exp(-2.6 * th)) / (1.0 - exp(-2.6));
    // Hard terrain is drawn by `terrain_over`; its cells shade as soil.
    if (kind == ROCK || kind == WALL || kind == DOOR) { h = 0.0; }
    else if (kind == WET) { h = max(h - 0.3, 0.0); }
    else if (kind == CRYSTAL && P.n_gems == 0u) { h = max(h, (0.6 + 9.0 * byte(g, 2u)) * v); }
    let hm = h;
    // Plants stand by their density and kind; the shading makes their
    // texture from the field's own variation.
    if (kind != ROCK && kind != WALL && kind != DOOR) {
        // Through the same 3 x 3 Gaussian (1 2 1) as their colour
        // (as `plant_look` smoothed it then). Read cell by cell, a row of reeds along a bank,
        // its density varying cell to cell, stood as a string of beads,
        // each with a lit and a shaded flank: at zoom 12-24 the waterline
        // read as a dark stepped edge (owner, 11-14 20:21Z: "the edges
        // between different grounds is pixalated").
        if (P.plant_at != 0u) {
            var ph = 0.0;
            for (var dy = -1; dy <= 1; dy++) {
                for (var dx = -1; dx <= 1; dx++) {
                    let j = cidx(clamp(ix + dx, 0, i32(P.ww) - 1), clamp(iy + dy, 0, i32(P.wh) - 1));
                    let pd = plant_d(j);
                    if (pd > 0.0) { ph += f32((2 - abs(dx)) * (2 - abs(dy))) / 16.0 * pd * plant_h(plant_k(j)); }
                }
            }
            h += ph;
        }
    }
    return vec2<f32>(land + h, hm);
}

// A fine cell's place in `hcell` and `mcell` (fine cells from the
// rectangle's corner, clamped to it).
fn ridx(ix: i32, iy: i32) -> u32 {
    let x = clamp(ix, 0, i32(P.rw) - 1);
    let y = clamp(iy, 0, i32(P.rh) - 1);
    return u32(y) * P.rw + u32(x);
}

// World point (x, y) in fine cells from the rectangle's corner, less a
// half, for bilinear samples of `hcell` and `mcell`.
fn fpos(x: f32, y: f32) -> vec2<f32> {
    let k = f32(P.fine);
    return vec2<f32>((x - f32(P.ox)) * k - 0.5, (y - f32(P.oy)) * k - 0.5);
}

fn hc(ix: i32, iy: i32) -> f32 { return hcell[ridx(ix, iy)]; }
// The mould's own height a fine cell (`cell_height`'s y), in the buffer's
// second half (`View::cell_buffers` sizes it for both).
fn hm(ix: i32, iy: i32) -> f32 { return hcell[P.rw * P.rh + ridx(ix, iy)]; }
// The mould film's thickness at (x, y): the inverse of the height curve on
// the mould's own height, bilinear between fine cells.
fn film_h(x: f32, y: f32) -> f32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let tx = f.x - floor(f.x); let ty = f.y - floor(f.y);
    return mix(mix(hm(ix, iy), hm(ix + 1, iy), tx), mix(hm(ix, iy + 1), hm(ix + 1, iy + 1), tx), ty);
}
// A mini-boss's skin over the point (`lump_mat`'s share, the material's
// third word's second byte), bilinear between fine cells.
fn lump_c(ix: i32, iy: i32) -> f32 { return f32((mcell[ridx(ix, iy)].z >> 8u) & 255u) / 255.0; }
fn lump_on(x: f32, y: f32) -> f32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let tx = f.x - floor(f.x); let ty = f.y - floor(f.y);
    return mix(mix(lump_c(ix, iy), lump_c(ix + 1, iy), tx), mix(lump_c(ix, iy + 1), lump_c(ix + 1, iy + 1), tx), ty);
}
fn film_th(x: f32, y: f32) -> f32 {
    return -log(1.0 - clamp(film_h(x, y) * 0.2, 0.0, 0.999) * (1.0 - exp(-2.6))) / 2.6;
}
// The same from the nearest fine cell (one read; a tree's wilt, 12-05).
fn film_th1(x: f32, y: f32) -> f32 {
    let f = fpos(x, y) + 0.5;
    return -log(1.0 - clamp(hm(i32(floor(f.x)), i32(floor(f.y))) * 0.2, 0.0, 0.999) * (1.0 - exp(-2.6))) / 2.6;
}

// Crystals drawn at screen resolution (2026-11-14, the owner's playtest,
// 01:49Z: "The crystals are pixelated"). Before, a crystal stood in the
// cell field: its footprint and its pyramid were cells, bilinear between
// them, so at zoom 6 its slanted edges were a staircase of 6-pixel steps.
// Now a crystal is its own hexagon, the one the simulation's footprint is
// cut from (`look::dish_crystals`, pointy-top, circumradius r): its
// height is a pyramid on the exact hexagon, its faces flat with the
// normal worked out, not sampled, and its edge antialiased to a pixel.
// Its charge is still each cell's (the ground's byte 1), so a crystal
// fed on unevenly still shows it.

// How far (x, y) is inside crystal k's hexagon, in cells (below 0 outside),
// and the gradient of that distance.
fn gem_in(k: u32, x: f32, y: f32) -> vec3<f32> {
    let g = gems[k];
    let p = vec2<f32>(x - g.x, y - g.y);
    let a = g.z * 0.8660254;
    let q = vec2<f32>(abs(p.x), abs(p.y));
    let side = q.x;
    let slant = 0.5 * q.x + 0.8660254 * q.y;
    if (side >= slant) { return vec3<f32>(a - side, -sign(p.x), 0.0); }
    return vec3<f32>(a - slant, -0.5 * sign(p.x), -0.8660254 * sign(p.y));
}

// The crystal (index + 1) whose footprint is at or next to (x, y); 0 none.
fn gem_near(x: f32, y: f32) -> u32 {
    if (P.n_gems == 0u || x < 0.0 || y < 0.0 || x >= f32(P.ww) || y >= f32(P.wh)) { return 0u; }
    return gem_cell[u32(y) * P.ww + u32(x)];
}

// ---- The crystals' state: charge, taking, spent ----
//
// What a crystal shows is its charge, cell by cell (owner's playtest
// 11-14 04:53Z: "harvesting crystals could look way better"): it stands
// as tall as its charge and glows with it, so the side being taken sinks
// and dims first; a cell being taken glows white-hot by how fast it goes
// (`drain`), whether a soldier or the mould is taking it; and a dry
// crystal is a low grey stub of spent rock. With `View::set_charge` the
// charge is the engine's, live each frame; without, the ground's share
// (refreshed once a game second).

// A crystal cell's share of its full charge (cell i of crystal k).
fn cell_share(k: u32, i: u32) -> f32 {
    if (P.live != 0u) { return clamp(charge[i] / max(gems[k].w, 1e-6), 0.0, 1.0); }
    return byte(ground[i], 1u);
}

// How hot a crystal cell is: the share of its full charge taken a game
// second, smoothed (`drain`); 0 without the live charge.
fn cell_heat(i: u32) -> f32 {
    if (P.live == 0u) { return 0.0; }
    return heat[i].y;
}

// Crystal k's charge share and heat at (x, y): a cubic B-spline (`bc`) over
// its own cells of the 4 x 4 round the point, so the soil beside it does not
// dim its edge; at the edge, where none is crystal, the nearest cell in
// towards the centre. Bilinear, a crystal harvested row by row (the
// squad's take works through its cells in rows) showed each cell's step
// at zoom 12 (2026-11-14).
fn gem_state(k: u32, x: f32, y: f32) -> vec2<f32> {
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let wx = bc(ux - floor(ux)); let wy = bc(uy - floor(uy));
    var acc = vec2<f32>(0.0);
    var wsum = 0.0;
    for (var j = 0; j < 4; j++) {
        for (var q = 0; q < 4; q++) {
            let cx = ix - 1 + q; let cy = iy - 1 + j;
            if (cx < 0 || cy < 0 || cx >= i32(P.ww) || cy >= i32(P.wh)) { continue; }
            let i = cidx(cx, cy);
            if ((ground[i] & 15u) != CRYSTAL) { continue; }
            let w = wx[q] * wy[j];
            acc += w * vec2<f32>(cell_share(k, i), cell_heat(i));
            wsum += w;
        }
    }
    if (wsum > 1e-3) { return acc / wsum; }
    let c = gems[k].xy;
    let d = c - vec2<f32>(x, y);
    let u = d / max(length(d), 1e-3);
    for (var s = 1; s <= 2; s++) {
        let q = vec2<f32>(x, y) + u * 0.9 * f32(s);
        let i = cidx(i32(floor(q.x)), i32(floor(q.y)));
        if ((ground[i] & 15u) == CRYSTAL) { return vec2<f32>(cell_share(k, i), cell_heat(i)); }
    }
    return vec2<f32>(0.0);
}

fn gem_charge(k: u32, x: f32, y: f32) -> f32 { return gem_state(k, x, y).x; }

// A spent crystal keeps this share of its height: a low stub of grey rock,
// not a hole.
const GEM_STUB: f32 = 0.1;
// A spent crystal's husk (`shaded`): shaded as if this share of a full
// crystal's height, its shards this share of its radius across, and its
// frosted glass's albedo.
const GEM_HUSK: f32 = 0.2;
const GEM_SHARD: f32 = 0.3;
const GEM_RAYS: f32 = 7.0;
const GEM_SPENT: vec3<f32> = vec3<f32>(56.0, 59.0, 64.0);
// A crystal is cut as a gem (Look C, 11-24, the polish review's third
// finding: "three flat-shaded faces, the shape of an isometric cube icon,
// the same on every planet"). From its edge in: a steep bevelled girdle
// (`GEM_GIRDLE` of the way to the middle), a crown of twelve facets (each
// of the six sides split at its middle and tilted `GEM_STAR` radians
// apart, so the crown catches the light in twelve tones, not three), and
// a flat table (from `GEM_TABLE`), darker, where the charge's light shows
// from inside.
// Slopes (horizontal over vertical) for the girdle and the crown.
const GEM_GIRDLE: f32 = 0.12;
const GEM_TABLE: f32 = 0.58;
const GEM_STAR: f32 = 0.38;
const GEM_BEVEL: f32 = 2.4;
const GEM_CROWN: f32 = 0.85;
// (Tried with it, 11-24: the charge's light pooled on the ground round a
// full crystal's foot, 1.4 cells out. At zoom 6 it barely showed, and
// what it did show was a cyan blur past the hexagon's crisp edge, which
// rule 4 and `crystals_are_their_hexagons_to_the_pixel` forbid.)
// A spent husk's outer edge crumbles in by up to this share of the way to
// its middle, by noise, so it lies in the ground as broken shards rather
// than a whole hexagon (the review's fourth finding, "a grey umbrella").
const GEM_CRUMBLE: f32 = 0.45;
// A crystal's cast shadow (`shaded`): how far a full crystal's falls, a
// share of its radius, and how dark it is at the crystal's foot.
const GEM_CAST: f32 = 0.55;
const GEM_SHADOW: f32 = 0.6;
// The most a mould film on a crystal covers it (`shaded`): a thick mat
// still lets a fifth of the faces and glow through, so it reads as a
// crystal under mould.
const GEM_FILM: f32 = 0.92;
// The share of that cover a full crystal's charge shines through
// (`shaded`), falling with the charge, so the food left under the slime
// shows.
const GEM_THROUGH: f32 = 0.55;
// How much of a crystal a mini-boss's body over it hides (`shaded`).
const LUMP_ON_GEM: f32 = 0.9;
// The rate (share of a cell's full charge a game second) that lights a
// cell half way.
const GEM_HOT: f32 = 0.15;
// How long a cell's heat lasts after the taking stops, game seconds.
const GEM_TAU: f32 = 0.35;

fn gem_tall(v: f32) -> f32 { return GEM_STUB + (1.0 - GEM_STUB) * v; }

// How far a spent husk's rim has crumbled in at (x, y), in cells
// (`GEM_CRUMBLE`): none while the crystal holds half its charge. Two
// octaves: a broad bite out of the rim and a finer break; one octave at
// 1.7 a cell (the first cut) left a spray of pixel islands at zoom 12.
fn gem_crumb(k: u32, x: f32, y: f32, v: f32) -> f32 {
    let rel = vec2<f32>(x, y) - gems[k].xy;
    return GEM_CRUMBLE * gems[k].z * 0.8660254 * smoothstep(0.5, 1.0, 1.0 - v) * (0.15 + 0.6 * vnoise(rel * 0.45 + f32(k) * 3.1) + 0.25 * vnoise(rel * 1.6 + f32(k) * 5.3));
}

// A crystal's height at (x, y) above the ground (0 off any crystal).
fn gem_height(x: f32, y: f32) -> f32 {
    let k1 = gem_near(x, y);
    if (k1 == 0u) { return 0.0; }
    let d = gem_in(k1 - 1u, x, y).x;
    if (d <= 0.0) { return 0.0; }
    let depth = min(d / (gems[k1 - 1u].z * 0.8660254), 1.0);
    // On the land under it (the cells' heights stand on it too).
    return land_at(x, y) + (0.6 + 9.0 * depth) * gem_tall(gem_charge(k1 - 1u, x, y));
}

// Each listed crystal cell's heat: how fast its charge is going, a share of
// its full charge a game second, held for GEM_TAU after it stops. A thread
// a crystal cell; nothing changes on a frame with no game time.
@compute @workgroup_size(256)
fn drain(@builtin(global_invocation_id) gid: vec3<u32>) {
    let q = gid.x;
    if (q >= P.n_list) { return; }
    let i = gem_list[q];
    let c = charge[i];
    let hp = heat[i];
    if (P.live == 2u) { heat[i] = vec2<f32>(c, 0.0); return; }
    if (P.dt <= 0.0) { return; }
    let k1 = gem_cell[i];
    var full = 1.0;
    if (k1 > 0u) { full = max(gems[k1 - 1u].w, 1e-6); }
    let rate = max(hp.x - c, 0.0) / full / P.dt;
    heat[i] = vec2<f32>(c, max(rate, hp.y * exp(-P.dt / GEM_TAU)));
}

fn height(x: f32, y: f32) -> f32 {
    return max(cells_height(x, y), gem_height(x, y));
}

// The cells' height at (x, y): a cubic B-spline of the fine cells round
// (smooth in its slope too). Bilinear, the slope jumped at each fine cell's
// border, and the shading showed faint squares a cell wide at zoom 12-24.
fn bspline(t: f32) -> vec4<f32> {
    let t2 = t * t; let t3 = t2 * t;
    return vec4<f32>((1.0 - t) * (1.0 - t) * (1.0 - t), 3.0 * t3 - 6.0 * t2 + 4.0, -3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0, t3) / 6.0;
}

fn cells_height_lin(x: f32, y: f32) -> f32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let tx = f.x - floor(f.x); let ty = f.y - floor(f.y);
    return mix(mix(hc(ix, iy), hc(ix + 1, iy), tx), mix(hc(ix, iy + 1), hc(ix + 1, iy + 1), tx), ty);
}

// `shaded`'s height and its forward slope are three plain B-splines (48
// reads of `hc`). Tried and reverted (11-21 to 11-22): `cells_height3`, the
// three from one read of the 5 x 5 fine cells they share (25 reads). The
// GTX 1070 timed it 1.27 ms slower in `base` (5.66 against 4.40 ms,
// planet 3, zoom 6, `slope3` in Reports/view-cost-2026-11-21/): its slope
// sums indexed the 25-word array by a run-time offset, which most likely puts the
// array in slow local memory instead of registers. If it comes back, the
// offsets must go into the weights (select), never the index.
fn cells_height(x: f32, y: f32) -> f32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let wx = bspline(f.x - floor(f.x)); let wy = bspline(f.y - floor(f.y));
    var h = 0.0;
    for (var j = 0; j < 4; j++) {
        let r = wx.x * hc(ix - 1, iy - 1 + j) + wx.y * hc(ix, iy - 1 + j) + wx.z * hc(ix + 1, iy - 1 + j) + wx.w * hc(ix + 2, iy - 1 + j);
        h += wy[j] * r;
    }
    return h;
}

// `body`: the wide walker count (`prep`'s `wide`, 0-1) in the byte the
// wound had (no wound is drawn, see `shaded`), for the specks' light.
// `vis`: how much of the ground shows through the slime (1 bare, 0.05
// under an opaque body), so `shaded` lays the plants and char under it.
struct Mat { albedo: vec3<f32>, glow: vec3<f32>, gloss: f32, body: f32, gem: f32, vis: f32, lump: f32 };

// The sharp walker count round the cell being made (`prep`'s `near`,
// 0-1; 1 in the far view), for `cell_mat_c`'s level colour: the level is
// a ratio of the level laid to the walkers laid, so where few walkers are
// it is noise (one walker's level over the tail of another's count), and
// it drew red rings and octagons round loose walkers (the layer audit,
// 11-28). Its colour now comes in with the walkers that carry it.
var<private> mk_near: f32;

// A cell's material: the engine's colour for agar (mould, scent, species,
// germ, grass all in it), the ground kinds in their own colours, scaled by
// their value where it is graded.
// `cut`: the share of the walkers round the cell whose news of food is
// stale (`View::set_news`), 0 without it.
// The engine's colour for cell (ix, iy), as the look takes it.
fn cell_colour(ix: i32, iy: i32) -> vec3<f32> {
    let i = cidx(ix, iy);
    var c = unpack(world[i]);
    let kind = ground[i] & 15u;
    // With crystals drawn as hexagons (`set_crystals`), a crystal cell's
    // own colour (the engine's crystal cyan) would tint the mould on it and
    // show as a cyan rim round the hexagon. The engine draws a crystal cell
    // as base = agar + (cyan - agar) x share, then the mould over it as
    // base + (gold - base) x g (`engine.wgsl`, the game's amber); so the
    // mould's own g comes back from the red channel, where gold and the
    // crystal differ most, and the cell is drawn as that mould on bare
    // agar. Before 11-14 08:30Z the colour was taken from the nearest
    // non-crystal cell within 6, which a crystal 30 cells wide never
    // reached: its middle kept the cyan, and the mould on it read pale.
    if (kind == CRYSTAL && P.n_gems > 0u) {
        let sh = byte(ground[i], 1u);
        let base = AGAR_RGB + (vec3<f32>(140.0, 235.0, 255.0) - AGAR_RGB) * sh;
        let g = clamp((c.x - base.x) / max(255.0 - base.x, 1.0), 0.0, 1.0);
        c = AGAR_RGB + (vec3<f32>(255.0, 190.0, 90.0) - AGAR_RGB) * g;
    }
    if (P.mask == 1u) { c *= 0.3 + 0.7 * clamp(vis[i], 0.0, 1.0); }
    return c;
}

// The engine's colour at world point (x, y): a Gaussian of the 4 x 4
// cells round, for the fine cells (`prep`), so the mould's hue does not
// change in cell-sized squares when zoomed in.
fn colour_at(x: f32, y: f32) -> vec3<f32> {
    let ix = i32(floor(x - 0.5)) - 1; let iy = i32(floor(y - 0.5)) - 1;
    var c = vec3<f32>(0.0);
    var ws = 0.0;
    for (var dy = 0; dy < 4; dy++) {
        for (var dx = 0; dx < 4; dx++) {
            let d = vec2<f32>(f32(ix + dx) + 0.5 - x, f32(iy + dy) + 0.5 - y);
            let w = exp(-dot(d, d) / (2.0 * 0.55 * 0.55));
            c += w * cell_colour(ix + dx, iy + dy);
            ws += w;
        }
    }
    return c / ws;
}

fn cell_mat(ix: i32, iy: i32, th: f32, cut: f32, dense: f32) -> Mat {
    return cell_mat_c(ix, iy, th, cut, dense, cell_colour(ix, iy));
}

// A cell's material with the engine's colour `c` (`cell_colour`, or the
// smoothed `colour_at` for a fine cell).
fn cell_mat_c(ix: i32, iy: i32, th: f32, cut: f32, dense: f32, c: vec3<f32>) -> Mat {
    var m: Mat;
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) {
        m.albedo = plain_soil(0.0); m.glow = vec3<f32>(0.0); m.gloss = 0.05; m.body = 0.0; m.gem = 0.0; m.vis = 1.0;
        return m;
    }
    let i = cidx(ix, iy);
    let g = ground[i];
    let kind = g & 15u;
    let v = byte(g, 1u);
    let lk = look[i];
    // The mould: the engine's colour carries the hue (species, germ); the
    // look carries it at full strength wherever there is mould, by the
    // thickness, so a thin film reads as slime, not as dim ground.
    let tint = max(c - AGAR_RGB, vec3<f32>(0.0));
    let tmax = max(tint.x, max(tint.y, tint.z));
    var hue = tint / max(tmax, 1.0) * 240.0;
    // Where walkers stand on little or no trail, the engine's colour has
    // next to no mould in it, and the line above blew that near-nothing
    // up to full strength: zero went black, a faint reddish ground tint
    // pure red. The owner (11-14 08:30Z, "Are these blackish spots in the
    // middle of the mold intentional?") saw black blobs with red rims in a
    // thick body: crater and scorch cells, whose trail is wiped while the
    // walkers stay (`look_trail` 0, `tm` from the walkers alone). There the
    // hue is the mould's own gold (the engine's `draw` gold over agar),
    // taking the engine's hue as its colour carries mould.
    hue = mix(MOULD_GOLD, hue, smoothstep(6.0, 40.0, tmax)) * (species_hue() / MOULD_GOLD);
    // A piece cut off from food (C8, 2026-11-14) goes ashen and dull as its
    // walkers' news goes stale, before they wither: the share of stale
    // walkers is the fade, so a piece greys as it starves, not on a timer.
    // The slime's level (`dense` under 0 is minus the mean level round the
    // cell, `prep`): from the gold at level 0 through red, crimson and
    // violet, by the mean, so where two crystals' slime meet the colour
    // runs between them as their walkers mix (no line is drawn).
    // Mixed in after the gold's saturation push (`vivid`, below): through
    // the push a deep wine came out hot pink, as the bronze came out orange.
    var dshare = dense;
    var lvl = 0.0;
    if (dense < 0.0) {
        lvl = -dense;
        dshare = 0.0;
    }
    hue = mix(hue, ASH_RGB, 0.75 * cut);
    // Bare ground is soil by the land's elevation, with the engine's tints
    // over it; before 2026-11-11 19:29Z it was the engine's flat near-black.
    // Flat land (elevation 0, every map until the simulation uses height)
    // is the middle of the range.
    var base = plain_soil(land_e(land_of(g)));
    let sk = (g >> 4u) & 7u;
    if (sk == 1u) { base = SAND_RGB; } else if (sk == 2u) { base = CLAY_RGB; } else if (sk == 3u) { base = barren_rgb(); }
    if (kind == RUBBLE) { base = rubble_rgb(ix, iy); }
    // Burnt ground and the plants are laid per pixel in `shaded`
    // (`plant_px`), under the slime by `vis`.
    let soil = base + tint * 0.6;
    // The slime's material (art director, 2026-11-14: "it still reads as
    // sand against the olive ground"). Before, the body was the hue at 55%
    // to 100% by thickness, laid over the soil up to 85%: a thin film was
    // dim opaque paint and a thick vein a flat ochre. Now, by the same
    // thickness: a thin film is a gel the ground shows through (the soil
    // tinted by the hue, as through coloured glass), and the body turns
    // opaque and brighter gold as it thickens, its hue pushed away from
    // grey so it is the most saturated warm colour on screen; a starving
    // piece loses the push with its colour (`cut`). Every weight is a
    // smooth function of `th`, so no line is drawn where the film ends.
    let lum = dot(hue, vec3<f32>(0.299, 0.587, 0.114));
    // The push eases off where the body is thickest (art director, 11-14
    // 08:15Z: the soldiers and the bullet light must still win the value
    // order), and the gel adds a little of the hue's own light, so a thin
    // film stays above the darker ground (crystals thread, 11-14) in grey.
    let thick = smoothstep(0.6, 1.0, th);
    var vivid = lum + (hue - vec3<f32>(lum)) * (1.0 + 0.45 * (1.0 - cut)) * (1.0 - 0.3 * thick);
    if (lvl > 0.0) { vivid = mix(vivid, mix(level_rgb(lvl), ASH_RGB, 0.75 * cut), smoothstep(0.0, 1.0, lvl) * smoothstep(0.0, 0.12, mk_near)); }
    // Condensed mould (11-14, the condense thread): where its walkers have
    // condensed (`dense`, the share of the mass round the cell) the body
    // turns deep bronze and holds near-full gloss, a harder, denser body,
    // so the half of the cover it gave up and the strength it kept both
    // show. The share is the fade, as the ash's is. It is mixed after the
    // gold's saturation push: mixed into the hue before it, the push turned
    // the bronze orange, the panic's colour.
    let shade_th = 0.95 + 0.2 * smoothstep(0.3, 1.0, th);
    let body_c = mix(vivid * shade_th, DENSE_RGB * shade_th, dshare * (1.0 - cut));
    var gel = soil * (0.55 + 0.7 * vivid / 255.0) + vivid * 0.06;
    // The film's inside lifted toward 95 in grey with its own light (art
    // lead 11-15: thin film from 80, above rock and soft rock), gated by
    // the thickness, which carries the walkers' count (`prep`), so the
    // faint tail past the last walkers keeps the ground's value and the
    // edge stays as sharp as its walkers. Lifted everywhere it widened
    // the edge from 0.96 to 1.74 cells (dead-ends 11-15).
    let gel_l = dot(gel, vec3<f32>(0.299, 0.587, 0.114));
    gel += vivid * max(95.0 - gel_l, 0.0) / max(lum, 1.0) * smoothstep(FILM_LIFT_A, FILM_LIFT_B, th);
    // Tried and reverted 11-15: lifting the gel to 100 grey with its own
    // light (rule 2, film from 80). It barely moved the review's film p10,
    // whose low end is the veins' shaded far flank (the shade floor in
    // `shaded` fixed that), and it widened the slime's edge from 0.96 to
    // 1.74 cells (the_slime_edge_is_as_sharp_as_its_walkers), because the
    // faint tail past the walkers lit up.
    // The gel comes in faster (was 1 - exp(-14 th)): a frontier film a
    // few hundredths thick was a third gel, 57 in grey over ground at 40,
    // under rock (the review 11-15: film 10th percentile 49-86).
    let film = 1.0 - exp(-40.0 * th);
    // Opaque from a third of full thickness (was 0.08 to 0.55). The fork's
    // start crystal stands on a disc of clay; the body over it was only
    // about half opaque, so the clay showed through as a flat orange-red
    // disc with the map patch's own edge (art director, 11-14, via the
    // crystals thread). The ground now shows through the frontier's thin
    // film only, where its thickness grades it.
    let opaque = smoothstep(0.05, 0.35, th);
    // The thin film's floor is absolute (art lead 11-15: over the fen's
    // dark mud the film fell to 73 in grey): wherever it has thickness,
    // the film is lifted with the slime's own light to at least 95 before
    // shading (80 on its shaded flank, the shade floor being 0.85) over any
    // ground, gated as the gel's lift so the tail past the walkers stays
    // ground.
    var thin = mix(soil, gel, film);
    let thin_l = dot(thin, vec3<f32>(0.299, 0.587, 0.114));
    thin += vivid / max(lum, 1.0) * max(95.0 * smoothstep(FILM_LIFT_A, FILM_LIFT_B, th) - thin_l, 0.0);
    m.albedo = mix(thin, body_c, opaque * 0.95);
    // How much of the ground's own detail (plants, char, soil texture)
    // shows through the slime here, gone by the thin film's middle (th
    // 0.05) by the colour's thickness, walkers counted (art lead 11-15,
    // planet review #8: under any slime only the slime's texture reads).
    // Before, 1 - 0.95 x opaque left the plants whole under a film of
    // explorers, whose height (`film_th`) is next to none.
    m.vis = 1.0 - smoothstep(0.004, 0.05, th);
    m.glow = vec3<f32>(0.0);
    m.gloss = mix((0.1 + 0.9 * sqrt(th)) * (1.0 - 0.6 * cut), 0.95, dense * (1.0 - cut));
    // Old looks, given back as body looks (the slime viewer, 11-21: the
    // owner's card "Bring back old looks", from git). 8, paint: the first
    // game's slime (11-12 to 11-14, before b9b30b9c), the hue at 55% to
    // 100% by thickness laid over the soil up to 85%, a dim opaque paint
    // with a flat ochre vein. 9, foil: the slime of 11-14 morning (#241,
    // before the art director's c5dc432b), the gel and the opaque body at
    // full saturation, which he read as crumpled gold foil.
    if (P.slime_look == 8u) {
        m.albedo = mix(soil, hue * (0.55 + 0.45 * th), clamp(1.0 - exp(-5.0 * th), 0.0, 1.0) * 0.85);
        m.gloss = (0.08 + 0.7 * sqrt(th)) * (1.0 - 0.6 * cut);
    } else if (P.slime_look == 9u) {
        let vivid0 = lum + (hue - vec3<f32>(lum)) * (1.0 + 0.45 * (1.0 - cut));
        let body0 = vivid0 * (0.95 + 0.3 * smoothstep(0.3, 1.0, th));
        let gel0 = soil * (0.55 + 0.7 * vivid0 / 255.0);
        m.albedo = mix(mix(soil, gel0, 1.0 - exp(-14.0 * th)), body0, smoothstep(0.08, 0.55, th) * 0.95);
        m.gloss = (0.1 + 0.9 * sqrt(th)) * (1.0 - 0.6 * cut);
    } else {
        // Living goo (the owner's pick, 11-28 19:22Z: "Living goo looks
        // best"; work on the step from the thick body to a lone walker). The
        // slime is one translucent material whose colour is the light that
        // passes through it (Beer-Lambert): the ground under a thin film is
        // tinted by the slime's absorption, `exp(-sig t)`, and the light the
        // slime scatters back, `deep`, takes over as it thickens, `a`. So a
        // lone walker's bead, a cluster's neck and the thick body are the
        // same goo at three thicknesses, deeper and more saturated where
        // thicker, with no band where a gel turned opaque (it did at th
        // 0.05 to 0.35, the `opaque` crossover above, which this replaces;
        // the layer audit, Reports/slime-feel-2026-11-28).
        // Absorption 0.4 and scattering 1.5 a unit of `t`: at 1.0 and 0.8
        // the thin film under the Drifter's body went dark brown, a halo.
        let t = th * 4.0;
        let deep = mix(vivid, DENSE_RGB, dshare * (1.0 - cut)) * (1.0 - 0.25 * smoothstep(0.5, 1.0, th));
        let sig = -log(clamp(deep / 255.0, vec3<f32>(0.05), vec3<f32>(1.0)));
        let a = 1.0 - exp(-1.5 * t);
        m.albedo = soil * exp(-sig * t * 0.4) * (1.0 - a) + deep * a;
        // The ground's detail fades as the film thickens, not gone at th
        // 0.05, so a bead and a neck show the ground through them.
        m.vis = exp(-5.0 * th);
        // Wet all over: a bead is as glossy as the body (it was 0.1 at no
        // thickness, a matt smudge beside a shining body).
        // A starving piece dries out: its gloss falls by 0.85 of its cut
        // share (was 0.6, 11-29: the owner, "the starving slime has always
        // looked bad"; with its grey disc gone it reads as a dull bead).
        m.gloss = mix((0.45 + 0.35 * sqrt(th)) * (1.0 - 0.85 * cut), 0.95, dshare * (1.0 - cut));
        // A thin film's own light, the edge lit from inside as light
        // scatters through it. It stands in for the gel's lift to 95 grey
        // (art lead 11-15), which kept a frontier film above dark ground.
        // 0.06 of the colour since 11-29 (was 0.2): at 0.2 it drew a bright
        // band round every body, part of the edge the owner called
        // "sharp/harsh" (11-29 04:03Z).
        m.glow = vivid * 0.06 * smoothstep(0.01, 0.1, th) * (1.0 - smoothstep(0.2, 0.6, th));
    }
    m.body = 0.0;
    m.gem = 0.0;
    if (kind == WET) {
        // Standing water over the soil: dark blue-green, glossy (darker
        // since 2026-11-14 with the ground); mould in it keeps its own colour.
        // Deep water's darkness is drawn at the pixel (`soil_detail`): a
        // darker cell colour here showed the cells' bilinear blend as a
        // stair inside the water.
        // Reeds (or any plant) on the water lie over it per pixel
        // (`shaded`), and dull its gloss by their cover.
        let water = wet_rgb() + tint * 0.4;
        let over = clamp(1.0 - exp(-5.0 * th), 0.0, 1.0) * 0.85;
        m.albedo = mix(water, m.albedo, over);
        m.vis = min(m.vis, 1.0 - over);
        m.gloss = max(m.gloss, 0.75);
    } else if (kind == ROCK || kind == WALL || kind == DOOR) {
        // Under hard terrain, the soil: `terrain_over` lays the rock or
        // wall over it with an edge of its own, so the cells next to
        // it blend toward soil, not toward a grey cell (`ter_cell` has
        // their colours).
        m.gloss = 0.05;
    } else if (kind == CRYSTAL && P.n_gems == 0u) {
        // The charge left is the glow, brightest deep inside; mould
        // feeding on it lies over it in its own colour.
        let dp = byte(g, 2u);
        m.albedo = mix(vec3<f32>(26.0, 36.0, 44.0), vec3<f32>(30.0, 120.0, 140.0), v);
        m.glow = vec3<f32>(10.0, 70.0, 75.0) * v * (0.25 + 0.75 * dp);
        m.albedo = mix(m.albedo, hue * (0.55 + 0.45 * th), clamp(1.0 - exp(-5.0 * th), 0.0, 1.0) * 0.7);
        m.gloss = 1.0;
        m.gem = 1.0;
    }
    // Fire: its heat glows (an emissive, so it lights the dark).
    // The halo's colour, with the cell's own heat over it: the flames'
    // flicker and embers (`plants::Fire::flicker`, `ember`) show cell by
    // cell inside the glow (owner 11-14 19:26Z, "The fire should also look
    // better": with the halo alone a front read as a soft orange smear).
    // Fire is drawn per pixel in `shaded` (`plant_px`, `flame_body`): a
    // cell-level halo here (the 3 x 3 Gaussian, 18:20Z to 21:01Z) showed
    // as stair-steps at zoom 12 once the flame was light, not paint.
    return m;
}

// A material in two u32s: albedo and gloss, glow and body, a byte each
// (albedo and glow in colour units, gloss and body 0-1 as 0-255), and a
// third for its look and the mini-boss's share. `gem` is not drawn and
// not kept. `prep` puts the planet's light in the fourth (`sky_tile`).
fn mat_pack(m: Mat) -> vec4<u32> {
    let a = vec4<u32>(vec4<f32>(clamp(m.albedo, vec3<f32>(0.0), vec3<f32>(255.0)), clamp(m.gloss, 0.0, 1.0) * 255.0) + 0.5);
    let g = vec4<u32>(vec4<f32>(clamp(m.glow, vec3<f32>(0.0), vec3<f32>(255.0)), clamp(m.body, 0.0, 1.0) * 255.0) + 0.5);
    let v = u32(clamp(m.vis, 0.0, 1.0) * 255.0 + 0.5) | u32(clamp(m.lump, 0.0, 1.0) * 255.0 + 0.5) << 8u;
    return vec4<u32>(a.x | a.y << 8u | a.z << 16u | a.w << 24u, g.x | g.y << 8u | g.z << 16u | g.w << 24u, v, 0u);
}

fn mc(ix: i32, iy: i32) -> Mat { return mat_of(mcell[ridx(ix, iy)]); }
fn mat_of(p: vec4<u32>) -> Mat {
    var m: Mat;
    m.albedo = unpack(p.x);
    m.gloss = byte(p.x, 3u);
    m.glow = unpack(p.y);
    m.body = byte(p.y, 3u);
    m.gem = 0.0;
    m.vis = f32(p.z & 255u) / 255.0;
    m.lump = f32((p.z >> 8u) & 255u) / 255.0;
    return m;
}

// Works out each shown cell's height and material once a frame (a thread
// a cell of the rectangle). The walkers for `body` come through a 20 x 20
// tile in workgroup memory (the 16 x 16 cells and a 2-cell rim), loaded once:
// reading the 25 cells from the look for each cell cost the 1070 about
// 0.5 ms at zoom 1 (1920 x 1080; 1.19 -> 1.68 ms, matched fast runs).
var<workgroup> crowd: array<u32, 576>;
// The fine grid's second half on the same tile (`set_dense`).
var<workgroup> crowd2: array<u32, 576>;
// The tile's rows summed across (the Gaussians' first, horizontal pass;
// 24 rows of the workgroup's 16 columns): the sharp count, the cut-off
// count, the condensed count and the fresh absorptions under the sharp
// Gaussian, and the count under the body's.
var<workgroup> rows5: array<array<f32, 6>, 384>;

// The slime below the cell (2026-11-14, the owner's playtest, 01:49Z: "The
// slime looks very blurry/out of focus"). Before, the body was one value a
// cell, from the walkers on the 5 x 5 cells round it, bilinear between
// cells and its slope sampled 1.5 cells apart: at zoom 6 its edge spread
// over some 30 pixels, at zoom 24 over 100. Now `prep` works on fine cells
// (`fine` a cell each way, 1 or 2 by the zoom) and the walkers are counted
// where they really are, a fine cell each (`draw_specks`), then summed
// round each fine cell with a Gaussian of SHARP_S cells (SHARP_S1 at one
// fine cell a cell), so the edge is as sharp as the walkers make it. The
// ground under it (kind, colour, trail) is still the cells', blended
// bilinear, so walls and soil look as before. A first step with the same
// cells and a 0.8-cell Gaussian and a 0.75-cell slope sharpened zoom 4-6
// but left zoom 12-24 as soft as it was (one cell 12-24 pixels).
const SHARP_S: f32 = 0.6;
const SHARP_S1: f32 = 0.8;
// The dense body is smoothed wider (BODY_S cells): grain only where the
// walkers really are sparse, at the frontier (the art director, 02:26Z:
// "sharp is right, lumpy is wrong"; the first fine try at 0.5 cells
// everywhere read as cauliflower inside the body).
const BODY_S: f32 = 1.1;

// The trail (the look's byte 0) at (x, y): a Gaussian of the 4 x 4 cells
// round, smooth in the position, so its slope has no crease at the cell
// borders (bilinear did: square facets a cell wide in the shading).
// The engine's scent at (x, y) (the look's byte 3, 1 - e^(-scent/60)),
// bilinear over the four cells round it.
fn look_scent(x: f32, y: f32) -> f32 {
    return look_byte(x, y, 3u);
}

// The look's byte k at (x, y), bilinear over the four cells round it.
fn look_byte(x: f32, y: f32, k: u32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - f32(ix); let ty = fy - f32(iy);
    let a = mix(byte(look[cidx(ix, iy)], k), byte(look[cidx(ix + 1, iy)], k), tx);
    let b = mix(byte(look[cidx(ix, iy + 1)], k), byte(look[cidx(ix + 1, iy + 1)], k), tx);
    return mix(a, b, ty);
}

// The scent view (F2): what the mould smells, over the dimmed world. The
// food scent (byte 3, 1 - e^(-scent/60)) is a blue wash by its strength
// with a contour line every eighth of the way to full, a pixel wide at any
// zoom (the line's width is set in screen pixels from the field's slope,
// so it stays sharp close up, owner 11-14 20:21Z: play is zoomed in); the
// slime climbs those lines. The trail (byte 0, the engine's soft curve of
// it) is a pink wash: it shows trail where no walker stands, such as a
// road or a bait round's line, which the slime's own look (trail x
// walkers) does not draw. Nothing here is painted: both are the engine's
// fields as this frame's look holds them.
const SCENT_RGB = vec3<f32>(70.0, 170.0, 255.0);
const TRAIL_RGB = vec3<f32>(255.0, 90.0, 190.0);
const SCENT_LINES: f32 = 8.0;
fn scent_view(c0: vec3<f32>, x: f32, y: f32) -> vec3<f32> {
    var c = c0 * 0.32;
    let tr = look_byte(x, y, 0u);
    c = mix(c, TRAIL_RGB, clamp(tr, 0.0, 1.0) * 0.75);
    let s = look_byte(x, y, 3u);
    c = mix(c, SCENT_RGB, clamp(s, 0.0, 1.0) * 0.7);
    if (s > 0.01) {
        let h = 0.5;
        let gx = (look_byte(x + h, y, 3u) - look_byte(x - h, y, 3u)) / (2.0 * h);
        let gy = (look_byte(x, y + h, 3u) - look_byte(x, y - h, 3u)) / (2.0 * h);
        // The field's change a screen pixel, and the pixels to the nearest line.
        let per_px = max(length(vec2<f32>(gx, gy)) / P.zoom, 1.0e-5);
        let v = s * SCENT_LINES;
        let px = abs(fract(v + 0.5) - 0.5) / SCENT_LINES / per_px;
        let line = 1.0 - smoothstep(0.5, 1.5, px);
        c = mix(c, vec3<f32>(225.0, 245.0, 255.0), line * 0.85);
    }
    // The crystals stay as drawn (the food the scent comes from), their
    // hexagon's edge antialiased to a pixel: under the wash they vanished
    // and the scent's rings circled nothing (first film, 11-15).
    let k1 = gem_near(x, y);
    if (k1 > 0u) {
        let inside = clamp(gem_in(k1 - 1u, x, y).x * P.zoom + 0.5, 0.0, 1.0);
        c = mix(c, c0 * 0.9, inside);
    }
    return c;
}

// The engine's alarm on cell (ix, iy) (the germ fields' second block).
fn alarm_cell(ix: i32, iy: i32) -> f32 {
    let i = P.ww * P.wh + cidx(ix, iy);
    if ((P.alarm_side & 1u) == 0u) { return germ0[i]; }
    return germ1[i];
}

// **The prey trail** (2026-11-28, the scent thread's experiment; the
// engine's `prey_at`, `gpu::Settings::prey_life`): the germ fields' fourth
// block on cell (ix, iy), which soldiers stamp and the slime follows.
fn prey_cell(ix: i32, iy: i32) -> f32 {
    let i = 3u * P.ww * P.wh + cidx(ix, iy);
    if ((P.alarm_side & 1u) == 0u) { return germ0[i]; }
    return germ1[i];
}
// The engine's defaults for the stamp and the floor it is smelled from
// (`Settings::prey_lay`, `prey_floor`): the view draws the field's log
// between them, 0 at the floor and 1 at a fresh stamp.
const PREY_LAY: f32 = 100.0;
const PREY_FLOOR: f32 = 0.1;
// The field's log at (x, y), bilinear over the four cells round it, as 0
// at the floor and 1 at a fresh stamp (below 0 past the floor; -1 or less
// where there is none), so a line of equal level is smooth at any zoom.
fn prey_px(x: f32, y: f32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - f32(ix); let ty = fy - f32(iy);
    let a = mix(prey_cell(ix, iy), prey_cell(ix + 1, iy), tx);
    let b = mix(prey_cell(ix, iy + 1), prey_cell(ix + 1, iy + 1), tx);
    let p = mix(a, b, ty);
    return (log(max(p, 1.0e-3 * PREY_FLOOR)) - log(PREY_FLOOR)) / (log(PREY_LAY) - log(PREY_FLOOR));
}
// The spoor (`prey_px`; owner's pick 11-29 09:19Z, "F + E", of seven
// mock-ups in `Reports/prey-trail-looks-2026-11-29/`): five one-pixel
// contour lines at even steps of the trail's log, the fresher brighter,
// over a glow of the scent itself, mint at the floor turning to your
// team's cream (art direction, rule 3) at a fresh stamp and gone below
// the floor, so the trail reads as a cloud pulled out behind each soldier
// with a map of its age on top. Under slime the lines and glow drop to
// half, as the Lure's rings do, so the slime stays the thing to read.
// Tried and not picked (the page): scent grains thinning as it fades, a
// darker trodden track (the only line-free one), the lines alone (round
// 1's pick), and the glow in puffs of world-fixed noise; noise stretched
// along the trail read as crumpled paper, as the gradient turns each cell.
// Before (11-28): a hairline at the floor, a fainter one at half and a
// faint lift inside, easy to lose against the ground.
const PREY_RGB: vec3<f32> = vec3<f32>(250.0, 242.0, 220.0);
const PREY_MINT: vec3<f32> = vec3<f32>(170.0, 205.0, 190.0);
// The glow's strength at a fresh stamp (0.26 was lost at zoom 6) and the
// lines' (five levels 0.2 apart, `0.10 + 0.24 * level`).
const PREY_GLOW: f32 = 0.42;
fn spoor(c0: vec3<f32>, x: f32, y: f32, under: f32) -> vec3<f32> {
    let u = prey_px(x, y);
    if (u < -0.35) { return c0; }
    let h = 0.5;
    let gx = (prey_px(x + h, y) - prey_px(x - h, y)) / (2.0 * h);
    let gy = (prey_px(x, y + h) - prey_px(x, y - h)) / (2.0 * h);
    let per_px = max(length(vec2<f32>(gx, gy)) / P.zoom, 1.0e-5);
    let k = 0.3 + 0.7 * under;
    let a = smoothstep(-0.35, 1.0, u);
    var c = c0 + mix(PREY_MINT, PREY_RGB, a) * PREY_GLOW * a * a * (0.5 + 0.5 * k);
    for (var i = 0; i < 5; i++) {
        let lv = f32(i) * 0.2;
        let e = 1.0 - smoothstep(0.4, 1.3, abs(u - lv) / per_px);
        c += PREY_RGB * e * (0.10 + 0.24 * lv) * k;
    }
    return c;
}

// **The slime that smelled you** (the owner's "E", 11-29 09:19Z: he could
// not tell when the slime smelled him): slime the engine sends at the
// squad flushes rose. Two fields say which (`prey_charge_to`): slime on
// the trail over the floor charges, and slime whose body heard the news
// (the germ fields' fifth block: the fine step it heard plus one, less
// its hops) fresher than `prey_fresh` rallies; the flush is the larger of
// the trail's level and the news's freshness, so it runs back through
// the body from where you were smelled and fades as the news ages. The
// news is read only while the engine's step count is bound
// (`View::set_prey`, `prey_fresh` fine steps, 0 none).
// The flush's hue and its strength at full (the mock-up's tint, 0.65 of
// c x (1.1, 0.82, 0.86) + (55, 20, 40), was lost on the orange slime).
const PREY_ROSE: vec3<f32> = vec3<f32>(255.0, 112.0, 150.0);
const PREY_FLUSH: f32 = 0.6;
fn prey_news_fresh(ix: i32, iy: i32, now: f32, fresh: f32) -> f32 {
    let i = 4u * P.ww * P.wh + cidx(ix, iy);
    var v = germ1[i];
    if ((P.alarm_side & 1u) == 0u) { v = germ0[i]; }
    if (v <= 0.0) { return 0.0; }
    return clamp(1.0 - (now - v) / fresh, 0.0, 1.0);
}
fn prey_flush(c0: vec3<f32>, x: f32, y: f32, under: f32) -> vec3<f32> {
    let body = 1.0 - under;
    if (body <= 0.01) { return c0; }
    var on = smoothstep(0.0, 0.8, prey_px(x, y));
    let fresh = P.prey_fresh;
    if (fresh > 0.0) {
        let now = f32(state[0]) + 1.0;
        let fx = x - 0.5; let fy = y - 0.5;
        let ix = i32(floor(fx)); let iy = i32(floor(fy));
        let tx = fx - f32(ix); let ty = fy - f32(iy);
        let n = mix(mix(prey_news_fresh(ix, iy, now, fresh), prey_news_fresh(ix + 1, iy, now, fresh), tx),
            mix(prey_news_fresh(ix, iy + 1, now, fresh), prey_news_fresh(ix + 1, iy + 1, now, fresh), tx), ty);
        on = max(on, 0.8 * smoothstep(0.0, 0.7, n));
    }
    // Rose at the slime's own brightness, so its relief and light stay.
    let lum = dot(c0, vec3<f32>(0.3, 0.55, 0.15));
    let rose = PREY_ROSE * clamp(lum / 150.0, 0.45, 1.4);
    return mix(c0, rose, PREY_FLUSH * on * body);
}

// Whether the engine keeps an alarm on cell (ix, iy): its agar, so not
// rock, wall or the world's rim (the engine's `trail` pass zeroes those).
fn alarm_open(ix: i32, iy: i32) -> f32 {
    if (ix <= 0 || iy <= 0 || ix + 1 >= i32(P.ww) || iy + 1 >= i32(P.wh)) { return 0.0; }
    let k = ground[cidx(ix, iy)] & 15u;
    return select(1.0, 0.0, k == ROCK || k == WALL || k == DOOR);
}

// The alarm at (x, y), bilinear over the open cells round it: x the
// alarm, y the open cells' share of the weight (0 deep in a wall).
// Plain bilinear (to 11-15) mixed a wall's 0 into the open cell beside
// it, so a plateau of alarm fell to nothing at every wall face and the
// haze's front term (it brightened the field's slope; gone 11-17) drew
// that fall as a bright straight line: the square edge of a blast's glow
// in the Fork's stem (the whole-game review's W27; the field itself is
// right, the walls hold none). The flush keeps the open weights, so slime
// against a wall flushes as the slime beside it does.
fn alarm_at(x: f32, y: f32) -> vec2<f32> {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - f32(ix); let ty = fy - f32(iy);
    let w = vec4<f32>((1.0 - tx) * (1.0 - ty) * alarm_open(ix, iy), tx * (1.0 - ty) * alarm_open(ix + 1, iy),
        (1.0 - tx) * ty * alarm_open(ix, iy + 1), tx * ty * alarm_open(ix + 1, iy + 1));
    let s = w.x + w.y + w.z + w.w;
    if (s <= 0.0) { return vec2<f32>(0.0, 0.0); }
    let a = vec4<f32>(alarm_cell(ix, iy), alarm_cell(ix + 1, iy), alarm_cell(ix, iy + 1), alarm_cell(ix + 1, iy + 1));
    return vec2<f32>(dot(w, a) / s, s);
}

// **The flinch, on the slime** (Look A, 2026-11-17). The alarm field is
// what a hit lays and the slime steers by (`BigParams::flinch`: it backs
// off ground a shot just struck; the Swarmer floods to it), so it is drawn
// where it acts, on the slime, as the slime's own colour: struck slime
// flushes hot, from its gold toward a deep orange with a little light of
// its own, by the alarm there (`FLUSH_KNEE` of the alarm that reads full
// is two-thirds of the way), for as long as the engine keeps the alarm (at
// the flinch's keep a shot's is gone in under a second). The hottest thing
// stays the crater's ember, the damage itself; the flush is the fainter
// warmth round it. It is worked out a fine cell in `prep`, with the
// slime's hue, and only where there is slime.
// Before: a pale cool haze by the alarm's strength with a brighter front
// on its slope, a pixel at a time in `shaded`, on bare ground and slime
// alike (11-14), scaled to a quarter on 11-15 (`set_alarm_look`, the
// whole-game review's W46: at full strength the fire zone washed mint),
// over a sharp green the engine painted on the same field. With the
// flinch on, every shot lays alarm, so the two together were a lime wash
// in cell-sized blobs over ground and slime round a firing squad, the
// largest thing on screen where the player aims (planning review, 11-17).
// Tried the same day and not kept: the slime blanching (toward pale
// straw; it washed the front out as the haze had) and dimming (pulling
// its light in; the fire zone read as a darker, dirtier slime).
// Bare ground shows no alarm now. A siren's call there (the siren is held
// out of the run, D10) shows by its lamp and by the slime it reaches.
const FLUSH_KNEE: f32 = 0.5;
const FLUSH_MUL: vec3<f32> = vec3<f32>(1.0, 0.76, 0.58);
const FLUSH_GLOW: vec3<f32> = vec3<f32>(24.0, 4.0, 0.0);
// How hot the slime at (x, y) is flushed, 0 to 1; `th` its thickness as
// its colour takes it (`prep`'s `tm`).
fn flush_at(x: f32, y: f32, th: f32) -> f32 {
    if (P.alarm_full <= 0.0 || th <= 0.004) { return 0.0; }
    let a = alarm_at(x, y);
    return (1.0 - exp(-a.x / (FLUSH_KNEE * P.alarm_full))) * a.y * smoothstep(0.004, 0.05, th);
}
fn flush_mat(m0: Mat, k: f32) -> Mat {
    if (k <= 0.0) { return m0; }
    var m = m0;
    m.albedo = mix(m.albedo, m.albedo * FLUSH_MUL, k);
    m.glow += FLUSH_GLOW * k;
    return m;
}

// **The front's tell** (Look, sound and frames lane, 2026-12-10; the
// 12-10 roadmap: "each slime's front has a tell he can see or hear").
// The slime fronts (Slime fights' roadmap phases 1-3: the Drifter's waves,
// the Sprawler's strikes, the Trunk's amber springs) keep four fields in
// the germ buffers, block b at b x cells: 6 the muster, a cell's charge
// toward its strike (0 to the engine's `muster_q`, 0.9, where a fed
// walker fires); 7 the call, 1 where a cell fired this step, fading by
// `call_keep` (0.8) a step; 8 the holders' mass collecting; 9 the go call
// that starts the lunge. What the tell draws comes from Slime fights' dumps
// (`/mnt/project-files/look-lane/front-dumps-2026-12-10/`): the muster's
// level is no tell, as it covers half the Drifter's home body at 0.3 or
// more for a minute (the first try heated it all pale, or at a third of
// that showed nothing at zoom 12). What changes is
// - slowly, its hottest patch (0.85 and over, `FRONT_CORE`) growing round
//   the home crystal for 15 s or more, 600 to 1,200 cells: it heats
//   toward a hotter gold and tightens (glossier) there;
// - in the last second or two, the calls firing at the body's edge, the
//   holders' mass collecting (0.2 and over on 47 to 249 cells of the
//   Sprawler's threads) and the go call lighting up to 2,000 cells: they
//   glow there, brightest where the go call is, so the edge about to lunge
//   lights before it moves.
// All are the fields' own values on the slime, nothing painted: no field,
// no tell (every slime without a front, and bare ground). Distinct from
// the alarm's deeper orange (backing off from fire), the prey's rose (it
// smelled you); under the Trunk's set amber and a mini-boss's skin, which
// keep their colours (the glow stays over them).
const FRONT_CORE: vec2<f32> = vec2<f32>(0.80, 0.90);
const FRONT_RGB: vec3<f32> = vec3<f32>(255.0, 214.0, 120.0);
const FRONT_GLOW: vec3<f32> = vec3<f32>(40.0, 26.0, 6.0);
const READY_GLOW: vec3<f32> = vec3<f32>(110.0, 76.0, 26.0);
const CALL_GLOW: vec3<f32> = vec3<f32>(150.0, 118.0, 64.0);
fn front_cell(b: u32, ix: i32, iy: i32) -> f32 {
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return 0.0; }
    let i = b * P.ww * P.wh + cidx(ix, iy);
    // The germ buffers hold ten blocks while the engine is bound, 16
    // bytes when it is not (`View::set_alarm`).
    if (i >= arrayLength(&germ0)) { return 0.0; }
    if ((P.alarm_side & 1u) == 0u) { return germ0[i]; }
    return germ1[i];
}
fn front_px(b: u32, x: f32, y: f32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - f32(ix); let ty = fy - f32(iy);
    let a = mix(front_cell(b, ix, iy), front_cell(b, ix + 1, iy), tx);
    let c = mix(front_cell(b, ix, iy + 1), front_cell(b, ix + 1, iy + 1), tx);
    return mix(a, c, ty);
}
// The front at (x, y) on slime `th` thick: x the hot core, y the edge
// readying (mass collecting or the go call), z the calls.
fn front_at(x: f32, y: f32, th: f32) -> vec3<f32> {
    if (P.alarm_full <= 0.0 || th <= 0.004) { return vec3<f32>(0.0); }
    let on = smoothstep(0.004, 0.05, th);
    let core = smoothstep(FRONT_CORE.x, FRONT_CORE.y, front_px(6u, x, y));
    let ready = max(smoothstep(0.1, 0.4, front_px(8u, x, y)), clamp(front_px(9u, x, y), 0.0, 1.0));
    let call = clamp(front_px(7u, x, y), 0.0, 1.0);
    return vec3<f32>(core, ready, call) * on;
}
fn front_mat(m0: Mat, f: vec3<f32>) -> Mat {
    if (f.x + f.y + f.z <= 0.0) { return m0; }
    var m = m0;
    m.albedo = mix(m.albedo, FRONT_RGB, 0.45 * f.x);
    m.gloss = mix(m.gloss, 0.8, 0.4 * max(f.x, f.y));
    m.glow += FRONT_GLOW * f.x + READY_GLOW * f.y + CALL_GLOW * f.z;
    return m;
}

// The thickness the Drifter's trail alone is drawn at, at full trail
// (filmed on planet 1 at 0.3 x trail squared, barely seen, and 0.5,
// a blur over the droplets at zoom 6).
// Since 11-29 the trail films are 0 for every slime (the owner's card,
// 11-29 04:17Z, "B. Trail not drawn"): the trail where no walker is
// (a debug render of the look's walker byte read 0 over the Trunk's whole
// gold area) was drawn as slime, a still, even gold layer the walkers
// streamed through ("What is this yellow area? Are there walkers there?",
// 11-28 21:43Z), and the static texture beside moving slime he flagged.
// Tried the same day (Reports/slime-trail-2026-11-28/): a wet amber stain
// on the ground (he saw no difference from none), thin goo fading with the
// trail (still a still layer, the Trunk's trail being near full), a wake
// of goo behind each walker, and the trail as dried crust. The numbers stay
// here so the slime viewer's Look tab can bring a film back.
const SHEET_VEIL: f32 = 0.0;
// The sheet's edge and relief (Look B, 11-24, the polish review's first
// finding: "at zoom 6 the Drifter is a flat orange wash with a wide
// glowing edge"). The trail fades over three or four cells, so a sheet
// drawn at `SHEET_VEIL` x trail faded over 20 px at zoom 6 and 40 at zoom
// 12, and it lay flat (no height), so it took no light. Now the sheet is
// the trail where the trail stands over `SHEET_EDGE` (a smooth step, so
// its rim is the trail's own contour, about a cell wide), and it rises
// `SHEET_RISE` x its square, so the key light runs over its swells and
// rims it. Filmed on planet 1 (run seed 1) at 180 s, zoom 6, and 150 s,
// zoom 12, against: a rise of 0.25 or 0.6 as a floor (`max`) over the
// body's, which buried the body's ridges under one glossy slab; a rise
// alone (0.1, 0.2 added), lit but still a 40 px blur at zoom 12; the
// film's colour cut under th 0.008 (a speckled, ragged edge: the
// thickness's tail is walker noise, the trail's is smooth).
const SHEET_EDGE: vec2<f32> = vec2<f32>(0.15, 0.3);
const SHEET_RISE: f32 = 0.0;
// The Sprawler's film under its threads (`prep`'s `th0`).
const THREAD_VEIL: f32 = 0.0;
// The Sprawler's dashes, the colour a walker's light goes to (Look A,
// 11-21): every other slime's specks go to a pale gold (255, 222, 130),
// and the Sprawler's, drawn as dashes, read round the squad as a spray of
// the shots' own gold tracers. Its body's amber, deeper and redder, away
// from the shots' and the strikers' gold.
const THREAD_RGB: vec3<f32> = vec3<f32>(226.0, 112.0, 40.0);
// The Trunk's cords off its body (`SlimeLook::Cords`, play-zoom pass,
// 11-20): the colour's thickness at full trail (0.55 read as solid slime,
// the same amber as the body; 0.3 a translucent tube), and the height at
// full trail, by trail squared so a cord is round, highest down its line.
// Both fade out as the wide count rises, so the body keeps its own grain:
// over the whole body, the first cut smoothed it into a glossy sheet.
const CORD_VEIL: f32 = 0.0;
const CORD_RISE: f32 = 0.0;
// The body's see-through margin (11-29, the owner: "the edge of the slime,
// the transition between slime and ground feels sharp/harsh"): a thin
// film of goo by the body's wide walker count, so where the count falls
// off the goo thins over a cell or two and the ground shows through,
// moving with the body. Was 0.3 and 0.5, and the sheet's 0.4 and 0.2,
// the Sprawler's 0.3 (see `SHEET_VEIL`).
const SOFT_TH: f32 = 0.14;
// Since 11-24 (polish review finding 1: "planet 3's Trunk trail is a flat
// translucent yellow sheet"), a cord is the trail where it stands over a
// smooth step from 0.15 to 0.3, the Drifter's `SHEET_EDGE`: kept 0.95, the
// Trunk's trail fanned off the body as wide blurred plumes and every cord
// wore a halo about 20 px wide at zoom 6. Now the cord's rim is its trail's
// contour, about a cell wide, and the faint tail past it shows on the
// ground as the trail does (the fen's slick track, `SLICK_*`).
const CORD_EDGE: vec2<f32> = vec2<f32>(0.15, 0.3);
// The Swarmer's swell (`SlimeLook::Swell`, 11-20): by the alarm's flush
// (`flush_at`, 0-1) its height grows by up to `SWELL_GAIN` times, and its
// walkers there stand up by `SWELL_RISE` more, so an alarmed loose edge is
// a field of beads, not a flat glow. Filmed on planet 4 at zoom 12.
const SWELL_GAIN: f32 = 1.5;
const SWELL_RISE: f32 = 0.25;
// The Sleeper's crust (`SlimeLook::Dormant`, 11-20): where its walkers lie
// dormant, its albedo falls to a dull, desaturated `DORMANT_DIM` of its
// brightness, its gloss by `DORMANT_MATTE` and its glow to none, so the
// sleeping crust is a dark matte rind and the walkers awake keep the gold.
const DORMANT_DIM: f32 = 0.7;
const DORMANT_MATTE: f32 = 0.6;
// The Dozer's nap (`SlimeLook::Doze`, planet 8, 11-24): the same crust, but
// a pale straw rind (`NAP_RGB` / 255 x `NAP_DIM` of its brightness) that
// keeps most of its wet gloss (`NAP_MATTE`), under the Swarmer's lemon
// awake: a dried Fuligo, not a stone. The Sleeper's grey on the core's dark
// ground read as gravel and made planet 8 read as planet 6; a darker tan
// (255, 199, 128 x 0.75, matte 0.6), tried first, read as bare dirt over
// the whole map at rest.
const NAP_RGB: vec3<f32> = vec3<f32>(255.0, 240.0, 200.0);
const NAP_DIM: f32 = 0.95;
const NAP_MATTE: f32 = 0.2;
// Either crust: the Sleeper's (5) or the Dozer's (10), with the walkers'
// life words bound.
fn crust_look() -> bool {
    return (P.slime_look == 5u || P.slime_look == 10u) && P.look_spare0 != 0u;
}
// The share of the walkers dormant round fine cell (gx, gy): over the 5 x 5
// fine cells round it, Gaussian-weighted, the dormant count (the fine grid's
// third part, low 16 bits) over dormant and awake (high 16), both from
// `draw_specks`. A plain 3 x 3 window, tried first, left each waking walker
// a square gold pixel in the crust at zoom 6.
fn dormant_share(gx: u32, gy: u32) -> f32 {
    if (!crust_look()) { return 0.0; }
    var d = 0.0;
    var a = 0.0;
    for (var dy = -2; dy <= 2; dy++) {
        for (var dx = -2; dx <= 2; dx++) {
            let x = i32(gx) + dx; let y = i32(gy) + dy;
            if (x < 0 || y < 0 || x >= i32(P.rw) || y >= i32(P.rh)) { continue; }
            let v = atomicLoad(&fgrid[2u * P.fhalf + u32(y) * P.rw + u32(x)]);
            let w = exp(-f32(dx * dx + dy * dy) / 4.5);
            d += w * f32(v & 0xFFFFu);
            a += w * f32(v >> 16u);
        }
    }
    return smoothstep(0.2, 0.8, d / max(d + a, 1e-3));
}
fn dormant_mat(m0: Mat, d: f32) -> Mat {
    if (d <= 0.0) { return m0; }
    var m = m0;
    let grey = dot(m.albedo, vec3<f32>(0.3, 0.5, 0.2));
    let tint = select(vec3<f32>(0.86, 0.84, 0.8) * DORMANT_DIM, NAP_RGB / 255.0 * NAP_DIM, P.slime_look == 10u);
    let dull = grey * tint;
    m.albedo = mix(m.albedo, dull, d);
    m.gloss *= 1.0 - select(DORMANT_MATTE, NAP_MATTE, P.slime_look == 10u) * d;
    m.glow *= 1.0 - d;
    return m;
}

// The Grudge's scars (`SlimeLook::Scarred`, 11-20): the engine's scar, the
// memory of where it was hurt that it steers away from (`scar_weight`).
// The scar that reads full is `SCAR_FULL`. Slime on scarred ground is scar
// tissue: paler and glossier than its gold, the way a healed wound is, by
// up to `SCAR_TISSUE`; bare scarred ground darkens by up to `SCAR_BRUISE`,
// so the places it shuns stay marked after it has left them.
// Since 2026-11-24 (Look's number, carried in the Enemy lane's scar tissue
// PR) the paleness is the toughness: `SCAR_FULL` is the engine's
// `scar_tough_full` (2,000), read linearly, so slime that shrugs off half
// its blows reads fully pale. At 1.0 any scar at all read full (the scar
// runs to the hundreds within a minute of fire), so the tissue said
// nothing.
const SCAR_FULL: f32 = 2000.0;
const SCAR_TISSUE: f32 = 0.5;
const SCAR_BRUISE: f32 = 0.3;
fn scar_cell(ix: i32, iy: i32) -> f32 {
    return bitcast<f32>(scar_words[P.ww * P.wh + cidx(ix, iy)]);
}
// The scar at (x, y), 0-1 of full, bilinear over the open cells round it
// (as `alarm_at`: the engine keeps none in rock or walls).
fn scar_share(x: f32, y: f32) -> f32 {
    if (P.slime_look != 6u || P.look_spare1 == 0u) { return 0.0; }
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - f32(ix); let ty = fy - f32(iy);
    let w = vec4<f32>((1.0 - tx) * (1.0 - ty) * alarm_open(ix, iy), tx * (1.0 - ty) * alarm_open(ix + 1, iy),
        (1.0 - tx) * ty * alarm_open(ix, iy + 1), tx * ty * alarm_open(ix + 1, iy + 1));
    let s = w.x + w.y + w.z + w.w;
    if (s <= 0.0) { return 0.0; }
    let a = vec4<f32>(scar_cell(ix, iy), scar_cell(ix + 1, iy), scar_cell(ix, iy + 1), scar_cell(ix + 1, iy + 1));
    return clamp(dot(w, a) / s / SCAR_FULL, 0.0, 1.0);
}
// `tm` the slime's thickness here: the tissue only where there is slime
// (its gloss over bare ground drew pale glossy streaks in the first cut),
// the bruise only where there is none. The bare ground's colour is this
// material's (`soil_detail` adds only its grain), so the bruise goes here,
// not in the ground estimate (`hg`), which the grain would cancel.
fn scar_mat(m0: Mat, s: f32, tm: f32) -> Mat {
    if (s <= 0.0) { return m0; }
    var m = m0;
    let slime = smoothstep(0.05, 0.3, tm);
    let pale = mix(m.albedo, vec3<f32>(dot(m.albedo, vec3<f32>(0.3, 0.5, 0.2))) * vec3<f32>(1.15, 1.05, 0.9), 0.6) * 1.15;
    m.albedo = mix(m.albedo * (1.0 - SCAR_BRUISE * s * (1.0 - slime)), pale, SCAR_TISSUE * s * slime);
    m.gloss = mix(m.gloss, max(m.gloss, 0.9), SCAR_TISSUE * s * slime);
    return m;
}

fn look_trail(x: f32, y: f32) -> f32 {
    let ix = i32(floor(x - 0.5)) - 1; let iy = i32(floor(y - 0.5)) - 1;
    var t = 0.0;
    var ws = 0.0;
    for (var dy = 0; dy < 4; dy++) {
        for (var dx = 0; dx < 4; dx++) {
            let cx = ix + dx; let cy = iy + dy;
            let d = vec2<f32>(f32(cx) + 0.5 - x, f32(cy) + 0.5 - y);
            let w = exp(-dot(d, d) / (2.0 * 0.55 * 0.55));
            t += w * byte(look[cidx(cx, cy)], 0u);
            ws += w;
        }
    }
    return t / ws;
}

// The trail, bilinear: four reads, for a look on every bare pixel.
fn trail_lin(x: f32, y: f32) -> f32 {
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let fx = ux - floor(ux); let fy = uy - floor(uy);
    let a = mix(byte(look[cidx(ix, iy)], 0u), byte(look[cidx(ix + 1, iy)], 0u), fx);
    let b = mix(byte(look[cidx(ix, iy + 1)], 0u), byte(look[cidx(ix + 1, iy + 1)], 0u), fx);
    return mix(a, b, fy);
}

// The barrens' dust tracks (`shaded`): the trail that starts and fills a
// track, how much of the way to worn dust a full track goes, and the
// dust's lift over the soil.
const DUST_TRAIL: vec2<f32> = vec2<f32>(0.02, 0.2);
const DUST: f32 = 0.8;
const DUST_LIFT: f32 = 1.3;
// The fen's slick (`shaded`): how much darker the wet mud's own colour
// goes, the cool sheen of the sky on it (on mud already near black a
// darker trail alone did not show), and its glints' light.
const SLICK_DARK: f32 = 0.3;
const SLICK_SHEEN: vec3<f32> = vec3<f32>(14.0, 20.0, 24.0);
const SLICK_GLINT: vec3<f32> = vec3<f32>(100.0, 110.0, 105.0);
// Planets 4 to 8's trail traits (`shaded`, Look C, 11-24): the valley's
// river scum and how much of the way to it a full trail goes; the
// jungle's wilt, the plants' grey times this, and its share; the
// highlands' gaps between stones filled with the slime's dried residue,
// and how far; the caves' phosphor pins; the core
// world's flora lit along the trail.
const SCUM_RGB: vec3<f32> = vec3<f32>(150.0, 122.0, 52.0);
const SCUM: f32 = 0.55;
const WILT_RGB: vec3<f32> = vec3<f32>(2.0, 1.55, 0.55);
const WILT: f32 = 0.85;
const GRAVEL_FILL: vec3<f32> = vec3<f32>(112.0, 76.0, 30.0);
const GRAVEL_FILL_K: f32 = 0.7;
const CAVE_GLOW: vec3<f32> = vec3<f32>(60.0, 82.0, 26.0);
const CORE_FLORA_GLOW: vec3<f32> = vec3<f32>(36.0, 8.0, 44.0);

// ---- Mini-boss bodies (2026-11-16) ----
//
// A mini-boss is a lump of the slime's own walkers held together and
// steered as one (`mould::big` lumps). Its look is those walkers: `prep`
// counts them on their own (`lcb`), and where they are a share of the
// mould round a cell, the body carries the lump's material over the
// ordinary slime's, by that share, so there is no drawn outline: a lump
// forming among the sheet shows as its members' colour spreading through
// it, and a held body is a solid patch of it. The members' own density
// (under the body's wide Gaussian) is its shape: it stands up as a glossy
// dome where they are thick, with a darker, wetter membrane where their
// cover falls off, and it lights from inside where they are thickest, so a
// body that clenches or bunches as it lunges shows that as it happens.
// Every member is also its own dot (`draw_specks`), so the body's churn is
// its walkers moving. The owner (11-16): from the simulation, not drawn on
// top; not bronze; varied per kind; stronger ones read so.
//
// Tried and dropped (11-16, independent review): the core lit where the
// members' sharp count stood above their wide one (their clumps). At 0.5
// members a cell the sharp window holds about one member, so the ratio is
// shot noise: about 30% of the body crossed the threshold by chance and
// re-rolled every frame, and the body boiled. The wide count is steady.
struct Lump { share: f32, look: u32, strength: f32, core: f32, rise: f32, cover: f32, fill: f32, dens: f32, pack: f32, tell: f32, bury: f32, front: f32, seam: f32, spot: f32, thin: f32, crack: f32, under: f32, edge: f32, tread: f32 };

// The mini-bosses', the fruit's and the heart's colours, by the view's
// kind (`LumpLook`: 1 ember, 2 violet, 3 ink, 4 bone, 5 fruit, 6 mortar,
// 7 pinwheel, 8 heart): the skin, then the core's light. Constants since
// 2026-11-20 so the slime viewer can tune them (`tweaks.rs`); the values
// and the notes on each are in `lump_skin` and `lump_core`.
const LUMP_SKIN_EMBER: vec3<f32> = vec3<f32>(96.0, 14.0, 26.0);
const LUMP_SKIN_VIOLET: vec3<f32> = vec3<f32>(120.0, 56.0, 190.0);
const LUMP_SKIN_INK: vec3<f32> = vec3<f32>(26.0, 20.0, 34.0);
const LUMP_SKIN_BONE: vec3<f32> = vec3<f32>(140.0, 134.0, 152.0);
const LUMP_SKIN_FRUIT: vec3<f32> = vec3<f32>(62.0, 34.0, 16.0);
const LUMP_SKIN_MORTAR: vec3<f32> = vec3<f32>(34.0, 58.0, 18.0);
const LUMP_SKIN_PINWHEEL: vec3<f32> = vec3<f32>(26.0, 44.0, 120.0);
const LUMP_SKIN_HEART: vec3<f32> = vec3<f32>(44.0, 12.0, 8.0);
const LUMP_SKIN_WRECKER: vec3<f32> = vec3<f32>(118.0, 18.0, 96.0);
const LUMP_CORE_EMBER: vec3<f32> = vec3<f32>(255.0, 120.0, 60.0);
const LUMP_CORE_VIOLET: vec3<f32> = vec3<f32>(220.0, 150.0, 255.0);
const LUMP_CORE_INK: vec3<f32> = vec3<f32>(200.0, 180.0, 255.0);
const LUMP_CORE_BONE: vec3<f32> = vec3<f32>(120.0, 90.0, 74.0);
const LUMP_CORE_FRUIT: vec3<f32> = vec3<f32>(255.0, 220.0, 150.0);
const LUMP_CORE_MORTAR: vec3<f32> = vec3<f32>(196.0, 245.0, 70.0);
const LUMP_CORE_PINWHEEL: vec3<f32> = vec3<f32>(150.0, 205.0, 255.0);
const LUMP_CORE_HEART: vec3<f32> = vec3<f32>(255.0, 120.0, 30.0);
const LUMP_CORE_WRECKER: vec3<f32> = vec3<f32>(255.0, 80.0, 200.0);

// Each look's skin (the body's albedo), core light (emissive, where its
// members are thickest) and hit colour (a member's dot as it takes hits).
// Violet is the hunter's: the one hue the screen did not use (the slime
// gold, bronze, the panic's amber and red, crystal cyan, the soldiers'
// blue, olive ground), the complement of the gold it forms inside, and it
// holds up for red-green colour blindness. Ember (crimson over orange) is
// kept for the A/B: its dots sat near the panic's amber and its red near
// the bolt's (review, 11-16). Ink is near-black over a pale lilac core, for
// kinds told apart by value rather than hue. Bone is a pale grey-lilac grub
// over a faint warm core: the palest thing on the slime, so it is told
// apart by value too; on so pale a skin a cold-white hit would not show,
// so its hits go rose, like a bruise. The game gives each kind its look
// (Larder World's `kind_look`): hunter violet, wanderer bone, sapper ember,
// leech ink.
fn lump_skin(k: u32) -> vec3<f32> {
    switch k {
        case 1u: { return LUMP_SKIN_EMBER; }
        case 2u: { return LUMP_SKIN_VIOLET; }
        case 3u: { return LUMP_SKIN_INK; }
        case 4u: { return LUMP_SKIN_BONE; }
        // The fruit (2026-11-20, `fruit.rs`): dark umber, a sporangium's
        // colour, darkening from a dull rust as it ripens (`lump_mat`).
        case 5u: { return LUMP_SKIN_FRUIT; }
        // The mortar (2026-11-20, the Enemy lane): deep moss, a hue
        // nothing else on the slime uses; its core's light brings it up
        // to a saturated green, apart from the plants' muted greens
        // (filmed on planet 4 at zoom 9 beside the grass).
        case 6u: { return LUMP_SKIN_MORTAR; }
        // The pinwheel (2026-11-20, the Enemy lane): cobalt, the one blue
        // on the slime, so its turning arms read against the gold.
        case 7u: { return LUMP_SKIN_PINWHEEL; }
        // The heart (the origin, and the last stand): a near-black
        // oxblood crust (Look and interface, 11-24; it was (110, 48, 4),
        // the slime's gold run dark, until the origin made it the thing to
        // kill on every planet: thin on its crystal it read as a brown
        // smear, mud or a burn). Its hot orange core shows through where
        // its members pack (`HEART_HOT`). Tried the same day: a lighter
        // crust (64, 20, 6) lit from 0.15 members a cell, a flat salmon
        // wash over the gold; a gold core, a pale straw disc like the
        // fruit's cream.
        case 8u: { return LUMP_SKIN_HEART; }
        // The wrecker (12-02, the base-eater): magenta, between the
        // ember's crimson and the pouncer's violet, apart from both by its
        // hot pink core (`LumpLook::Wrecker`).
        case 9u: { return LUMP_SKIN_WRECKER; }
        default: { return species_hue(); }
    }
}
fn lump_core(k: u32) -> vec3<f32> {
    switch k {
        case 1u: { return LUMP_CORE_EMBER; }
        case 2u: { return LUMP_CORE_VIOLET; }
        case 3u: { return LUMP_CORE_INK; }
        case 4u: { return LUMP_CORE_BONE; }
        // The fruit's spores: cream points, its members' own dots
        // (`draw_specks`). Its body's light is a fifth of the others'
        // (`lump_mat`): at full a cream light washed a packed knot pale
        // tan, the bone wanderer's read.
        case 5u: { return LUMP_CORE_FRUIT; }
        // The mortar's acid yellow-green core.
        case 6u: { return LUMP_CORE_MORTAR; }
        // The pinwheel's ice-blue core.
        case 7u: { return LUMP_CORE_PINWHEEL; }
        // The heart's hot orange core (255, 196, 80 to 11-24).
        case 8u: { return LUMP_CORE_HEART; }
        case 9u: { return LUMP_CORE_WRECKER; }
        default: { return vec3<f32>(0.0); }
    }
}
// A hit member: cold white, away from the shot spray's warm white-hot.
fn lump_hit(k: u32) -> vec3<f32> {
    switch k {
        case 1u: { return vec3<f32>(255.0, 250.0, 235.0); }
        case 4u: { return vec3<f32>(235.0, 64.0, 118.0); }
        default: { return vec3<f32>(225.0, 245.0, 255.0); }
    }
}
// A lump's core colour as it has drunk (`fill`, a leech's take from the
// pump it sits on): toward the crystals' charge cyan, the colour of what
// it took (the only cyan in the world is charge).
fn lump_glow(k: u32, fill: f32) -> vec3<f32> {
    return mix(lump_core(k), CHARGE, clamp(fill, 0.0, 1.0));
}
const LUMP_GLOSS: f32 = 0.9;
// A fruit's rise as a share of a mini-boss's (`lump_here`).
const FRUIT_RISE: f32 = 0.4;
const LUMP_RISE: f32 = 1.1;
// How bright the core light burns at full (0.9 in round 1). Since the
// mini-boss engine's tighter clench (11-16, round 3) a body that sits (a
// sapper at its wall, a wanderer rooted) packs past `LUMP_HOT` all over,
// and at 0.7 its core light swamped its skin: the ember sapper read salmon,
// the bone wanderer clipped white. Now the skin is the read and the light
// a glow under it; the members' own dots carry the bright points.
const LUMP_CORE: f32 = 0.4;
// A leech's glow by its fill, over `LUMP_CORE`'s (1.5 x 0.4: at 2.5 a
// leech two-thirds full washed its pump pale cyan and its ink was lost).
const LUMP_DRINK: f32 = 1.5;
// Members a cell at which a lump's own cover is 1 - 1/e (its dome). A
// held hunter of 420 is about 25 x 35 cells, 0.5-0.6 members a cell: far
// thinner than the sheet it left (`BODY_N`), so its cover is counted on
// its own scale; at 0.5 a cell the cover was 0.98 at 2 members a cell, so
// a denser body read the same.
const LUMP_N: f32 = 0.35;
// How much more a lump rises as it packs past its cover (`lump_here`), and
// the members a cell over which it does.
const LUMP_PACK: f32 = 2.0;
const LUMP_PACK_N: vec2<f32> = vec2<f32>(0.5, 2.2);
// The cover over which a held lump's own members carry its look whatever
// the sheet round them (`lump_here`): 0.2 is 0.08 members a cell, 0.8 is
// 0.56.
const LUMP_OWN: vec2<f32> = vec2<f32>(0.2, 0.8);
// The same for a boss's sent slime (`LumpBody::thin`).
const LUMP_THIN: vec2<f32> = vec2<f32>(0.04, 0.35);
// Members a cell (wide) where the core light starts and is full ((0.55,
// 1.3) in round 1, for a loose 0.5-a-cell body; raised with the clench,
// so a held body glows where it packs and a lunge's clench lights it).
const LUMP_HOT: vec2<f32> = vec2<f32>(0.65, 1.5);
// The heart's (`LumpLook::Heart`: the origin, and the last stand) core
// lights at its own looser packing, and burns brighter (`HEART_LIGHT`, over
// `LUMP_CORE`'s 0.4). Look and interface, 2026-11-24 (Milestone 2, the
// origin): an origin of 700 holds its crystal at about 0.3 to 0.9 members
// a cell, under `LUMP_HOT`, so it showed no light at all, only its skin.
// Now its crust lights from inside where its members pack, a hot disc on
// its crystal while it is whole and embers through the crust as it
// spreads or is cut down (`strength`, its members over the most it held).
const HEART_HOT: vec2<f32> = vec2<f32>(0.45, 1.6);
const HEART_LIGHT: f32 = 0.7;
// A member's energy at which its dot burns full, and how much of its core
// colour the dot lays over the body at full energy.
const LUMP_FULL: f32 = 1.5;
const LUMP_SPECK: f32 = 0.75;

// The lump at world point (x, y): `share` its members over all walkers
// (both under the body's wide Gaussian), `wide` its members a cell, and
// `flags` the lumps with members in the 5 x 5 fine cells round (bits 0-3,
// `FG_FLAGS`): the look is that lump's, or of the nearest flagged centre
// where two meet (so two lumps side by side meet where their members do,
// not on a line between their centres).
fn lump_here(x: f32, y: f32, share: f32, wide: f32, flags: u32) -> Lump {
    var l: Lump;
    l.share = 0.0; l.look = 0u; l.strength = 0.0; l.core = 0.0; l.rise = 0.0; l.cover = 0.0; l.fill = 0.0; l.dens = wide; l.pack = 0.0; l.tell = 0.0; l.bury = 0.0; l.front = 0.0; l.seam = 0.0; l.spot = 0.0; l.thin = 0.0; l.crack = 0.0; l.under = 0.0; l.edge = 0.0; l.tread = 0.0;
    if (P.n_lumps == 0u || wide <= 1e-3) { return l; }
    var best = 1e30;
    var bk = 0u;
    for (var k = 0u; k < 4u; k++) {
        let q = P.lumps[k];
        if (q.z < 0.5) { continue; }
        // Unflagged lumps only when no lump is flagged here (the wide
        // Gaussian's tail past the members' last cells).
        let far = select(0.0, 1e20, flags != 0u && (flags & (1u << k)) == 0u);
        let d = dot(q.xy - vec2<f32>(x, y), q.xy - vec2<f32>(x, y)) + far;
        if (d < best) { best = d; l.look = u32(q.z + 0.5); l.strength = q.w; bk = k; }
    }
    if (l.look == 0u) { return l; }
    // How much of its look is left (a broken or spent lump fading, its
    // members still marked): the light goes out first (by the square), the
    // body sinks and its colour drains back to the slime's with it, so it
    // comes apart into the sheet rather than popping back to gold.
    let rem = clamp(P.lump_fade[bk], 0.0, 1.0);
    l.fill = P.lump_fill[bk];
    l.tell = clamp(P.lump_tell[bk], 0.0, 1.0) * rem;
    l.bury = clamp(P.lump_bury[bk], 0.0, 1.0);
    // How far round to its front this cell is, while it rushes: 1 dead
    // ahead, 0 from its flanks back.
    let dir = vec2<f32>(P.lump_dir_x[bk], P.lump_dir_y[bk]);
    let off = vec2<f32>(x, y) - P.lumps[bk].xy;
    if (dot(dir, dir) > 0.25 && dot(off, off) > 1e-4) {
        l.front = smoothstep(0.4, 0.9, dot(normalize(off), dir)) * rem;
    }
    // **Rolling over** (`LumpBody::roll`, the mini-boss look thread,
    // 2026-12-03; Scott: it "just crashes into the squad like a normal
    // slime", nothing on it turning): bands across its body, square to the
    // way it rolls, laid round it as on a ball seen from above, so they
    // crowd at its front and back edges (asin) and sweep over its top by
    // the ground it has covered. They move only as it moves (no clock).
    if (dot(dir, dir) > 0.25) {
        let rr = max(P.lump_radius[bk], 4.0);
        let u = clamp(dot(off, dir) / rr, -0.995, 0.995);
        let w = dot(off, vec2<f32>(-dir.y, dir.x)) / rr;
        let lat = asin(u) - ROLL_SPIN * P.lump_roll[bk];
        let band = smoothstep(TREAD_SHARP, 1.0, cos(TREAD_N * lat));
        // Across its width it is a ball too: the bands fade off its sides.
        let side = 1.0 - smoothstep(0.7, 1.05, length(vec2<f32>(u, w)));
        l.tread = band * side * rem;
    }
    // By the body's wide Gaussian: by the sharp one the skin's edge
    // changed within a fine cell and drew as stairs at zoom 24.
    l.cover = 1.0 - exp(-wide / LUMP_N);
    // A held lump (out on its errand) shows wherever its own members
    // stand thick enough (`LUMP_OWN`, by their cover), however thick the
    // sheet they stand in: a leech ringing its pump (mini-boss #396) puts
    // 123 members in a band 14-18 cells round the pump, about 0.36 a cell
    // in the thick sheet that grows there, and by its share of the walkers
    // alone it showed only as dark flecks in a raised gold collar. A
    // gathering one still seeps through by its share. A stray member (0.1
    // a cell, cover 0.25) adds nothing.
    // A boss's sent slime (`LumpBody::thin`: a herald's surge, a siphon's
    // tendril, a shell) shows down to a much thinner cover: strung out
    // over its way it never packed, and drew as the slime's orange (run
    // 1795106014:2, `boss_kind=2 boss_herald_every=6`, 23.5 s).
    let thin = clamp(P.lump_thin[bk], 0.0, 1.0);
    l.thin = thin;
    let own = smoothstep(mix(LUMP_OWN.x, LUMP_THIN.x, thin), mix(LUMP_OWN.y, LUMP_THIN.y, thin), l.cover) * clamp(P.lump_held[bk], 0.0, 1.0);
    l.share = max(smoothstep(0.05, 0.7, clamp(share, 0.0, 1.0)), own) * rem;
    // A fruit's few strays round its rim (2026-11-20): where only they
    // stand, their share of the walkers is whole however thin they are,
    // and the share stopped dead where the Gaussian's nine cells ran out,
    // so its skin ended in squares the shape of that window (a dark stair
    // a cell wide at zoom 12). By its members' cover, it fades out first.
    // Every lump since 11-21 (exit test 2 pass): a hunter's strays round a
    // body sitting in a thin sheet drew the same, a flat band of violet a
    // cell wide stepped by the cell along its rim (run 1:3,
    // `boss=85,310,85`, 95 s, zoom 12).
    l.share *= smoothstep(mix(0.05, 0.02, thin), mix(0.35, 0.15, thin), l.cover);
    // A leech's drink lights the whole of it (`LUMP_DRINK`), wherever its
    // members are, not only where they pack: on its pump it sits under the
    // rig and on the crystal, and only a glow round them showed it there.
    // So a full one reads as worth breaking (its take goes back to the
    // bank).
    let hot = select(LUMP_HOT, HEART_HOT, l.look == 8u);
    l.core = l.share * (smoothstep(hot.x, hot.y, wide) * (0.6 + 0.4 * l.strength) + LUMP_DRINK * l.fill) * rem;
    l.rise = LUMP_RISE * l.share * l.cover * l.cover * (0.7 + 0.3 * l.strength);
    // In the air it stands taller (`LIFT_RISE`), so it catches the light.
    l.rise *= 1.0 + LIFT_RISE * clamp(P.lump_lift[bk], 0.0, 1.0);
    // A fruit (2026-11-20) packs three and four members a cell over a
    // span of 30 cells and more: at the full rise its edge was a cliff
    // that shaded as dark steps a cell wide at zoom 12. It swells low.
    if (l.look == 5u) { l.rise *= FRUIT_RISE; }
    // Past the cover's saturation (exit test 2 pass, 11-21): a gathering
    // or sitting body packs 0.6 to 2 members a cell, where `cover` is 1
    // everywhere, so by the cover alone it was one even slab the light
    // washed pale. It keeps rising with its members, so where they pack it
    // swells and where they thin it dips, and the sheen runs over that.
    // Added to the cell's height after `cell_height`'s saturating curve,
    // as set slime's rise is: added to `rise` before it, the curve took
    // it flat (raised 1.6 and 3.0 that way, the slab did not change).
    // Not the fruit's: it packs its own way and swells low on purpose.
    if (l.look != 5u) { l.pack = LUMP_PACK * l.share * smoothstep(LUMP_PACK_N.x, LUMP_PACK_N.y, wide); }
    // Its skin, close in (`boss_skin`); not a thrown or sent lump's.
    if (P.look_zoom > SKIN_ZOOM.x && l.share > 0.0 && P.lump_thin[bk] < 0.5) {
        // Rolling, its hub rolls over with it: carried forward across its
        // top by the turn and gone round its far side for half of each
        // turn, as a mark on a ball does (a still hub on a rolling body
        // read as the body sliding).
        var srel = off;
        var shown = 1.0;
        if (dot(dir, dir) > 0.25) {
            let ph = ROLL_SPIN * P.lump_roll[bk];
            srel = off - dir * max(P.lump_radius[bk], 4.0) * sin(ph);
            shown = smoothstep(-0.05, 0.35, cos(ph));
        }
        boss_skin(&l, srel, P.lump_radius[bk], shown * smoothstep(SKIN_ZOOM.x, SKIN_ZOOM.y, P.look_zoom));
    }
    // **Gone under** (Scott 12-02 21:39Z, the third try: "It should
    // disappear (and have some visible disturbance in the ground, but not
    // just change colors/skin"). A buried body's members are not drawn as
    // body at all (`splat` leaves them out of the sheet's count and draws
    // no bead), so nothing of its skin, light, rise or pack stays; what is
    // left is `under`, by its members' cover alone (not their share of
    // the walkers, which they no longer are), for the ground's heave and
    // churn (`bury_ground`). The two tries before, the skin under a gold
    // veil and the body as a slab of earth, both read as the boss itself
    // in a new coat.
    // Its core only (cover 0.25 to 0.7): by the wide Gaussian's tail the
    // churn spread a body's width past its members, a dark spotted field.
    l.under = l.bury * smoothstep(0.25, 0.7, l.cover);
    // The options of 12-02 23:24Z (`BURY_STYLE` 1-3): by the body's
    // centre and radius, not its members' cover, which at a ridge's height
    // stood every member up as its own bump (a pocked field). `under` a
    // dome over its middle, `edge` a band round its rim.
    if (BURY_STYLE != 0u) {
        let dd = length(off) / max(P.lump_radius[bk], 3.0);
        l.under = l.bury * (1.0 - smoothstep(0.35, 1.15, dd));
        l.edge = l.bury * smoothstep(0.6, 0.9, dd) * (1.0 - smoothstep(1.0, 1.3, dd));
    }
    let up = 1.0 - l.bury;
    l.share *= up; l.core *= up; l.rise *= up; l.pack *= up; l.seam *= up; l.spot *= up;
    return l;
}

// **A skin per kind** (the mini-boss look thread, 2026-12-02, Scott's
// order: the tell, then a shape per kind, skins last): a pattern over the
// body in its own frame, so it rides with the members, seen only close in
// (`SKIN_ZOOM`: the mock-up's skins washed out under the core's light and
// read only from zoom 12). It bends the rule that everything on screen is
// the simulation: the seams and spots are drawn, not walkers; they only
// darken or light the members' own body, never where no member stands.
// Still, no clock: an animated pattern (the mock-up's beating heart,
// turning ribs, outgoing rings) moved on its own and read as painted.
// Hunter: chitin plates. Burrower: segment rings. Siphon: veins to its
// heart. Herald: rings round its heart. Mortar: a vent pit. Roller:
// none, its turning arms are the engine's own.
fn skin_hash(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.5453);
}
// Voronoi: how far into a plate (second-nearest minus nearest seed).
fn skin_plates(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var d1 = 9.0;
    var d2 = 9.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = vec2<f32>(f32(x), f32(y));
            let d = length(g + skin_hash(i + g) - f);
            if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) { d2 = d; }
        }
    }
    return d2 - d1;
}
fn boss_skin(l: ptr<function, Lump>, rel: vec2<f32>, radius: f32, fade: f32) {
    let r = length(rel) / max(radius, 4.0);
    // Off the exact centre: the centre is eased between cells now
    // (`ease_lump_at` in the game), and atan2(0, 0) is undefined in WGSL.
    let a = atan2(rel.y, rel.x + 1e-4);
    var seam = 0.0;
    var spot = 0.0;
    var relief = 0.0;
    switch (*l).look {
        case 2u: {
            let v = skin_plates(rel / 4.2);
            seam = 1.0 - smoothstep(0.05, 0.2, v);
            relief = smoothstep(0.0, 0.5, v);
        }
        case 1u: {
            // Wide dark bands (from a third of each ring, was a tenth): at
            // zoom 6 the thin ones showed as one faint ring.
            let w = sin(6.2831853 * r * 3.0);
            seam = smoothstep(-0.1, 0.6, w) * smoothstep(0.12, 0.3, r);
            // No lit centre: its packed body already glows there, and a
            // spot on top washed out the inner rings.
            relief = 0.5 + 0.5 * w;
        }
        case 3u: {
            let n = vnoise(rel * 0.35);
            // Wide: the skin is read off the coarse cells and blended, so
            // a vein under a cell or two wide (7 at |sin| < 0.16) vanished.
            let vein = abs(sin(5.0 * a + 3.0 * n + 2.0 * r));
            let line = (1.0 - smoothstep(0.15, 0.5, vein)) * smoothstep(0.1, 0.3, r);
            seam = 0.8 * line;
            spot = line;
            relief = 0.3 * n;
        }
        case 4u: {
            let w = sin(6.2831853 * r * 2.2);
            // Out to the ends of a long body: faded from half its disc
            // radius to one (`lump_radius`, a disc of its members), a body
            // strung out along a rock showed one ring at its middle and
            // plain ends (the review, 12-02, `rest-z12.jpg`).
            let fade = 1.0 - smoothstep(1.8, 2.8, r);
            spot = smoothstep(0.75, 1.0, w) * fade;
            // A faint dark band between its rings: by light alone they
            // hardly showed on so pale a skin away from its heart.
            seam = 0.5 * (1.0 - smoothstep(-0.95, -0.5, w)) * fade * smoothstep(0.15, 0.35, r);
            relief = 0.5 + 0.5 * w;
        }
        // The mortar: a crater, its vent a lit disc ringed dark, lit
        // brighter by its throw's tell. A vent a tenth of its radius
        // across (exp(-r^2 / 0.06), dark at the centre) showed nothing at
        // zoom 6; pocks in the middle of each Voronoi cell (and before
        // them seams round it, which read as the hunter's plates) were
        // lost under its members' specks at zoom 12 (the review, 12-02,
        // `skins-z12.jpg`).
        case 6u: {
            let pit = exp(-r * r / 0.08);
            let lip = exp(-pow((r - 0.42) / 0.12, 2.0));
            seam = 0.9 * lip;
            relief = 1.0 * lip - 0.8 * pit;
            spot = 0.8 * pit * (1.0 + 0.8 * (*l).tell);
        }
        // The roller: a lit hub, the axle its arms turn about, ringed by
        // a dark band, and a dark pin at its centre; nothing over the arms
        // themselves. Spiral ribs (sin(5a + 7r)) were tried: fixed in the
        // body's frame, they showed as straight spokes from its centre
        // and slid across its real arms (the engine's `PIN_ARMS`, which turn
        // as it closes on its prey); the arms are its pattern (the review,
        // 12-02).
        case 7u: {
            let hub = exp(-pow((r - 0.2) / 0.08, 2.0));
            spot = 1.3 * hub;
            seam = 0.8 * exp(-pow((r - 0.36) / 0.07, 2.0)) + 0.6 * exp(-r * r / 0.008);
            relief = hub;
        }
        // The wrecker: a ring of dark teeth round its rim pointing in, a
        // mouth, and lit pits inside where it digests (12-02). Static in
        // its frame like the others; its members' churn moves under it.
        case 9u: {
            let tooth = 1.0 - smoothstep(0.0, 0.35, abs(fract(a * 1.7507 + 0.5) - 0.5) * 2.0 - (r - 0.5) * 1.6);
            let rim = smoothstep(0.45, 0.6, r) * (1.0 - smoothstep(1.3, 1.6, r));
            seam = 0.9 * tooth * rim;
            let n = vnoise(rel * 0.45);
            spot = smoothstep(0.62, 0.8, n) * (1.0 - smoothstep(0.35, 0.5, r));
            relief = 0.5 * tooth * rim + 0.3 * n;
        }
        default: {}
    }
    let body = (*l).share * fade;
    // Buried: its skin is under the earth, so none of it shows; the
    // ground it heaves up splits in cracks lit by its core (`BURY_CRACK`).
    // Plates a third of a cell's Voronoi scale (`skin_plates`), so the
    // cracks are a few cells apart at zoom 6 to 12.
    let b = (*l).bury;
    if (b > 0.0) {
        let v = skin_plates(rel / 3.0);
        (*l).crack = (1.0 - smoothstep(0.04, 0.16, v)) * b * body;
        seam *= 1.0 - b;
        spot *= 1.0 - b;
        relief *= 1.0 - b;
    }
    (*l).seam = seam * body;
    (*l).spot = spot * body;
    (*l).pack += SKIN_RELIEF * relief * body * smoothstep(0.1, 0.5, (*l).cover);
}

// **Under the ground** (the behaviour thread's #1114, 12-02: the whole
// body dives). A buried body is not drawn (`lump_here`'s `under`): what
// shows is the ground it moves under. Under slime, only a low heave in the
// sheet over it (`BURY_HEAVE`, in `prep`'s height); on bare ground the
// same heave, and the soil over it churned, clods darker and lighter
// (`BURY_CHURN`), dry, with faint cracks in its core colour close in
// (`Lump::crack`). Scott 12-02 21:39Z on the second try (this function
// drew the whole patch as darkened soil, the film lifted off): "It
// doesn't look like it burrows but just changes appearance ... it still
// clearly take up its own space. It should disappear (and have some
// visible disturbance in the ground)". 19:02Z on the first (a brown
// cracked slab, `BURY_SOIL`): "doesn't look like it goes underground at
// all". `slime`: how much other slime covers the point (its thickness).
fn bury_ground(m0: Mat, l: Lump, slime: f32, wp: vec2<f32>) -> Mat {
    let open = 1.0 - smoothstep(0.05, 0.3, slime);
    var m = m0;
    if (BURY_STYLE == 0u) {
        let b = l.under * open;
        if (b <= 0.0) { return m0; }
        // Clods a cell or two across, by the world point (still while it
        // moves: the churn is where it is, not a pattern it carries).
        let clod = vnoise(wp * 0.9) - 0.5;
        // On the ground as drawn (`m0`): mixed toward the soil's own
        // colour (the ground cell's stored colour, darker than the lit
        // ground) the patch drew as a dark brown disc, the body's outline
        // again.
        m.albedo = m.albedo * (1.0 + (BURY_TURNED - 1.0 + BURY_CHURN * clod) * b);
        m.gloss = mix(m.gloss, 0.05, b);
        m.glow = m.glow + lump_core(l.look) * BURY_CRACK * clamp(l.crack, 0.0, 1.0) * b;
        return m;
    }
    // A dome of lifted soil (1, 3): a little darker and drier where it is
    // pushed up, the light doing the rest (`bury_heave`).
    if (BURY_STYLE == 1u || BURY_STYLE == 3u) {
        let b = l.under * open;
        m.albedo = m.albedo * (1.0 - 0.12 * b);
        m.gloss = mix(m.gloss, 0.05, b);
    }
    // Split ground round its rim (2, 3): the soil breaks along cracks a
    // couple of cells apart, dark in the cracks, pale lifted crumbs beside.
    if (BURY_STYLE == 2u || BURY_STYLE == 3u) {
        let e = l.edge * open;
        let v = skin_plates(wp / 2.2);
        let crack = 1.0 - smoothstep(0.03, 0.12, v);
        let crumb = smoothstep(0.12, 0.2, v) * (1.0 - smoothstep(0.2, 0.32, v));
        m.albedo = m.albedo * (1.0 - BURY_SPLIT * crack * e) * (1.0 + 0.35 * crumb * e);
    }
    return m;
}

// The ground's lift over a buried body (`prep`): a low swell by its cover,
// a dome over its middle (1, 3) and a raised broken rim (2, 3).
fn bury_heave(l: Lump) -> f32 {
    if (BURY_STYLE == 0u) { return BURY_HEAVE * l.under; }
    var h = 0.0;
    if (BURY_STYLE == 1u || BURY_STYLE == 3u) { h += BURY_RIDGE * l.under * l.under * (3.0 - 2.0 * l.under); }
    if (BURY_STYLE == 2u || BURY_STYLE == 3u) { h += BURY_RIM * l.edge; }
    return h;
}

// The material over a cell where a lump is (`lump_here`): its skin by its
// share, its gloss, and its core's light.
fn lump_mat(m0: Mat, l: Lump, th: f32) -> Mat {
    if (l.look == 0u || l.share <= 0.0) { return m0; }
    var m = m0;
    let s = l.share * smoothstep(0.02, 0.2, th);
    // Darker where its members thin out, so its edge is theirs: a dark,
    // wet membrane where their cover falls off (`rim`, its slope's middle),
    // lighter inside where they are thick.
    let rim = 4.0 * l.cover * (1.0 - l.cover);
    var sk = lump_skin(l.look);
    var core = LUMP_CORE;
    // A fruit darkens as it ripens: from a dull rust, still slime, to
    // umber at its burst, so the clock reads on the knot itself. Where its
    // members pack tighter it is darker, where they thin lighter, so the
    // knot is mottled by its own walkers' churn rather than flat (it packs
    // past the cover's 1 - 1/e everywhere, so `cover` alone is even).
    if (l.look == 5u) {
        sk = mix(vec3<f32>(150.0, 84.0, 30.0), sk, 0.25 + 0.75 * clamp(l.strength, 0.0, 1.0));
        sk *= mix(1.35, 0.8, smoothstep(0.6, 3.2, l.dens));
        core *= 0.2;
    }
    if (l.look == 8u) { core = HEART_LIGHT; }
    // Sent slime (`thin`: a herald's surge, a siphon's tendril, a shell)
    // keeps its skin's own tone: strung out it is all thin cover and all
    // membrane, and by the body's darkening the bone herald's surge
    // reached the squad as dark slate streaks, the ink siphon's colour
    // (run 1795106014:2, 23.5 s, on the behaviour thread's #1096).
    let tone = mix(0.55 + 0.55 * smoothstep(0.3, 0.9, l.cover), 1.0, l.thin);
    let skin = sk * tone * (1.0 - 0.45 * rim * (1.0 - l.thin));
    // **Buried** (`LumpBody::bury`, the mini-boss look thread, 2026-12-02:
    // a burrower's seed diving through the slime at three times a
    // mini-boss's pace): its skin sinks under the sheet's own gold and
    // gloss (`BURY_HIDE`), and its core shows through only as a dull heat
    // (`BURY_HEAT`): a rust stain under a glossy gold film, raised, so it
    // reads as under the sheet and still as the boss to shoot (its counter
    // is catching the seed before it rises). Hidden by 0.85 (and 0.6-0.7
    // with a brighter `BURY_GLOW`) the ember seed went the slime's own
    // orange and could not be found at zoom 12 (run 1795106014:2,
    // `boss_kind=3 boss_burrow=3`, 22.75 s).
    let sv = s * (1.0 - BURY_HIDE * l.bury);
    m.albedo = mix(m.albedo, skin, sv);
    m.gloss = mix(m.gloss, min(LUMP_GLOSS + 0.1 * rim, 1.0), sv);
    m.lump = max(m.lump, s);
    // The tell dims the core's light here, before a seam dims it: taken
    // off after, it drove the glow below zero on a seam (0.3 - 0.7 of the
    // core's light), cancelling the fed and vein glow added later (the
    // review, 12-02).
    let dim = 1.0 - TELL_DIM * l.tell;
    m.glow = m.glow * (1.0 - sv) + lump_glow(l.look, l.fill) * core * l.core * (1.0 - (1.0 - BURY_HEAT) * l.bury) * dim;
    // Its skin (`boss_skin`): seams darken, spots glow in its core colour.
    // A seam dims the core's light too: by the albedo alone, an ink or
    // mortar body packed past `LUMP_HOT` glowed over its seams and showed
    // none (run 1795106014:2, 26 s, zoom 12).
    m.albedo = mix(m.albedo, m.albedo * SKIN_SEAM, clamp(l.seam, 0.0, 1.0) * sv);
    m.glow *= 1.0 - SKIN_SEAM_GLOW * clamp(l.seam, 0.0, 1.0) * sv;
    // Its spots dim with its core under the tell, and go out under the
    // slime: added after both, a burrower's lit centre showed through its
    // bury and the tell's dimmed core was lit again by its spots (the
    // review, 12-02).
    m.glow += lump_core(l.look) * SKIN_SPOT * clamp(l.spot, 0.0, 1.5) * sv * dim * (1.0 - l.bury);
    // Its own warmth through the sheet wherever its members are, not only
    // where they pack: a diving seed is clenched but thin (about a tenth
    // of the body), so by its core alone it showed nothing.
    m.glow += lump_core(l.look) * BURY_GLOW * s * l.cover * l.bury;
    // **The tell** (`LumpBody::tell`, the mini-boss look thread,
    // 2026-12-02): before it commits to an attack its skin darkens, its
    // core light dims, and its membrane glows hot in
    // its own core colour run toward white: the light goes from the body to
    // its edge. Mocked up first on all six
    // kinds (`Reports/miniboss-look-2026-12-02/`): the darkened body with a
    // burning edge read at zoom 10 at once, where skin patterns did not.
    // The edge is by the members' own cover (the body's wide Gaussian), a
    // band about its middle, not times its share (a gathering body's share
    // falls off where it meets the sheet, and its edge stayed dark): by
    // `rim` x the share it stepped by the cell on one side, and lone strays
    // (cover under 0.3) lit as small white rings. At 1.6 x a core run
    // 40% to white the edge clipped white at zoom 12; at 1.1 it keeps the
    // kind's hue.
    //
    // The rim's band starts at a cover of 0.4 (was 0.3), and its light is
    // the core colour brought to one brightness (`TELL_LUM`): the roller's
    // pale blue run 20% to white at 1.1 burned white, and its members
    // round the edge, each a bump of cover 0.3-0.5, lit as white squares a
    // cell wide (run 1795106014:2, `boss_kind=6 boss_roll_every=8`, 34.5 s,
    // zoom 12).
    let rim_col = mix(lump_core(l.look), vec3<f32>(255.0, 250.0, 240.0), 0.2);
    let rim_lit = rim_col * (TELL_LUM / max(dot(rim_col, vec3<f32>(0.2126, 0.7152, 0.0722)), 1.0));
    if (l.tell > 0.0) {
        let edge = smoothstep(0.4, 0.55, l.cover) * (1.0 - smoothstep(0.6, 0.92, l.cover));
        m.albedo = m.albedo * (1.0 - tell_dark(l.look) * l.tell * s);
        m.glow += rim_lit * TELL_RIM * l.tell * edge;
    }
    // **Rushing** (`LumpBody::dir`, the mini-boss look thread, 2026-12-02:
    // a roller in its roll, the behaviour thread's step 3): the membrane
    // on its front burns in the tell's light and the body ahead of its
    // middle glosses, a bow wave on the members piling up where it
    // drives, so a roll reads as a charge, not as the blob drifting.
    // At 1.0 over the front 60 degrees either side and a band out to a
    // cover of 1 it lit the whole front half pale, a headlight bigger than
    // the roll (37 s, zoom 12); now its front third's membrane.
    // Its tread bands (`Lump::tread`): darker skin, a little matte, so the
    // lit gloss between them shows the turn.
    if (l.tread > 0.0) {
        m.albedo = m.albedo * (1.0 - TREAD_DARK * l.tread * s);
        m.glow += rim_lit * TREAD_GLOW * l.tread * s;
    }
    if (l.front > 0.0) {
        let band = smoothstep(0.4, 0.55, l.cover) * (1.0 - smoothstep(0.62, 0.9, l.cover));
        m.glow += rim_lit * ROLL_RIM * l.front * band;
        m.gloss = mix(m.gloss, 1.0, ROLL_GLOSS * l.front * s);
    }
    return m;
}
// **A mini-boss in the air** (`LumpBody::lift`, the mini-boss look thread,
// 2026-12-02; the behaviour thread's pouncer leaps at its prey as one
// body): its shadow on the ground is its own body's shape (its members'
// share in the prepared cells, `lump_share_at`), moved away from the light
// by its height and softened as it rises, so the shadow is the body's
// outline and leaves its feet as it goes up. Its members are where they are
// in the dish; only the shadow and its rise (`LIFT_RISE`) say it is up.
// First cut (dropped 12-02, the owner's "not even close to looking
// correct"): a soft disc of 0.85 its radius cast 12 cells or 1.1 radii
// away. The disc did not match the body, which on film was a surge strung
// along the ground, so it read as a dark blot beside it, not under it.
fn lump_cast(x: f32, y: f32) -> f32 {
    if (P.n_lumps == 0u) { return 0.0; }
    let ld = normalize(LIGHT.xy);
    // Height over ground to ground offset, from the light's slope.
    let slope = length(LIGHT.xy) / max(LIGHT.z, 0.1);
    var sh = 0.0;
    for (var k = 0u; k < 4u; k++) {
        let lift = P.lump_lift[k];
        let r = P.lump_radius[k];
        if (lift <= 0.02 || r <= 0.0 || P.lumps[k].z < 0.5) { continue; }
        // The body above this point of ground: toward the light by its
        // height. Far from the body's footprint there is nothing to read.
        let h = LIFT_HEIGHT * max(r, LIFT_HEIGHT_MIN) * lift * slope;
        let q = vec2<f32>(x, y) + ld * h;
        if (length(q - P.lumps[k].xy) > LIFT_REACH * r + 3.0) { continue; }
        // Softer the higher it is: five reads on a cross `LIFT_SOFT` x the
        // height wide (a penumbra grows with the gap).
        let s = 0.5 / P.zoom + LIFT_SOFT * h;
        let cov = 0.4 * lump_share_at(q.x, q.y) + 0.15 * (lump_share_at(q.x + s, q.y) + lump_share_at(q.x - s, q.y) + lump_share_at(q.x, q.y + s) + lump_share_at(q.x, q.y - s));
        sh = max(sh, LIFT_SHADOW * (1.0 - 0.35 * lift) * smoothstep(LIFT_EDGE.x, LIFT_EDGE.y, cov) * clamp(P.lump_fade[k], 0.0, 1.0));
    }
    return sh;
}
// A boss's members' share of the prepared cell at world point (x, y),
// bilinear (`mat_at`'s `lump`, without the rest of the material).
fn lump_share_at(x: f32, y: f32) -> f32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let tx = f.x - floor(f.x); let ty = f.y - floor(f.y);
    let a = f32((mcell[ridx(ix, iy)].z >> 8u) & 255u);
    let b = f32((mcell[ridx(ix + 1, iy)].z >> 8u) & 255u);
    let c = f32((mcell[ridx(ix, iy + 1)].z >> 8u) & 255u);
    let d = f32((mcell[ridx(ix + 1, iy + 1)].z >> 8u) & 255u);
    return mix(mix(a, b, tx), mix(c, d, tx), ty) / 255.0;
}
// Its height at the top of the leap, in its radii (at least
// `LIFT_HEIGHT_MIN` cells' worth), and how far round its centre its body
// may lie (`lump_cast` reads nothing past it).
const LIFT_HEIGHT: f32 = 0.9;
const LIFT_HEIGHT_MIN: f32 = 8.0;
const LIFT_REACH: f32 = 2.2;
const LIFT_SOFT: f32 = 0.18;
// The share over which the shadow's edge goes from none to full.
const LIFT_EDGE: vec2<f32> = vec2<f32>(0.08, 0.45);
const LIFT_SHADOW: f32 = 0.65;
const LIFT_RISE: f32 = 1.5;
// How much of the Sprawler's dash light a mini-boss's body takes away.
const DASH_OFF_BOSS: f32 = 0.9;

// How much the tell darkens the skin, dims the core's light and lights
// the membrane at full. A brighter core (x2.5 at full) was tried first:
// a gathering body packs past `LUMP_HOT` all over, so it washed the whole
// body pale pink and the edge was lost (run 1795106014:2, 0:21, zoom 6).
const TELL_DARK: f32 = 0.55;
// The bone herald's: its pale skin taken down by 0.55 went the ink
// siphon's dark slate under a pale rim, and it read as the siphon at the
// moment it warns (the review, 12-02). By a quarter it stays the palest
// body on the slime with its edge burning. The siphon, the burrower and
// the ember have no tell since then (`boss_tell` in the game: no gather
// tell for a body that does not set off at the squad), so the near-black
// ink, which a darkening could not change, needs none of its own.
const TELL_DARK_BONE: f32 = 0.25;
fn tell_dark(k: u32) -> f32 {
    if (k == 4u) { return TELL_DARK_BONE; }
    return TELL_DARK;
}
const TELL_DIM: f32 = 0.7;
const TELL_RIM: f32 = 1.1;
// The brightness the tell's rim light is brought to (its luminance, 0-255
// a channel): about the ember's core run 20% to white.
const TELL_LUM: f32 = 165.0;
// A rushing body's front membrane light and gloss (`LumpBody::dir`).
const ROLL_RIM: f32 = 0.8;
const ROLL_GLOSS: f32 = 0.5;
// A roller's tread bands while it rolls (`Lump::tread`): how many round
// it (TREAD_N bands a turn: 4 puts about two on its top), how sharp they
// are (the cosine they start at) and how much they darken its skin.
const TREAD_N: f32 = 4.0;
// How many times faster than a true ball of its radius it turns over: at
// 1 a roller of radius 14 rolling 17 units a second turned once in 5 s,
// under once a roll, and read as sliding. A whole number, since the turn
// comes wrapped to one (`LumpBody::roll`).
const ROLL_SPIN: f32 = 2.0;
const TREAD_SHARP: f32 = 0.7;
const TREAD_DARK: f32 = 0.3;
const TREAD_GLOW: f32 = 0.5;
// The zooms a skin fades in over (`boss_skin`, screen pixels a cell), how
// dark its seams go, how bright its spots, and how much it raises.
const SKIN_ZOOM: vec2<f32> = vec2<f32>(3.5, 5.5);
const SKIN_SEAM: f32 = 0.4;
const SKIN_SEAM_GLOW: f32 = 0.7;
const SKIN_SPOT: f32 = 0.5;
const SKIN_RELIEF: f32 = 1.2;
// How much of a rising body's skin the slime hides and how much of its
// core light shows through, over its second of coming up (`Lump::bury`
// falling from 1).
const BURY_HIDE: f32 = 0.3;
const BURY_HEAT: f32 = 0.45;
const BURY_GLOW: f32 = 0.1;
// The ground over a buried body (`bury_ground`): its own soil, darkened
// as turned earth; faint cracks in the body's core colour close in.
const BURY_TURNED: f32 = 0.92;
const BURY_CRACK: f32 = 0.35;
// The heave over a buried body, in the land's height (`prep`), by its
// members' cover: a low swell, not a body (the members' own height at 0.3
// of it, the second try, still stood as the burrower's outline). And how
// far the churned soil's clods go darker and lighter than turned earth.
const BURY_HEAVE: f32 = 0.6;
const BURY_CHURN: f32 = 0.3;
// Which buried look (Scott 12-02 23:24Z, "give me a couple options"): 0
// the low swell, 1 a tall ridge (`BURY_RIDGE`), 2 split ground round its
// edge (`BURY_SPLIT`), 3 both. He picked 3 on the card (12-03 01:02Z);
// 0 read as a recolour, 1 alone as a soft bump, 2 alone as a ring with
// nothing inside it.
const BURY_STYLE: u32 = 3u;
// How much bigger a boss's flung member draws at the top of its arc.
const DROP_LIFT_SWELL: f32 = 0.8;
const BURY_RIDGE: f32 = 6.0;
const BURY_SPLIT: f32 = 0.6;
const BURY_RIM: f32 = 1.6;

// **Set slime** (the simulation-use plan's E2b, 2026-11-17;
// `BigDish::set_cells`): walkers that stopped where they were hurt are drawn
// by their own state, a material over the body where they stand: amber, a
// deep resin with a low warm glow inside (set slime as hardened, dried
// sap). It was one side of a blind A/B to 2026-11-18, settled by the Look
// and interface lane from frames of planet 3's walls at zoom 6: the other
// side, a pale glass-glossy glaze toward (255, 238, 196), read as bare
// sand and is the team's cream and the wanderer's pale bone; and with no
// mark a wall that stops soldiers looked like slime they can walk
// (`Reports/dead-ends.md`). Not dark ridges (they read as the player's
// walls), not bronze (the owner turned it down). The body's opacity stays
// the sheet's; its edge is the set walkers' own, smoothed over the 6 x 6
// cells round (`SET_SOFT`; a lone set walker is a faint fleck, a set rim
// a band).
// It stands `SET_RISE` above the sheet (2026-11-18). To then it kept the
// sheet's height too (the graphics thread, 11-17), which was a detail while
// it formed only under fire; the Trunk's fort (Enemy, #473) made it a ring
// round every crystal the slime holds, and flat it read as a rust stain or
// a drawn target on the slime, not a wall a soldier cannot cross. Raised,
// the light gives it a lit flank and a shaded one, as a wall.
fn set_c(ix: i32, iy: i32) -> f32 { return f32(news[P.setc_at + cidx(ix, iy)]); }
fn set_share(x: f32, y: f32) -> f32 {
    if (P.setc_at == 0u) { return 0.0; }
    let ix = i32(floor(x - 0.5)) - 2; let iy = i32(floor(y - 0.5)) - 2;
    var c = 0.0;
    var ws = 0.0;
    for (var dy = 0; dy < 6; dy++) {
        for (var dx = 0; dx < 6; dx++) {
            let d = vec2<f32>(f32(ix + dx) + 0.5 - x, f32(iy + dy) + 0.5 - y);
            let w = exp(-dot(d, d) / (2.0 * SET_SOFT * SET_SOFT));
            c += w * set_c(ix + dx, iy + dy);
            ws += w;
        }
    }
    return smoothstep(0.2, 0.6, c / ws);
}
// How wide the set walkers are smoothed, cells (11-19; 0.7 over 4 x 4
// cells to then). A walker holds a cell to itself, so a wall's cells are
// set or not one by one; at 0.7 its share swung cell to cell and so did
// its `SET_RISE` of height: the Trunk's fort walls had pale flecks and
// dark pits on top that were not their height, and their arcs stepped by
// the cell at zoom 12. At 1.2, over 6 x 6 cells, the share is the wall's
// fill and its flank about a cell and a half wide.
const SET_SOFT: f32 = 1.2;
const SET_AMBER: vec3<f32> = vec3<f32>(112.0, 46.0, 14.0);
const SET_AMBER_GLOW: vec3<f32> = vec3<f32>(255.0, 110.0, 30.0);
// How far set slime stands above the sheet: the dense body is at most 5.
const SET_RISE: f32 = 4.0;
// Both by the wide count (`wide`, 11-19), not the colour's thickness: set
// walkers lay little trail, so inside a wall that thickness was the sharp
// count's, which goes cell to cell as a walker holds a cell or not; the
// rise and the amber went with it, and the Trunk's fort walls had pale
// flecks and dark pits on top at zoom 12 that were not their height (with
// the rise at 0 the wall was flat and smooth: it was the rise).
// **The Trunk's amber heating before it springs** (its tell, 12-11; the
// Slime fights lane's charge spreads through the amber, `amber_spread`, so
// a shot patch's muster, germ block 6, climbs from about 0.1 to 0.9 as a
// body over 10-15 s before the big spring). The set amber (the dark brown,
// `SET_AMBER`) heats where its muster runs from `AMBER_CHARGE.x` to `.y`:
// first a deep glowing orange, then a pale, near-white heat with a hard
// gloss, lit from inside (`AMBER_HOT_GLOW`), so the patch reads as
// charging and not as melting (a runny orange would read as the body
// softening). Tried first (12-11 03:10Z, before the spread): the same skin
// from 0.5-0.9 showed only a thin haze on edge cells, as the charge then
// came from shots within a second.
const AMBER_CHARGE: vec2<f32> = vec2<f32>(0.3, 0.75);
const AMBER_WARM: vec3<f32> = vec3<f32>(250.0, 150.0, 50.0);
const AMBER_HOT: vec3<f32> = vec3<f32>(255.0, 244.0, 214.0);
const AMBER_HOT_GLOW: vec3<f32> = vec3<f32>(150.0, 105.0, 40.0);
fn amber_mat(m0: Mat, x: f32, y: f32, share: f32, wide: f32) -> Mat {
    if (share <= 0.0 || P.alarm_full <= 0.0) { return m0; }
    let c = smoothstep(AMBER_CHARGE.x, AMBER_CHARGE.y, front_px(6u, x, y)) * share * set_body(wide);
    if (c <= 0.0) { return m0; }
    var m = m0;
    let hot = mix(AMBER_WARM, AMBER_HOT, smoothstep(0.4, 1.0, c));
    m.albedo = mix(m.albedo, hot, 0.85 * smoothstep(0.0, 0.5, c));
    m.gloss = mix(m.gloss, 0.9, 0.6 * c);
    m.glow = m.glow + AMBER_HOT_GLOW * c * c;
    return m;
}
fn set_body(wide: f32) -> f32 { return smoothstep(0.15, 0.45, wide); }
fn set_rise(share: f32, wide: f32) -> f32 { return SET_RISE * share * set_body(wide); }
fn set_mat(m0: Mat, share: f32, wide: f32) -> Mat {
    if (share <= 0.0) { return m0; }
    var m = m0;
    let s = share * set_body(wide);
    m.albedo = mix(m.albedo, SET_AMBER, s);
    m.gloss = mix(m.gloss, 0.5, s);
    m.glow = m.glow + SET_AMBER_GLOW * 0.14 * s;
    return m;
}

// **The fed swell** (Look B, 2026-11-28, the owner's pick "the slime up
// close"). Inside a packed body every cell holds a walker, so its count is
// flat and the body was one even crinkle at zoom 6 (the 11-24 polish
// review's "flat"); the trail saturates there too, and the food scent
// lies only in a ring round each crystal. What does vary is how fed each
// walker is: energy flows through the body from the crystals it covers
// (`energy_flow`, `egain` in the engine), so the mean energy round a cell
// is a smooth hill over each crystal falling to the hungry rim. The body
// rises by it (`FED_RISE`), so the key light models a mound over its
// food, and glows a little in its own colour (`FED_GLOW`); a hungry rim
// sits lower and duller. A shot or a cut changes it as the energy does.
// The energy between `FED_E.x` and `.y` is the ramp, straight (a
// smoothstep from 0.3 to 1.8, the first cut, flattened the top into a
// plateau with a ledge round it, a contour the data does not have). The
// hungry rim's colour falls to `FED_DIM` of itself. On with lives (the
// game's walkers have energy) and off for the Sleeper, whose crust uses
// the fine grid's third block.
fn fed_on() -> bool { return P.lives != 0u && !crust_look(); }
const FED_E: vec2<f32> = vec2<f32>(0.0, 2.0);
const FED_RISE: f32 = 0.35;
const FED_GLOW: f32 = 0.25;
const FED_DIM: f32 = 0.8;
const FED_GLOSS: f32 = 0.15;
fn fed_mat(m0: Mat, f: f32, body: f32) -> Mat {
    if (body <= 0.0) { return m0; }
    var m = m0;
    m.albedo = m.albedo * mix(1.0, mix(FED_DIM, 1.0, f), body);
    m.glow = m.glow + m.albedo * FED_GLOW * f * body;
    m.gloss = min(m.gloss + FED_GLOSS * f * body, 1.0);
    return m;
}

// **The veins** (Look B, 2026-11-28; the owner, 08:26Z: "Land it, then
// real veins", and "the real veins is just a prototype or experimental
// option. It doesnt default to on"): drawn only while the streaming body
// is on (`stream`, Experiments; `P.veins` its strength, 0 off). With it,
// the packed body sorts into lanes a few cells wide (Enemy, #934): half
// its walkers stream in up the crystals' scent, half out between them.
// The vein is how one way the walkers round a point run (`flow`, their
// headings under `prep`'s sharp Gaussian over their count): down a lane
// they all run one way, so it shows as a full, glossy cord lit a little
// from inside; where two lanes going opposite ways meet, or the walkers
// mill every way, the headings cancel and it sinks darker. So a vein is
// where the walkers stream, as they stream, and nowhere else.
// Tried first (the same day): the trail's ridges, as the Enemy lane
// read the lanes (only the incoming half lays trail). Inside a packed
// body the look's trail byte is saturated, 1 nearly everywhere, so its
// ridges against a ring round them were nothing to draw; and the
// crystals' scent the lanes run along is not in the view's data (the
// look's scent byte is the food's, near 0 in the body).
const VEIN_FLOW: vec2<f32> = vec2<f32>(0.3, 0.75);
const VEIN_DARK: f32 = 0.3;
const VEIN_GLOW: f32 = 0.25;
const VEIN_GLOSS: f32 = 0.25;
fn vein_mat(m0: Mat, flow2: vec2<f32>, body: f32) -> Mat {
    let flow = clamp(length(flow2), 0.0, 1.0);
    if (P.veins <= 0.0 || body <= 0.05) { return m0; }
    let v = (2.0 * smoothstep(VEIN_FLOW.x, VEIN_FLOW.y, flow) - 1.0) * P.veins * smoothstep(0.05, 0.5, body);
    var m = m0;
    let lane = max(v, 0.0);
    let seam = max(-v, 0.0);
    m.albedo = m.albedo * (1.0 - VEIN_DARK * seam) * (1.0 + 0.15 * lane);
    m.glow = m.glow + m.albedo * VEIN_GLOW * lane;
    m.gloss = clamp(m.gloss + VEIN_GLOSS * lane - 0.5 * VEIN_GLOSS * seam, 0.0, 1.0);
    return m;
}

// How far beyond the map's edge `prep` works the ground out, in cells.
const OFF_MAP: f32 = 8.0;

@compute @workgroup_size(16, 16)
fn prep(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    // The walkers a fine cell (and, above bit 16, the cut-off ones) on a
    // 24 x 24 tile: the workgroup's 16 x 16 and a 4-cell rim.
    let bx = i32(wid.x * 16u) - 4;
    let by = i32(wid.y * 16u) - 4;
    // Fine cells well beyond the map's edge (the dark round a map smaller
    // than the screen, which is rock) are never read: `base` draws a pixel
    // the rock covers whole as the rock's top alone, and the ground's
    // samples near the edge reach a few cells out at most (the slope 2,
    // the cast shadow 3, the sheen 1.5). Their terrain is still written
    // (`tcell`, which the rock's top reads); the rest is skipped, a whole
    // workgroup at a time before its tile. (Performance thread, 11-15: at
    // zoom 1 on the fork, three quarters of `prep` was off the map.)
    let kf0 = f32(P.fine);
    let lo = vec2<f32>(f32(P.ox), f32(P.oy)) + vec2<f32>(f32(wid.x * 16u), f32(wid.y * 16u)) / kf0;
    let hi = lo + 16.0 / kf0;
    let wgf = vec2<f32>(f32(P.ww), f32(P.wh));
    let group_off = any(hi < vec2<f32>(-OFF_MAP)) || any(lo > wgf + OFF_MAP);
    if (group_off) {
        if (gid.x >= P.rw || gid.y >= P.rh) { return; }
        if (gid.x % P.fine == 0u && gid.y % P.fine == 0u) {
            ter_prep_put(gid);
        }
        return;
    }
    // The planet's light and the water's depth on this fine cell
    // (`sky_tile`), before the tile is loaded: it borrows the tile's
    // memory, and little else is live yet.
    let sky_w = sky_tile(gid, wid, li);
    for (var k = li; k < 576u; k += 256u) {
        let fx = bx + i32(k % 24u); let fy = by + i32(k / 24u);
        var v = 0u;
        var v2 = 0u;
        if (fx >= 0 && fy >= 0 && fx < i32(P.rw) && fy < i32(P.rh)) {
            v = atomicLoad(&fgrid[u32(fy) * P.rw + u32(fx)]);
            if (P.dense_at > 0u) { v2 = atomicLoad(&fgrid[P.fhalf + u32(fy) * P.rw + u32(fx)]); }
        }
        crowd[k] = v;
        crowd2[k] = v2;
    }
    workgroupBarrier();
    let kf = f32(P.fine);
    var sig = SHARP_S * kf;
    if (P.fine == 1u) { sig = SHARP_S1; }
    let sigb = BODY_S * kf;
    // Gaussians are separable: nine weights a side each, not 81 exps.
    var g1: array<f32, 9>;
    var g2: array<f32, 9>;
    var s1 = 0.0;
    var s2 = 0.0;
    for (var q = 0; q < 9; q++) {
        let d2 = f32((q - 4) * (q - 4));
        g1[q] = exp(-d2 / (2.0 * sig * sig));
        // The body's Gaussian tapered to nothing just past the window's
        // edge (4.5 fine cells, so the square's 20.25): at fine 2 its sigma
        // is 2.2 fine cells, cut at 1.8 sigma by the nine taps, and the cut
        // drew an eight-sided disc round each loose walker in every reader
        // of `wide` (the layer audit, 11-28). The taper rounds them.
        let tp = 1.0 - d2 / 20.25;
        g2[q] = exp(-d2 / (2.0 * sigb * sigb)) * tp * tp;
        s1 += g1[q];
        s2 += g2[q];
    }
    // And applied separably: each of the tile's 24 rows summed across its
    // nine columns once (`rows5`), then nine rows down a cell. Before
    // (to 11-15) each fine cell took all 81 of its window's tile words, two
    // thirds of `prep` at zoom 1 on llvmpipe (33 of 59 ms, planet 8); the
    // sums differ only in the float rounding of their order.
    for (var k = li; k < 384u; k += 256u) {
        let r = k / 16u;
        let c0 = k % 16u;
        var a = array<f32, 6>(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for (var dx = 0u; dx < 9u; dx++) {
            let t = crowd[r * 24u + c0 + dx];
            let c = f32(t & 0xFFFFu) / 15.0;
            let t2 = crowd2[r * 24u + c0 + dx];
            a[0] += g1[dx] * c;
            a[1] += g1[dx] * f32(t >> 16u) / 15.0;
            a[2] += g1[dx] * f32(t2 & FG_DENSE) / 15.0;
            a[3] += g1[dx] * f32(t2 >> FG_ABSORB);
            a[4] += g2[dx] * c;
            // A mini-boss's members, under the body's Gaussian (`lump_here`).
            a[5] += g2[dx] * f32((t2 >> FG_LUMP) & FG_LUMP_MASK);
        }
        rows5[k] = a;
    }
    workgroupBarrier();
    // The columns down before the edge test, so the fed pass below can
    // reuse the tile with every thread at its barriers.
    var n = 0.0;
    var m = 0.0;
    var nb = 0.0;
    var dn = 0.0;
    var ab = 0.0;
    var lcb = 0.0;
    for (var dy = 0u; dy < 9u; dy++) {
        let a = rows5[(lid.y + dy) * 16u + lid.x];
        n += g1[dy] * a[0];
        m += g1[dy] * a[1];
        dn += g1[dy] * a[2];
        ab += g1[dy] * a[3];
        nb += g2[dy] * a[4];
        lcb += g2[dy] * a[5];
    }
    // How fed the walkers round here are (`fed_on`, Look B 11-28): their
    // mean energy under the body's Gaussian, from the fine grid's third
    // block, on the tile `crowd` held (free once the rows were summed).
    var fed = 0.0;
    if (fed_on()) {
        workgroupBarrier();
        for (var k = li; k < 576u; k += 256u) {
            let fx = bx + i32(k % 24u); let fy = by + i32(k / 24u);
            var v = 0u;
            if (fx >= 0 && fy >= 0 && fx < i32(P.rw) && fy < i32(P.rh)) { v = atomicLoad(&fgrid[2u * P.fhalf + u32(fy) * P.rw + u32(fx)]); }
            crowd[k] = v;
        }
        workgroupBarrier();
        for (var k = li; k < 384u; k += 256u) {
            let r = k / 16u;
            let c0 = k % 16u;
            var es = 0.0;
            var ec = 0.0;
            for (var dx = 0u; dx < 9u; dx++) {
                let t = crowd[r * 24u + c0 + dx];
                es += g2[dx] * f32(t >> 8u) / 64.0;
                ec += g2[dx] * f32(t & 255u);
            }
            rows5[k][0] = es;
            rows5[k][1] = ec;
        }
        workgroupBarrier();
        var es = 0.0;
        var ec = 0.0;
        for (var dy = 0u; dy < 9u; dy++) {
            let a = rows5[(lid.y + dy) * 16u + lid.x];
            es += g2[dy] * a[0];
            ec += g2[dy] * a[1];
        }
        if (ec > 0.05) { fed = clamp((es / ec - FED_E.x) / (FED_E.y - FED_E.x), 0.0, 1.0); }
    }
    // How one way the walkers here run (the veins, `vein_mat`): their
    // headings summed under the body's Gaussian, over their count, 0 (every
    // way, or two streams meeting) to 1 (all one way, a lane).
    var flow = vec2<f32>(0.0);
    if (P.veins > 0.0) {
        workgroupBarrier();
        for (var k = li; k < 576u; k += 256u) {
            let fx = bx + i32(k % 24u); let fy = by + i32(k / 24u);
            var v = 0u;
            if (fx >= 0 && fy >= 0 && fx < i32(P.rw) && fy < i32(P.rh)) { v = atomicLoad(&fgrid[3u * P.fhalf + u32(fy) * P.rw + u32(fx)]); }
            crowd[k] = v;
        }
        workgroupBarrier();
        for (var k = li; k < 384u; k += 256u) {
            let r = k / 16u;
            let c0 = k % 16u;
            var hx = 0.0;
            var hy = 0.0;
            var hc = 0.0;
            for (var dx = 0u; dx < 9u; dx++) {
                let t = crowd[r * 24u + c0 + dx];
                let c = f32(t & 255u);
                hx += g2[dx] * (f32((t >> 8u) & 4095u) / 7.5 - c);
                hy += g2[dx] * (f32(t >> 20u) / 7.5 - c);
                hc += g2[dx] * c;
            }
            rows5[k][0] = hx;
            rows5[k][1] = hy;
            rows5[k][2] = hc;
        }
        workgroupBarrier();
        var hx = 0.0;
        var hy = 0.0;
        var hc = 0.0;
        for (var dy = 0u; dy < 9u; dy++) {
            let a = rows5[(lid.y + dy) * 16u + lid.x];
            hx += g2[dy] * a[0];
            hy += g2[dy] * a[1];
            hc += g2[dy] * a[2];
        }
        if (hc > 0.3) { flow = vec2<f32>(hx, hy) / hc; }
    }
    if (gid.x >= P.rw || gid.y >= P.rh) { return; }
    let i = gid.y * P.rw + gid.x;
    let ws = s1 * s1;
    let wb = s2 * s2;
    let cut_share = clamp(m / max(n, 1e-3), 0.0, 1.0);
    // The share of the mould's mass round the cell that has condensed (a
    // condensed walker counts two in `n`).
    var dense_share = clamp(2.0 * dn / max(n, 1e-3), 0.0, 1.0);
    // With nothing ripening (`ripe_at` 0, the game) those bits hold the
    // walkers' levels (`draw_specks`): the mean level round the cell, 0 to
    // 7, which colours the material (`cell_mat_c`), and no bronze.
    var level = 0.0;
    if (P.ripe_at == 0u) {
        level = clamp(15.0 * dn / max(n, 1e-3), 0.0, 7.0);
        dense_share = 0.0;
    }
    let mat_dense = select(dense_share, -level, P.ripe_at == 0u && level > 0.0);
    // Fresh absorptions round the cell (the last 0.3 s, `draw_specks`)
    // light it warm-white by how many (art director, 11-14: a big
    // condensation flares, a trickle glints), a fine cell's worth of them
    // near full; it cools into the condensed colour as they age out.
    let flash = 1.0 - exp(-0.6 * ab / ws * kf * kf);
    // Walkers a cell here, as the 5 x 5 window `BODY_N` was set on: near
    // (the sharp count) and wide (the body's).
    var n0 = BODY_N;
    if (P.body_density > 0.0) { n0 = BODY_N * max(P.body_density / BODY_DENSITY, 0.05); }
    let near0 = 1.0 - exp(-25.0 * n / ws * kf * kf / n0);
    // Living goo (11-28): where walkers are loose (the wide count under
    // a body's), the film round each one falls off as the square of its
    // sharp count, so a lone walker is a small bead of the body's goo,
    // joined to its neighbours by necks (`draw_specks`), and not a flat
    // disc of film 3.5 cells wide with a dot on it. The old looks keep
    // their discs.
    var loose = 1.0 - smoothstep(0.12, 0.45, 1.0 - exp(-25.0 * nb / (s2 * s2) * kf * kf / n0));
    if (P.slime_look == 8u || P.slime_look == 9u) { loose = 0.0; }
    let near = mix(near0, near0 * near0, loose);
    let wide = 1.0 - exp(-25.0 * nb / wb * kf * kf / n0);
    // The fine cell's centre in the world, and the cells round it.
    let wx = f32(P.ox) + (f32(gid.x) + 0.5) / kf;
    let wy = f32(P.oy) + (f32(gid.y) + 0.5) / kf;
    // Where the wide count says body, its smooth value; towards the
    // frontier, the sharp one; a smooth blend between, so no contour.
    // The body's middle keeps 40% of the sharp count (owner's playtest,
    // 11-14 04:50Z: "The middle still looks blurry"): with the wide count
    // alone there the sheet was a smooth swell with no structure of its own;
    // the sharp share shows its walkers' own clumps and channels, at the
    // fine grid, while the wide share keeps them calm (all-sharp, at four
    // fine cells a cell, was lumpy squares).
    let dense = smoothstep(0.15, 0.45, wide) * 0.6;
    let trail = look_trail(wx, wy);
    var th0 = trail * mix(near, wide, dense);
    // The Drifter's sheet (`SlimeLook::Sheet`, Look B, 2026-11-19): its
    // trail where its walkers have just been is a thin gel of its own, so
    // the body drags a fading wake as it drifts. Only its colour's
    // thickness: the height still rises with the walkers (`th_h` takes the
    // wide count), so the sheet lies flat round the raised body. Since
    // 11-24 it has an edge and a low relief of its own (`SHEET_EDGE`,
    // `SHEET_RISE`).
    let sheet = trail * smoothstep(SHEET_EDGE.x, SHEET_EDGE.y, trail);
    if (P.slime_look == 2u) { th0 = max(th0, SHEET_VEIL * sheet); }
    // The Sprawler's threads (`SlimeLook::Threads`) lie in a faint film of
    // their own trail (play-zoom pass, 11-20): bare, its loose front was a
    // spray of separate glowing dashes, the owner's "a bunch of individual
    // walkers instead of a single slime unit" (11-18 15:56Z). A third of
    // the Drifter's sheet, so the dashes still show through as threads.
    // Only where walkers are near (Look, 11-24, carried in the Enemy lane's
    // threads PR): with the threads built in, the trail fills the holes
    // between the spokes, and the veil there painted them orange; a cell
    // with no walker in its 3x3 (`wide` under 0.02, the Lab's hole) now
    // shows bare ground, and the frontier dashes keep their joining film.
    // A gate of 0.2 to 0.55 looked the same.
    // Since 11-28 (living goo) the veil grows with the walkers' count, as
    // its square up to wide 0.5, so it is as thick as the walkers near it
    // make it. The gate at 0.02 to 0.12 sat below the wide blur's value at
    // the window's edge (0.107 at fine 2), so each loose walker stood in a
    // flat octagon of veil 4.5 cells across with a cliff at its rim, the
    // owner's "red octagon" (11-28 18:10Z; the layer audit).
    if (P.slime_look == 1u) { let wv = min(wide / 0.5, 1.0); th0 = max(th0, THREAD_VEIL * trail * wv * wv); }
    // The Trunk's cords (`SlimeLook::Cords`): off the body only (`off`).
    let off = 1.0 - smoothstep(0.25, 0.55, wide);
    if (P.slime_look != 8u && P.slime_look != 9u) { th0 = max(th0, SOFT_TH * smoothstep(0.01, 0.5, wide)); }
    let cord = trail * smoothstep(CORD_EDGE.x, CORD_EDGE.y, trail) * off;
    if (P.slime_look == 3u) { th0 = max(th0, CORD_VEIL * cord); }
    // Condensed mould keeps tight, raised edges (art director, 11-14: it
    // should read tougher at a glance): where it has condensed the
    // thickness is pushed through a steep curve, so the body is a full,
    // smooth plateau with a short edge (its highlight sits tight on the
    // rim), and stands up to a half taller (`th_h`, the height only). Taking
    // more of the sharp count instead made the inside lumpy and glittering.
    let th = mix(th0, smoothstep(0.04, 0.3, th0), 0.45 * dense_share);
    // The height's thickness comes in with the wide count (art director,
    // 11-14 08:15Z: the thin frontier read as bubble wrap, each lone walker
    // a dome with a cast shadow and a glint). A walker alone (wide about
    // 0.4) is a point of light (its speck) on a flat film; the height
    // rises as walkers gather, full in the body (wide 0.6 and up).
    // Living goo (11-28) bends that ruling: the gate is 0.05 to 0.45. At
    // 0.3 to 0.6 the median body (wide about 0.6 by `BODY_N`'s calibration)
    // sat on the gate's knee, so the walkers' count noise became even,
    // hammered relief, and the height fell off a cliff the colour did not
    // have, which the light drew as an embossed rim round every body. Now
    // (11-29: 0.15 to 0.6, so the see-through margin, `SOFT_TH`, lies flat
    // and the body's rise starts inside it, not at the ground.)
    // the body is near full height and a cluster's bead keeps a low dome
    // (a lone walker's is small: `near` falls off as its square), so a
    // bead reads as a drop of the body's goo, not a lit dot on a flat film.
    // Settled condensed mould keeps its veins (art director, 11-14
    // follow-up: the plateau read as a flat plate): its height takes the
    // raw thickness `th0`, veins and all, raised by up to 0.6, so the broad
    // sheen runs over it as over dense wet metal; only its colour takes the
    // plateau. The first cut fed the plateau to the height too.
    var th_h = mix(th, th0 * (1.0 + 0.6 * dense_share), dense_share) * smoothstep(0.15, 0.6, wide);
    // The old looks (8 paint, 9 foil) as they were: every walker its own
    // dome, the frontier's "bubble wrap".
    if (P.slime_look == 8u || P.slime_look == 9u) { th_h = mix(th, th0 * (1.0 + 0.6 * dense_share), dense_share); }
    if (P.slime_look == 3u) { th_h = max(th_h, CORD_RISE * trail * cord); }
    if (P.slime_look == 2u) { th_h = th_h + SHEET_RISE * sheet * sheet; }
    // The fed swell: the body stands up where its walkers are fed.
    let fed_in = smoothstep(0.3, 0.6, wide) * select(0.0, 1.0, fed_on());
    let fed_b = fed * fed_in;
    th_h = th_h + FED_RISE * fed_b;
    // A mini-boss's body (2026-11-16): its members' share of the walkers
    // round the cell (a member counts once in `n` and once in `lc`), and the
    // nearest lump's look. Where its members are, it stands up from the
    // sheet as a raised, rounder body (by their share and how tightly they
    // pack, `near`), so it casts its own shadow and catches the sheen.
    // Which lumps have members in the 5 x 5 fine cells round (the tile's
    // flags, `FG_FLAGS`), read only where members are.
    var flags = 0u;
    if (lcb > 1e-3) {
        for (var fy = 2u; fy < 7u; fy++) {
            for (var fx = 2u; fx < 7u; fx++) {
                flags |= (crowd2[(lid.y + fy) * 24u + lid.x + fx] >> FG_FLAGS) & 15u;
            }
        }
    }
    let lump = lump_here(wx, wy, lcb / max(nb, 1e-3), lcb / wb * kf * kf, flags);
    th_h = th_h + lump.rise;
    // A buried body (`bury_ground`): a low heave of the land over it, so
    // the slime over it (other walkers, drawn as ever) lifts with it.
    let heave = bury_heave(lump);
    // The hard terrain a whole cell (`tcell`), from the fine cell at the
    // cell's corner.
    if (gid.x % P.fine == 0u && gid.y % P.fine == 0u) {
        ter_prep_put(gid);
    }
    // The colour's thickness counts the walkers on their own too (owner,
    // 11-14: lone walkers read dim): an explorer lays little trail, so by
    // the trail alone it was a dark film bead; where walkers are, it is
    // mould and takes the mould's colour. The height keeps `th`.
    let tm = max(th, 0.4 * near);
    // The level's and the starving share's colour come in with the
    // walkers: the sharp count or the body's, whichever is more, and full
    // by 0.12 (11-29). By the sharp count alone (0.02 to 0.5, #943) a
    // sparse patch inside a red body fell back to gold, and the last cell
    // of every body drew a yellow outline. The starving share `cut` is the
    // same kind of ratio over the window, so a lone starving walker greyed
    // the whole window, an eight-sided disc about 5 cells across (the
    // owner's grey spots, 11-28 21:43Z).
    mk_near = max(near, wide);
    let cut_v = cut_share * smoothstep(0.0, 0.12, max(near, wide));
    // The alarm on the slime here (`flush_at`), under a mini-boss's skin
    // and the set slime's, which keep their own colours.
    let hot = flush_at(wx, wy, tm);
    if (P.slime_look == 4u || P.slime_look == 10u) { th_h = th_h * (1.0 + SWELL_GAIN * hot) + SWELL_RISE * hot * smoothstep(0.1, 0.4, near); }
    let ss = set_share(wx, wy);
    if (P.fine == 1u) {
        let ix = i32(floor(wx)); let iy = i32(floor(wy));
        let hh = cell_height(ix, iy, th_h);
        hcell[i] = hh.x + heave + set_rise(ss, wide) + lump.pack;
        hcell[P.rw * P.rh + i] = hh.y;
        hcell[2u * P.rw * P.rh + i] = ground_pack(ground_cell(ix, iy).col);
        var m1 = cell_mat(ix, iy, tm, cut_v, mat_dense);
        m1.body = wide;
        m1.glow += ABSORB_RGB * 0.45 * flash;
        m1 = flush_mat(m1, hot);
        // The front's tell (`front_mat`) under a mini-boss's skin, which
        // keeps its own look (its burn ring washed out over it, 12-10),
        // and under the Trunk's set amber.
        m1 = front_mat(m1, front_at(wx, wy, tm));
        m1 = lump_mat(m1, lump, tm);
        m1 = bury_ground(m1, lump, tm, vec2<f32>(wx, wy));
        m1 = set_mat(m1, ss, wide);
        m1 = amber_mat(m1, wx, wy, ss, wide);
        m1 = dormant_mat(m1, dormant_share(gid.x, gid.y));
        m1 = scar_mat(m1, scar_share(wx, wy), tm);
        m1 = fed_mat(m1, fed, fed_in);
        m1 = vein_mat(m1, flow, wide);
        let mp1 = mat_pack(m1);
        mcell[i] = vec4<u32>(mp1.xy, mp1.z | (sky_w.y << 16u), sky_w.x);
        return;
    }
    // The ground under it: the four cells round, bilinear (their kinds and
    // colours, this fine cell's body).
    let fx = wx - 0.5; let fy = wy - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    let w4 = vec4<f32>((1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty);
    let o = array<vec2<i32>, 4>(vec2<i32>(0, 0), vec2<i32>(1, 0), vec2<i32>(0, 1), vec2<i32>(1, 1));
    var h = vec2<f32>(0.0);
    var gcol = vec3<f32>(0.0);
    var mt: Mat;
    mt.albedo = vec3<f32>(0.0); mt.glow = vec3<f32>(0.0); mt.gloss = 0.0; mt.body = wide; mt.gem = 0.0; mt.vis = 0.0;
    let cs = colour_at(wx, wy);
    for (var q = 0; q < 4; q++) {
        let wq = w4[q];
        if (wq <= 0.0) { continue; }
        let cx = ix + o[q].x; let cy = iy + o[q].y;
        h += wq * cell_height(cx, cy, th_h);
        gcol += wq * ground_cell(cx, cy).col;
        let mq = cell_mat_c(cx, cy, tm, cut_v, mat_dense, cs);
        mt.albedo += wq * mq.albedo; mt.glow += wq * mq.glow; mt.gloss += wq * mq.gloss; mt.vis += wq * mq.vis;
    }
    mt.glow += ABSORB_RGB * 0.45 * flash;
    mt = flush_mat(mt, hot);
    mt = front_mat(mt, front_at(wx, wy, tm));
    mt = lump_mat(mt, lump, tm);
    mt = bury_ground(mt, lump, tm, vec2<f32>(wx, wy));
    mt = set_mat(mt, ss, wide);
    mt = amber_mat(mt, wx, wy, ss, wide);
    mt = dormant_mat(mt, dormant_share(gid.x, gid.y));
    mt = scar_mat(mt, scar_share(wx, wy), tm);
    mt = fed_mat(mt, fed, fed_in);
    mt = vein_mat(mt, flow, wide);
    hcell[i] = h.x + heave + set_rise(ss, wide) + lump.pack;
    hcell[P.rw * P.rh + i] = h.y;
    hcell[2u * P.rw * P.rh + i] = ground_pack(gcol);
    let mpt = mat_pack(mt);
    mcell[i] = vec4<u32>(mpt.xy, mpt.z | (sky_w.y << 16u), sky_w.x);
}

fn mat_at(x: f32, y: f32) -> Mat {
    let f = fpos(x, y);
    let fx = f.x; let fy = f.y;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    let pa = mcell[ridx(ix, iy)]; let pb = mcell[ridx(ix + 1, iy)];
    let pc = mcell[ridx(ix, iy + 1)]; let pd = mcell[ridx(ix + 1, iy + 1)];
    let a = mat_of(pa); let b = mat_of(pb);
    let c = mat_of(pc); let d = mat_of(pd);
    // The planet's light here (`sky_tile`), from the same four reads.
    under_sky = 0u;
    if (P.sky != 0u) { under_sky = sky_pair(pa.w, pb.w, pc.w, pd.w, tx, ty); }
    var m: Mat;
    m.albedo = mix(mix(a.albedo, b.albedo, tx), mix(c.albedo, d.albedo, tx), ty);
    m.glow = mix(mix(a.glow, b.glow, tx), mix(c.glow, d.glow, tx), ty);
    m.gloss = mix(mix(a.gloss, b.gloss, tx), mix(c.gloss, d.gloss, tx), ty);
    m.body = mix(mix(a.body, b.body, tx), mix(c.body, d.body, tx), ty);
    m.gem = mix(mix(a.gem, b.gem, tx), mix(c.gem, d.gem, tx), ty);
    m.vis = mix(mix(a.vis, b.vis, tx), mix(c.vis, d.vis, tx), ty);
    // A mini-boss's share (12-02: it was left 0 here, so nothing that read
    // `mat_at` knew where a boss's body was).
    m.lump = mix(mix(a.lump, b.lump, tx), mix(c.lump, d.lump, tx), ty);
    return m;
}

// The wide walker count under the last `shaded` point, for the specks' light.
var<private> under_body: f32;
// The planet's light (`sky_pair` of `sky_tile`'s words) at the last
// `mat_at` point, for `shaded` and `terrain_over`: packed, one register
// through `shaded`.
var<private> under_sky: u32;
// A mini-boss's share of the material there (`shaded`'s `m.lump`), for the
// Sprawler's dashes (`DASH_OFF_BOSS`).
var<private> under_lump: f32;
// How much of a walker's speck light shows at the pixel `shaded` last
// worked out: on a crystal's faces only where the slime's film lies there
// (polish review 11-23, finding 14), else 1. Set in `shaded`'s crystal
// block from what it already reads, so `base` reads no crystal itself: a
// `gem_near` + `gem_in` + `film_th` in `base`'s speck light cost 1.5 ms a
// frame on the 1070 at 4K (planet 8, the 4K thread, 11-24), the hot
// path's registers, not the work.
var<private> speck_gem: f32;

// The shaded colour at world point (x, y); `e` is the slope's sample step.
// ---- Soil materials (art lead, 11-14, review issue 7 on the planets) ----
//
// The soil kinds were flat colours, so the planets' biomes (built from
// them) looked alike in a grey thumbnail and zoom 6 was a flat field. Each
// soil now has a material read from the soil field at the pixel: the
// bilinear share of each kind over the four cells round it, so a patch's
// texture fades out over its own edge, not on a cell line. The patterns
// are fixed in world cells (they do not crawl with the camera) and fade
// out where they would alias (under about 3 pixels a feature) and under
// the mould, whose film covers them.
fn hash2(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

// Smooth value noise in 0..1, one lattice point a unit.
fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), u.x), mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// The share of sand, clay, barren and wet ground at (x, y), a cubic
// B-spline over the 4 x 4 cells round (no cell stair in a patch's edge),
// and the wet share's gradient (per cell), for the water's crisp edge.
struct Soil { w: vec4<f32>, wg: vec2<f32>, deep: f32, bridge: f32, bg: vec2<f32> };
fn soil_share(x: f32, y: f32) -> Soil {
    var o: Soil;
    o.w = vec4<f32>(0.0); o.wg = vec2<f32>(0.0);
    o.deep = 0.0; o.bridge = 0.0; o.bg = vec2<f32>(0.0);
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let fx = ux - floor(ux); let fy = uy - floor(uy);
    let wx = bc(fx); let wy = bc(fy);
    let dx = bcd(fx); let dy = bcd(fy);
    for (var j = 0; j < 4; j++) {
        for (var i = 0; i < 4; i++) {
            let cx = clamp(ix - 1 + i, 0, i32(P.ww) - 1); let cy = clamp(iy - 1 + j, 0, i32(P.wh) - 1);
            let g = ground[cidx(cx, cy)];
            let k = g & 15u;
            let sk = (g >> 4u) & 7u;
            var e = vec4<f32>(0.0);
            if (k == WET) { e.w = 1.0; }
            else if (sk == 1u) { e.x = 1.0; } else if (sk == 2u) { e.y = 1.0; } else if (sk == 3u) { e.z = 1.0; }
            let wt = wx[i] * wy[j];
            let dw = vec2<f32>(dx[i] * wy[j], wx[i] * dy[j]);
            o.w += e * wt;
            o.wg += e.w * dw;
            // Deep water (soil 4 with the wet bit) and bridges (soil 5;
            // ground kinds thread, #285).
            if (k == WET && sk == SOIL_DEEP) { o.deep += wt; }
            if (k != WET && sk == SOIL_BRIDGE) { o.bridge += wt; o.bg += dw; }
        }
    }
    return o;
}

// The water at (x, y), bilinear over the 2 x 2 cells round it: the wet
// share (any water) and the deep share. For the plants over water
// (`shaded`); the water's own crisp edge is `soil_share`'s.
fn water_share(x: f32, y: f32) -> vec2<f32> {
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let f = vec2<f32>(ux - floor(ux), uy - floor(uy));
    var o = vec2<f32>(0.0);
    for (var j = 0; j < 2; j++) {
        for (var i = 0; i < 2; i++) {
            let g = ground[cidx(clamp(ix + i, 0, i32(P.ww) - 1), clamp(iy + j, 0, i32(P.wh) - 1))];
            let wt = mix(1.0 - f.x, f.x, f32(i)) * mix(1.0 - f.y, f.y, f32(j));
            if ((g & 15u) == WET) {
                o.x += wt;
                if (((g >> 4u) & 7u) == SOIL_DEEP) { o.y += wt; }
            }
        }
    }
    return o;
}

// How much thinner plants are drawn over water (their density for the
// crowns' size, so the stems shrink and the water shows between).
const WATER_THIN: f32 = 0.65;
// And how much of their flat far-view cover is taken off over water.
const WATER_VEIL: f32 = 0.6;

// Is cell (ix, iy) deep water?
fn deep_at(ix: i32, iy: i32) -> f32 {
    let g = ground[cidx(clamp(ix, 0, i32(P.ww) - 1), clamp(iy, 0, i32(P.wh) - 1))];
    return select(0.0, 1.0, (g & 15u) == WET && ((g >> 4u) & 7u) == SOIL_DEEP);
}


// The bare ground's colour at a cell as `cell_mat_c` makes it (soil by
// kind and elevation; water), with no tint. (Plants and char are drawn at
// the pixel over it since the plants thread's crowns.)
struct GroundB { col: vec3<f32>, elev: f32 };
fn ground_cell(ix: i32, iy: i32) -> GroundB {
    var o: GroundB;
    let cx = clamp(ix, 0, i32(P.ww) - 1); let cy = clamp(iy, 0, i32(P.wh) - 1);
    let i = cidx(cx, cy);
    let g = ground[i];
    let kind = g & 15u;
    let sk = (g >> 4u) & 7u;
    o.elev = land_e(land_of(g));
    var base = plain_soil(o.elev);
    if (sk == 1u) { base = SAND_RGB; } else if (sk == 2u) { base = CLAY_RGB; } else if (sk == 3u) { base = barren_rgb(); }
    if (kind == RUBBLE) { base = rubble_rgb(ix, iy); }
    if (kind == WET) { base = wet_rgb(); }
    // Scree at a cliff's foot: the open ground within two cells below a
    // face, strewn with its fallen stone (lighter, grainy), so the low
    // side of a drop reads as the low side at any zoom.
    if ((g & 128u) == 0u && kind != WET && kind != CRYSTAL && kind != ROCK) {
        let l0 = land_of(g);
        var foot = 0.0;
        for (var j = -2; j <= 2; j++) {
            for (var k = -2; k <= 2; k++) {
                let q = ground[cidx(clamp(cx + k, 0, i32(P.ww) - 1), clamp(cy + j, 0, i32(P.wh) - 1))];
                let dd = length(vec2<f32>(f32(j), f32(k)));
                if (is_face(q)) {
                    foot = max(foot, smoothstep(0.3, 1.5, land_of(q) - l0) * (1.0 - smoothstep(0.8, 2.9, dd)));
                } else if ((q & 15u) == ROCK) {
                    // Talus round a formation: as tall rock sheds more.
                    foot = max(foot, smoothstep(1.5, 8.0, rise_of(q) + land_of(q) - l0) * (1.0 - smoothstep(0.8, 2.9, dd)));
                }
            }
        }
        let grit = hash2(vec2<f32>(f32(cx), f32(cy)) + 3.0);
        base = mix(base, vec3<f32>(84.0, 80.0, 72.0) * rock_tint() * (0.7 + 0.6 * grit), 0.55 * foot);
    }
    o.col = base;
    return o;
}

// `ground_cell` blended bilinearly between the four cells round (x, y),
// as the cells' material is.
// The bare ground's colour a fine cell, as `prep` blends `cell_mat_c`'s
// (`ground_cell`'s colour by the same weights), in the third grid of
// `hcell`: r, g, b packed as one whole number under 2^24, which an f32
// holds exactly. `soil_detail` reads it bilinear, as `mat_at` reads the
// material, so the difference it adds cancels the material's own cell
// steps exactly. (First cuts worked it out at the pixel: a bilinear of the
// four cells round left a cell-wide scallop along waterlines at zoom 12,
// since at `fine` 2 the material is a blend of blends; the exact weights,
// nine `ground_cell`s a pixel, cost 40% of the frame on llvmpipe.)
fn ground_pack(c: vec3<f32>) -> f32 {
    let q = vec3<u32>(clamp(c, vec3<f32>(0.0), vec3<f32>(255.0)) + 0.5);
    return f32(q.x * 65536u + q.y * 256u + q.z);
}
fn hg(ix: i32, iy: i32) -> vec3<f32> {
    let u = u32(hcell[2u * P.rw * P.rh + ridx(ix, iy)]);
    return vec3<f32>(f32(u >> 16u), f32((u >> 8u) & 255u), f32(u & 255u));
}
fn ground_est(x: f32, y: f32) -> vec3<f32> {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let tx = f.x - floor(f.x); let ty = f.y - floor(f.y);
    return mix(mix(hg(ix, iy), hg(ix + 1, iy), tx), mix(hg(ix, iy + 1), hg(ix + 1, iy + 1), tx), ty);
}
// The plain soil's elevation share at (x, y) (`land_e`), from the land
// bilinear over the four cells round, for its colour.
fn ground_elev(x: f32, y: f32) -> f32 {
    return land_e(land_at(x, y));
}

// What each soil does to the ground's albedo at (x, y), `bare` the share
// not under mould: (multiplier, added light).
// The plain soil's micro-look on each biome (`soil_detail`), a signed
// share of its colour. Every grid is turned off the cells' axes (value
// noise on the axes shows squares at zoom 24) and costs one to three
// value noises a pixel; the highlands' gravel adds one 3 x 3 cell search.
// The barrens' plates: how far each plate's value strays from the
// ground's (a share), how wide the turned-up rim is (cells: about three
// pixels at zoom 6), and how strongly it takes the light.
const HARDPAN_PLATE: f32 = 0.05;
// The dried-mud plates' pixel fade (clay and hardpan, 12-03): their cracks
// and shades go from none at a plate `x` pixels across in the drawn
// picture to full at `y`. A crack is about a pixel wide, so a plate of 3
// pixels was a mesh (zoom 2 at World detail 50%); at 100% every zoom from
// 2 up keeps them, as before but for zoom 2's softer cracks.
const MUD_PX: vec2<f32> = vec2<f32>(4.0, 7.0);
const HARDPAN_RIM: f32 = 0.45;
const HARDPAN_CURL: f32 = 0.18;
// The salt pan's crust (`SALT_RGB`): the net's size and a ridge's half
// width (cells), how much lighter its crest is and how much the light's
// side of it differs from the far side.
const SALT_NET: f32 = 2.8;
const SALT_RIDGE: f32 = 0.22;
const SALT_CREST: f32 = 0.22;
const SALT_FLANK: f32 = 0.18;
// The highlands' gravel (`plain_look`) at `q1`: the stone's own shade
// (0-1) and how much of a dark gap between stones the pixel is (1 in the
// gap, about a pixel and a half wide at any zoom). The trail's trait in
// `shaded` fills the gaps.
fn gravel(q1: vec2<f32>) -> vec2<f32> {
    let g = q1 / 0.7;
    let gi = floor(g);
    var d1 = 9.0; var d2 = 9.0; var c1 = gi;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = gi + vec2<f32>(f32(i), f32(j));
            let o = c + vec2<f32>(hash2(c * 1.3 + 5.1), hash2(c * 2.9 + 1.7)) * 0.8 + 0.1;
            let d = length(g - o);
            if (d < d1) { d2 = d1; d1 = d; c1 = c; } else if (d < d2) { d2 = d; }
        }
    }
    let gap = (d2 - d1) * 0.7 * P.zoom;
    return vec2<f32>(hash2(c1 * 4.1 + 2.3), 1.0 - smoothstep(0.6, 2.0, gap));
}
fn plain_look(fl: u32, p: vec2<f32>) -> f32 {
    let q1 = vec2<f32>(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
    let q2 = vec2<f32>(0.28 * p.x + 0.96 * p.y, -0.96 * p.x + 0.28 * p.y);
    if (fl == 1u) {
        // Barrens: dry grit, fine pale and dark specks, and faint wind
        // streaks drawn out along one direction.
        let n = vnoise(q1 * 3.2 + 9.0);
        let speck = 0.10 * smoothstep(0.66, 0.86, n) - 0.08 * smoothstep(0.66, 0.86, 1.0 - n);
        let streak = 0.05 * (vnoise(vec2<f32>(q2.x * 0.25, q2.y * 2.2) + 4.0) - 0.5) * 2.0;
        // A hardpan of large faint polygons, about four cells across,
        // their seams a pixel or two (art lead 11-15).
        let g = p / 4.0;
        let gi = floor(g);
        var d1 = 9.0; var d2 = 9.0;
        var o1 = vec2<f32>(0.0); var o2 = vec2<f32>(0.0); var c1 = vec2<f32>(0.0);
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = gi + vec2<f32>(f32(i), f32(j));
                let o = c + vec2<f32>(hash2(c * 1.9 + 0.7), hash2(c * 3.1 + 4.3)) * 0.8 + 0.1;
                let d = length(g - o);
                if (d < d1) { d2 = d1; o2 = o1; d1 = d; o1 = o; c1 = c; } else if (d < d2) { d2 = d; o2 = o; }
            }
        }
        // Its seams and plate shades fade as the clay's do (`MUD_PX`):
        // a plate 4 cells across is 4 pixels at zoom 2 and 50% detail.
        let px = smoothstep(MUD_PX.x, MUD_PX.y, 4.0 * P.zoom);
        let seam = (1.0 - smoothstep(0.8, 2.2, (d2 - d1) * 4.0 * P.zoom)) * px;
        // Curled plates (Look C 2026-11-20, planet 2's pass): each plate a
        // shade of its own, and its rim along a seam turned up, so the rim
        // that faces the light is lit and the far one shaded: the hardpan
        // reads as baked mud plates, not a crack pattern drawn on one
        // flat brown. 2 (d2 - d1) is about the distance to the seam in
        // cells, and the rim faces from the plate's middle toward its
        // neighbour's.
        let plate = HARDPAN_PLATE * (hash2(c1 * 5.3 + 2.1) - 0.5) * 2.0 * px;
        let w = (d2 - d1) * 2.0;
        let rim = (1.0 - smoothstep(0.05, HARDPAN_RIM, w)) * (1.0 - seam) * smoothstep(3.0, 6.0, P.look_zoom);
        // The rim rises toward the seam, so it faces back toward the
        // plate's middle: lit on the plate's far side from the light (a
        // dish; the other sign drew pillows, which read as paving).
        let face = dot(normalize(o1 - o2), normalize(LIGHT.xy));
        return 0.7 * speck + streak - 0.10 * seam + plate + HARDPAN_CURL * rim * face;
    }
    if (fl == 2u) {
        // Fen: mud, darker wet blotches a couple of cells across, with a
        // few wet glints in them.
        let b = smoothstep(0.42, 0.72, vnoise(q1 / 1.5 + 3.0));
        let glint = smoothstep(0.86, 0.96, vnoise(q2 * 3.4 + 15.0));
        return -0.14 * b + 0.16 * glint * b;
    }
    if (fl == 3u) {
        // Valley: river silt laid in soft bands, bent, with pale pebbles.
        let band = 0.06 * sin(6.2831853 * (q2.x / 2.3 + 1.4 * vnoise(p / 9.0 + 2.0)));
        let peb = 0.12 * smoothstep(0.78, 0.9, vnoise(q1 * 1.4 + 40.0));
        return band + peb;
    }
    if (fl == 4u) {
        // Jungle: dark humus, a dense two-scale mottle of leaf litter.
        let m = 0.6 * vnoise(q1 * 0.9 + 1.0) + 0.4 * vnoise(q2 * 2.6 + 6.0);
        let fleck = smoothstep(0.8, 0.92, vnoise(q2 * 1.7 + 30.0));
        return 0.26 * (m - 0.5) - 0.12 * fleck;
    }
    if (fl == 5u) {
        // Highlands: gravel, stones about two thirds of a cell, each its
        // own shade, dark gaps between.
        let gr = gravel(q1);
        return 0.16 * (gr.x - 0.5) - 0.22 * gr.y;
    }
    if (fl == 6u) {
        // Caves: stone dust, a faint fine grain over broad pale and dark
        // drifts.
        // Smooth, with sparse pale grit and dark damp patches (art lead
        // 11-15: the first cut's even grain read as the barrens').
        let damp = smoothstep(0.55, 0.8, vnoise(q2 / 4.5 + 8.0));
        let grit = smoothstep(0.9, 0.97, vnoise(q1 * 3.3 + 13.0));
        return 0.04 * (vnoise(q1 / 2.0 + 2.0) - 0.5) - 0.12 * damp + 0.14 * grit * (1.0 - damp);
    }
    // Meadow and the core world: loam, soft crumbs at two scales.
    return 0.13 * (vnoise(q1 * 1.6 + 2.0) - 0.5) + 0.09 * (vnoise(q2 * 3.1 + 19.0) - 0.5);
}

fn soil_detail(x: f32, y: f32, bare: f32) -> vec4<f32> {
    // Under slime thick enough that the texture has faded out (most of a
    // big body), nothing to do (art lead 11-14: early-outs; cost both ways
    // in Reports/river-look-2026-11-14).
    if (bare <= 0.03) { return vec4<f32>(1.0, 0.0, 0.0, 0.0); }
    // Where the 4 x 4 cells the spline reads are one ground (kind and
    // soil), which is most pixels, the spline is skipped: its shares are
    // then that ground's alone, exactly. (Art lead, 11-14 22:15Z: the
    // ground had grown by about half on llvmpipe over four looks.) The
    // first skip (#305) tested only the 2 x 2 cells round the pixel, but
    // the spline reaches a cell further, and the bank, the shallow margin,
    // the bridge's shadow and the depth read its shares as a distance: at
    // every cell middle half a cell to a cell and a half off a shore or a
    // bridge they jumped (a hard step of 56 to 89 in brightness at 24 px a
    // cell beside the River's bridge, bug check 11-15).
    var so: Soil;
    let ux = i32(floor(x - 0.5)); let uy = i32(floor(y - 0.5));
    let g0 = ground[cidx(clamp(ux, 0, i32(P.ww) - 1), clamp(uy, 0, i32(P.wh) - 1))] & 127u;
    let k0 = g0 & 15u; let sk0 = g0 >> 4u;
    var one = !(k0 != WET && sk0 == SOIL_BRIDGE);
    for (var j = -1; j < 3 && one; j++) {
        for (var i = -1; i < 3; i++) {
            let c = cidx(clamp(ux + i, 0, i32(P.ww) - 1), clamp(uy + j, 0, i32(P.wh) - 1));
            if ((ground[c] & 127u) != g0) { one = false; break; }
        }
    }
    if (one) {
        so.w = vec4<f32>(0.0); so.wg = vec2<f32>(0.0); so.bridge = 0.0; so.bg = vec2<f32>(0.0);
        if (k0 == WET) { so.w.w = 1.0; } else if (sk0 == 1u) { so.w.x = 1.0; } else if (sk0 == 2u) { so.w.y = 1.0; } else if (sk0 == 3u) { so.w.z = 1.0; }
        so.deep = select(0.0, 1.0, k0 == WET && sk0 == SOIL_DEEP);
    } else {
        so = soil_share(x, y);
    }
    let w = so.w;
    if (dot(w, vec4<f32>(1.0)) + so.bridge <= 0.001) {
        // Plain soil alone (most of most maps): its biome's look only.
        let wp = bare * smoothstep(3.0, 8.0, P.look_zoom);
        if (wp > 0.001) { return vec4<f32>(1.0 + wp * PLAIN_AMP * plain_look(P.flora, vec2<f32>(x, y)), 0.0, 0.0, 0.0); }
        return vec4<f32>(1.0, 0.0, 0.0, 0.0);
    }
    var mul = 1.0;
    var add = vec3<f32>(0.0);
    // The water's crisp cover (its edge where the smooth wet share crosses
    // one half, antialiased over a pixel) and the signed distance to it.
    var cw = 0.0;
    var wd = -9.0;
    if (w.w >= 0.999) { cw = 1.0; wd = 9.0; }
    else if (w.w > 0.001) {
        wd = (w.w - 0.5) / max(length(so.wg), 1e-3);
        cw = clamp(0.5 + wd * P.zoom, 0.0, 1.0);
    }
    // The land's soils, crisp: each kind's smooth share (the cubic spline
    // over the cells) sharpened at the pixel into one kind or another, the
    // boundary where two shares are equal, antialiased over about a pixel
    // at any zoom (a softmax whose sharpness grows with the zoom). The
    // owner (11-14 20:21Z): "when I zoom in on the world, the edges between
    // different grounds is pixalated"; the material is blended between
    // cells, so at 24 px a cell every edge showed the cells' steps, and
    // the textures faded across two cells with the shares.
    let land_w = max(1.0 - w.w, 1e-3);
    let a = vec4<f32>(w.x, w.y, w.z, max(1.0 - w.x - w.y - w.z - w.w, 0.0)) / land_w;
    let sharp = clamp(3.4 * P.zoom, 2.0, 80.0);
    let am = max(max(a.x, a.y), max(a.z, a.w));
    let ea = exp((a - vec4<f32>(am)) * sharp);
    let ls = ea / dot(ea, vec4<f32>(1.0));
    // Each soil's texture by its crisp share on the land. (The plants'
    // crowns are drawn over it by their own cover, `plant_layer`.)
    let ws = ls.xyz * (1.0 - cw);
    // Sand: wind ripples about 1.6 cells apart, the flank toward the
    // light lighter. Low-frequency noise in their phase bends them and
    // stretches or squeezes their spacing (art lead, 11-14: straight even
    // diagonals read as a hatch at zoom 6 and a moire at zoom 1), and they
    // fade to flat sand below about zoom 3, where a ripple is under five
    // pixels and would alias.
    if (ws.x > 0.001) {
        let p = vec2<f32>(x, y);
        // Long dune swells about 14 cells apart, bent at their own scale,
        // which a whole-map view still shows,
        let big = vnoise(p / 24.0);
        var k = 0.12 * sin(6.2831853 * ((x * 0.55 + y * 0.3) / 14.0 + 1.6 * big));
        // and the ripples on them, bent by the same noise and one finer
        // octave (two vnoise a pixel; sums of sines cost the same on
        // llvmpipe and looked like wood grain).
        let fade = smoothstep(2.5, 4.0, P.look_zoom);
        if (fade > 0.0) {
            let bend = 4.0 * big + 1.2 * vnoise(p / 4.0 + 17.0);
            k += 0.14 * fade * sin(6.2831853 * ((x * 0.82 + y * 0.42) / 1.6 + bend));
        }
        mul *= 1.0 + k * ws.x * bare;
    }
    // Clay: dried into plates about 3 cells across, dark cracks between,
    // a pixel or so wide (the second-nearest minus nearest jittered point).
    // (Its cracks and plates are flat below zoom 1: skipped there.)
    if (ws.y > 0.001 && P.look_zoom > 1.0) {
        let p = vec2<f32>(x, y) / 3.0;
        let pi = floor(p);
        var d1 = 9.0; var d2 = 9.0;
        var c1 = pi;
        for (var j = -1; j <= 1; j++) {
            for (var i = -1; i <= 1; i++) {
                let c = pi + vec2<f32>(f32(i), f32(j));
                let o = c + vec2<f32>(hash2(c * 1.7 + 3.1), hash2(c * 2.3 + 7.9)) * 0.8 + 0.1;
                let d = length(p - o);
                if (d < d1) { d2 = d1; d1 = d; c1 = c; } else if (d < d2) { d2 = d; }
            }
        }
        let gap = (d2 - d1) * 3.0 * P.zoom;
        // The plates fade by their size in the drawn picture's own pixels
        // too (`MUD_PX`): the owner, 12-03, saw "a grid pattern in the
        // ground" at zoom 2 on his 4K screen, where World detail 50% draws
        // a plate 3 pixels across with a crack a pixel wide between: a
        // mesh. The fade on `look_zoom` alone kept them, as the screen's
        // zoom was 2.
        let px = smoothstep(MUD_PX.x, MUD_PX.y, 3.0 * P.zoom);
        let crack = (1.0 - smoothstep(0.6, 1.6, gap)) * smoothstep(3.0, 8.0, 3.0 * P.look_zoom) * px;
        // Each plate its own shade. (It was hashed on squares a seventh
        // of a plate across, a mottle of squares that read as pixels at
        // zoom 24; owner, 11-14 20:21Z.)
        let plate = 0.92 + 0.16 * hash2(c1 * 3.7 + 1.3);
        mul *= mix(1.0, (1.0 - 0.6 * crack) * mix(1.0, plate, smoothstep(3.0, 8.0, P.look_zoom) * px), ws.y * bare);
    }
    // Barren: dry ash, its grains soft and about a cell across, in clumps
    // a few cells wide with bare ash between (art lead, 11-14: a hashed
    // speckle half a cell across read as TV static at zoom 6).
    // (Its grains are flat below zoom 2: skipped there.)
    if (ws.z > 0.001 && P.look_zoom > 2.0) {
        let p = vec2<f32>(x, y);
        // Two octaves on turned grids, so a grain is round: one value
        // noise thresholded made squares on the cells' axes, which read as
        // pixels at zoom 12-24 (owner, 11-14 20:21Z).
        let q1 = vec2<f32>(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
        let q2 = vec2<f32>(0.28 * p.x + 0.96 * p.y, -0.96 * p.x + 0.28 * p.y);
        let n = 0.5 + 1.4 * (0.5 * (vnoise(q1 * 1.3 + 5.0) + vnoise(q2 * 1.5 + 21.0)) - 0.5);
        let clump = smoothstep(0.4, 0.7, vnoise(p / 3.5 + 11.0));
        var sp = (0.2 * smoothstep(0.6, 0.85, n) - 0.15 * smoothstep(0.6, 0.85, 1.0 - n)) * clump;
        let fade = smoothstep(2.0, 4.0, P.look_zoom);
        if (P.flora == 1u) {
            // The salt pan's crust: a net of raised ridges about
            // `SALT_NET` cells across, pale along their crests and their
            // flank toward the light, a little shade on the far one; the
            // ash's grain kept faint between. The net is bent by a slow
            // noise and its ridges rise and sink along their length, or
            // it read as a tiled floor (first cut, 11-20).
            let wv = vec2<f32>(vnoise(p * 0.45 + 3.0), vnoise(p * 0.45 + 71.0)) - 0.5;
            let g = (p + 1.6 * wv) / SALT_NET;
            let gi = floor(g);
            var d1 = 9.0; var d2 = 9.0;
            var o1 = vec2<f32>(0.0); var o2 = vec2<f32>(0.0);
            for (var j = -1; j <= 1; j++) {
                for (var i = -1; i <= 1; i++) {
                    let c = gi + vec2<f32>(f32(i), f32(j));
                    let o = c + vec2<f32>(hash2(c * 2.7 + 1.1), hash2(c * 1.3 + 8.7)) * 0.8 + 0.1;
                    let d = length(g - o);
                    if (d < d1) { d2 = d1; o2 = o1; d1 = d; o1 = o; } else if (d < d2) { d2 = d; o2 = o; }
                }
            }
            // About the distance to the ridge's crest, in cells.
            let w = 0.5 * (d2 - d1) * SALT_NET;
            let crest = (1.0 - smoothstep(0.0, SALT_RIDGE, w)) * smoothstep(0.2, 0.75, vnoise(p * 0.6 + 29.0));
            let face = dot(normalize(o1 - o2), normalize(LIGHT.xy));
            sp = 0.35 * sp + crest * (SALT_CREST + SALT_FLANK * face) * smoothstep(3.0, 6.0, P.look_zoom);
        }
        mul *= 1.0 + sp * ws.z * fade * bare;
    }
    // Plain soil: each planet's own ground up close (art lead's planet
    // review 11-15, item 3: the planets' plain ground was one flat colour
    // at zoom 12). The map's biome is `P.flora` (the plants thread's
    // per-map value, `levelgen::Biome as u8`; one uniform for both). A
    // signed change of at most about an eighth, so the ground keeps its
    // value band (20-45 in grey); it comes in from zoom 3 to 8, below
    // which it would alias, and lies under the slime by `bare`.
    let wl = ls.w * (1.0 - cw) * bare * smoothstep(3.0, 8.0, P.look_zoom);
    if (wl > 0.001) {
        mul *= 1.0 + wl * PLAIN_AMP * plain_look(P.flora, vec2<f32>(x, y));
    }
    // What the cells' material already gives here (`cell_mat_c`'s bare
    // ground, blended between the four cells round: `est`), and what this
    // pixel should be (`want`); the difference is added, so the soils' and
    // water's edges are redrawn at the pixel. (Plants and char are drawn
    // over all this in `shaded`.)
    let est = ground_est(x, y);
    let land = SAND_RGB * ls.x + CLAY_RGB * ls.y + barren_rgb() * ls.z + plain_soil(ground_elev(x, y)) * ls.w;
    var want = land;
    // Wet: the water's edge is where the smooth wet share crosses one
    // half, worked out at the pixel (one pixel antialiased, as rock's), so
    // a pond is a curve, not the cells' stair the material's blend drew.
    // Out from it: a thin light waterline, then damp dark ground about a
    // cell wide. In from it: a shallow margin where the bed shows through,
    // then (deep water) darkening toward the middle, and a glitter of the
    // key light in streaks across its direction.
    if (w.w > 0.001) {
        let d = wd;
        // How deep it reads (`water_cell`): the bed showing through near
        // the bank (the fen's peat), the shallow water's colour a cell or
        // two out, and the deep colour toward the middle of a wide pond or
        // a river's deep run.
        let depth = water_depth_at(x, y);
        let bed = select(WATER_BED, FEN_SHALLOW * 0.8, P.flora == 2u);
        var water = mix(bed, wet_rgb(), smoothstep(0.0, 0.45, depth));
        water = mix(water, deep_rgb(), smoothstep(0.35, 1.0, depth));
        // The surface (planet review 12-04): the sky's colour (the planet's
        // own, `planet_sky`) in slow swells, out in the open more than at
        // the bank and less over the deep, and wind ripples whose crests
        // catch it, from zoom 3 to 7 (under that they alias). The ripples
        // are bands across one wind, broken by a noise so they lie in
        // patches, and bent by a slower one. (Tried and dropped before:
        // streaks of glitter across the key light read as rain at zoom 6
        // and 12; thresholded noise as angular chips and square blobs. The
        // swell lifting the deep as much as the shallows took the fen's
        // pools out of their dark middle.)
        //
        // It moves (12-04, Scott: "could water be moving? (in a river)"):
        // the whole surface is carried along the river's current
        // (`flow_at`) and a slow wind on every water (`water_surface`).
        let p = vec2<f32>(x, y);
        var sky = WATER_SKY;
        if (P.sky != 0u) { sky = planet_sky(P.flora); }
        let open = smoothstep(0.1, 0.6, depth);
        // The ripples' crests fade in by their size in drawn pixels (12-12,
        // Scott 05:04Z: "at some zooms it looks like it is writhing and
        // flashing"): a crest's band repeats every 1.85 cells, so by the
        // look zoom (3 to 7) they were 4-6 pixels apart at zoom 3 and,
        // below 100% World detail, fewer, and aliased into crawling moire
        // as the surface drifted. Now from 4.5 to 9 drawn pixels a cell.
        let zf = smoothstep(4.5, 9.0, P.zoom) * open;
        let fl = flow_at(x, y);
        let bank_on = WATER_FOAM > 0.0 && depth < 0.5 && P.look_zoom > 2.0;
        let surf = water_surface(p, fl, zf > 0.0, bank_on);
        water += sky * (2.0 + 7.0 * surf.x) * (0.35 + 0.65 * open) * (1.0 - 0.55 * depth);
        if (zf > 0.0) {
            water += sky * WATER_RIPPLE * surf.y * zf * (1.0 - 0.35 * depth);
            // The sun on the ripples' crests: the crests' tops only, a
            // touch more on the current, so it glints as it runs.
            var sun = vec3<f32>(1.0);
            if (P.sky != 0u) { sun = planet_sun(P.flora); }
            let glint = surf.w * (1.0 + 0.6 * min(length(fl) / FLOW_FULL, 1.0));
            water += sun * WATER_GLINT * glint * zf;
        }
        // The ripples: soldiers and the slime moving through the water.
        let rp = ripple_at(x, y);
        if (rp.x != 0.0 || rp.y != 0.0) {
            var sun_r = vec3<f32>(1.0);
            if (P.sky != 0u) { sun_r = planet_sun(P.flora); }
            water = max(water + ripple_light(rp, sky, sun_r) * smoothstep(1.5, 3.0, P.look_zoom), vec3<f32>(0.0));
        }
        // Foam by the bank, a broken pale line that rides the current
        // (the eddies' froth caught at the edge): only in the cell or so
        // nearest the bank, and more where the water runs.
        var fleck = 0.0;
        if (bank_on) {
            let edge = 1.0 - smoothstep(0.05, 0.5, depth);
            let runs = 0.35 + 0.65 * min(length(fl) / FLOW_FULL, 1.0);
            fleck = smoothstep(0.45, 0.72, surf.z) * edge * runs * smoothstep(4.0, 7.0, P.zoom) * WATER_FOAM;
        }
        if (w.w >= 0.999) {
            want = mix(water, WATER_FOAM_RGB, fleck);
        } else {
            // The shallow margin: the bed (the land's colour, wet-dark)
            // through a little water, about a cell in.
            let shallow = mix(land * 0.7, select(vec3<f32>(30.0, 52.0, 56.0), FEN_SHALLOW, P.flora == 2u), 0.55);
            water = mix(water, shallow, exp(-max(d, 0.0) / 0.9) * 0.8);
            water = mix(water, WATER_FOAM_RGB, fleck);
            // The bank: damp darker ground out to about a cell, and a light
            // waterline right at the edge.
            let out_d = max(-d, 0.0);
            let bank = land * (1.0 - 0.4 * exp(-out_d / 0.9)) + vec3<f32>(30.0, 40.0, 42.0) * exp(-abs(d) / 0.12);
            want = mix(bank, water, cw);
        }
    }
    // A bridge: a plank deck across the water, planks laid across the way
    // over (the axis along which the deck meets no deep water), a seam
    // between planks, each plank its own shade, and a darker rail along
    // both edges with posts. Its edge is crisp like the water's.
    if (so.bridge > 0.001) {
        let gl = max(length(so.bg), 1e-3);
        let d = select((so.bridge - 0.5) / gl, 9.0, so.bridge >= 0.999);
        let cb = clamp(0.5 + d * P.zoom, 0.0, 1.0);
        if (cb > 0.0) {
            var sx = 0.0; var sy = 0.0;
            for (var k = 1; k <= 3; k++) {
                let r = f32(k) * 5.0;
                sx += deep_at(i32(floor(x + r)), i32(floor(y))) + deep_at(i32(floor(x - r)), i32(floor(y)));
                sy += deep_at(i32(floor(x)), i32(floor(y + r))) + deep_at(i32(floor(x)), i32(floor(y - r)));
            }
            let along = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), sx >= sy);
            let u = dot(vec2<f32>(x, y), along);
            let v = dot(vec2<f32>(x, y), vec2<f32>(along.y, along.x));
            let pw = 0.8;
            let f = fract(u / pw);
            let px = 1.0 / P.zoom;
            let seam = 1.0 - smoothstep(0.5 * px, 1.5 * px, min(f, 1.0 - f) * pw);
            let plank = floor(u / pw);
            let tint = 0.82 + 0.3 * hash2(vec2<f32>(plank, 3.0));
            let grain = 1.0 + 0.07 * sin(v * 5.0 + 9.0 * hash2(vec2<f32>(plank, 7.0)));
            var wood = WOOD_RGB * tint * grain * (1.0 - 0.6 * seam * smoothstep(3.0, 6.0, P.look_zoom));
            // The rails: a beam about 0.5 cell wide along each edge, a post
            // every 3 cells standing lighter.
            let rail = 1.0 - smoothstep(0.45, 0.45 + px, d);
            let post = rail * (1.0 - smoothstep(0.35, 0.35 + px, abs(fract(u / 3.0) - 0.5) * 3.0 - 1.05));
            // The deck's edge as a bevel: the rail facing the key light
            // lit, the far one shaded. (A deck height in `cell_height` was
            // tried: the shading reads height as mould, so the soil
            // texture faded off the deck.)
            let outn = -so.bg / gl;
            let facing = dot(outn, normalize(-LIGHT.xy));
            wood = mix(wood, vec3<f32>(58.0, 53.0, 47.0), rail);
            wood = mix(wood, vec3<f32>(118.0, 110.0, 99.0), post);
            wood *= 1.0 + 0.25 * facing * rail;
            want = mix(want, wood, cb);
        }
        // Its shadow on the water, on the side away from the key light,
        // about half a cell wide.
        let outn = -so.bg / gl;
        let away = max(dot(outn, normalize(LIGHT.xy)), 0.0);
        want *= 1.0 - 0.55 * away * exp(min(d, 0.0) / 0.5) * (1.0 - cb);
    }
    add += (want - est) * bare;
    return vec4<f32>(mul, add);
}

// The Lure's steering field as the engine holds it (2026-11-18; the lab's
// prototype of 11-17 made a rule): a word a 2 x 2 block of cells, the
// walking distance to the nearest lure in cells + 1, and 0 where the field
// does not reach (past its reach, behind rock, or no lure standing).
// Calm walkers lean down it; the engine rewrites it once a game second.
fn steer_w(bx: i32, by: i32) -> u32 {
    let bw = (P.ww + 1u) / 2u; let bh = (P.wh + 1u) / 2u;
    let x = u32(clamp(bx, 0, i32(bw) - 1)); let y = u32(clamp(by, 0, i32(bh) - 1));
    return news[P.steer_at + y * bw + x];
}
// (distance, cover) at a point: bilinear over the blocks the field
// reaches, so a line of equal distance is smooth at any zoom and stops
// where the field does.
fn steer_px(x: f32, y: f32) -> vec2<f32> {
    let fx = x / 2.0 - 0.5; let fy = y / 2.0 - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    var sum = 0.0; var ws = 0.0;
    for (var j = 0; j < 2; j++) {
        for (var i = 0; i < 2; i++) {
            let v = steer_w(ix + i, iy + j);
            if (v == 0u) { continue; }
            let w = select(1.0 - tx, tx, i == 1) * select(1.0 - ty, ty, j == 1);
            sum += w * f32(v - 1u); ws += w;
        }
    }
    if (ws <= 0.0) { return vec2<f32>(0.0, 0.0); }
    return vec2<f32>(sum / ws, ws);
}
// The rings' colour is your team's cream (art direction, rule 3: the Lure
// is your tool). Not the lab's pink (255, 110, 215): that hue is the core
// planet's flora, the only purple on the map. Not the Lure's old scent
// green either: on the meadow's green it was lost, and a green over the
// fight is what the flinch's wash was (`flush_at`). Tried on the lab's
// scene at zoom 6, planet 1, 2026-11-18.
const STEER_RGB: vec3<f32> = vec3<f32>(250.0, 242.0, 220.0);
// A ring every 20 cells of walking, and how bright a ring is at the lure.
const STEER_RING: f32 = 20.0;
const STEER_LINE: f32 = 0.42;

// **The biting slime** (the owner, 2026-11-18 18:04Z: "When the slime is
// attacking/damagin my soliders, I cannot really tell. It just looks like
// walkers are running past them", and 18:08Z: "The issue isn't that the
// bite was too brite or too weak it just looks like more of the same
// slime"). A soldier is bitten by every walker within its touch
// (`squad::read`, `Rules::touch`), so while it is bitten (`touching` above
// 0) the window sends that disc as a bite zone (`Light::bite`: a light
// whose lift is `BITE_LIFT`, which lights nothing), and the slime in it
// takes its own colour: a wet crimson, where the rest is gold, by the
// slime's thickness there. Most of the disc lies under the figure, so the
// marks draw it over the soldier too (`slime_on`). Until 11-18 a bite showed
// as an orange light 3.5 cells wide on the slime round the soldier and an
// orange flush on its bitten side, the slime's own colours.
const BITE_LIFT: f32 = 1.0e9;
// A ring light (`Light::ring`): its lift is this plus its half width; the
// height its light stands over the circle, in cells; the share of it that
// glows of itself.
const RING_LIFT: f32 = 1.0e6;
const RING_HEIGHT: f32 = 1.2;
const RING_GLOW: f32 = 0.4;
const BITE_SLIME: vec3<f32> = vec3<f32>(178.0, 18.0, 44.0);
const BITE_SLIME_GLOW: vec3<f32> = vec3<f32>(70.0, 0.0, 14.0);
fn bite_share(x: f32, y: f32) -> f32 {
    var s = 0.0;
    for (var j = 0u; j < P.n_lights; j++) {
        let a = lights[2u * j];
        if (a.w < BITE_LIFT) { continue; }
        let d = length(vec2<f32>(a.x - x, a.y - y));
        s = max(s, lights[2u * j + 1u].w * (1.0 - smoothstep(a.z - 0.25, a.z + 0.15, d)));
    }
    return s;
}

// Each planet its own light (planet review 2026-12-03, the owner's "make
// it look better"; Reports/planet-review-2026-12-03/). Before, every
// planet was lit by the same white sun from the same height, so the late
// planets read as flat navy and maroon washes and the caves were lit like
// a meadow. Now each biome (`P.flora`, the map's `Biome` index) has a sun
// colour, a sky colour that fills the shadows, and a sun height that sets
// how far rock's long shadow reaches; the caves have no sun at all and are
// lit only by what gives light there (`cave_light`). The colours are
// divided by their luma (written so here), so a planet's light changes the
// hue and never the value order (rule 2: a first cut lifted the barrens'
// ground above its rock). They were divided where they were used, per
// pixel; written divided here, `shaded` does none of that work (12-04).
const LUMA: vec3<f32> = vec3<f32>(0.299, 0.587, 0.114);
const FLORA_CAVES: u32 = 6u;
fn planet_sun(fl: u32) -> vec3<f32> {
    // Meadow a warm morning, the barrens a low orange sun, the fen a pale
    // green haze, the valley a golden evening, the jungle a green light
    // through the canopy, the highlands a cold high sun, the core world a
    // magenta light (no sun in the caves). The barrens' and the valley's
    // suns are softer than the review's mock-up (1.31, 1.03, 0.69 and
    // 1.28, 1.00, 0.72): the look review of #1158 found the orange sun
    // pulled the barrens' hardpan toward the slime's own hue. Before their
    // luma: meadow (1.140, 1.028, 0.804), barrens (1.200, 1.020, 0.800),
    // fen (0.972, 1.070, 0.916), valley (1.200, 1.000, 0.800), jungle
    // (0.944, 1.140, 0.804), highlands (1.000, 1.056, 1.168), core world
    // (1.224, 0.860, 1.084).
    if (fl == 0u) { return vec3<f32>(1.100, 0.992, 0.776); }
    if (fl == 1u) { return vec3<f32>(1.144, 0.973, 0.763); }
    if (fl == 2u) { return vec3<f32>(0.950, 1.046, 0.895); }
    if (fl == 3u) { return vec3<f32>(1.157, 0.964, 0.771); }
    if (fl == 4u) { return vec3<f32>(0.905, 1.093, 0.771); }
    if (fl == 5u) { return vec3<f32>(0.951, 1.004, 1.110); }
    if (fl == 7u) { return vec3<f32>(1.231, 0.865, 1.090); }
    return vec3<f32>(1.0);
}
fn planet_sky(fl: u32) -> vec3<f32> {
    // Before their luma: meadow (0.580, 0.748, 1.140), barrens (0.790,
    // 0.608, 0.930), fen (0.692, 0.888, 0.888), valley (0.468, 0.664,
    // 1.210), jungle (0.524, 0.860, 0.720), highlands (0.580, 0.720,
    // 1.252), core world (0.468, 0.440, 1.140).
    if (fl == 0u) { return vec3<f32>(0.781, 1.007, 1.535); }
    if (fl == 1u) { return vec3<f32>(1.130, 0.870, 1.330); }
    if (fl == 2u) { return vec3<f32>(0.834, 1.071, 1.071); }
    if (fl == 3u) { return vec3<f32>(0.701, 0.995, 1.812); }
    if (fl == 4u) { return vec3<f32>(0.705, 1.157, 0.968); }
    if (fl == 5u) { return vec3<f32>(0.785, 0.975, 1.695); }
    if (fl == 7u) { return vec3<f32>(0.886, 0.833, 2.158); }
    return vec3<f32>(1.0);
}
// How low the sun stands: the height a shadow's ray climbs a cell toward
// it (lower, a longer shadow). The barrens' evening sun throws rock's
// shadow about 15 cells, the jungle's high one about 6.
fn planet_rise(fl: u32) -> f32 {
    if (fl == 1u) { return 0.12; }
    if (fl == 3u || fl == 7u) { return 0.16; }
    if (fl == 2u || fl == 4u) { return 0.35; }
    return 0.22;
}
// Rock's long shadow: the ray toward the sun, `SKY_STEPS` samples
// `SKY_STEP` cells apart, darkens the ground by up to `SKY_SHADE` and
// tints it toward the sky. The short crisp shadow at rock's foot
// (`TER_CAST`) is kept; this one reaches as far as the sun is low.
const SKY_STEPS: i32 = 16;
const SKY_STEP: f32 = 0.85;
const SKY_SHADE: f32 = 0.5;
// The long shadow's soft edge, cells across, `x + y d` at `d` cells from
// what casts it: sharp at the rock's foot, softer far out, as a real
// shadow is (the mountains look's reviews, 12-12: "contact-hardening,
// sharp at the foot, 2-3 cells soft far out"). It was 1.2 of height over
// the sun's rise everywhere, a soft edge 3.4 cells across under the
// meadow's sun and 10 under the barrens' low one, so rock's shadow came
// away from its foot in a blur and the rock read as floating.
const SKY_PEN: vec2<f32> = vec2<f32>(0.5, 0.2);
// The caves (`cave_light`): the dark between lights, a crystal's pool by
// its charge (cyan, a few of its radii wide), and the warm glow of the
// slime's trail where it lies; rock's top in the dark, and how much of the
// light reaches it. The look review of #1158 (12-04): rock's top at 0.16
// all but vanished into the floor (now 0.30, so walls read above the dark
// floor, as rock stands above ground in the value order); and the trail's
// glow, gathered from six taps 5 cells round as well as its own, was a
// warm halo wider than the slime, close to the trail the owner turned
// down on 11-29 ("no trail was still best"), so it is the trail under the
// cell alone, dimmer and only where the trail is strong.
const CAVE_AMB: vec3<f32> = vec3<f32>(0.20, 0.22, 0.30);
const CAVE_GEM: vec3<f32> = vec3<f32>(0.30, 0.72, 0.85);
const CAVE_TRAIL: vec3<f32> = vec3<f32>(0.55, 0.43, 0.25);
const CAVE_ROCK: vec3<f32> = vec3<f32>(0.30, 0.32, 0.40);
const CAVE_ROCK_LIT: f32 = 0.7;

// The planet's light where `prep` works (`sky_tile`): a word a fine cell,
// in `mcell`'s fourth word (unused till then), so `shaded` gets it with
// the material's own four reads (`mat_at`, `under_sky`). Bytes: 0 rock's
// long shadow, 1 the crystals' light (caves; 0-2 as 0-255), 2 the slime
// trail's glow (caves), 3 the ground's damp (the plants' moisture, 0-1).
//
// The first build (PR #1158, 12-04) cost the 1070 0.8 to 1.2 ms a frame
// at 4K, half in `prep` and half in `base`, and a cheaper ray and read
// (fewer samples, no divisions) changed nothing measurable: the cost was
// where the work sat, not how much there was. Each whole cell's word was
// worked out by one thread in four (the cells' corners) deep in `prep`,
// where most of its state is live, so the others waited on its serial ray
// and the whole pass needed more registers; and `base` read the words
// from a buffer of their own, four more reads a pixel in its heaviest
// function. Now the whole workgroup works the tile's cells out together
// at `prep`'s start, a ray split across threads, and each pixel reads
// the light with its material.
//
// The tile's whole cells (the 16 x 16 fine cells' bilinear corners), from
// `lo` to `hi` inclusive.
fn sky_cells(wid: vec3<u32>) -> vec4<i32> {
    let kf = f32(P.fine);
    let o = vec2<f32>(f32(P.ox), f32(P.oy));
    let f0 = vec2<f32>(f32(wid.x * 16u), f32(wid.y * 16u));
    let lo = vec2<i32>(floor(o + (f0 + 0.5) / kf - 0.5));
    let hi = vec2<i32>(ceil(o + (f0 + 15.5) / kf - 0.5));
    return vec4<i32>(lo, hi);
}
// Rock's long shadow on a cell's centre `c` from samples `i0` up to (not
// including) `i1` of its ray toward the sun, `SKY_STEP` cells apart.
// Rock stands on the land (2026-12-04, the relief): its top is the land
// under it and its own height, so rock on a terrace above the cell casts
// farther. The land's own long shadow was tried and left out: each bank
// away from the sun laid a band of shadow 5 to 13 cells wide below it,
// which at zoom 3 read as dark stripes over the whole map; the banks'
// own shading reads the terraces without it.
fn sky_ray(c: vec2<f32>, i0: i32, i1: i32) -> f32 {
    let ld = normalize(LIGHT.xy);
    let rise = planet_rise(P.flora);
    let l0 = land_c(i32(floor(c.x)), i32(floor(c.y)));
    var sh = 0.0;
    var i = i0;
    loop {
        if (i >= i1) { break; }
        let d = SKY_STEP * f32(i);
        let qx = i32(floor(c.x + ld.x * d));
        let qy = i32(floor(c.y + ld.y * d));
        // Where a sample is marked far from hard terrain (`look::FAR`: none
        // within 4 cells, a square), the next three samples, at most 2.55
        // cells on, cannot meet any: skip them.
        let inside = qx >= 0 && qy >= 0 && qx < i32(P.ww) && qy < i32(P.wh);
        let g = ground[cidx(clamp(qx, 0, i32(P.ww) - 1), clamp(qy, 0, i32(P.wh) - 1))];
        if (inside && (g & 128u) != 0u) { i += 4; continue; }
        let th = byte(ter_pack(qx, qy), 1u) * TER_TALL;
        if (is_face(g)) {
            // A cliff's face casts from its rim: the land a cell on toward
            // the sun, where the face faces away from it (from its own
            // land, partway up the step, the cells' rays caught the face
            // at different heights and the shadow fell in streaks).
            let up = max(land_of(g), land_c(qx + i32(round(ld.x)), qy + i32(round(ld.y))));
            sh = max(sh, clamp((up - l0 - d * rise) / (rise * (SKY_PEN.x + SKY_PEN.y * d)), 0.0, 1.0) * (1.0 - 0.025 * f32(i)));
        } else if (th > 0.0) {
            sh = max(sh, clamp((th + land_of(g) - l0 - d * rise) / (rise * (SKY_PEN.x + SKY_PEN.y * d)), 0.0, 1.0) * (1.0 - 0.025 * f32(i)));
        }
        i += 1;
    }
    return sh;
}
// How many crystals a tile's list holds (`crowd2`, four words each).
const SKY_GEMS: u32 = 144u;
var<workgroup> sky_gn: atomic<u32>;
// This fine cell's sky word and water depth (a byte, `water_cell`),
// worked out with the whole workgroup (every thread calls it, in uniform
// control flow): the tile's whole cells' words into `crowd` (rays split
// across threads, partials in `crowd2`; in the caves the crystals near the
// tile listed in `crowd2` first) and their water depths after them, then
// this cell's bilinear over the cells' centres. `crowd` and `crowd2` are
// free again when it returns. The sky word is 0 with the planet's light
// off (`P.sky`); the water's depth is worked out on every map.
fn sky_tile(gid: vec3<u32>, wid: vec3<u32>, li: u32) -> vec2<u32> {
    let sky_on = P.sky != 0u;
    let cr = sky_cells(wid);
    let tw = cr.z - cr.x + 1;
    let nc = u32(tw * (cr.w - cr.y + 1));
    let caves = P.flora == FLORA_CAVES;
    // Rays a cell in `split` parts (no more than 256 parts in all).
    var split = 1u;
    loop {
        if (split >= 16u || 2u * split * nc > 256u) { break; }
        split *= 2u;
    }
    let per = SKY_STEPS / i32(split);
    if (li == 0u) { atomicStore(&sky_gn, 0u); }
    workgroupBarrier();
    if (!sky_on) {
        // The light off: no rays, no crystals' light.
    } else if (caves) {
        // The crystals whose light can reach the tile (`sky_word`'s own
        // test, on the tile's box), with their charge.
        let blo = vec2<f32>(cr.xy) + 0.5;
        let bhi = vec2<f32>(cr.zw) + 0.5;
        for (var k = li; k < P.n_gems; k += 256u) {
            let g = gems[k];
            let r2 = 2.0 * max(g.z, 1.0) * 4.5;
            if (g.x + r2 < blo.x || g.x - r2 > bhi.x || g.y + r2 < blo.y || g.y - r2 > bhi.y) { continue; }
            let v = cell_share(k, cidx(i32(g.x), i32(g.y)));
            if (v <= 0.0) { continue; }
            let slot = atomicAdd(&sky_gn, 1u);
            if (slot < SKY_GEMS) {
                crowd2[4u * slot] = bitcast<u32>(g.x);
                crowd2[4u * slot + 1u] = bitcast<u32>(g.y);
                crowd2[4u * slot + 2u] = bitcast<u32>(g.z);
                crowd2[4u * slot + 3u] = bitcast<u32>(v);
            }
        }
    } else {
        for (var k = li; k < split * nc; k += 256u) {
            let q = k % nc;
            let part = i32(k / nc);
            let ix = cr.x + i32(q % u32(tw));
            let iy = cr.y + i32(q / u32(tw));
            // Hard terrain's own cell is drawn as its top and never shaded.
            var sh = 0.0;
            if ((ter_pack(ix, iy) & 0xff00u) == 0u) {
                sh = sky_ray(vec2<f32>(f32(ix), f32(iy)) + 0.5, 1 + part * per, 1 + (part + 1) * per);
            }
            crowd2[k] = bitcast<u32>(sh);
        }
    }
    workgroupBarrier();
    let ng = min(atomicLoad(&sky_gn), SKY_GEMS);
    for (var q = li; q < nc; q += 256u) {
        let ix = cr.x + i32(q % u32(tw));
        let iy = cr.y + i32(q / u32(tw));
        let c = vec2<f32>(f32(ix), f32(iy)) + 0.5;
        var sh = 0.0;
        var gem = 0.0;
        var tr = 0.0;
        var damp = 0.0;
        if (!sky_on) {
        } else if (caves) {
            for (var j = 0u; j < ng; j++) {
                let g = vec4<f32>(bitcast<f32>(crowd2[4u * j]), bitcast<f32>(crowd2[4u * j + 1u]), bitcast<f32>(crowd2[4u * j + 2u]), bitcast<f32>(crowd2[4u * j + 3u]));
                let r = max(g.z, 1.0) * 4.5;
                let dv = c - g.xy;
                if (abs(dv.x) > 2.0 * r || abs(dv.y) > 2.0 * r) { continue; }
                let rv = max(g.z, 1.0) * (2.5 + 2.0 * g.w);
                gem += g.w * exp(-dot(dv, dv) / (rv * rv));
            }
            tr = smoothstep(0.05, 0.4, trail_lin(c.x, c.y));
        } else {
            for (var p = 0u; p < split; p++) { sh = max(sh, bitcast<f32>(crowd2[p * nc + q])); }
        }
        if (sky_on) { damp = clamp(plant_moist(ix, iy), 0.0, 1.0); }
        crowd[q] = pack4x8unorm(vec4<f32>(sh, min(gem * 0.5, 1.0), tr, damp));
        // The water's depth in the upper half: a tile has at most 256 whole
        // cells (16 x 16 at fine 1, 9 x 9 at fine 2; `sky_cells`), so this
        // ends by word 511 of `crowd`'s 576 (Look review of #1162).
        crowd[256u + q] = bitcast<u32>(water_cell(ix, iy));
    }
    workgroupBarrier();
    // This fine cell's word: bilinear over the whole cells' centres.
    let kf = f32(P.fine);
    let u = vec2<f32>(f32(P.ox), f32(P.oy)) + (vec2<f32>(f32(gid.x), f32(gid.y)) + 0.5) / kf - 0.5;
    let iu = vec2<i32>(floor(u));
    let t = u - floor(u);
    let x0 = clamp(iu.x - cr.x, 0, tw - 1); let x1 = clamp(iu.x + 1 - cr.x, 0, tw - 1);
    let y0 = clamp(iu.y - cr.y, 0, cr.w - cr.y) * tw; let y1 = clamp(iu.y + 1 - cr.y, 0, cr.w - cr.y) * tw;
    let a = unpack4x8unorm(crowd[u32(y0 + x0)]);
    let b = unpack4x8unorm(crowd[u32(y0 + x1)]);
    let cc = unpack4x8unorm(crowd[u32(y1 + x0)]);
    let d = unpack4x8unorm(crowd[u32(y1 + x1)]);
    let w = pack4x8unorm(mix(mix(a, b, t.x), mix(cc, d, t.x), t.y));
    let wa = bitcast<f32>(crowd[256u + u32(y0 + x0)]);
    let wb = bitcast<f32>(crowd[256u + u32(y0 + x1)]);
    let wc = bitcast<f32>(crowd[256u + u32(y1 + x0)]);
    let wd = bitcast<f32>(crowd[256u + u32(y1 + x1)]);
    let wdep = u32(clamp(mix(mix(wa, wb, t.x), mix(wc, wd, t.x), t.y), 0.0, 1.0) * 255.0 + 0.5);
    // `prep` loads its tile over these next.
    workgroupBarrier();
    return vec2<u32>(w, wdep);
}
// How deep the water of a whole cell reads, 0 at its bank to 1 well out
// (planet review 12-04, the owner: "improve the look of what we already
// have (water, River, rock)"): the share of water on rings 1.5, 3 and 5.5
// cells round, so every pond and stream deepens toward its middle, and of
// the map's deep water on the outer two, so a river's deep cells darken it
// over about five cells. Before, depth came from the deep cells alone,
// blended over one cell: a river's deep middle drew as a hard-edged black
// block in the deep cells' square outline, and ponds and streams were one
// flat dark fill. 0 off the water. Worked out once a cell in `prep`
// (`sky_tile`), into `mcell`'s third word.
const WRING: array<vec2<f32>, 8> = array<vec2<f32>, 8>(vec2<f32>(1.0, 0.0), vec2<f32>(0.707, 0.707), vec2<f32>(0.0, 1.0), vec2<f32>(-0.707, 0.707), vec2<f32>(-1.0, 0.0), vec2<f32>(-0.707, -0.707), vec2<f32>(0.0, -1.0), vec2<f32>(0.707, -0.707));
fn water_cell(ix: i32, iy: i32) -> f32 {
    if ((ground[cidx(ix, iy)] & 15u) != WET) { return 0.0; }
    let c = vec2<f32>(f32(ix), f32(iy)) + 0.5;
    var n = vec3<f32>(0.0);
    var deep = 0.0;
    for (var k = 0; k < 8; k++) {
        let r = WRING[k];
        // The middle ring turned half a step, so the rings' spokes differ.
        let rr = vec2<f32>(r.x * 0.92 - r.y * 0.38, r.x * 0.38 + r.y * 0.92);
        let q1 = c + r * 1.5; let q2 = c + rr * 3.0; let q3 = c + r * 5.5;
        let g1 = ground[cidx(i32(floor(q1.x)), i32(floor(q1.y)))];
        let g2 = ground[cidx(i32(floor(q2.x)), i32(floor(q2.y)))];
        let g3 = ground[cidx(i32(floor(q3.x)), i32(floor(q3.y)))];
        n += vec3<f32>(select(0.0, 1.0, (g1 & 15u) == WET), select(0.0, 1.0, (g2 & 15u) == WET), select(0.0, 1.0, (g3 & 15u) == WET));
        deep += select(0.0, 1.0, (g2 & 15u) == WET && ((g2 >> 4u) & 7u) == SOIL_DEEP) + select(0.0, 1.0, (g3 & 15u) == WET && ((g3 >> 4u) & 7u) == SOIL_DEEP);
    }
    let shore = smoothstep(0.0, 1.0, dot(n, vec3<f32>(0.3, 0.35, 0.35)) / 8.0);
    return clamp(max(0.85 * shore * shore, deep / 16.0), 0.0, 1.0);
}
// **The ripples** (12-04, Scott: "when the solider move through it should
// disturb water and rivers"): a wave field on the water, a height a world
// cell, stepped once a frame over the shown cells and a rim (`ripple`,
// leapfrog: each step writes the new height over the step before's, in
// the other half), with the dry cells held at 0 so the waves stop at the
// bank. What pushes it is the simulation's own: the slime's body presses
// the water down where it lies (the look's thickness), and each soldier in
// the water where it stands (`ripple_stamp`), so walking or the slime's
// edge advancing through water sends rings out from the way it moves, and
// standing still leaves the water calm. It is drawn as the slope of the
// field under the light (`ripple_light`).
// How long the ripples last (seconds to a 1/e), how deep the slime and a
// soldier press the water, and how firmly (a share a step).
const RIPPLE_TAU: f32 = 1.1;
const RIPPLE_SLIME: f32 = 0.6;
const RIPPLE_SLIME_GRIP: f32 = 0.35;
const RIPPLE_WADE: f32 = 1.0;
const RIPPLE_WADE_GRIP: f32 = 0.5;
const RIPPLE_BOB: f32 = 1.5;
const RIPPLE_BOB_DEPTH: f32 = 0.45;
const RIPPLE_RIM: i32 = 12;
fn ripple_cells() -> u32 { return P.ww * P.wh; }
// The height of cell (ix, iy) in half `h` (0 off the map).
fn ripple_h(h: u32, ix: i32, iy: i32) -> f32 {
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return 0.0; }
    return ripple_words[h * ripple_cells() + u32(iy) * P.ww + u32(ix)];
}
// A step: the dispatch's z count names the half written (1 the first, 2
// the second), so the one pass serves both without a second uniform.
@compute @workgroup_size(16, 16)
fn ripple(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(workgroup_id) wid: vec3<u32>, @builtin(num_workgroups) nw: vec3<u32>) {
    if (wid.z + 1u != nw.z) { return; }
    let dst = nw.z - 1u;
    let src = 1u - dst;
    let ix = P.ox - RIPPLE_RIM + i32(gid.x);
    let iy = P.oy - RIPPLE_RIM + i32(gid.y);
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return; }
    let i = u32(iy) * P.ww + u32(ix);
    let n = ripple_cells();
    if ((ground[i] & 15u) != WET) { ripple_words[dst * n + i] = 0.0; return; }
    let h = ripple_words[src * n + i];
    let hp = ripple_words[dst * n + i];
    let lap = ripple_h(src, ix - 1, iy) + ripple_h(src, ix + 1, iy) + ripple_h(src, ix, iy - 1) + ripple_h(src, ix, iy + 1) - 4.0 * h;
    let dt = sqrt(P.ripple_c2) / 9.0;
    let keep = exp(-dt / RIPPLE_TAU);
    var hn = h + (h - hp) * keep + P.ripple_c2 * lap;
    // The slime's body presses it down where it lies.
    let th = byte(look[i], 0u);
    hn = mix(hn, -RIPPLE_SLIME * th, RIPPLE_SLIME_GRIP * th);
    ripple_words[dst * n + i] = clamp(hn, -3.0, 3.0);
}
// Each soldier in water presses it down over a disc of its radius (25
// threads a soldier, 5 x 5 cells round it), after the step, into the half
// the step wrote.
@compute @workgroup_size(64)
fn ripple_stamp(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(workgroup_id) wid: vec3<u32>, @builtin(num_workgroups) nw: vec3<u32>) {
    if (wid.z + 1u != nw.z) { return; }
    let dst = nw.z - 1u;
    let k = gid.x / 25u;
    if (k >= (P.ripple & 0xffffu)) { return; }
    let o = i32(gid.x % 25u);
    let n = ripple_cells();
    let b = 2u * n + 4u * k;
    let at = vec2<f32>(ripple_words[b], ripple_words[b + 1u]);
    let r = ripple_words[b + 2u];
    let ix = i32(floor(at.x)) + o % 5 - 2;
    let iy = i32(floor(at.y)) + o / 5 - 2;
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return; }
    let i = u32(iy) * P.ww + u32(ix);
    if ((ground[i] & 15u) != WET) { return; }
    let d = length(vec2<f32>(f32(ix), f32(iy)) + 0.5 - at);
    let f = 1.0 - smoothstep(r * 0.4, r + 0.6, d);
    if (f <= 0.0) { return; }
    // Legs in the water bob it about `RIPPLE_BOB` times a second, each
    // soldier at its own phase, so one standing or walking sends out rings.
    let bob = 1.0 + RIPPLE_BOB_DEPTH * sin(6.2831853 * (RIPPLE_BOB * P.water_t + 0.37 * f32(k)));
    ripple_words[dst * n + i] = mix(ripple_words[dst * n + i], -RIPPLE_WADE * bob, RIPPLE_WADE_GRIP * f);
}
// The ripples' slope at a world point (x, y) and height (z): each cell's
// slope by central differences, bilinear over the four cells' middles
// round it, so the light runs smooth across cells. Zero with the ripples
// off; four reads where the water is calm.
fn ripple_at(x: f32, y: f32) -> vec3<f32> {
    if (((P.ripple >> 17u) & 1u) == 0u) { return vec3<f32>(0.0); }
    let h = (P.ripple >> 16u) & 1u;
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let tx = ux - floor(ux); let ty = uy - floor(uy);
    let a = ripple_h(h, ix, iy); let b = ripple_h(h, ix + 1, iy);
    let c = ripple_h(h, ix, iy + 1); let d = ripple_h(h, ix + 1, iy + 1);
    let near = vec4<f32>(ripple_h(h, ix - 1, iy), ripple_h(h, ix + 2, iy), ripple_h(h, ix - 1, iy + 1), ripple_h(h, ix + 2, iy + 1));
    let far = vec4<f32>(ripple_h(h, ix, iy - 1), ripple_h(h, ix + 1, iy - 1), ripple_h(h, ix, iy + 2), ripple_h(h, ix + 1, iy + 2));
    if (abs(a) + abs(b) + abs(c) + abs(d) + abs(near.x) + abs(near.y) + abs(far.x) + abs(far.z) < 0.004) { return vec3<f32>(0.0); }
    let ga = 0.5 * vec2<f32>(b - near.x, c - far.x);
    let gb = 0.5 * vec2<f32>(near.y - a, d - far.y);
    let gc = 0.5 * vec2<f32>(d - near.z, far.z - a);
    let gd = 0.5 * vec2<f32>(near.w - c, far.w - b);
    let g = mix(mix(ga, gb, tx), mix(gc, gd, tx), ty);
    return vec3<f32>(g, mix(mix(a, b, tx), mix(c, d, tx), ty));
}
// The ripples' light on the water: the slope toward the key light lit by
// the sky, the slope away darker, and the sun on the steepest lit faces.
const RIPPLE_SHADE: f32 = 220.0;
const RIPPLE_GLINT: f32 = 40.0;
fn ripple_light(r: vec3<f32>, sky: vec3<f32>, sun: vec3<f32>) -> vec3<f32> {
    let s = dot(-r.xy, normalize(LIGHT.xy));
    let lit = clamp(s, -0.2, 0.2);
    return sky * RIPPLE_SHADE * select(lit, 0.35 * lit, lit < 0.0) + sun * RIPPLE_GLINT * smoothstep(0.05, 0.18, s);
}

// **The river's current** (12-04, Scott: "could water be moving? (in a
// river)"): the way and speed `look::river_flow` worked out once a map
// from the water's shape, in a water cell's ground byte 2 (5 bits the way
// in 32nds of a turn, 3 the speed in sevenths), in cells a second; 0 on
// still water and off it. Drawn, not simulated: it bends the 11-09 "no
// drawn-only effects" ruling at Scott's ask.
const FLOW_FULL: f32 = 2.6;
fn flow_cell(ix: i32, iy: i32) -> vec2<f32> {
    let g = ground[cidx(clamp(ix, 0, i32(P.ww) - 1), clamp(iy, 0, i32(P.wh) - 1))];
    if ((g & 15u) != WET) { return vec2<f32>(0.0); }
    let b = (g >> 16u) & 255u;
    let a = f32(b & 31u) * (6.2831853 / 32.0);
    return vec2<f32>(cos(a), sin(a)) * (f32(b >> 5u) * (FLOW_FULL / 7.0));
}
// The current at a world point, bilinear over the cells' middles (the bank's
// dry cells count as still, so it slows toward the bank).
fn flow_at(x: f32, y: f32) -> vec2<f32> {
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let tx = ux - floor(ux); let ty = uy - floor(uy);
    return mix(mix(flow_cell(ix, iy), flow_cell(ix + 1, iy), tx), mix(flow_cell(ix, iy + 1), flow_cell(ix + 1, iy + 1), tx), ty);
}
// The wind on still water, cells a second, and how long each of the
// surface's two layers runs before it fades out and starts again (an hour
// holds a whole number of them: `water_t` wraps there).
// The sun's glint on the ripples' crests and the bank's foam (its
// strength and colour), `soil_detail`'s water.
// The sun's glints on the crests: 0 since 12-12 (Scott, twice: "too
// shimmery", then "writhing and flashing"); each glint is a short piece of
// a crest's top that winks on and off as the two layers cross-fade, so at
// any strength they read as flashing.
const WATER_GLINT: f32 = 0.0;
const WATER_FOAM: f32 = 0.7;
const WATER_FOAM_RGB: vec3<f32> = vec3<f32>(78.0, 92.0, 94.0);
const WATER_WIND: vec2<f32> = vec2<f32>(0.11, -0.06);
const FLOW_CYCLE: f32 = 6.0;
// The drawn current's share of `flow_cell`'s speed. Calmed 12-11 (Scott,
// 07:13Z: "water seems to be too shimmery or waving too fast"): at the
// full speed, the wind at (0.22, -0.12) and a cycle of 2.4 s the surface
// raced and its two layers swapped every 1.2 s, a pulse you could see;
// the wind, the cycle and the speed went to a half, 6 s and a half, and the
// glints to about half. The fish still drift at the game's own speed.
const FLOW_SHOW: f32 = 0.5;
// The surface at a point, carried by current `v` (cells a second) and the
// wind: the slow swell (0-1) and, with `ripples`, the wind ripples' crests
// (0-1). The flow-map way of moving a picture along a current that bends:
// two layers of the one pattern, each slid along the current for a cycle
// from where it starts and faded in and out so that each starts again
// unseen while the other is at full, half a cycle apart; the sum is
// scaled back to one layer's contrast. (A pattern slid by the time alone
// smears out where the current bends or slows at a bank.)
fn water_layer(q: vec2<f32>, ripples: bool, bank: bool) -> vec4<f32> {
    let swell = vnoise(vec2<f32>(0.8 * q.x - 0.6 * q.y, 0.6 * q.x + 0.8 * q.y) / 7.0 + 9.0);
    var crest = 0.0;
    var glint = 0.0;
    if (ripples) {
        let u = (0.45 * q.x + 0.89 * q.y) * 3.4 + 6.9 * vnoise(q * 0.35 + 4.0);
        let band = pow(0.5 + 0.5 * sin(u), 5.0);
        crest = band * smoothstep(0.35, 0.75, vnoise(q * 0.55 + 21.0));
        // The sun catches a crest's top in short pieces, not along it.
        glint = smoothstep(0.6, 0.98, band) * smoothstep(0.62, 0.85, vnoise(q * 1.9 + 5.0));
    }
    // The foam's flecks by the bank: a finer noise, two octaves.
    var foam = 0.0;
    if (bank) { foam = 0.65 * vnoise(q * 1.1 + 51.0) + 0.35 * vnoise(q * 2.3 + 77.0); }
    return vec4<f32>(swell, crest, foam, glint);
}
// The surface: x the swell, y the ripples' crests, z the bank's foam noise
// (with `bank`), w the sun's glints on the crests.
fn water_surface(p: vec2<f32>, flow: vec2<f32>, ripples: bool, bank: bool) -> vec4<f32> {
    let v = flow * FLOW_SHOW + WATER_WIND;
    let ph = fract(P.water_t / FLOW_CYCLE);
    let ph1 = fract(ph + 0.5);
    let w0 = 1.0 - abs(2.0 * ph - 1.0);
    let w1 = 1.0 - w0;
    let a = water_layer(p - v * (ph * FLOW_CYCLE), ripples, bank);
    let b = water_layer(p - v * (ph1 * FLOW_CYCLE) + vec2<f32>(23.7, 41.3), ripples, bank);
    let n = inverseSqrt(w0 * w0 + w1 * w1);
    let sw = clamp(vec4<f32>(0.5) + (w0 * (a - vec4<f32>(0.5)) + w1 * (b - vec4<f32>(0.5))) * n, vec4<f32>(0.0), vec4<f32>(1.0));
    let peaks = min((w0 * vec2<f32>(a.y, a.w) + w1 * vec2<f32>(b.y, b.w)) * n, vec2<f32>(1.0));
    return vec4<f32>(sw.x, peaks.x, sw.z, peaks.y);
}
// The water's depth at a world point (`water_cell`), bilinear over the
// fine cells.
fn water_depth_at(x: f32, y: f32) -> f32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    let tx = f.x - floor(f.x); let ty = f.y - floor(f.y);
    let a = f32((mcell[ridx(ix, iy)].z >> 16u) & 255u);
    let b = f32((mcell[ridx(ix + 1, iy)].z >> 16u) & 255u);
    let c = f32((mcell[ridx(ix, iy + 1)].z >> 16u) & 255u);
    let d = f32((mcell[ridx(ix + 1, iy + 1)].z >> 16u) & 255u);
    return mix(mix(a, b, tx), mix(c, d, tx), ty) / 255.0;
}
// The two bytes of the sky word a pixel uses, bilinear over the four fine
// cells round it, packed: rock's long shadow and the ground's damp under a
// sun, the crystals' light and the trail's glow in the caves (which have
// no sun and no damp drawn). The first cut blended all four bytes, packed
// them and unpacked them again in `shaded`: with the light's colours
// divided by their luma per pixel, the light cost the 1070's `base` pass
// 0.43 to 0.46 ms at 4K on every planet (Engine, 12-04).
fn sky_pair(pa: u32, pb: u32, pc: u32, pd: u32, tx: f32, ty: f32) -> u32 {
    let caves = P.flora == FLORA_CAVES;
    let s0 = select(0u, 8u, caves);
    let s1 = select(24u, 16u, caves);
    let a = vec2<f32>(f32(extractBits(pa, s0, 8u)), f32(extractBits(pa, s1, 8u)));
    let b = vec2<f32>(f32(extractBits(pb, s0, 8u)), f32(extractBits(pb, s1, 8u)));
    let c = vec2<f32>(f32(extractBits(pc, s0, 8u)), f32(extractBits(pc, s1, 8u)));
    let d = vec2<f32>(f32(extractBits(pd, s0, 8u)), f32(extractBits(pd, s1, 8u)));
    return pack2x16unorm(mix(mix(a, b, tx), mix(c, d, tx), ty) * (1.0 / 255.0));
}
// `sky_pair`'s word at a world point (`mat_at` makes it with the
// material's own reads).
fn sky_at(x: f32, y: f32) -> u32 {
    let f = fpos(x, y);
    let ix = i32(floor(f.x)); let iy = i32(floor(f.y));
    return sky_pair(mcell[ridx(ix, iy)].w, mcell[ridx(ix + 1, iy)].w, mcell[ridx(ix, iy + 1)].w, mcell[ridx(ix + 1, iy + 1)].w, f.x - floor(f.x), f.y - floor(f.y));
}
// The caves' light from `sky_pair`'s word there, in units of full light
// (the crystals' byte holds 0-2 as 0-255).
fn cave_light(w: u32) -> vec3<f32> {
    let s = unpack2x16unorm(w);
    return CAVE_GEM * (2.0 * s.x) + CAVE_TRAIL * s.y;
}
// Rock's top in the caves: dark, lit by the crystals and the slime near it
// (`w` `sky_pair`'s word there).
fn cave_rock(top: vec3<f32>, w: u32) -> vec3<f32> {
    return top * (CAVE_ROCK + CAVE_ROCK_LIT * cave_light(w));
}
fn caves_lit() -> bool { return P.sky != 0u && P.flora == FLORA_CAVES; }

fn shaded(x: f32, y: f32, e: f32) -> vec3<f32> {
    var m = mat_at(x, y);
    under_body = m.body;
    under_lump = m.lump;
    speck_gem = 1.0;
    // No wound is drawn (owner, 2026-11-12 04:38Z, on a blind A/B of the
    // old ember burn and a char where walkers died: "Neither. Both of
    // those look like stamps. Placed on the slime that fade"). A hit shows
    // as what it is: the hole in the body (`body`, the living walkers),
    // open until walkers flow back. The engine still keeps the wound byte
    // (`cut`, `set_hits`); a lasting hole is a rule (Larder thread) that
    // will come with its own field.
    // The slope from samples 2e apart (e: 0.75 / `fine` cells): the
    // B-spline's own slope showed the walkers' one-a-cell lattice as a fine
    // plaid in the dense body (2026-11-14); the wider difference smooths it.
    // A crystal's own faces are worked out in its block below.
    let hc0 = cells_height(x, y);
    // The soil's own material where the ground is bare (the mould's film,
    // thickness by the inverse of the height curve, covers it).
    let th_here = film_th(x, y);
    // Under any slime the ground's own detail (clay cracks, ripples, the
    // plants' crowns, char) goes fully under, gone by the thin film's
    // middle (th 0.05), so only the slime's texture reads where it lies
    // (art lead 11-15, planet review #8: cracks and crowns showed through
    // the film). Before, `exp(-30 th)` left 40% of it at th 0.03, and the
    // plants took the per-fine-cell `vis` alone, 1 under any thin film.
    let under = 1.0 - smoothstep(0.004, 0.05, th_here);
    // Scree at the rock's foot (`scree_over`), on the bare soil only: the
    // soil's own detail (plates, cracks, ripples) fades under it, as under
    // the film, so the gravel covers the ground rather than tinting it.
    let scr = scree_at(x, y) * under * m.vis;
    let sd = soil_detail(x, y, exp(-30.0 * th_here) * under * m.vis * (1.0 - 0.9 * smoothstep(0.0, 0.6, scr)));
    m.albedo = (m.albedo + sd.yzw) * sd.x;
    if (scr > 0.004) { m.albedo = scree_over(m.albedo, x, y, scr); }
    // The barrens' trait (Look C, 2026-11-20): the slime's trail scuffs the
    // dust, so the lanes its threads run along stay on the bare ground as
    // pale worn tracks with the hardpan's seams rubbed out, fading as the
    // trail does. Only on bare land: under the film it is the slime's.
    // The fen's (the same day): the trail leaves the mud wet and slick,
    // darker, with the key light caught in pin glints along it, as a
    // snail's track shines.
    if ((P.flora == 1u || P.flora == 2u) && under * m.vis > 0.01) {
        let tr = trail_lin(x, y);
        if (tr > DUST_TRAIL.x && (ground[cidx(i32(floor(x)), i32(floor(y)))] & 15u) != WET) {
            let k = smoothstep(DUST_TRAIL.x, DUST_TRAIL.y, tr) * under * m.vis;
            if (P.flora == 1u) {
                let flat = m.albedo / max(sd.x, 0.5);
                let grain = 1.0 + 0.06 * (vnoise(vec2<f32>(x, y) * 2.9 + 31.0) - 0.5) * 2.0 * smoothstep(5.0, 9.0, P.look_zoom);
                m.albedo = mix(m.albedo, flat * DUST_LIFT * grain, DUST * k);
            } else {
                let q = vec2<f32>(0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y);
                let glint = smoothstep(0.86, 0.96, vnoise(q * 3.7 + 51.0)) * smoothstep(4.0, 8.0, P.look_zoom);
                m.albedo = m.albedo * (1.0 - SLICK_DARK * k) + (SLICK_SHEEN + SLICK_GLINT * glint) * k;
            }
        }
    }
    // Planets 4 to 8's traits (Look C, 11-24): each biome shows the slime's
    // trail on its bare land in its own way, as the barrens' dust and the
    // fen's slick do, all from `trail_lin` and fading as the trail does.
    // The valley's rivers carry a scum of it in floating flecks; the
    // jungle's undergrowth wilts yellow along it (in the plants, below);
    // the highlands' gravel has the gaps between its stones filled with the
    // slime's dried residue, so the stones stand outlined in amber; the
    // caves' floor holds a phosphor in pin points where it lies; the core
    // world's purple plants light up along it (below), the slime's home
    // feeding its flora. Tried the same day: the gravel polished (a lift of
    // 0.12 and pin glints of the key light), unseen at zoom 6; the caves'
    // phosphor as a wash under the pins, which ringed the body in a green
    // halo, the kind the sheets and cords had just lost.
    var trk = 0.0;
    if (P.flora >= 3u && under * m.vis > 0.01) {
        let tr = trail_lin(x, y);
        if (tr > DUST_TRAIL.x) {
            // The water's share, bilinear (a per-cell test stepped the
            // scum's edge at the deep pool's cells), so a trait fades out
            // over a cell at the waterline rather than stopping on a stair.
            let w = water_share(x, y).x;
            trk = smoothstep(DUST_TRAIL.x, DUST_TRAIL.y, tr) * under * m.vis;
            let zf = smoothstep(4.0, 8.0, P.look_zoom);
            if (P.flora == 3u) {
                let fl = smoothstep(0.55, 0.75, vnoise(vec2<f32>(x, y) * 1.7 + 7.0));
                m.albedo = mix(m.albedo, SCUM_RGB, SCUM * trk * w * mix(0.5, fl, zf));
            } else if (P.flora == 5u) {
                let gm = gravel(vec2<f32>(0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y)).y * smoothstep(3.0, 5.0, P.look_zoom);
                m.albedo = mix(m.albedo, GRAVEL_FILL, GRAVEL_FILL_K * trk * gm * (1.0 - w));
            } else if (P.flora == 6u) {
                let pin = smoothstep(0.82, 0.92, vnoise(vec2<f32>(x, y) * 2.9 + 17.0));
                m.glow += CAVE_GLOW * trk * pin * (1.0 - w);
            }
            if (P.flora != 3u) { trk *= 1.0 - w; }
        }
    }
    // Burnt ground, then the plants, at this pixel and under the slime
    // (`vis`): one B-spline of the plant fields (`plant_px`), which the
    // fire below shares.
    let pp = plant_px(x, y);
    var pl: PlantLayer;
    pl.rgb = vec3<f32>(0.0); pl.cover = 0.0;
    pl.fl = vec3<f32>(0.0); pl.fc = 0.0; pl.fw = 0.0; pl.dark = 1.0;
    // How much of the bare ground (and so of its plants) shows here.
    let gv = m.vis * under;
    // The water's share here (read with the plants; the flowers too).
    var ws = vec2<f32>(0.0);
    if (P.plant_at != 0u) {
        // Char: near-black grey with a crisp edge (a narrow rise of the
        // per-pixel char, a few pixels at zoom 24), a little ash grain.
        // Over water the plants thin out so the water shows between
        // them, and none lie over deep water (whole-game review, 11-15:
        // the rivers vanished under reeds within two minutes, the reeds
        // spreading over the shallows and the plants' spline bleeding
        // over the narrow deep channel). Only the look: the reeds still
        // grow there, and burn.
        // Zoomed out, where the crowns fade to their flat mean cover, that
        // cover is veiled over water too (the shallows read green at zoom
        // 4 with the thinning alone).
        // The crowns only where they can show: on ground the slime leaves
        // bare (`gv`), or burning (their flames light the slime over
        // them too). Under the body they were worked out and then
        // weighted by a `gv` of 0: on the 1070 the plants were the base
        // pass's dearest part, 1.04 of its 3.42 ms on planet 3
        // (`Reports/view-cost-2026-11-21`).
        var dp = pp.d;
        let hot = pp.heat > 0.002;
        if (gv > 0.001 || hot) {
            if (dot(dp, vec4<f32>(1.0)) > 0.003) {
                ws = water_share(x, y);
                dp *= (1.0 - WATER_THIN * ws.x) * (1.0 - smoothstep(0.25, 0.6, ws.y));
            }
            pl = plant_layer(x, y, dp, hot);
            let tot = max(dot(pp.d, vec4<f32>(1.0)), 1e-4);
            let yf = clamp(pp.young / tot, 0.0, 1.0);
            if (yf > 0.0) { pl.rgb *= mix(vec3<f32>(1.0), YOUNG_TINT, yf); }
        }
        if (P.flora == 4u && trk > 0.0) { pl.rgb = mix(pl.rgb, vec3<f32>(dot(pl.rgb, vec3<f32>(0.3, 0.55, 0.15))) * WILT_RGB, WILT * trk); }
        if (P.flora == 7u && trk > 0.0) { m.glow += CORE_FLORA_GLOW * pl.cover * gv * trk; }
        if (ws.x > 0.0) {
            let far = 1.0 - clamp(pl.fw / max(pl.cover, 1e-3), 0.0, 1.0);
            let veil = 1.0 - WATER_VEIL * ws.x * far;
            pl.rgb *= veil; pl.cover *= veil;
        }
        let pv = pl.cover * gv;
        m.albedo = m.albedo * (1.0 - pv) * mix(1.0, pl.dark, gv) + pl.rgb * gv;
        m.gloss *= 1.0 - pv;
        // Over the plants too: what is left of a burnt stand is stubble.
        let ch = smoothstep(0.06, 0.3, pp.char) * (0.85 + 0.15 * smoothstep(0.3, 0.8, pp.char));
        // Black char with pale ash in streaks where the stalks lay and
        // burnt down (12-05: a flat dark smudge before).
        let aq = vec2<f32>(x * 0.94 + y * 0.34, y * 0.94 - x * 0.34);
        let streak = smoothstep(0.62, 0.8, vnoise(aq * vec2<f32>(3.4, 0.8) + 11.0)) * smoothstep(0.35, 0.7, vnoise(vec2<f32>(x, y) * 0.45 + 5.0));
        let ash = mix(CHAR_RGB * (0.85 + 0.3 * vnoise(vec2<f32>(x, y) * 2.3)), BURN_ASH_RGB * (0.8 + 0.3 * vnoise(aq * 6.0)), 0.75 * streak);
        m.albedo = mix(m.albedo, ash * (0.8 + 0.4 * (pl.rgb / max(pl.cover, 0.01)).g / 60.0 * pv), ch * gv);
    }
    // The trees over the plants, under the slime (`tree_px`): their dark
    // ring and shadows on the ground, their crowns and a burning crown's
    // light. The shadow joins the light's below, so it takes the sky.
    var tree_sh = 0.0;
    var crown = vec4<f32>(0.0);
    var crown_glow = vec3<f32>(0.0);
    var crown_sh = 0.0;
    // Read under the slime too (until 12-04 pm only where ground showed,
    // `gv`), for the crowns laid over it at the end.
    if (P.plant_at != 0u) {
        // Worked out by the `trees` pass before this one (12-05).
        let tp = tree_cached();
        crown_sh = tp.sh;
        crown = vec4<f32>(tp.rgb, tp.cover);
        crown_glow = tp.glow;
        // The ground layer (team C, 12-05): a wood's floor where the
        // trees stand, wildflowers in the open grass; under the slime none.
        if (gv > 0.001 && pl.fc < 0.5) {
            let wf = wood_floor(x, y, tp.fl);
            if (wf.w > 0.0) { m.albedo = mix(m.albedo, wf.rgb, wf.w * gv); }
            let fw = flowers_at(x, y, pp.d.x * (1.0 - smoothstep(0.25, 0.6, ws.y)), 1.0 - smoothstep(0.3, 0.9, tp.fl), clamp(pp.young / max(pp.d.x, 1e-4), 0.0, 1.0));
            if (fw.w > 0.0) { m.albedo = mix(m.albedo, fw.rgb, fw.w * gv); }
        }
        if (gv > 0.001 && (tp.cover > 0.0 || tp.sh > 0.0 || tp.ao > 0.0)) {
            m.albedo *= 1.0 - tp.ao * (1.0 - tp.cover) * gv;
            m.albedo = m.albedo * (1.0 - tp.cover * gv) + tp.rgb * gv;
            m.gloss *= 1.0 - tp.cover * gv;
            m.glow += tp.glow * gv;
            // On the ground only, never over a crown (the owner 12-04
            // 17:29Z: shadows "placed on top of the tree"; it was 0.75 of
            // it off under a crown, then 0.45 for look A).
            tree_sh = tp.sh * gv * (1.0 - tp.cover);
        }
    }
    // The crust over the bare ground and its plants, under the slime.
    m.albedo = crust_over(m.albedo, x, y, m.vis * under);
    let h = max(hc0, gem_height(x, y));
    // Where the living goo lies (11-28; not the old looks 8 and 9), its
    // softer light: below.
    let goo = smoothstep(0.005, 0.04, th_here) * select(1.0, 0.0, P.slime_look == 8u || P.slime_look == 9u);
    // Forward differences: three B-spline samples, not five. Over the
    // goo, over 1.6 steps, so the light reads its broad swell and not each
    // walker's ripple; the slope is still per step (`/ e` below). Central
    // differences over the same span looked the same and cost two more
    // samples a pixel.
    let gstep = 1.0 + 0.6 * goo;
    let dx = (cells_height(x + gstep * e, y) - hc0) / gstep;
    let dy = (cells_height(x, y + gstep * e) - hc0) / gstep;
    // The slope capped at 0.7 (2026-11-14, owner: lone walkers looked
    // dim). The sharp count makes a lone walker a bump some 3 cells tall
    // and a cell wide; its flank away from the light shaded to the floor,
    // so explorers on bare ground read as black dots. Capped, the far
    // flank stays at about 0.4 of the light and a vein still has a lit and
    // a shaded side.
    var g = vec2<f32>(dx, dy) / e;
    let gl = length(g);
    if (gl > 0.7) { g *= 0.7 / gl; }
    let n = normalize(vec3<f32>(-g.x, -g.y, 1.0));
    // A crystal stands as a pyramid on its footprint (height from its
    // depth inside it), so a hexagonal crystal has six flat faces. An
    // earlier version turned each slope to the nearest sixth to fake faces
    // on round crystals; the hexagon footprint made that unneeded.
    let l = normalize(LIGHT);
    // The goo's gain is 0.55 (was 1.25 everywhere): at 1.25 any ripple
    // in its height was drawn as hammered, embossed metal (the layer
    // audit, 11-28), the opposite of a soft wet body. The ground, rock and
    // crystals keep theirs.
    var shade = 1.0 + mix(1.25, 0.55, goo) * (dot(n, l) - l.z);
    // A short cast shadow: something taller toward the light.
    // (Bilinear: the shadow is soft anyway, and it saves a B-spline.)
    let tx = x + l.x * 3.0; let ty = y + l.y * 3.0;
    let toward = cells_height_lin(tx, ty);
    // Over the goo the shadow takes 0.15 of the light (11-29, was 0.35):
    // the softer edge.
    shade *= 1.0 - mix(0.35, 0.15, goo) * clamp((toward - h - 0.3) * 0.5, 0.0, 1.0);
    // A crystal's own cast shadow (Look C, 2026-11-20: crystals stood on
    // the ground with no shadow at play zoom and read pasted on; the
    // short sample above caught only a sliver past their far faces, 35%
    // dark on ground already near black). Its hexagon swept away from
    // the light by `GEM_CAST` of its radius (at most 8 cells,
    // the search's reach) times its height share (so a spent
    // husk casts next to none), on the slime as on the ground, soft over a pixel at the crystal's foot
    // and wider toward the shadow's end, and lighter there. Not from the
    // pyramid's own heights: its faces slope about as the sun's line, so
    // that shadow was a sliver a cell wide.
    let ld = normalize(l.xy);
    var gem_shade = 0.0;
    var gk = 0u;
    for (var si = 0; si < 4 && gk == 0u; si++) {
        let sd = 1.5 + 2.0 * f32(si);
        gk = gem_near(x + ld.x * sd, y + ld.y * sd);
    }
    // Not on the crystal's own faces, where the film lies on them and is
    // shaded by the face (first cut: the film over a crystal's lit rim
    // went dark in cell-sized steps).
    if (gk > 0u && gem_in(gk - 1u, x, y).x <= 0.0) {
        let k = gk - 1u;
        let cc = gems[k].xy;
        let vc = cell_share(k, cidx(i32(cc.x), i32(cc.y)));
        let reach = min(GEM_CAST * gems[k].z, 8.0) * gem_tall(vc);
        var gsh = 0.0;
        for (var si = 0; si <= 8; si++) {
            let t = reach * f32(si) / 8.0;
            // A spent husk's shadow follows its crumbled rim (`gem_crumb`).
            let sx = x + ld.x * t; let sy = y + ld.y * t;
            let gd = gem_in(k, sx, sy).x - select(0.0, gem_crumb(k, sx, sy, vc), vc < 0.5);
            let soft = 0.5 / P.zoom + 0.25 * t;
            gsh = max(gsh, smoothstep(-soft, soft, gd) * (1.0 - 0.45 * t / max(reach, 1.0)));
        }
        gem_shade = GEM_SHADOW * gsh;
    }
    // A mini-boss in the air casts its shadow (`lump_cast`), on everything
    // but itself: its body is up above where the shadow falls.
    let air_sh = lump_cast(x, y) * (1.0 - clamp(m.lump, 0.0, 1.0));
    gem_shade = 1.0 - (1.0 - gem_shade) * (1.0 - air_sh);
    let half_v = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
    // A wet sheet: the glossier (thicker) the mould, the tighter and
    // brighter its highlight, so a raised vein carries a sharp white glint
    // along its lit flank and a thin film only a faint sheen.
    // The highlight takes its normal from the height sampled wider than
    // the shading's (bilinear, four cheap samples) and a broad lobe (art director,
    // 11-14 08:15Z: at the fine slope and exponent 16-80 the dense body
    // glittered like crumpled gold foil): wet sheens along the veins, not
    // one glint a walker clump.
    // The spacing is some 9 screen pixels (1.5 cells at zoom 6, 0.75 at
    // 12): a fixed 1.5 cells made zoom 12 read soft again.
    // 11-28 (Look B, "the slime up close"): 6 pixels and an exponent of
    // 22 + 46 x the gloss (was 9 and 14 + 30), with the fed swell, so the
    // sheen sits tighter on the body's crinkle at zoom 12 without going
    // back to the 11-14 foil.
    // Living goo (11-28): over the goo 9 pixels again, at least 0.8
    // cells, so the sheen is one broad wet highlight across a bead or a
    // swell of the body, as on a drop of liquid, and the same on both; at 6
    // pixels each walker's ripple caught its own glint.
    let so = clamp(mix(6.0, 9.0, goo) / P.zoom, mix(0.4, 0.8, goo), mix(1.5, 2.5, goo));
    // From the mould's own height (`hm`): the sheen is the wet film's and
    // the water's, which is flat. Taken from the whole height, a reed bed's
    // slope down into the water caught the highlight on the water's gloss,
    // a pale blurred band a cell wide along every bank (11-14).
    let sx = film_h(x + so, y) - film_h(x - so, y);
    let sy = film_h(x, y + so) - film_h(x, y - so);
    let ns = normalize(vec3<f32>(-sx / (2.0 * so), -sy / (2.0 * so), 1.0));
    var spec = mix(1.0, 0.9, goo) * pow(max(dot(ns, half_v), 0.0), 22.0 + 46.0 * m.gloss) * m.gloss * (0.6 + 0.9 * m.gloss);
    // The old looks' highlights, off the fine slope as they were: paint's
    // one soft lobe, foil's tight glints (11-21, the slime viewer).
    if (P.slime_look == 8u) {
        spec = pow(max(dot(n, half_v), 0.0), 28.0) * m.gloss * 0.7;
    } else if (P.slime_look == 9u) {
        spec = pow(max(dot(n, half_v), 0.0), 16.0 + 64.0 * m.gloss) * m.gloss * (0.5 + 0.9 * m.gloss);
    }
    // The thin film's shaded flank keeps most of its light (rule 2: the
    // film from 80; the planet review 11-15 measured its 10th percentile
    // at 65-80 on slime-coloured pixels, the far flank of the frontier's
    // veins, which fell to 0.4 of the light). Thick veins keep their full
    // relief.
    // Over the goo (11-28) the floor falls only to 0.45 of the light, and
    // from th 0.25 to 0.8: it fell to 0.15 by th 0.6, just the band where
    // the body's edge rises, so its far flank went near black, the dark
    // half of the embossed rim (the layer audit).
    let thin_floor = 0.15 + 0.7 * smoothstep(0.005, 0.04, th_here) * mix(1.0 - smoothstep(0.25, 0.6, th_here), 1.0 - 0.47 * smoothstep(0.25, 0.8, th_here), goo);
    // The slime biting a soldier (`bite_share`) in its own colour.
    if (th_here > SLIME_ON_TH.x) {
        let bs = bite_share(x, y) * smoothstep(SLIME_ON_TH.x, SLIME_ON_TH.y, th_here);
        if (bs > 0.0) {
            m.albedo = mix(m.albedo, BITE_SLIME, bs);
            m.glow = mix(m.glow, BITE_SLIME_GLOW, bs);
            spec *= 1.0 + 0.6 * bs;
        }
    }
    // The crystal's cast shadow under the thin film's floor too: the floor
    // is for the film's own far flank, and a shadow is not.
    // The planet's own light (`planet_sun`): the sun's colour where the
    // ground is lit, the sky's in its shade and rock's long shadow, the
    // bare ground darker where the soil is damp. On the slime the light's
    // hue is taken out (60% to the look review of #1158, which found the
    // barrens' slime pulled toward its ground), so each slime keeps its
    // own colour and only the light's strength falls on it.
    // Under a sun `under_sky` holds rock's long shadow and the damp; in
    // the caves the crystals' and the trail's light (`sky_pair`).
    let sky_on = P.sky != 0u;
    let caves = sky_on && P.flora == FLORA_CAVES;
    var ls = 0.0;
    if (sky_on && !caves) {
        let sp = unpack2x16unorm(under_sky);
        ls = sp.x;
        if (P.plant_at != 0u) {
            let damp = smoothstep(0.05, 0.75, sp.y);
            m.albedo = mix(m.albedo, m.albedo * mix(vec3<f32>(1.12, 1.08, 1.0), vec3<f32>(0.80, 0.86, 0.84), damp), gv);
        }
    }
    let lit_amt = max(shade, thin_floor) * (1.0 - SKY_SHADE * ls) * (1.0 - gem_shade) * (1.0 - tree_sh);
    var grade = vec3<f32>(1.0);
    if (sky_on) {
        // The sun's and the sky's colours have luma 1, so the grade's
        // luma is the mix of 0.85 and 1: the hue goes from the slime
        // without a dot product.
        let t = clamp(lit_amt / 1.1, 0.0, 1.0);
        grade = mix(planet_sky(P.flora) * 0.85, planet_sun(P.flora), t);
        grade = mix(grade, vec3<f32>(0.85 + 0.15 * t), goo);
    }
    let lit_c = m.albedo * lit_amt * grade + vec3<f32>(255.0, 250.0, 236.0) * spec * (1.0 - gem_shade) * (1.0 - 0.6 * ls);
    var c = lit_c + m.glow;
    if (caves) {
        // The caves have no sun: only what gives light lights them. The
        // slime itself stays lit (it is what the player reads), the ground
        // and the crystals' faces by the crystals' charge and the trail.
        let self_lit = smoothstep(0.004, 0.08, th_here);
        let cl = cave_light(under_sky);
        c = mix(lit_c * (CAVE_AMB + cl), lit_c * (0.75 + 0.25 * cl), self_lit) + m.glow;
    }
    // The fire's body, at this pixel (`flame_body` of the B-spline heat):
    // worked out in `prep` per fine cell it stair-stepped at the owner's
    // zoom 24 (11-14 20:21Z). The heat comes with the plants' own reads.
    if (P.plant_at != 0u) {
        // Emission over the darkened ground (graphics lead 21:01Z).
        // Zoomed in, the flames are the burning crowns' own (`plant_layer`)
        // and, where the plants are gone, ember points: the heat still in
        // the char as scattered glowing grains whose size follows the heat,
        // so they shrink and go as it fades (graphics lead 21:26Z: the
        // smooth heat alone read as a soft orange blob). Zoomed out (a crown
        // or grain under about 3 pixels) the smooth heat's flame stands in.
        let hf = pp.heat;
        var fl = pl.fl;
        var fc = pl.fc;
        let rest = 1.0 - pl.fw;
        if (hf > 0.002) {
            // Flames (12-05, the owner: "burning undergrowth or small
            // plants is very fake"): a sheet of ragged tongues over the
            // blackened stalks, leaning down the wind, tallest and brightest
            // at the fresh front (`PB_FRESH`) and gone soon behind it, as a
            // grass fire burns through in a band. Behind, the char smoulders
            // in glowing cracks and a few sparks, and the cracks go dark as
            // the heat dies. Before, every burning crown was drawn in flame
            // colour (orange grass) and the char held round ember grains.
            let fr = sqrt(clamp(pp.fresh, 0.0, 1.0));
            let wd = normalize(FIRE_WIND);
            let pq = vec2<f32>(x * wd.x + y * wd.y, y * wd.x - x * wd.y);
            let n1 = vnoise(vec2<f32>(pq.x * 0.6, pq.y * 2.6) + 17.0);
            let n2 = vnoise(vec2<f32>(pq.x * 2.4, pq.y * 4.6) + 41.0);
            let rag = 0.6 * n1 + 0.4 * n2 - 0.5;
            let fh = hf * (0.3 + 0.7 * fr);
            // How far inside a tongue: its rim red, its body orange, its
            // root yellow.
            let fd = fh + 0.26 * rag - 0.11;
            let fm = smoothstep(0.0, 0.04, fd);
            let tone = clamp(0.32 + 2.6 * fd + 0.25 * fr, 0.0, 1.0);
            let fcol = mix(flame_body(tone), FLAME_CORE, smoothstep(0.5, 0.95, fr * (0.55 + 0.7 * n2)));
            fl += fcol * fm * (1.0 - fc);
            fc += fm * (1.0 - fc);
            // Smouldering char: its cracks glow, red and fading with the heat.
            let lc = leaf_cells(vec2<f32>(x, y) * 1.3, 7.0);
            let crack = (1.0 - smoothstep(0.0, 0.12, lc.z)) * smoothstep(0.02, 0.3, hf) * (1.0 - fm) * rest;
            fl += flame_body(0.25 + 0.5 * hf) * crack * (0.6 + 0.6 * lc.w);
            // Sparks: a few bright grains where it is still hot.
            let sg = vec2<f32>(x, y) * 2.2;
            let sh2 = hash2(floor(sg) + 3.7);
            let sp = step(0.955, sh2) * (1.0 - smoothstep(0.06, 0.16, length(fract(sg) - 0.5))) * smoothstep(0.05, 0.35, hf) * (1.0 - fm);
            fl += flame_body(0.75 + 0.25 * fr) * sp;
            fc += sp * (1.0 - fc);
        }
        c = c * (1.0 - 0.6 * fc) + fl + flame_spill(hf) * (1.0 - fc);
    }
    // Each point light on this surface: diffuse on its albedo, a highlight
    // by its gloss, falling to nothing at the light's reach. The surface's
    // own height is in `to`, so a tube's flank toward a bullet lights and
    // the far flank stays dark.
    for (var j = 0u; j < P.n_lights; j++) {
        let a = lights[2u * j];
        let lc = lights[2u * j + 1u];
        if (a.w >= BITE_LIFT) { continue; }
        // A ring light (`Light::ring`, healing's heartbeat, 12-05): a band
        // of light on the ground, `w` either side of the circle, lit as
        // from a light `RING_HEIGHT` over the circle's nearest point, so
        // the ground's own relief catches it as the ripple runs over it.
        // A little of it glows of itself, so it reads on dark ground too.
        if (a.w >= RING_LIFT) {
            let w = a.w - RING_LIFT;
            let rad = a.z - w;
            let dv = vec2<f32>(x - a.x, y - a.y);
            let dd = dot(dv, dv);
            if (dd >= a.z * a.z || (rad > w && dd <= (rad - w) * (rad - w))) { continue; }
            let d = sqrt(dd);
            let u = abs(d - rad) / w;
            if (u >= 1.0) { continue; }
            let f = 1.0 - u * u;
            let ratt = f * f * lc.w;
            let on = vec2<f32>(a.x, a.y) + dv / max(d, 1e-3) * rad;
            let rld = normalize(vec3<f32>(on.x - x, on.y - y, RING_HEIGHT - h));
            let rdiff = max(dot(n, rld), 0.0);
            let rhv = normalize(rld + vec3<f32>(0.0, 0.0, 1.0));
            let rsp = pow(max(dot(n, rhv), 0.0), 24.0) * (0.15 + m.gloss);
            c += (m.albedo * (lc.xyz / 255.0) * rdiff * 1.6 + lc.xyz * rsp * 0.9 + lc.xyz * RING_GLOW) * ratt;
            continue;
        }
        let to = vec3<f32>(a.x - x, a.y - y, abs(a.w) - h);
        let d2 = dot(to.xy, to.xy);
        let rr = a.z * a.z;
        if (d2 >= rr) { continue; }
        let fall = 1.0 - d2 / rr;
        var att = fall * fall * lc.w;
        // A scent light (lift below 0, a burning lure's, 11-14): lit only
        // as far as the engine's scent there (the look's byte 3), so what
        // glows is the scent the lure really lays, spreading while it
        // burns and fading as the field does once it stops.
        // The scent glows a little of itself too, as the gas cloud does,
        // so it shows on the dark bare ground the light alone barely lifts.
        if (a.w < 0.0) {
            // While the steering field's rings are drawn they are the
            // Lure's sign and the scent light is not lit: its green pool
            // turned the slime at the lure lime, and at cream it read as
            // the pale haze the alarm lost (11-18, the lab's scene).
            if (P.steer_at != 0u) { continue; }
            att *= look_scent(x, y);
            c += lc.xyz * att * 0.22;
        }
        let ld = normalize(to);
        let diff = max(dot(n, ld), 0.0);
        let hv = normalize(ld + vec3<f32>(0.0, 0.0, 1.0));
        let sp = pow(max(dot(n, hv), 0.0), 24.0) * (0.15 + m.gloss);
        c += (m.albedo * (lc.xyz / 255.0) * diff * 1.6 + lc.xyz * sp * 0.9) * att;
    }
    // (The alarm field's pale haze was laid here, to 2026-11-17: `flush_at`.)
    // The Lure's steering field, drawn as it is: hairlines of equal walking
    // distance to the lure every `STEER_RING` cells (they bend round rock
    // and walls as the field does), brightest at the lure and fading with
    // the distance, so what the rings cover is what the Lure reaches and
    // the slime leans across them toward the middle. Lines only: the lab's
    // prototype also filled the field with a haze and lit a core at the
    // lure, which was a wash over the kill zone the Lure is built to make;
    // the Lure building marks the middle. Under slime the lines drop to
    // 30%, so the slime stays the thing to read. They do not move: a
    // drifting ring would be a drawn pulse, not the field.
    if (P.steer_at != 0u) {
        let sp = steer_px(x, y);
        if (sp.y > 0.0) {
            let d = sp.x;
            let ring = STEER_RING * max(round(d / STEER_RING), 1.0);
            let dr = abs(d - ring);
            // No ring within half a ring of the field's reach. There the
            // field stops on its blocks' stepped edge, so a ring drew as a
            // dotted line round the pull's rim; the game's reach (60 dish
            // cells, 120 cells) is a multiple of the spacing, so its last
            // ring fell on that edge (seen on planets 2 and 3, 11-18). The
            // pull's rim is where the rings stop.
            let kept = select(1.0, 0.0, P.steer_reach > 0.0 && ring > P.steer_reach - 0.5 * STEER_RING);
            let line = (1.0 - smoothstep(0.6 / P.zoom, 1.6 / P.zoom, dr)) * kept;
            c += STEER_RGB * STEER_LINE * line * (0.25 + 0.75 * exp(-d / 110.0)) * sp.y * (0.3 + 0.7 * under);
        }
    }
    // The prey trail's spoor (`spoor`; 2026-11-28, the scent thread's
    // experiment), only while the engine lays one.
    // The prey trail is on (`View::set_prey`, bit 1 of `alarm_side`).
    if ((P.alarm_side & 2u) != 0u) { c = spoor(prey_flush(c, x, y, under), x, y, under); }
    let k1 = gem_near(x, y);
    if (k1 > 0u) {
        let k = k1 - 1u;
        let gi = gem_in(k, x, y);
        let st = gem_state(k, x, y);
        if (gi.x > 0.0) { speck_gem = smoothstep(0.005, 0.03, th_here); }
        let v = st.x;
        // Antialiased to a pixel: `zoom` pixels a cell. A spent husk's rim
        // crumbles in by noise (`GEM_CRUMBLE`), so it is a ring of broken
        // shards in the ground, not a whole grey hexagon.
        let crumb = gem_crumb(k, x, y, v);
        let cover = clamp((gi.x - crumb) * P.zoom + 0.5, 0.0, 1.0);
        // A cell being taken: white-hot by how fast its charge goes.
        let hot = 1.0 - exp(-0.693 * st.y / GEM_HOT);
        if (cover > 0.0) {
            let a = gems[k].z * 0.8660254;
            let depth = clamp(gi.x / a, 0.0, 1.0);
            // Spent, it is the same crystal emptied (Look C, 2026-11-20): a
            // husk of frosted, cracked glass. Its six faces still light and
            // shade as the live one's do, a little lower; it breaks into
            // shards about a third of its radius across, each tilted and toned on
            // its own, with dark cracks between, and the cracks and tilts
            // come in as the charge goes, so a draining crystal crazes from
            // its spent side. Matte, a cool pale grey above rock and under a
            // live face (the only cyan in the world is charge).
            // Before (11-14 to 11-20): worn stone darker than rock, stepped
            // in three hexagonal terraces; at zoom 12 it read as a smooth
            // dark CAD block. Before that a flat (84,88,92) grey, and steps
            // tried as dark seams alone read as a target.
            // Since 11-24 (the polish review: "a grey umbrella ... as large
            // and as tall as a live crystal") it is lower (`GEM_HUSK` 0.2,
            // from 0.45), darker (`GEM_SPENT` about rock's value, from
            // 66-76), in seven shards round the middle, not eleven, with
            // finer cracks, and its rim crumbles (`gem_crumb`).
            let spent = 1.0 - v;
            let craze = smoothstep(0.25, 0.85, spent);
            // Cracked as glass cracks from a blow at its middle: rays out
            // from the centre a little off even, and chords across each
            // ray's wedge, each wedge's chords at its own radii, so the
            // shards are its own (not the hardpan's polygons round it).
            let rel = vec2<f32>(x, y) - gems[k].xy;
            let rad = length(rel);
            let rt = (atan2(rel.y, rel.x) / 6.2831853 + hash2(vec2<f32>(f32(k), 1.3))) * GEM_RAYS;
            let ri = floor(rt);
            var lo = -99.0; var hi = 99.0;
            for (var q = -1; q <= 2; q++) {
                let bi = ri + f32(q);
                // (Round the circle by the ray's index, or the seam where
                // the angle wraps shows as a straight crack.)
                let bm = bi - GEM_RAYS * floor(bi / GEM_RAYS);
                let bq = bi + 0.55 * (hash2(vec2<f32>(bm, f32(k) * 1.9 + 0.4)) - 0.5);
                if (bq <= rt) { lo = max(lo, bq); } else { hi = min(hi, bq); }
            }
            let wl = floor(lo + 0.5);
            let wedge = wl - GEM_RAYS * floor(wl / GEM_RAYS);
            let ray_px = min(rt - lo, hi - rt) * (6.2831853 / GEM_RAYS) * rad * P.zoom;
            let mid = ((lo + hi) * 0.5 / GEM_RAYS - hash2(vec2<f32>(f32(k), 1.3))) * 6.2831853;
            let pr = dot(rel, vec2<f32>(cos(mid), sin(mid)));
            let sp = max(GEM_SHARD * gems[k].z, 1.5);
            let ru = pr / sp + 0.7 * hash2(vec2<f32>(wedge, f32(k) + 5.7));
            let ring = floor(ru);
            let ring_px = min(fract(ru), 1.0 - fract(ru)) * sp * P.zoom * select(1.0, 99.0, pr < 0.5 * sp);
            let c1 = vec2<f32>(wedge, ring + f32(k) * 13.0);
            // The crack: about a pixel and a half wide at any zoom, a
            // little wider deep in the husk where it is oldest; the rays
            // stop short of the middle, where they would close up.
            let ray = (1.0 - smoothstep(0.4, 1.0 + 0.5 * depth, ray_px)) * smoothstep(0.1, 0.22, rad / gems[k].z);
            let chord = 1.0 - smoothstep(0.5, 1.2 + 0.6 * depth, ring_px);
            let crack = max(ray, chord) * craze;
            let tilt = (vec2<f32>(hash2(c1 * 4.7 + 1.1), hash2(c1 * 5.3 + 6.2)) - 0.5) * 0.6 * craze;
            // The pyramid's face: height (0.6 + 9 depth) tall(v), so its
            // slope is 9 tall(v) / a along the distance's gradient; the
            // husk is shaded as if half again its stub's height, so its
            // faces read, and each shard tilts on its own.
            // The cut (`GEM_GIRDLE`, `GEM_TABLE`): the facet a pixel is on,
            // its edges antialiased to a pixel. Until 11-24 it was one
            // pyramid of slope 9 tall(v) / a, six faces in three tones.
            let tall = max(gem_tall(v), GEM_HUSK);
            let out = -gi.yz;
            let tang = vec2<f32>(-out.y, out.x);
            let along = dot(rel, tang);
            let star = select(-1.0, 1.0, along > 0.0);
            let facet = normalize(out * cos(GEM_STAR) + tang * star * sin(GEM_STAR));
            let dpx = gi.x * P.zoom;
            let w_bevel = 1.0 - smoothstep(GEM_GIRDLE * a * P.zoom - 0.5, GEM_GIRDLE * a * P.zoom + 0.5, dpx);
            let w_table = smoothstep(GEM_TABLE * a * P.zoom - 0.5, GEM_TABLE * a * P.zoom + 0.5, dpx);
            let slope = tall * (GEM_BEVEL * w_bevel + GEM_CROWN * (1.0 - w_bevel) * (1.0 - w_table));
            let hz = mix(facet, out, w_bevel) * slope;
            let gn = normalize(vec3<f32>(hz.x + tilt.x, hz.y + tilt.y, 1.0));
            var gs = 1.0 + 1.25 * (dot(gn, l) - l.z);
            // A fine dark seam where facets meet (a pixel), so the cut reads
            // as cut glass at zoom 6: the girdle's and table's edges, and
            // the crown's split down each side's middle.
            let seam_g = 1.0 - smoothstep(0.0, 1.0, abs(dpx - GEM_GIRDLE * a * P.zoom));
            let seam_t = 1.0 - smoothstep(0.0, 1.0, abs(dpx - GEM_TABLE * a * P.zoom));
            let seam_s = (1.0 - smoothstep(0.0, 1.0, abs(along) * P.zoom)) * (1.0 - w_bevel) * (1.0 - w_table);
            // To zoom 2 since 12-11 (the slime at map scale; from 3.5-5
            // before): without the seams a crystal under the film read as
            // a flat pale hexagon at zoom 2.5-4.
            let seam = max(max(seam_g, seam_t), seam_s) * smoothstep(2.0, 3.0, P.look_zoom);
            // (Fracture planes inside the glass, `GEM_VEINS` 2, from 11-24
            // to 11-28: two hairlines of light at random angles through
            // each charged stone. The owner, 11-28 03:37Z: "two randomly
            // oriented sharp lines through each. Not sure what this is
            // supposed to be but it should be improved or removed." They
            // showed nothing the game did, and a drained crystal already
            // cracks from its middle as its charge goes (`GEM_RAYS`), so
            // they are gone.)
            // Charged, it is glassy cyan lit from inside; spent, frosted:
            // a broad dull sheen, no glint.
            let gspec = pow(max(dot(gn, half_v), 0.0), 28.0) * (0.08 + 0.92 * v) + pow(max(dot(gn, half_v), 0.0), 6.0) * 0.1 * spent;
            // Milky toward its middle, each shard its own tone, a fine
            // frost from zoom 8 (under that it is under 2 px and shimmers).
            let frost = 1.0 + 0.1 * (vnoise(rel * 2.6 + 5.0) - 0.5) * 2.0 * smoothstep(7.0, 11.0, P.look_zoom);
            let worn = (0.82 + 0.22 * depth) * (0.9 + 0.2 * hash2(c1 * 9.1 + 2.7) * craze) * frost * (1.0 - 0.6 * crack);
            // Charged faces from about 110 in grey (rule 2: above rock, soft
            // rock and the thin film; the review 11-15 measured 93-126).
            // The table is deeper glass, darker, its light from inside.
            var alb = mix(GEM_SPENT * worn, vec3<f32>(38.0, 142.0, 165.0) * (1.0 - 0.3 * w_table), v) * (1.0 - 0.35 * seam);
            let glow = vec3<f32>(10.0, 70.0, 75.0) * v * (0.25 + 0.75 * depth) + vec3<f32>(150.0, 230.0, 255.0) * hot * (0.25 + 0.35 * v);
            // Mould on a crystal grows over it (owner, 11-14 08:15Z: "slime
            // shouldn't go under crystals, they should grow over it but it
            // needs to still clearly look like a crystal"). Before, the
            // hexagon was drawn over the slime with the mould mixed into its
            // albedo at most 70%, lit by the crystal's faces only, so the
            // mould read as sliding underneath. Now the slime there is a
            // film on the faces: its cover follows its real thickness (the
            // inverse of the cells' height curve), at most `GEM_FILM`, so a
            // thin film shows the faces through and a feeding mat covers
            // more; it is lit by the face it lies on with a little of its
            // own relief, so the six faces and their edges still read; the
            // crystal's glow shines through it, weakened by the cover; and
            // a mould that is draining it (`hot`, the same charge loss the
            // harvest glow shows) takes a cyan cast.
            // The charge shines up through the film (`GEM_THROUGH`, 11-21):
            // the fuller the crystal, the less of it the mould hides, so a
            // full crystal the slime sits on reads as cyan glass under a gold
            // veil, one it has eaten down sinks under the gold, and a spent
            // one is a husk under a full mat. Until then a full and an
            // eaten crystal under the slime were the same gold hexagon (the
            // regrowth review, 11-21: crystals held 401k charge at a game's
            // end, and nothing on screen said so).
            let th = film_th(x, y);
            let film = GEM_FILM * (1.0 - exp(-40.0 * th)) * (1.0 - GEM_THROUGH * v);
            // The faces' light compressed toward the middle while charged
            // (a shaded face of a live crystal stays above 110 in grey;
            // the spent husk keeps the full relief of its faces and shards).
            var rock = alb * max(mix(gs, 1.0 + 0.6 * (gs - 1.0), v), 0.15) + vec3<f32>(255.0, 248.0, 230.0) * gspec * 0.7;
            // And a floor: a face holding charge never reads under 112 in
            // grey with its glow (art lead 11-15: crystals are the
            // objective; the compression alone left meadow 2 at 101 and
            // caves at 105-109, shaded faces and part-charged cells). The
            // floor fades in with the charge, so the spent husk stays under it.
            let rl = dot(rock + glow, vec3<f32>(0.299, 0.587, 0.114));
            let want = 112.0 * smoothstep(0.15, 0.45, v);
            rock *= max(1.0, (want - (rl - dot(rock, vec3<f32>(0.299, 0.587, 0.114)))) / max(dot(rock, vec3<f32>(0.299, 0.587, 0.114)), 1.0));
            // The film is the slime as shaded off the crystal (its own
            // bumps, gloss and glint), tilted by the face it lies on.
            let lum = dot(c, vec3<f32>(0.299, 0.587, 0.114));
            let fed = mix(c, vec3<f32>(0.45, 1.05, 1.2) * lum, clamp(0.2 * hot, 0.0, 0.2));
            let on = fed * clamp(0.5 + 0.5 * gs, 0.4, 1.4);
            // The silhouette stays crisp under the film: a dark line a pixel
            // and a half wide inside the hexagon's edge, where the faces
            // meet the ground (a hard shape's edge, art direction rule 4).
            let rim = 0.72 + 0.28 * smoothstep(0.0, 1.5, gi.x * P.zoom);
            // The charge's light comes up through the film, brightest deep in a
            // full crystal, so a covered crystal still glows cyan.
            let through = glow * (1.0 - 0.8 * film) + vec3<f32>(8.0, 40.0, 50.0) * v * depth * film;
            let gc = mix(rock * rim, on, film) + through;
            // A mini-boss on a crystal stands over it (exit test 2 pass,
            // 11-21): a raised body, it is drawn as off the crystal, with
            // its own relief and sheen, and the crystal shows round it and
            // a little through its thin edge. Until then it was a film on
            // the faces like the sheet's, and a wanderer rooted on its
            // crystal was hidden but for a few beads at the hexagon's rim.
            let over = LUMP_ON_GEM * smoothstep(0.15, 0.7, lump_on(x, y));
            c = mix(c, gc, cover * (1.0 - over));
        }
        if (cover < 1.0 && hot > 0.0) {
            // Where its rim is being taken, the light spills a little onto
            // the ground and whatever stands there (half a cell).
            c += vec3<f32>(120.0, 220.0, 255.0) * hot * 0.6 * exp(min(gi.x, 0.0) / 0.5) * (1.0 - cover);
        }
    }
    // The slime goes under the trees (the owner 12-04 17:29Z: "Make sure
    // slime looks like it is going under the tree"): a crown over slime is
    // laid over it again, lit as on open ground, so the goo shows only
    // through the gaps between the clumps. Where ground shows (`gv`) the
    // crown is already in the albedo above; this lays it over what hides
    // the ground.
    let hid = 1.0 - gv;
    // The crowns' shadow on the slime (12-04 20:39Z): a tree stands in
    // the goo as in a flood, not laid on it.
    c *= 1.0 - SLIME_TREE_SHADE * crown_sh * hid * (1.0 - crown.w);
    if (crown.w > 0.0 && hid > 0.0) {
        var gr = vec3<f32>(1.0);
        if (sky_on) { gr = mix(planet_sky(P.flora) * 0.85, planet_sun(P.flora), 0.91); }
        if (caves) { gr *= CAVE_AMB + cave_light(under_sky); }
        let k = SLIME_UNDER_CROWN * hid;
        c = mix(c, crown.rgb / max(crown.w, 1e-3) * gr + crown_glow / max(crown.w, 1e-3), crown.w * k);
    }
    return c;
}
// How much of a crown covers the slime under it. It was 0.9, the rest
// the goo through the leaves, so a squad could read where it is; the
// owner (12-04 20:39Z) saw it as "little bits of slime go over the
// tree". The goo still shows between the clumps.
const SLIME_UNDER_CROWN: f32 = 1.0;
// How dark a crown's shadow lies on the slime (the ground's light takes
// `TREE_SHADE` through the sky; the slime's is laid on after).
const SLIME_TREE_SHADE: f32 = 1.1;

// ---- Hard terrain: rock, walls, rubble ----
//
// The simulation's rock and walls are whole cells, and drawn as cells
// they stepped every `zoom` pixels with a dark band a cell wide (the art
// director's review, 2026-11-14: "drawn from the cell grid"). Here the
// cells' occupancy is a smooth field, a cubic B-spline over the 4 x 4
// cells round the point (`bc`: C2, so its outline has no corners a cell apart),
// and the edge is where it crosses `TER_ISO`, worked out at the screen
// pixel: the coverage is the signed distance to that crossing (the field
// over its gradient) in pixels, so every zoom gets a one-pixel
// antialiased edge. The B-spline of a straight run of cells crosses 0.5
// on the cells' boundary; a lone cell or a one-cell diagonal comes out
// rounder and thinner, so the level is 0.4, which puts a straight edge
// about a tenth of a cell outside the cells. The height (rock 3, a wall by its health,
// rubble low) and colour are the weighted means of the solid cells, so a
// worn wall still sinks and dims cell by cell. A short soft shadow falls
// away from the light; the old cast shadow came from cell heights three
// cells toward the light and read as a black band.
const TER_ISO: f32 = 0.4;
// The tallest terrain `tcell`'s height byte holds, cells: crags stand up
// to about 30 (`levelgen::crags`); it was 4, rock a 3-cell slab.
const TER_TALL: f32 = 32.0;
// A rock top's steepest slope as the light sees it (height over cells):
// a sheer face is a band a cell wide, lit or shaded, not black.
const ROCK_SLOPE: f32 = 1.3;
const MK_SLOPE: f32 = 2.6;
const MK_EXAG: f32 = 1.5;
// A cliff's face's slope at most, for its light (`terrain_top`).
const FACE_SLOPE: f32 = 3.0;
// The beds a slope or face of rock shows, fine cells of height apart, and
// how much a bed's value swings (a face's strata).
const ROCK_BED: f32 = 1.4;
const ROCK_BED_AMP: f32 = 0.09;
// How far in from the edge the top bevels (cells), and the shadow's reach
// a cell of the terrain's height.
const TER_BEVEL: f32 = 0.9;
const TER_SHADOW: f32 = 0.35;
// How far rock's cast shadow falls (cells) and how dark it is. Look C,
// 2026-11-20, with the crystals' cast shadows: 1.6 and 0.55, from 1.2 and
// 0.45, so rock stands on the ground as the crystals do at play zoom.
const TER_CAST: f32 = 1.6;
const TER_SHADE: f32 = 0.55;
const TER_CONTACT: f32 = 0.22;
// The planet's soft rock drawn as rock (12-12): how far its outline is
// pushed in and out (cells), and how steep its boulders swell.
const SOFT_LUMP: f32 = 0.6;
const SOFT_BOULDER: f32 = 1.5;
// Boulders a noise cell across: 1 / this, cells (0.8, stones a cell across, read as crumpled foil at zoom 12).
const SOFT_STONE: f32 = 0.5;
// How much of the planet's light colour rock takes (`terrain_top`): its
// stone already holds 40% of the ground's hue, and at the ground's full
// grade the core world's rock went the magenta of its soil and the
// highlands' a cold blue (first films, 12-12).
const TER_GRADE: f32 = 0.6;
// Rock's stone (`terrain_top`): the mottling's size in cells, and how dark
// and wide (in the noise's units) its cracks are.
const ROCK_MOTTLE: f32 = 2.5;
// The barrens' sandstone beds (cells apart, and how much a band's value
// swings), and the fen's moss on stone (its colour and how far it covers
// a patch).
const STRATA: f32 = 2.6;
const STRATA_AMP: f32 = 0.07;
const ROCK_MOSS: vec3<f32> = vec3<f32>(42.0, 56.0, 30.0);
const MOSS_COVER: f32 = 0.75;
const ROCK_CRACK: f32 = 0.3;
const ROCK_CRACK_W: f32 = 0.012;

// A cell's own terrain, packed as `tcell` holds it (byte 0 left 255 for
// solid, 0 open; `prep` smooths it). Off the world is rock, as before.
fn ter_pack(ix: i32, iy: i32) -> u32 {
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return 255u | (191u << 8u) | (ROCK << 16u); }
    let g = ground[cidx(ix, iy)];
    let kind = g & 15u;
    let v = byte(g, 1u);
    var h = 0.0;
    var val = v;
    // Declared before the chain: a statement between `if (kind == ROCK)`
    // and the wall's branch ended the chain, so rock fell to the last
    // `else` and was drawn as open ground (2026-11-30, the owner: "Stone
    // on the planet now just looks like ground").
    var hard = 0u;
    // Rock's stone lighter up high (a ridge's crest over its foot).
    if (is_face(g)) { h = 0.3; val = clamp(land_of(g) / 28.0, 0.0, 1.0); hard = 15u; }
    else if (kind == ROCK) { h = rise_of(g); val = clamp((land_of(g) + 0.4 * h) / 28.0, 0.0, 1.0); }
    // A wall's Harden level (the ground's byte 2, which only a crystal
    // uses otherwise: `draw::wall_hard`, 0 placed to 1 at its last level)
    // stands it taller and goes into the kind's byte's top nibble for
    // `ter_cell`'s colour. Owner 2026-11-30 17:26Z: "when walls are being
    // hardened, the look should change". It follows the cells' own full
    // health, so it changes as the wall hardens, a tenth at a time.
    // (Byte 2's low nibble is the wall's direction, read by `wall_dir`.)
    // A door's cells are its wall's stone (`door_over` draws the door).
    else if (kind == WALL || kind == DOOR) {
        hard = (g >> 20u) & 15u;
        h = 0.6 + 2.6 * v + 0.2 * f32(hard) / 3.0;
        // The planet's own soft rock (`SOFT_ROCK`, level 15): a low rise
        // of stone like rock's, lower as it is worn.
        if (kind == WALL && hard == 15u) { h = 0.8 + 2.2 * v; }
    }
    else { return 0u; }
    return 255u | (u32(min(h / TER_TALL, 1.0) * 255.0 + 0.5) << 8u) | ((kind | (hard << 4u)) << 16u) | (u32(val * 255.0 + 0.5) << 24u);
}

// The smoothed terrain cell for `prep`: its own kind, height and value, and
// the 3 x 3 occupancy round it weighted 1 2 1 (x) 1 2 1. With the cubic
// spline over these, a straight edge stays on the cells' boundary and the
// maps' 2-cell staircases (their rock is drawn on the coarse grid) smooth
// out; the spline alone left a notch every step at zoom 12 and 24, and
// working the smoothing out a pixel at a time (four splines at +-0.75
// cells) cost 7 ms a frame more on llvmpipe at 1280 x 800 (2026-11-14).
fn ter_prep(ix: i32, iy: i32) -> u32 {
    var occ = 0u;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            if ((ter_pack(ix + i, iy + j) & 255u) != 0u) { occ += (2u - u32(abs(i))) * (2u - u32(abs(j))); }
        }
    }
    let own = ter_pack(ix, iy);
    return (own & 0xffffff00u) | ((occ * 255u + 8u) / 16u);
}

// `prep`'s whole cell at the fine cell `gid`'s corner: its `tcell`
// word, and in `tcell`'s second plane (from `P.rw * P.rh`) its height
// for the rock's crest light, rock's rise over the land plus the land
// (`crest_h`). Before 12-23 `terrain_top` worked that out at five
// points a pixel from the fields, 40 reads and unpacks: 0.49 ms of
// `base` on the 1070 at 4K (Engine's g6, planet 8, zoom 6).
fn ter_prep_put(gid: vec3<u32>) {
    let ix = P.ox + i32(gid.x / P.fine);
    let iy = P.oy + i32(gid.y / P.fine);
    let i = (gid.y / P.fine) * (P.rw / P.fine) + gid.x / P.fine;
    let w = ter_prep(ix, iy);
    tcell[i] = w;
    let k = (w >> 16u) & 15u;
    let rise = select(0.0, byte(w, 1u) * TER_TALL, k == ROCK && ((w >> 20u) & 15u) != 15u && byte(w, 0u) > 0.0);
    tcell[P.rw * P.rh + i] = bitcast<u32>(rise + land_c(ix, iy));
}

// A whole cell's place in `tcell` (clamped to `prep`'s rectangle).
fn tidx(ix: i32, iy: i32) -> u32 {
    let w = i32(P.rw / P.fine);
    let x = clamp(ix - P.ox, 0, w - 1);
    let y = clamp(iy - P.oy, 0, i32(P.rh / P.fine) - 1);
    return u32(y * w + x);
}

// A shown cell's terrain from its `tcell` word: colour and height (0: open).
// Rock's hue by planet (Look C 2026-11-20, planets 2 and 3): the barrens'
// a warm sandstone, the fen's a cooler, greener wet stone; the value kept
// (each tint's luma within a point or two of 1), so rock stays in its band.
fn rock_tint() -> vec3<f32> {
    if (P.flora == 1u) { return vec3<f32>(1.24, 0.96, 0.84); }
    if (P.flora == 2u) { return vec3<f32>(0.94, 1.02, 0.97); }
    return vec3<f32>(1.0);
}
// Which reinforced (level 4) and futuristic (level 5) looks are drawn:
// the options rendered for the owner on 2026-11-30. He picked R 2 (C4,
// reinforced concrete) and F 2 (blue lattice) at 19:28Z.
const R_LOOK: u32 = 2u;
const F_LOOK: u32 = 2u;
// Level 3: 0 dressed sandstone, 1 the same blocks in brick red, 2 brick
// courses in brick red. He liked "the red" (19:28Z) without naming one;
// the blocks are kept, as they read at zoom 6.
const L3_LOOK: u32 = 1u;

// A whole wall cell's colour at Harden level `lv` (0 placed to 4 at level
// 5, in thirds as it hardens): plain rock, fieldstone, dressed sandstone,
// then the reinforced and futuristic looks' own.
fn wall_rgb(lv0: f32) -> vec3<f32> {
    let lv = clamp(lv0, 0.0, 4.0);
    let c0 = vec3<f32>(74.0, 67.0, 58.0);
    let c1 = vec3<f32>(80.0, 73.0, 63.0);
    var c2 = vec3<f32>(98.0, 90.0, 74.0);
    if (L3_LOOK > 0u) { c2 = vec3<f32>(108.0, 64.0, 50.0); }
    var c3 = vec3<f32>(100.0, 60.0, 46.0);
    if (R_LOOK == 1u) { c3 = vec3<f32>(84.0, 88.0, 92.0); }
    if (R_LOOK == 2u) { c3 = vec3<f32>(104.0, 104.0, 100.0); }
    var c4 = vec3<f32>(62.0, 70.0, 82.0);
    if (F_LOOK == 1u) { c4 = vec3<f32>(46.0, 50.0, 58.0); }
    if (F_LOOK == 2u) { c4 = vec3<f32>(36.0, 42.0, 54.0); }
    if (lv < 1.0) { return mix(c0, c1, lv); }
    if (lv < 2.0) { return mix(c1, c2, lv - 1.0); }
    if (lv < 3.0) { return mix(c2, c3, lv - 2.0); }
    return mix(c3, c4, lv - 3.0);
}

fn ter_cell(p: u32) -> vec4<f32> {
    let kind = (p >> 16u) & 15u;
    let hard = f32((p >> 20u) & 15u) / 3.0;
    let v = byte(p, 3u);
    let h = byte(p, 1u) * TER_TALL;
    // The value order (rule 2; the planet review 11-15, its luma table):
    // ground 20-45, rock 50-60, soft rock 60-72 at full health, then the
    // slime's thin film from 80, crystals from 110, thick slime from 140.
    // Rock was 98 and soft rock 107-123 in grey, above the thin film on
    // all 14 planet-seeds and above the crystals on 12.
    // A cliff's face: mostly the rock formations' stone, a little of the
    // land's soil in it. (Soil-dark at 0.3 stone, a shaded face read as
    // asphalt, Scott's pick A on 12-04 being "a strip of rock".)
    if (kind == ROCK && ((p >> 20u) & 15u) == 15u) { return vec4<f32>(mix(plain_soil(0.2) * 0.8, vec3<f32>(64.0, 62.0, 58.0) * rock_tint(), 0.75), h); }
    if (kind == ROCK) { return vec4<f32>(mix(vec3<f32>(50.0, 52.0, 56.0), vec3<f32>(66.0, 65.0, 62.0), v) * rock_tint(), h); }
    // Health is the wall's brightness as well as its height: a warm grey
    // just above rock at full health, darkening as it is worn. (Before:
    // up to (128, 118, 104), and its pale beige 168 before 11-14 18:56Z.)
    // Hardened (owner 2026-11-30 18:24Z: "rough stone to worked stone
    // to reinforced brick/Stone to something more futuristic"), each
    // level is its own material: its colour here, its pattern in
    // `terrain_top` (`wall_face`). `hard` runs 0-1 over levels 1-4, so a
    // wall hardening a tenth at a time crossfades from one to the next.
    // (A first cut only cooled the grey toward a blue slate; he found the
    // levels too alike, Reports/hardened-wall-look-2026-11-30/.)
    // The planet's own soft rock (the map's hedges, a nest's ring, a
    // cave's gate; `draw::SOFT_ROCK`): rock's stone a touch lighter (soft
    // rock stands 60-72 at full health), darkening as it is worn.
    if (kind == WALL && ((p >> 20u) & 15u) == 15u) { return vec4<f32>(vec3<f32>(62.0, 62.0, 60.0) * rock_tint() * mix(0.62, 1.08, v), h); }
    if (kind == WALL || kind == DOOR) {
        let hi = wall_rgb(hard);
        return vec4<f32>(mix(hi * 0.46, hi, v), h);
    }
    return vec4<f32>(0.0);
}

// Cubic B-spline weights (cells -1..2 round floor(x - 0.5)) and their
// derivatives, at t = (x - 0.5) - floor(x - 0.5). The quadratic spline (3 x 3
// cells) left a diagonal ridge's staircase as a scalloped edge at zoom 12
// (2026-11-14); the cubic's 4 x 4 smooths it to a ripple under a pixel.
fn bc(t: f32) -> vec4<f32> {
    let s = 1.0 - t;
    return vec4<f32>(s * s * s, 3.0 * t * t * t - 6.0 * t * t + 4.0, -3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0, t * t * t) / 6.0;
}
fn bcd(t: f32) -> vec4<f32> {
    let s = 1.0 - t;
    return vec4<f32>(-s * s, 3.0 * t * t - 4.0 * t, -3.0 * t * t + 2.0 * t + 1.0, t * t) * 0.5;
}

// `rv`, `rg`: rock's rise as a cubic B-spline over the cells (open
// cells 0) and its slope per cell, for the crags' faces (`terrain_top`).
struct Ter { s: f32, grad: vec2<f32>, h: f32, albedo: vec3<f32>, wall: f32, wal: vec3<f32>, hd: f32, rv: f32, rg: vec2<f32>, face: f32, soft: f32 };

// The terrain field at world point (x, y): occupancy, its gradient (per
// cell), and the solid cells' mean height and colour.
fn terrain(x: f32, y: f32) -> Ter {
    var t: Ter;
    t.s = 0.0; t.grad = vec2<f32>(0.0); t.h = 0.0; t.albedo = vec3<f32>(0.0); t.wall = 0.0; t.wal = vec3<f32>(0.0); t.hd = 0.0; t.rv = 0.0; t.rg = vec2<f32>(0.0); t.face = 0.0; t.soft = 0.0;
    var hw = 0.0;
    let ux = x - 0.5; let uy = y - 0.5;
    let ix = i32(floor(ux)); let iy = i32(floor(uy));
    let fx = ux - floor(ux); let fy = uy - floor(uy);
    let wx = bc(fx); let wy = bc(fy);
    let dx = bcd(fx); let dy = bcd(fy);
    for (var j = 0; j < 4; j++) {
        for (var i = 0; i < 4; i++) {
            let p = tcell[tidx(ix - 1 + i, iy - 1 + j)];
            let o = byte(p, 0u);
            if (o > 0.0) {
                let w = wx[i] * wy[j];
                t.s += w * o;
                t.grad += o * vec2<f32>(dx[i] * wy[j], wx[i] * dy[j]);
                // Height and colour from the solid cells themselves.
                let c = ter_cell(p);
                if (c.w > 0.0) {
                    t.h += w * c.w; t.albedo += w * c.xyz; hw += w;
                    let kk = (p >> 16u) & 15u;
                    let hn = (p >> 20u) & 15u;
                    // The planet's own soft rock (level 15) is drawn as rock
                    // with its own rise (the mountains look, 12-12: as a
                    // laid wall, level and beveled with an offset shadow,
                    // a nest ring's arcs read as slabs stuck on the slime).
                    if ((kk == WALL && hn != 15u) || kk == DOOR) { t.wall += w; t.wal += w * c.xyz; t.hd += w * f32(hn) / 3.0; }
                    else if (kk == ROCK && hn == 15u) { t.face += w; }
                    else {
                        t.rv += w * c.w; t.rg += c.w * vec2<f32>(dx[i] * wy[j], wx[i] * dy[j]);
                        if (kk == WALL) { t.soft += w; }
                    }
                }
            }
        }
    }
    if (hw > 0.0) {
        // Where soft rock meets rock, each keeps its own colour up to a
        // crisp joint (the wall share's half, over a few pixels): the
        // weighted mean blurred the seam over 25 px (the review 11-15).
        let rk = t.albedo - t.wal;
        let wl = t.wall;
        if (wl > 0.0) { t.hd /= wl; }
        t.h /= hw; t.wall = wl / hw; t.face /= hw; t.soft /= hw;
        if (wl > 0.0 && hw - wl > 0.0) {
            let js = smoothstep(0.5 - 1.5 / P.zoom, 0.5 + 1.5 / P.zoom, t.wall);
            t.albedo = mix(rk / (hw - wl), t.wal / wl, js);
            t.wall = js;
        } else { t.albedo /= hw; }
    } else { t.h = 0.0; }
    return t;
}

// The hard terrain at world point (x, y) as `terrain_over` draws it: the
// field, the signed distance to its edge in cells (inside positive) and
// the pixel's coverage. `near` is false where no hard terrain is within
// reach of this cell (`look::FAR`), at the cost of one read.
struct TerAt { t: Ter, d: f32, cov: f32, near: bool, p: vec2<f32> };
fn terrain_at(x: f32, y: f32) -> TerAt {
    var o: TerAt;
    o.d = 0.0; o.cov = 0.0; o.p = vec2<f32>(x, y);
    o.near = (ground[cidx(i32(floor(x)), i32(floor(y)))] & 128u) == 0u;
    if (!o.near) { return o; }
    o.t = terrain(x, y);
    let gl = max(length(o.t.grad), 1e-4);
    if (o.t.s > 0.0) {
        o.d = (o.t.s - TER_ISO) / gl;
        // Soft rock (the hedges) is grown, not cut: its edge is pushed in
        // and out by a lumpy noise about a cell across, so it reads as a
        // broken, bushy line, not a tube (the planet review 11-15, item 10).
        if (o.t.wall > 0.0) {
            let q = vec2<f32>(0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y);
            // Rough stone only: a worked wall's edge is cut straight.
            o.d += o.t.wall * 0.45 * (1.0 - smoothstep(1.0, 2.0, o.t.hd)) * (vnoise(q * 1.1 + 31.0) + 0.5 * vnoise(vec2<f32>(x, y) * 2.7 + 7.0) - 0.75);
        }
        // The planet's soft rock (drawn as rock since 12-12): the map lays
        // it as capsules, so its outline is broken in and out by a lumpy
        // noise a few cells across (a cell either way), or every arc of a
        // nest's ring read as a pill.
        if (o.t.soft > 0.0) {
            let q = vec2<f32>(0.6 * x + 0.8 * y, -0.8 * x + 0.6 * y);
            o.d += o.t.soft * SOFT_LUMP * (vnoise(q * 0.45 + 13.0) + 0.6 * vnoise(q * 1.3 + 57.0) - 0.8);
        }
        let rk = (1.0 - o.t.wall) * (1.0 - o.t.face);
        if (rk > 0.0) {
            let q = vec2<f32>(0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y);
            let jag = (ridged(q * 0.9 + 3.0) - 0.5) * 0.35;
            o.d += rk * jag * smoothstep(0.0, 0.6, length(o.t.grad));
        }
        o.cov = clamp(0.5 + o.d * P.zoom, 0.0, 1.0);
    }
    return o;
}

// Soft rock's boulders (`terrain_top`): rounded swells, the square root
// of a value noise's peaks so each stone has a round top and a crease
// between it and the next.
fn boulders(q: vec2<f32>) -> f32 {
    let n = vnoise(q) * 0.7 + vnoise(q * 2.1 + 17.0) * 0.3;
    return sqrt(max(n - 0.25, 0.0));
}
// The mountains look (2026-12-12): rock's own rise over the land, for
// curvature (crests lit, gullies in shade).
// Rock's rise plus the land, bilinear over `prep`'s cells (`ter_prep_put`),
// for the crest light: one read a corner. (Until 12-23 `rock_rise` +
// `land_at`, the rise eased between cells; linear reads the same.)
fn crest_hc(ix: i32, iy: i32) -> f32 { return bitcast<f32>(tcell[P.rw * P.rh + tidx(ix, iy)]); }
fn crest_h(x: f32, y: f32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    return mix(mix(crest_hc(ix, iy), crest_hc(ix + 1, iy), tx), mix(crest_hc(ix, iy + 1), crest_hc(ix + 1, iy + 1), tx), ty);
}
fn ridged(p: vec2<f32>) -> f32 {
    let n = face_noise(p);
    return 1.0 - abs(2.0 * n - 1.0);
}
// A cliff face's stone: value noise on two turned grids (on the cells'
// own grid it shows their squares), `terrain_top` smears it down the face.
fn face_noise(p: vec2<f32>) -> f32 {
    let q1 = vec2<f32>(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
    let q2 = vec2<f32>(0.28 * p.x + 0.96 * p.y, -0.96 * p.x + 0.28 * p.y);
    return vnoise(q1 * 1.1 + 5.0) * 0.65 + vnoise(q2 * 2.6 + 9.0) * 0.35;
}

// The terrain's top at a covered point: flat, beveled down to the edge.
fn terrain_top(ta: TerAt) -> vec3<f32> {
    let t = ta.t;
    let d = ta.d;
    let l = normalize(LIGHT);
    let gl = max(length(t.grad), 1e-4);
    let inward = t.grad / gl;
    // At most 5 pixels wide, so at zoom 12-24 the shaded side is a crisp
    // band, not a cell of blur (the planet review 11-15).
    let k = (1.0 - smoothstep(0.0, min(TER_BEVEL, 5.0 / P.zoom), d)) * (1.0 - t.face) * t.wall;
    // Raised: the bevel tilts enough that the side toward the light is lit
    // and the far side shaded (11-14, art lead: rock read as a flat
    // cutout at barren's value; the tilt was 0.35 + 0.15 h), and a thin
    // rim along the lit edge catches the key light.
    // Soft rock takes no bevel (its tilt rounded it into a tube): its
    // relief is the grain below.
    // Rock's top follows the land under it (2026-12-04, the relief: a
    // ridge peaks along its spine, `levelgen::relief`), so its flanks take
    // the light as the land's do; the slope over two cells, so the cells'
    // bilinear land shows no facets. Walls stand level.
    // Since the crags (2026-12-04 16:03Z) it is the rock's own top: the
    // land under it and its rise, so a formation's peaks, saddles, slopes
    // and faces take the light; a sheer face, where the top drops to the
    // land outside within a cell or two (the rise's B-spline, `Ter::rg`), is a band at the edge, capped at
    // `ROCK_SLOPE` so it reads lit or shaded, not black. The bevel stays
    // for the slab-high edge and fades where the rock meets the ground
    // low (a sloping foot), which had drawn an edge round every rock.
    var lg = vec2<f32>(0.0);
    var lraw = vec2<f32>(0.0);
    if (t.wall < 1.0) {
        let p = ta.p;
        lg = (0.5 * vec2<f32>(land_at(p.x + 1.0, p.y) - land_at(p.x - 1.0, p.y), land_at(p.x, p.y + 1.0) - land_at(p.x, p.y - 1.0)) + t.rg) * (1.0 - t.wall);
        // A cliff's face as steep as the land through it, so it is lit or
        // in shade by the way it faces (at `ROCK_SLOPE` a face toward the
        // sun and one away read alike).
        lraw = lg;
        // One light across land and rock (the mountains look's reviews,
        // 12-12): the rock's slope is drawn as the ground's is at its foot
        // (no lift, the ground's cap) and gains its lift over 4 cells in, so
        // a lit slope carries across the edge and the brightness changes
        // over cells, not at the outline.
        let fo = smoothstep(0.0, 4.0, d);
        let cap = mix(mix(1.2, MK_SLOPE, fo), FACE_SLOPE, t.face);
        lg *= mix(mix(1.0, MK_EXAG, fo), 1.0, t.face);
        let sl = length(lg);
        if (sl > cap) { lg *= cap / sl; }
    }
    // Soft rock (the map's hedges and rings) is a heap of boulders, each a
    // cell or two across (`SOFT_BOULDER` the slope of their swell): its
    // rise alone, over cells a capsule 3 to 6 wide, stood flat from a
    // cell in, a pill with a bevel. (A dome from the distance in was
    // tried: the field's distance runs off to many cells within a cell
    // and a half of the edge, so the dome was a rim.)
    if (t.soft > 0.0) {
        let p = ta.p;
        let q = vec2<f32>(0.6 * p.x + 0.8 * p.y, -0.8 * p.x + 0.6 * p.y) * SOFT_STONE;
        let e = 0.25;
        let b0 = boulders(q);
        let bx = boulders(q + vec2<f32>(e, 0.0)) - b0;
        let by = boulders(q + vec2<f32>(0.0, e)) - b0;
        // Back from the turned grid to the world's axes.
        let gq = vec2<f32>(bx, by) / e * SOFT_STONE;
        lg += t.soft * SOFT_BOULDER * vec2<f32>(0.6 * gq.x - 0.8 * gq.y, 0.8 * gq.x + 0.6 * gq.y) * smoothstep(0.0, 0.8, d);
    }
    // A cliff's face: chutes and buttresses down its fall line (the land's
    // slope), each buttress lit on one side and shaded on the other, the
    // chutes dark; a crisp lit lip along its rim.
    var chute = 0.5;
    var lip = 0.0;
    var down = 0.0;
    if (t.face > 0.0) {
        let p = ta.p;
        let fl = vec2<f32>(land_at(p.x + 1.0, p.y) - land_at(p.x - 1.0, p.y), land_at(p.x, p.y + 1.0) - land_at(p.x, p.y - 1.0));
        let dn = fl / max(length(fl), 1e-4);
        let tg = vec2<f32>(-dn.y, dn.x);
        // Noise smeared down the fall line (five samples 0.6 of a cell
        // apart along it), so each ridge runs down the face. The first cut
        // read the noise in the slope's own frame (`dot(p, tg)`): the
        // frame turns as the face bends, and far from the map's corner a
        // small turn swept the noise by many cells, so its ridges drew
        // arcs across the face like contour lines.
        var c0 = 0.0;
        var c1 = 0.0;
        for (var j = 0; j < 5; j++) {
            let o = p + dn * (0.6 * f32(j) - 1.2);
            c0 += face_noise(o);
            c1 += face_noise(o + tg * 0.15);
        }
        c0 = clamp(0.5 + 1.7 * (c0 / 5.0 - 0.5), 0.0, 1.0);
        c1 = clamp(0.5 + 1.7 * (c1 / 5.0 - 0.5), 0.0, 1.0);
        chute = c0;
        lg += tg * (c1 - c0) / 0.15 * 0.9 * t.face;
        // The rim: the face's edge on its high side.
        lip = t.face * smoothstep(0.2, 0.7, -dot(inward, dn)) * (1.0 - smoothstep(0.0, max(2.5, 0.2 * P.zoom), d * P.zoom));
        // How far down the face (0 at its rim, 1 at its foot), from the
        // land four cells up and down its fall line: the stone darkens
        // toward its foot, where less of the sky reaches, with a dark seam
        // where it meets the ground, so the face reads as a drop and which
        // side is high (the first films: an even ribbon, either way up).
        let lu = land_at(p.x + dn.x * 4.0, p.y + dn.y * 4.0);
        let lo = land_at(p.x - dn.x * 4.0, p.y - dn.y * 4.0);
        down = clamp((lu - land_at(p.x, p.y)) / max(lu - lo, 0.5), 0.0, 1.0);
        down = max(down, t.face * smoothstep(0.2, 0.7, dot(inward, dn)) * (1.0 - smoothstep(0.0, max(2.0, 0.15 * P.zoom), d * P.zoom)));
    }
    // A formation's steep slopes in the cliffs' language: chutes and
    // buttresses down their fall line.
    var rch = 0.5;
    let lrl = length(lraw);
    let st = smoothstep(0.08, 0.6, lrl) * (1.0 - t.face) * (1.0 - t.wall) * smoothstep(3.5, 6.5, P.look_zoom);
    if (st > 0.0) {
        let p = ta.p;
        let dn = lraw / lrl;
        let tg = vec2<f32>(-dn.y, dn.x);
        var c0 = 0.0;
        var c1 = 0.0;
        var f0 = 0.0;
        var f1 = 0.0;
        // The fine chutes only from zoom 6.5 (12-22, the 1070 at 4K, planet
        // 8, zoom 6, detail 40: their 8 ridged noises a pixel cost base
        // 0.38 ms, Engine's g6, while at zoom 6 they were weighted 0.1;
        // `P.zoom`-uniform, so the branch is free below it). Was
        // smoothstep(5, 10).
        let fz = smoothstep(6.5, 10.0, P.look_zoom);
        for (var j = 0; j < 4; j++) {
            let o = (p + dn * (0.7 * f32(j) - 1.05)) * 0.8;
            c0 += ridged(o);
            c1 += ridged(o + tg * 0.2);
        }
        if (fz > 0.0) {
            for (var j = 0; j < 4; j++) {
                let o2 = (p + dn * (0.35 * f32(j) - 0.5)) * 2.1 + 40.0;
                f0 += ridged(o2);
                f1 += ridged(o2 + tg * 0.12);
            }
        }
        c0 = clamp(0.5 + 1.8 * (c0 / 4.0 - 0.5), 0.0, 1.0);
        c1 = clamp(0.5 + 1.8 * (c1 / 4.0 - 0.5), 0.0, 1.0);
        rch = mix(0.5, c0, st);
        lg += tg * ((c1 - c0) / 0.2 * 0.62 + fz * (f1 - f0) / 0.12 * 0.3 / 4.0) * st;
    }
    var crest = 0.0;
    var gully = 0.0;
    var hgt = 0.0;
    if (t.wall < 1.0 && t.face < 0.5) {
        let p = ta.p;
        let r = 1.25;
        let h0 = crest_h(p.x, p.y);
        let hs = crest_h(p.x + r, p.y) + crest_h(p.x - r, p.y) + crest_h(p.x, p.y + r) + crest_h(p.x, p.y - r);
        let lap = hs * 0.25 - h0;
        crest = smoothstep(0.15, 1.1, -lap) * (1.0 - t.wall);
        gully = smoothstep(0.1, 1.0, lap) * (1.0 - t.wall);
        hgt = t.rv;
    }
    let rim = mix(smoothstep(0.0, 2.0, t.h), 1.0, t.wall);
    let n = normalize(vec3<f32>(-inward * k * rim * (0.8 + 0.2 * min(t.h, 3.0)) * (1.0 - 0.85 * t.wall) - lg, 1.0));
    var shade = 1.0 + 1.25 * (dot(n, l) - l.z);
    // Rock's faces away from the sun keep the sky's light: at 2.2 a
    // hogback's long back went near black at zoom 12.
    shade = mix(shade, 0.36 + 0.64 * shade, 1.0 - t.wall);
    shade *= (1.0 - 0.45 * gully) * (1.0 + 0.35 * crest * max(dot(n, l), 0.2));
    // aerial: high rock a little lighter and cooler, the foot darker
    shade *= 1.1 * mix(0.92, 1.15, smoothstep(0.0, 10.0, hgt)) * mix(1.0, 1.0, t.wall);
    // A cliff's face in shade keeps more of the sky: from straight above
    // a face away from the sun is steep enough to go black, and a black
    // band with a lit rim read as a trench, not rock (the first films).
    shade = mix(shade, 0.42 + 0.6 * max(shade, 0.0), t.face);
    let half_v = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
    let spec = pow(max(dot(n, half_v), 0.0), 20.0) * 0.08;
    let lit_edge = max(dot(-inward, normalize(l.xy)), 0.0) * (1.0 - smoothstep(0.0, 2.0, d * P.zoom)) * (1.0 - t.face) * t.wall;
    // The hedge's grain: clumps a cell and a half across, finer leaves
    // in them, darker where the cells are worn (their health is already
    // the albedo's value), and a dark fringe where the lumpy edge ends.
    var alb = t.albedo * mix(1.0, (0.45 + 1.1 * chute) * (1.12 - 0.6 * down * down), t.face) * (0.78 + 0.44 * rch);
    if (t.wall > 0.0) {
        let p = ta.p;
        // (On turned grids: on the cells' axes value noise reads as
        // squares at zoom 24.)
        let q1 = vec2<f32>(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
        let q2 = vec2<f32>(0.28 * p.x + 0.96 * p.y, -0.96 * p.x + 0.28 * p.y);
        let gr = vnoise(q1 / 1.5 + 3.0) * 0.6 + vnoise(q2 * 2.3 + 11.0) * 0.4;
        let rough = (0.72 + 0.56 * gr) * (0.8 + 0.2 * smoothstep(0.0, 0.6, d));
        alb *= mix(vec3<f32>(1.0), wall_face(wall_uv(p, inward, d), t.hd, rough), t.wall);
    }
    // Rock's stone (Look C, 2026-11-20: rock read as a flat slate slab,
    // one grey from rim to rim): broad mottling a few cells across, a fine
    // grit faded in from zoom 5 to 10 (under that it is under 2 px and
    // shimmers), and a few thin dark cracks along a noise's half-way line. All
    // within about +-12% of the rock's value, so it stays in its band
    // (50-60, under the thin film). Value noise on turned grids, as the
    // hedge's, so it never shows the cell squares.
    if (t.wall < 1.0) {
        let p = ta.p;
        let q1 = vec2<f32>(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
        let q2 = vec2<f32>(0.28 * p.x + 0.96 * p.y, -0.96 * p.x + 0.28 * p.y);
        let mott = vnoise(q1 / ROCK_MOTTLE + 5.0) * 0.7 + vnoise(q2 / (0.45 * ROCK_MOTTLE) + 9.0) * 0.3;
        let grit = (vnoise(q2 * 3.1 + 2.0) - 0.5) * smoothstep(5.0, 10.0, P.look_zoom);
        let cn = vnoise(q1 * 0.3 + 17.0) * 0.8 + vnoise(q2 * 1.3 + 23.0) * 0.2;
        // Only in patches (a fifth of the rock or so), or the half-way
        // line of value noise nets the whole face like crazed glaze (the
        // first cut, every cell crossed).
        let crackle = smoothstep(0.55, 0.75, vnoise(q2 * 0.18 + 41.0));
        let crack = crackle * (1.0 - smoothstep(0.0, ROCK_CRACK_W + 0.5 / P.zoom, abs(cn - 0.5)));
        var stone = (0.88 + 0.24 * mott) * (1.0 + 0.14 * grit) * (1.0 - ROCK_CRACK * crack * smoothstep(0.3, 1.2, d));
        // Beds by height where the rock slopes (2026-12-04, the crags): a
        // face or a slope shows its strata as bands along it, each a shade
        // of its own; a level top keeps one bed, so it shows none.
        let hz = (land_at(p.x, p.y) + t.rv) / ROCK_BED + 1.5 * vnoise(q1 / 9.0 + 71.0);
        let bed = 0.5 + 0.5 * sin(6.2831853 * hz) + 0.6 * (hash2(vec2<f32>(floor(hz), 19.0)) - 0.5);
        // (Not on a cliff's face: its beds ran along it, a grain that read
        // as a trench; its chutes run down it instead.)
        stone *= 1.0 + ROCK_BED_AMP * (1.0 - t.face) * (bed - 0.5) * smoothstep(0.15, 0.7, length(lg)) * smoothstep(3.0, 6.0, P.look_zoom);
        if (P.flora == 1u) {
            // Sandstone (planet 2): beds about `STRATA` cells thick,
            // bent by a slow noise, each bed a shade of its own (a step at
            // its plane), with a soft swell inside it; from zoom 3, under
            // which they alias. Beds 1.4 cells apart with a strong swell
            // read as wood grain at zoom 12 (first cut).
            let u = (0.34 * p.x + 0.94 * p.y) / STRATA + 1.8 * vnoise(p / 7.0 + 3.0);
            let band = 0.5 + 0.5 * sin(6.2831853 * u);
            let bed = hash2(vec2<f32>(floor(u), 7.0));
            stone *= 1.0 + (STRATA_AMP * (band - 0.5) + 0.14 * (bed - 0.5)) * smoothstep(3.0, 6.0, P.look_zoom);
        }
        alb *= mix(stone, 1.0, t.wall);
        if (P.flora == 2u) {
            // Mossy stone (planet 3): moss in patches over the rock's top,
            // thickest away from its edge, with a grain of its own; its
            // value a little under the stone's, so the rock keeps its band.
            let mp = smoothstep(0.45, 0.75, vnoise(q1 / 1.6 + 61.0) + 0.15 * (mott - 0.5)) * smoothstep(0.2, 0.9, d);
            let moss = ROCK_MOSS * (0.8 + 0.4 * vnoise(q2 * 2.2 + 13.0));
            alb = mix(alb, moss, MOSS_COVER * mp * (1.0 - t.wall));
        }
    }
    // Rock takes 40% of its planet's ground hue (the mountains look's
    // reviews, 12-12: one grey on every planet read as laid on top).
    if (t.wall < 1.0) {
        let gs = plain_soil(0.3);
        let gl = max(dot(gs, vec3<f32>(0.3, 0.59, 0.11)), 1.0);
        let al = dot(alb, vec3<f32>(0.3, 0.59, 0.11));
        alb = mix(alb, gs / gl * al, 0.4 * (1.0 - t.wall));
        // Never more than 1.7 times the ground's own value, so dark
        // planets' rock does not glow on its floor.
        let cap = 1.7 * dot(gs, vec3<f32>(0.3, 0.59, 0.11));
        let a2 = dot(alb, vec3<f32>(0.3, 0.59, 0.11));
        alb *= mix(1.0, min(1.0, cap / max(a2, 1e-3)), 1.0 - t.wall);
        // And its value eases from the ground's at the foot to its own
        // over 4 cells in (one light, above): the step in value was all at
        // the outline.
        let near = (1.0 - smoothstep(0.5, 4.5, d)) * (1.0 - t.face) * (1.0 - t.wall);
        let a3 = dot(alb, vec3<f32>(0.3, 0.59, 0.11));
        alb *= mix(1.0, gl / max(a3, 1e-3), 0.35 * near);
    }
    // (A door's cells drew a timber grate on the map's grid here until
    // 2026-11-30; `door_over` draws the door now.)
    // Level 4's alloy: a little gloss, and its plate seams lit from
    // inside (a cool white, not the crystals' cyan or the slime's amber).
    let alloy = t.wall * smoothstep(3.0, 4.0, t.hd);
    let seam = alloy * future_glow(wall_uv(ta.p, inward, d)) * smoothstep(0.15, 0.35, d);
    // The planet's light as on the ground (`shaded`'s grade): the sun's
    // colour where the top is lit, the sky's in its shade. Rock was lit in
    // white on ground lit in the sun's colour (one light, above).
    var lit = vec3<f32>(max(shade, 0.15));
    if (P.sky != 0u && P.flora != FLORA_CAVES) {
        lit *= mix(vec3<f32>(1.0), mix(planet_sky(P.flora) * 0.85, planet_sun(P.flora), clamp(max(shade, 0.15) / 1.1, 0.0, 1.0)), TER_GRADE);
    }
    return alb * lit + vec3<f32>(255.0, 248.0, 230.0) * spec * (1.0 - t.wall + 2.5 * alloy) + vec3<f32>(60.0, 58.0, 52.0) * lit_edge * (1.0 - 0.7 * t.wall) + vec3<f32>(96.0, 90.0, 78.0) * lip + select(vec3<f32>(120.0, 170.0, 190.0) * 0.55, vec3<f32>(110.0, 175.0, 255.0) * 0.8, F_LOOK == 2u) * seam;
}

// A wall's own frame at point `p` (owner 2026-11-30 18:36Z: the patterns
// must follow the wall's "orientation/width/thickness", not lie on the
// map's grid): `.x` along the wall and `.y` across it (its direction from
// the cell under the pixel, `wall_dir`), so courses, straps and plates
// run with the wall at any angle; `.z` in from its nearer face, cells
// (`d`, the terrain's own edge distance, which follows the rounded ends),
// for trims along the faces. Courses counted in from the face first
// (`d`) bunched into rings toward the middle, where the field's slope
// flattens and `d` swells.
fn wall_dir(p: vec2<f32>, inward: vec2<f32>) -> vec2<f32> {
    var g = ground[cidx(i32(floor(p.x)), i32(floor(p.y)))];
    if ((g & 15u) != WALL && (g & 15u) != DOOR) {
        let q = p + inward * 0.7;
        g = ground[cidx(i32(floor(q.x)), i32(floor(q.y)))];
    }
    let a = f32((g >> 16u) & 15u) * 3.14159265 / 16.0;
    return vec2<f32>(cos(a), sin(a));
}
fn wall_uv(p: vec2<f32>, inward: vec2<f32>, d: f32) -> vec3<f32> {
    let t = wall_dir(p, inward);
    return vec3<f32>(dot(p, t), dot(p, vec2<f32>(-t.y, t.x)), max(d, 0.0));
}

// A joint's darkness in courses of blocks `bw` long and `bh` deep in a
// wall's frame (`wall_uv`: `.x` along it, `.y` across it), every other
// course offset by half a block (running bond), `mw` cells of mortar:
// `.x` 1 in a joint, `.y` the block's own tone, 0-1.
fn courses(uv: vec2<f32>, bw: f32, bh: f32, mw: f32) -> vec2<f32> {
    let row = floor(uv.y / bh);
    let off = select(0.0, 0.5 * bw, fract(row * 0.5) > 0.25);
    let col = floor((uv.x + off) / bw);
    let lx = fract((uv.x + off) / bw) * bw;
    let ly = fract(uv.y / bh) * bh;
    let m = min(min(lx, bw - lx), min(ly, bh - ly));
    let aa = 0.7 / P.zoom;
    return vec2<f32>(1.0 - smoothstep(mw - aa, mw + aa, m), hash2(vec2<f32>(col, row) + 3.7));
}

// Level 1's fieldstone: rough stones about `FIELD` cells across, laid
// where they fall (a jittered grid's nearest point), with dark gaps between.
// `.x` is 1 in a gap, `.y` the stone's own tone.
const FIELD: f32 = 0.8;
fn fieldstone(p: vec2<f32>) -> vec2<f32> {
    let q = p / FIELD;
    let c = floor(q);
    var f1 = 9.0; var f2 = 9.0; var id = vec2<f32>(0.0);
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let n = c + vec2<f32>(f32(i), f32(j));
            let o = n + 0.15 + 0.7 * vec2<f32>(hash2(n + 1.3), hash2(n + 7.9));
            let d = length(q - o);
            if (d < f1) { f2 = f1; f1 = d; id = n; } else if (d < f2) { f2 = d; }
        }
    }
    let aa = 0.7 / P.zoom;
    let gap = 0.5 * (f2 - f1) * FIELD;
    return vec2<f32>(1.0 - smoothstep(0.05 - aa, 0.05 + aa, gap), hash2(id + 4.4));
}

// Level 4's plate seams in a wall's frame: plates two cells long that
// span the wall, a seam across between them, and a trim seam 0.3 cells in
// from the face all round.
fn plate_seam(uv: vec2<f32>) -> f32 {
    let aa = 0.7 / P.zoom;
    let along = abs(fract(uv.x / 2.0) - 0.5) * 2.0;
    let m = min((1.0 - along) * 1.0, abs(uv.y - 0.3));
    return 1.0 - smoothstep(0.035 - aa, 0.035 + aa, m);
}

// Hex cells `r` across in a wall's frame: distance to the nearest edge
// (0 on an edge), for level 5's lattice option.
fn hex_edge(p: vec2<f32>, r: f32) -> f32 {
    let k = vec2<f32>(1.0, 1.7320508);
    let q = p / r;
    let a = (q - k * floor(q / k + 0.5)) ;
    let b = (q - k * floor((q - 0.5 * k) / k + 0.5) - 0.5 * k);
    let g = select(b, a, dot(a, a) < dot(b, b));
    let h = abs(g);
    return (0.5 - max(dot(h, normalize(k)), h.x)) * r;
}

// ---- The squads' energy shields (`View::set_shield`, 12-03) -------------
// The engine's block (`larder_world/shields.rs`, `engine.wgsl`'s `SH_HEAD`):
// four header words a slot (slot 0: the game second and the look; slot s:
// charge 0-1, seconds since raised, state | pressed << 8, fade 0-1), the
// engine's counts, then a word a cell: slot, inside, a dying bubble's
// inside, the distance to the edge in quarter cells, the way out, and the
// walkers that pressed on the cell this frame. The picture is that data:
// the skin is where the cells say the bubble ends, and it lights where the
// slime pushes on it (the engine's count), never on a timer of its own.
const SHV_HEAD: u32 = 80u;
const SHV_VIOLET: vec3<f32> = vec3<f32>(150.0, 95.0, 255.0);
const SHV_PALE: vec3<f32> = vec3<f32>(225.0, 205.0, 255.0);
const SHV_ROSE: vec3<f32> = vec3<f32>(255.0, 120.0, 200.0);

fn shv_word(ix: i32, iy: i32) -> u32 {
    if (ix < 0 || iy < 0 || ix >= i32(P.ww) || iy >= i32(P.wh)) { return 0u; }
    return news[P.shield_at + SHV_HEAD + u32(iy) * P.ww + u32(ix)];
}

// A cell's signed distance to its bubble's edge, cells (inside over 0).
fn shv_sd(w: u32) -> f32 {
    if ((w & 15u) == 0u) { return -8.5; }
    let d = f32((w >> 8u) & 255u) * 0.25;
    if ((w & 48u) != 0u) { return d - 0.5; }
    return 0.5 - d;
}

struct Shv { slot: u32, sd: f32, press: f32 };

// The bubble at (x, y): the slot, the distance (bilinear over the four
// cells round) and the slime's press (the same).
fn shv_at(x: f32, y: f32) -> Shv {
    let gx = x - 0.5;
    let gy = y - 0.5;
    let ix = i32(floor(gx));
    let iy = i32(floor(gy));
    let f = vec2<f32>(gx - floor(gx), gy - floor(gy));
    let w00 = shv_word(ix, iy);
    let w10 = shv_word(ix + 1, iy);
    let w01 = shv_word(ix, iy + 1);
    let w11 = shv_word(ix + 1, iy + 1);
    var o: Shv;
    o.slot = max(max(w00 & 15u, w10 & 15u), max(w01 & 15u, w11 & 15u));
    o.sd = mix(mix(shv_sd(w00), shv_sd(w10), f.x), mix(shv_sd(w01), shv_sd(w11), f.x), f.y);
    let pr = vec4<f32>(f32(w00 >> 24u), f32(w10 >> 24u), f32(w01 >> 24u), f32(w11 >> 24u));
    o.press = mix(mix(pr.x, pr.y, f.x), mix(pr.z, pr.w, f.x), f.y);
    return o;
}

// The press's glow over the skin round (x, y): the pressed cells within a
// cell and a half, so a dent glows as a patch, not a speck.
fn shv_press(x: f32, y: f32) -> f32 {
    var p = 0.0;
    let ix = i32(floor(x));
    let iy = i32(floor(y));
    for (var j = -2; j <= 2; j++) {
        for (var i = -2; i <= 2; i++) {
            let w = shv_word(ix + i, iy + j);
            let d = length(vec2<f32>(f32(ix + i) + 0.5 - x, f32(iy + j) + 0.5 - y));
            p += f32(w >> 24u) * max(1.0 - d / 2.2, 0.0);
        }
    }
    return 1.0 - exp(-p * 0.35);
}

// A bubble over colour `c` at world point (x, y), in its look.
fn shield_px(c0: vec3<f32>, x: f32, y: f32) -> vec3<f32> {
    let b = shv_at(x, y);
    if (b.slot == 0u) { return c0; }
    let t = bitcast<f32>(news[P.shield_at]);
    let look = news[P.shield_at + 1u];
    let hb = P.shield_at + 4u * b.slot;
    let charge = bitcast<f32>(news[hb]);
    let age = bitcast<f32>(news[hb + 1u]);
    let state = news[hb + 2u] & 255u;
    let fade = clamp(bitcast<f32>(news[hb + 3u]), 0.0, 1.0);
    if (state == 0u) { return c0; }
    var sd = b.sd;
    // A broken bubble bursts outward as it fades; one that ran out of
    // time shrinks into its soldiers.
    if (state == 2u) { sd = sd - (1.0 - fade) * 3.0; }
    if (state == 3u) { sd = sd + (1.0 - fade) * 2.0; }
    let px = 1.0 / max(P.zoom, 0.5);
    let press = shv_press(x, y) * select(0.0, 1.0, state == 1u);
    // The slime's push dents the skin inward where it presses.
    sd = sd + press * 0.7;
    // A low charge stutters.
    var on = fade;
    if (charge < 0.3 && state == 1u) { on *= mix(0.45, 1.0, step(0.35, fract(t * 7.0 + hash2(vec2<f32>(floor(t * 7.0), f32(b.slot))) ))); }
    // A broken bubble goes in shards.
    if (state == 2u) { on *= step(1.0 - fade, vnoise(vec2<f32>(x, y) * 0.9) * 1.1); }
    // The raise: a bright front running out from the soldiers.
    let boot = select(0.0, exp(-pow((sd - (2.5 - age * 9.0)) / 0.8, 2.0)) * max(1.0 - age / 0.5, 0.0), state == 1u && age < 0.5);
    let wr = max(0.45, 1.6 * px);
    let rim = exp(-(sd * sd) / (wr * wr));
    let inside = smoothstep(-px, px, sd);
    let halo = exp(min(sd, 0.0) / 1.3) * (1.0 - inside);
    let fres = exp(-max(sd, 0.0) / 2.2);
    var add = vec3<f32>(0.0);
    var tint = 0.0;
    var tcol = SHV_VIOLET;
    if (look == 1u) {
        // Film: a soap skin, its thickness drifting, coloured by it.
        let th = vnoise(vec2<f32>(x, y) * 0.12 + vec2<f32>(t * 0.15, -t * 0.11)) * 1.6 + max(sd, 0.0) * 0.12 + t * 0.05;
        let iri = 0.5 + 0.5 * cos(6.2831 * (vec3<f32>(th) + vec3<f32>(0.0, 0.33, 0.67)));
        let film = mix(SHV_VIOLET, iri * 255.0, 0.75);
        tcol = film;
        tint = inside * (0.06 + 0.32 * fres);
        add = film * (rim * 0.85 + halo * 0.25);
        // A highlight where the light would catch the curve.
        let hl = exp(-pow((sd - 1.6) / 0.7, 2.0)) * smoothstep(0.55, 0.9, vnoise(vec2<f32>(x, y) * 0.05 + 3.0));
        add += vec3<f32>(255.0) * hl * 0.35 * inside;
    } else if (look == 2u) {
        // Arc fence: the skin is a crackle of arcs, never still.
        let n1 = vnoise(vec2<f32>(x, y) * 0.8 + vec2<f32>(t * 5.0, t * 3.1)) - 0.5;
        let n2 = vnoise(vec2<f32>(x, y) * 1.7 - vec2<f32>(t * 7.3, t * 4.4)) - 0.5;
        let a1 = exp(-pow((sd + n1 * 1.8) / max(0.16, px), 2.0));
        let a2 = exp(-pow((sd - 0.4 + n2 * 2.4) / max(0.12, px), 2.0)) * 0.7;
        let crack = clamp(a1 + a2, 0.0, 1.4);
        tint = inside * (0.04 + 0.16 * fres);
        add = mix(SHV_VIOLET, vec3<f32>(250.0, 245.0, 255.0), clamp(crack, 0.0, 1.0)) * (crack * 1.1 + halo * 0.35 + rim * 0.25);
        // Sparks thrown off the fence.
        let g = floor(vec2<f32>(x, y) * 1.2 + vec2<f32>(0.0, floor(t * 12.0)));
        let sp = step(0.985, hash2(g)) * exp(-pow((sd + 0.8) / 1.0, 2.0));
        add += vec3<f32>(255.0, 240.0, 255.0) * sp * 0.9;
    } else if (look == 3u) {
        // Motes: a swarm of sparks streaming over the skin.
        let q = vec2<f32>(x, y) * 1.4 + vec2<f32>(t * 0.9, t * 0.55);
        let g = floor(q);
        let h = hash2(g);
        let o = vec2<f32>(hash2(g + 17.0), hash2(g + 41.0)) * 0.6 + 0.2;
        let d = length(q - g - o);
        let tw = 0.55 + 0.45 * sin(t * 6.0 + h * 40.0);
        let mote = step(0.6, h) * smoothstep(0.32, 0.0, d) * tw * exp(-pow((sd - 0.4) / 1.6, 2.0));
        tcol = mix(SHV_VIOLET, SHV_ROSE, 0.35);
        tint = inside * (0.05 + 0.2 * fres);
        add = mix(SHV_ROSE, SHV_PALE, 0.5) * mote * 1.2 + tcol * (rim * 0.5 + halo * 0.3);
    } else {
        // Lattice: a hex mesh, bright at the skin, faint inside, a wave of
        // light running over it.
        let e = hex_edge(vec2<f32>(x, y), 1.7);
        let line = 1.0 - smoothstep(0.04, 0.04 + 1.4 * px, e);
        let wave = 0.5 + 0.5 * sin(t * 2.4 - (x + y) * 0.35);
        let mesh = line * inside * (0.18 + 0.75 * fres) * (0.7 + 0.3 * wave);
        tint = inside * (0.06 + 0.26 * fres);
        add = mix(SHV_VIOLET, SHV_PALE, 0.45) * mesh + SHV_PALE * rim * 0.9 + SHV_VIOLET * halo * 0.35;
        // The pressed hexes light whole.
        add += SHV_PALE * press * line * 0.6;
    }
    // Every look: the press lights the skin, the boot runs out, and the
    // charge left shows as the skin's strength.
    add += mix(SHV_PALE, vec3<f32>(255.0), 0.5) * press * (rim * 1.4 + 0.25 * inside * fres);
    add += SHV_PALE * boot * 1.3;
    let k = 0.55 + 0.45 * charge;
    var c = mix(c0, tcol, clamp(tint * k * on, 0.0, 0.6));
    c = c + add * k * on;
    return min(c, vec3<f32>(255.0));
}

// Level 5's light from inside, 0-1, by `F_LOOK`: the plates' seams, the
// armour spine's edges, or the shield lattice's lines.
fn future_glow(w: vec3<f32>) -> f32 {
    let aa = 0.7 / P.zoom;
    if (F_LOOK == 1u) { return 1.0 - smoothstep(0.03 - aa, 0.03 + aa, abs(w.z - 0.52)); }
    if (F_LOOK == 2u) {
        // A thin bright line in a soft halo, so it reads as lit from inside.
        let e = hex_edge(w.xy, 0.7);
        // Round 5's 0.75 line + 0.25 halo 0.08 wide read as engraved, not lit
        // (owner 19:28Z): the halo now spreads a third of a cell and carries
        // half the light, so the core around the lines is lit too.
        let halo = 1.0 - smoothstep(0.0, 0.3, e);
        return (1.0 - smoothstep(0.025 - aa, 0.025 + aa, e)) + 0.55 * halo * halo;
    }
    return plate_seam(w.xz);
}

// A wall's face at Harden level `lv` (0-4), as a factor on its colour, in
// the wall's own frame `w` (`wall_uv`): 0 plain rock (the grain it always
// had, `rough`), 1 fieldstone, 2 dressed blocks, 3 reinforced (`R_LOOK`),
// 4 futuristic (`F_LOOK`). Neighbouring levels crossfade, so a hardening
// wall changes over as it hardens.
fn wall_face(w: vec3<f32>, lv0: f32, rough: f32) -> vec3<f32> {
    let uv = w.xy;
    let face = w.z;
    let lv = clamp(lv0, 0.0, 4.0);
    let wt = array<f32, 5>(max(1.0 - lv, 0.0), max(1.0 - abs(lv - 1.0), 0.0), max(1.0 - abs(lv - 2.0), 0.0), max(1.0 - abs(lv - 3.0), 0.0), max(lv - 3.0, 0.0));
    let aa = 0.7 / P.zoom;
    var f = vec3<f32>(0.0);
    if (wt[0] > 0.0) { f += vec3<f32>(wt[0] * rough); }
    if (wt[1] > 0.0) {
        // Fieldstone: stones laid along the wall, the grain on each, a
        // tone of its own, dark gaps.
        let fs = fieldstone(vec2<f32>(uv.x * 0.75, uv.y));
        f += vec3<f32>(wt[1] * mix(rough * (0.92 + 0.36 * fs.y), 0.4, fs.x));
    }
    if (wt[2] > 0.0) {
        // Dressed stone: long blocks in courses along the wall.
        var c = courses(uv, 1.5, 0.6, 0.05);
        if (L3_LOOK == 2u) { c = courses(uv, 0.62, 0.26, 0.04); }
        let tool = 0.95 + 0.1 * vnoise(uv * 3.3 + 5.0);
        f += vec3<f32>(wt[2] * mix((0.88 + 0.22 * c.y) * tool, 0.5, c.x));
    }
    if (wt[3] > 0.0) {
        var b = vec3<f32>(1.0);
        if (R_LOOK == 0u) {
            // Brick with pale mortar; a steel band along each face, straps
            // across every 2.5 cells, a rivet where each meets the band.
            let c = courses(uv, 0.62, 0.26, 0.04);
            b = vec3<f32>(mix(0.82 + 0.3 * c.y, 1.25, c.x));
            let steel = vec3<f32>(0.95, 1.6, 2.1);
            let band = 1.0 - smoothstep(0.16 - aa, 0.16 + aa, face);
            let sx = abs(fract(uv.x / 2.5) - 0.5) * 2.5;
            let strap = 1.0 - smoothstep(0.14 - aa, 0.14 + aa, sx);
            let rivet = 1.0 - smoothstep(0.06 - aa, 0.06 + aa, length(vec2<f32>(sx, face - 0.08)));
            b = mix(b, steel * (0.85 + 0.5 * rivet), max(band, strap));
        } else if (R_LOOK == 1u) {
            // Ironbound granite: big grey blocks, iron bands along both
            // faces and heavy straps across every 2 cells, bolt heads.
            let c = courses(uv, 1.9, 0.75, 0.05);
            let grit = 0.94 + 0.12 * vnoise(uv * 4.1 + 2.0);
            b = vec3<f32>(mix((0.86 + 0.22 * c.y) * grit, 0.5, c.x));
            let iron = vec3<f32>(0.55, 0.56, 0.6);
            let band = 1.0 - smoothstep(0.22 - aa, 0.22 + aa, face);
            let sx = abs(fract(uv.x / 2.0) - 0.5) * 2.0;
            let strap = 1.0 - smoothstep(0.2 - aa, 0.2 + aa, sx);
            let by = fract(face / 0.45) - 0.5;
            let bolt = strap * (1.0 - smoothstep(0.07 - aa, 0.07 + aa, length(vec2<f32>(sx, by * 0.45))));
            let bolt2 = band * (1.0 - smoothstep(0.06 - aa, 0.06 + aa, length(vec2<f32>((fract(uv.x / 0.5) - 0.5) * 0.5, face - 0.11))));
            b = mix(b, iron * (1.0 + 0.9 * max(bolt, bolt2)), max(band, strap));
        } else {
            // Reinforced concrete: smooth cast panels 1.5 cells long with
            // formwork joints across, tie-bolt holes in pairs, a steel
            // angle along each face.
            let sx = abs(fract(uv.x / 1.5) - 0.5) * 1.5;
            let joint = 1.0 - smoothstep(0.03 - aa, 0.03 + aa, 0.75 - sx);
            let pan = hash2(vec2<f32>(floor(uv.x / 1.5), 5.0));
            let mottle = 0.95 + 0.08 * vnoise(uv * 2.2 + 8.0);
            b = vec3<f32>((0.93 + 0.1 * pan) * mottle * mix(1.0, 0.55, joint));
            let tie = 1.0 - smoothstep(0.06 - aa, 0.06 + aa, length(vec2<f32>(sx - 0.45, face - 0.55)));
            b *= 1.0 - 0.6 * tie * step(0.3, face);
            let angle = 1.0 - smoothstep(0.14 - aa, 0.14 + aa, face);
            b = mix(b, vec3<f32>(0.7, 0.74, 0.8), angle);
        }
        f += wt[3] * b;
    }
    if (wt[4] > 0.0) {
        var b = vec3<f32>(1.0);
        if (F_LOOK == 0u) {
            // Alloy plates spanning the wall, each its own faint shade.
            let pl = hash2(vec2<f32>(floor(uv.x / 2.0), 9.1));
            b = vec3<f32>(mix(0.92 + 0.16 * pl, 0.45, plate_seam(vec2<f32>(uv.x, face))));
        } else if (F_LOOK == 1u) {
            // Armour: long chamfered slabs, a raised spine down the wall
            // (brighter past the face's first half cell), vents across.
            let pl = hash2(vec2<f32>(floor(uv.x / 3.0), 3.3));
            let spine = smoothstep(0.45, 0.6, face);
            let sx = abs(fract(uv.x / 3.0) - 0.5) * 3.0;
            let seam = 1.0 - smoothstep(0.04 - aa, 0.04 + aa, 1.5 - sx);
            let vent = (1.0 - smoothstep(0.05 - aa, 0.05 + aa, abs(fract(uv.x / 0.3) - 0.5) * 0.3)) * step(abs(sx - 0.9), 0.35) * step(0.2, face) * (1.0 - spine);
            b = vec3<f32>((0.9 + 0.1 * pl) * (1.0 + 0.25 * spine) * (1.0 - 0.5 * seam) * (1.0 - 0.45 * vent));
        } else {
            // Shield lattice: a dark core under a hex lattice.
            let e = hex_edge(uv, 0.7);
            let line = 1.0 - smoothstep(0.03 - aa, 0.03 + aa, e);
            b = vec3<f32>(mix(0.95, 1.2, line));
        }
        f += wt[4] * b;
    }
    return f;
}

// Scree on open ground (the mountains look, 2026-12-12; the owner 08:47Z:
// the rock looked "placed on top or even floating a little instead of
// integrated into the ground"): the generator sheds stone off the rock
// onto the land at its foot, deepest just below it and in fans below its
// gullies (`levelgen::foot`), into open ground's byte 1 (`look`), 0-1
// here, bilinear over the cells round. Three review rounds settled the
// look: gravel in the ground's own hue a little toward the rock's (a
// rock-grey gravel read as a halo), stones one by one on a jittered grid,
// bigger and denser where the scree is deep (stones keyed to a distance
// drew contour rings), all laid on the soil under the plants and the
// slime, so the ground's plates, cracks and ripples go under it. Before
// it, a scan of the rock cells round each pixel stood in for the field:
// about 120 reads a pixel, which a lookup replaces.
fn scree_at(x: f32, y: f32) -> f32 {
    let fx = x - 0.5; let fy = y - 0.5;
    let ix = i32(floor(fx)); let iy = i32(floor(fy));
    let tx = fx - floor(fx); let ty = fy - floor(fy);
    var v = vec4<f32>(0.0);
    for (var k = 0; k < 4; k++) {
        let cx = clamp(ix + (k & 1), 0, i32(P.ww) - 1);
        let cy = clamp(iy + (k >> 1), 0, i32(P.wh) - 1);
        let g = ground[cidx(cx, cy)];
        v[k] = select(0.0, byte(g, 1u), (g & 15u) == AGAR);
    }
    return mix(mix(v.x, v.y, tx), mix(v.z, v.w, tx), ty);
}
// The soil's albedo `a` with the scree `sc` (0-1) laid over it at (x, y).
fn scree_over(a: vec3<f32>, x: f32, y: f32, sc: f32) -> vec3<f32> {
    let p = vec2<f32>(x, y);
    let lw = vec3<f32>(0.3, 0.59, 0.11);
    let gl = max(dot(a, lw), 1e-3);
    let ra = vec3<f32>(58.0, 58.5, 59.0) * rock_tint();
    let rl = max(dot(ra, lw), 1e-3);
    let gs = plain_soil(0.0);
    let gh = gs / max(dot(gs, lw), 1e-3);
    // The ragged outer edge: the field fades over a few cells, noise
    // breaks the line it fades along.
    let nr = vnoise(p * 0.22 + 17.0) * 0.6 + vnoise(p * 0.6 + 3.0) * 0.4;
    let deb = clamp(sc * (1.0 + 0.9 * (nr - 0.5)) * 1.25, 0.0, 1.0);
    if (deb <= 0.01) { return a; }
    let grav0 = mix(gh, ra / rl, 0.3) * gl * 0.95;
    let grav = mix(a, grav0, 0.55) * (0.94 + 0.12 * vnoise(p * 0.7));
    var stone = 0.0;
    var sn = vec2<f32>(0.0);
    var sh = 0.0;
    let cs = 0.85;
    let g0 = floor(p / cs);
    // A stone's centre sits 0.15-0.85 into its grid cell and its radius
    // is at most 0.42 of one, so it reaches at most 0.27 into the next:
    // only the 2 x 2 cells on the pixel's nearer side can hold it (the
    // 3 x 3 scan before 12-23 drew the same; the scree cost `base` 0.31
    // ms on the 1070, Engine's g6). Under zoom 3 the stones are not
    // drawn, so not looked for.
    let f = p / cs - g0;
    let o = select(vec2<f32>(0.0), vec2<f32>(-1.0), f < vec2<f32>(0.5));
    let n_st = select(0, 2, P.look_zoom > 3.0);
    for (var j = 0; j < n_st; j++) {
        for (var i = 0; i < 2; i++) {
            let g = g0 + o + vec2<f32>(f32(i), f32(j));
            if (hash2(g + 11.3) > deb * 1.15) { continue; }
            let ctr = (g + 0.15 + 0.7 * vec2<f32>(hash2(g + 3.1), hash2(g + 7.7))) * cs;
            let rad = cs * mix(0.16, 0.42, hash2(g + 5.9)) * (0.55 + 0.45 * deb);
            let v = (p - ctr) / rad;
            if (dot(v, v) < 1.0) { stone = 1.0; sn = v; sh = hash2(g + 2.2); }
        }
    }
    // Each stone a little dome lit from the key light (`LIGHT`); its
    // albedo carries it, as the plants' crowns do.
    let l = normalize(LIGHT);
    let nz = sqrt(max(1.0 - dot(sn, sn), 0.0));
    let lit = clamp(0.55 + 0.9 * dot(normalize(vec3<f32>(sn, nz + 0.2)), l), 0.45, 1.35);
    let stc = mix(ra / rl * gl * 1.15, grav0, 0.45) * (0.85 + 0.3 * sh) * lit;
    // Stones from zoom 4 in; farther out the gravel's flat tone alone.
    let g = mix(grav, stc, stone * smoothstep(3.0, 5.0, P.look_zoom));
    return mix(a, g, smoothstep(0.0, 0.4, deb) * 0.9);
}

// The ground's colour `c` at world point (x, y) with the hard terrain over
// it (`terrain_at`): the shadow it casts, then its top, lit, with an
// antialiased edge. Where the terrain covers the pixel whole, `base` takes
// `terrain_top` alone and never shades the ground under it.
// It works the terrain out again rather than taking `base`'s: held across
// `shaded`, the terrain's fields cost the 1070 0.15-0.18 ms at zoom 6 and
// 24 on the fork (registers; 2011eb65, Reports/view-cost-2026-11-15).
fn terrain_over(c0: vec3<f32>, x: f32, y: f32) -> vec3<f32> {
    let ta = terrain_at(x, y);
    if (!ta.near) { return c0; }
    let l = normalize(LIGHT);
    let cov = ta.cov;
    var c = c0;
    if (cov < 1.0) {
        // The shadow on the ground: the terrain a short way toward the
        // light, as far as its height casts; soft over about a cell.
        let ld = normalize(l.xy);
        let q = terrain(x + ld.x * TER_CAST, y + ld.y * TER_CAST);
        if (q.s > 0.0) {
            var reach = clamp(q.h * TER_SHADOW, 0.0, 1.0);
            if (q.face > 0.5) { reach = clamp((land_at(x + ld.x * TER_CAST, y + ld.y * TER_CAST) - land_at(x, y)) * TER_SHADOW * 0.6, 0.0, 1.0); }
            // Its edge is the offset terrain's own edge, antialiased over
            // two pixels (the planet review 11-15: the shaded side was a
            // soft band 20-25 px wide at zoom 24; it faded over the field's
            // 0.05-0.6, a cell or so).
            let qd = (q.s - TER_ISO) / max(length(q.grad), 1e-4);
            // No offset copy of the outline under rock (it read as a drop
            // shadow, so the rock floated); the long shadow from the
            // height (`sky_ray`) carries it. Only walls keep theirs.
            c *= 1.0 - TER_SHADE * reach * clamp(0.5 + 0.5 * qd * P.zoom, 0.0, 1.0) * q.wall;
        }
        // The contact shade (the mountains look's reviews, 12-12): the
        // ground at rock's foot sees less of the sky, on every side, so a
        // darker seam about a cell wide ties the rock to it (the terrain's
        // own field, which falls from the edge's `TER_ISO` to nothing about
        // two cells out). Not under walls, which keep their cast shadow.
        let ao = clamp(ta.t.s / TER_ISO, 0.0, 1.0);
        c *= 1.0 - TER_CONTACT * ao * ao * (1.0 - ta.t.wall);
    }
    var cv = cov;
    if (ta.t.s > 0.0 && ta.t.wall < 0.5 && ta.t.face < 0.5) {
        let p = vec2<f32>(x, y);
        let nb = vnoise(p * 2.2 + 41.0) - 0.5;
        cv = clamp(0.5 + (ta.d + 0.25 * nb) * P.zoom, 0.0, 1.0);
    }
    if (cv <= 0.0) { return c; }
    // The top: flat, beveled down to the edge within TER_BEVEL, the bevel
    // a little steeper the taller the terrain.
    var top = terrain_top(ta);
    // The foot: low rock is half buried in its own scree and the land's
    // soil, so it rises out of the ground rather than sitting on it.
    if (ta.t.wall < 0.5 && ta.t.face < 0.5) {
        let p = vec2<f32>(x, y);
        let nn = vnoise(p * 0.35 + 77.0) * 0.7 + vnoise(p * 0.8 + 5.0) * 0.3;
        let em = smoothstep(0.2, 1.6, 0.7 * ta.d + 0.35 * ta.t.rv + 1.4 * (nn - 0.5));
        let st = smoothstep(0.48, 0.62, vnoise(p * 0.85 + 9.0) * 0.6 + vnoise(p * 1.9 + 3.0) * 0.4);
        let scree = mix(c, top * 0.9, 0.25 + 0.45 * st);
        top = mix(scree, top, em);
    }
    if (caves_lit()) { top = cave_rock(top, under_sky); }
    return mix(c, top, cv);
}

// An absorbed walker (the engine's `ABSORB_BIT`, 11-14; art director:
// the turn should be an implosion, the absorbed half streaming into their
// survivors, not vanishing). For `ABSORB_STEPS` (0.5 s) after it is
// absorbed its slot still holds where it died and the steps since; it is
// drawn as a short bright streak pulled from there toward the condensed
// walkers round it: the centre of the engine's per-cell condensed count
// (`dcount`, after the slots) in the 9 x 9 cells round, so it lands on its
// survivors and the patch draws in as it thickens. It speeds up as it
// goes (the square of its age) and dims. For its first 0.3 s it also
// counts a fresh absorption in its fine cell (the grid's second half,
// above bit 16) for `prep`'s warm-white flash. It adds nothing to the body.
fn draw_absorbed(k: u32, dw: u32) {
    let w = walkers[k];
    if (!(w.x >= 0.0 && w.y >= 0.0 && w.x < f32(P.ww) && w.y < f32(P.wh))) { return; }
    let age = f32(dw & 0xFFFFu);
    let u = clamp(age / ABSORB_STEPS, 0.0, 1.0);
    let cx = i32(floor(w.x)); let cy = i32(floor(w.y));
    var pull = vec2<f32>(0.0);
    var tot = 0.0;
    let cells = P.dense_at + P.n_walk;
    for (var dy = -4; dy <= 4; dy++) {
        for (var dx = -4; dx <= 4; dx++) {
            let x = cx + dx; let y = cy + dy;
            if (x < 0 || y < 0 || x >= i32(P.ww) || y >= i32(P.wh)) { continue; }
            let c = f32(news[cells + u32(y) * P.ww + u32(x)]);
            pull += c * (vec2<f32>(f32(x), f32(y)) + 0.5 - vec2<f32>(w.x, w.y));
            tot += c;
        }
    }
    // At least a cell and a half: inside an even body the centre is
    // close, and a pull that short drew a tick, not a stream.
    if (tot > 0.0) { pull /= tot; }
    let pl = length(pull);
    if (pl > 1e-3) { pull *= max(pl, 1.5) / pl; }
    let head = vec2<f32>(w.x, w.y) + pull * u * u;
    let tail = vec2<f32>(w.x, w.y) + pull * max(u - 0.3, 0.0) * max(u - 0.3, 0.0);
    if (age < 9.0) {
        let kf = f32(P.fine);
        let gx = i32(floor((w.x - f32(P.ox)) * kf));
        let gy = i32(floor((w.y - f32(P.oy)) * kf));
        if (gx >= 0 && gy >= 0 && gx < i32(P.rw) && gy < i32(P.rh)) { atomicAdd(&fgrid[P.fhalf + u32(gy) * P.rw + u32(gx)], 1u << FG_ABSORB); }
    }
    // The streak in screen pixels, tail to head, brightest at the head.
    let a = (tail - vec2<f32>(P.cx, P.cy)) * P.zoom;
    let b = (head - vec2<f32>(P.cx, P.cy)) * P.zoom;
    let len = max(abs(b.x - a.x), abs(b.y - a.y));
    let steps = clamp(i32(ceil(len)), 1, 48);
    // The streak buffer (the specks' second half, `base`): up to 3 a pixel
    // at the head, so a streak shows warm-white over the bright body, where
    // a calm speck's light is all but off.
    let bright = 3.0 * (1.0 - 0.6 * u);
    let th = clamp(i32(P.zoom / 6.0), 1, 3);
    for (var j = 0; j <= steps; j++) {
        let f = f32(j) / f32(steps);
        let q = mix(a, b, f);
        let v = u32(round(bright * (0.35 + 0.65 * f)));
        // A pixel wide per 6 of zoom (a hair at zoom 12 read as texture).
        for (var ty = 0; ty < th; ty++) {
            for (var tx = 0; tx < th; tx++) {
                let px = i32(floor(q.x)) + tx; let py = i32(floor(q.y)) + ty;
                if (px < 0 || py < 0 || px >= i32(P.sw) || py >= i32(P.sh)) { continue; }
                atomicAdd(&specks[P.shalf + u32(py) * P.stride + u32(px)], v);
            }
        }
    }
}

// **A Mind status on the slime it holds** (Look A5, 2026-11-18; the 11-18
// reviews of Provoke and Still: "a stilled or provoked body has no look of
// its own"). A walker under a status (blind, sour, spin, provoke, still:
// the engine's Mind word, `mind_of`) lays a soft rose disc a cell across
// the radius round itself in the specks' third screen, below the droplets
// and members (a value under 256, layer 0: its strength in the low byte,
// `atomicMax`, so overlapping discs make one haze over the walkers held
// and the brightest is the walker itself). `base` tints the slime there
// toward the Mind cards' rose (`card_look`'s 255, 90, 190), so a status
// shows on the slime it holds, moves with it, and what the walkers do (a
// blind one walking straight, a spinning one curling, a still one
// stopped) shows in the rose. It fades over the status's last
// `mind_fade` steps, so how long is left reads too. One hue for the
// family, as the cards have; which status it is shows in the motion.
const MIND_T_VIEW: u32 = 0x1FFFFFFFu;
const MIND_HALO: f32 = 1.0;
const MIND_ROSE: vec3<f32> = vec3<f32>(255.0, 96.0, 196.0);
const MIND_TINT: f32 = 0.6;
fn draw_mind(k: u32, s: vec2<f32>) {
    let w = news[P.mind_at + k];
    let end = w & MIND_T_VIEW;
    let now = state[0] & MIND_T_VIEW;
    if ((w >> 29u) == 0u || now >= end) { return; }
    let fade = clamp(f32(end - now) / f32(P.mind_fade), 0.0, 1.0);
    let r = max(MIND_HALO * P.zoom, 1.5);
    let lo = vec2<i32>(floor(s - vec2<f32>(r)));
    let hi = vec2<i32>(ceil(s + vec2<f32>(r)));
    for (var qy = max(lo.y, 0); qy <= min(hi.y, i32(P.sh) - 1); qy++) {
        for (var qx = max(lo.x, 0); qx <= min(hi.x, i32(P.sw) - 1); qx++) {
            let d = distance(vec2<f32>(f32(qx) + 0.5, f32(qy) + 0.5), s);
            if (d >= r) { continue; }
            let v = u32(round(255.0 * fade * (1.0 - smoothstep(0.0, r, d))));
            if (v > 0u) { atomicMax(&specks[2u * P.shalf + u32(qy) * P.stride + u32(qx)], min(v, 255u)); }
        }
    }
}

// Every walker a speck of light at its own position (one thread a walker),
// counted a screen pixel; `base` adds and clears them.
// ---- The slime's own looks (Look B, 2026-11-19) ----
//
// The owner (00:08Z): "instead of having a single look to build multiple
// looks could eventually apply to different slimes". Each look is how that
// slime's own walkers lay their film, so it shows what the slime does.
const LOOK_THREADS: u32 = 1u;

// The Sprawler's threads: its explorers walk away from trail at 1.5 times
// the plain pace and only then join the mesh, so in the plain look its
// edge was a field of separate glowing beads (the baseline films, 11-19:
// planet 2's "fast threads" read as rows of dots). Here each walker lays
// its film along the way it has just come, `P.streak` cells behind it
// (its pace over `STREAK_SECS`), heaviest where it stands and tapering to
// nothing at the tail: a fast walker is a dash pointing where it goes, and
// walkers on one path overlap into a thread. The dash holds one walker in
// all, so the slime reads no bigger than it is and the thick body, the
// same walkers spread a little, looks as it did. (First cut, 11-19: every
// fine cell of the dash at up to a whole walker, which drew the loose
// walkers as fat slugs six cells long and filled planet 2's hub in as a
// thick body.) Its cut-off share runs down the dash with its count, so a
// cut-off walker's ash does too.
// Its speck is the same dash at the pixel: the walker's way over
// `STREAK_SECS` (`P.streak` cells, at most 48 pixels), `d` pixels wide at
// the walker and thinning to a pixel at the tail, each pixel lit as a
// walker's speck (`base`). At zoom 12 the Sprawler goes about 9 pixels a
// frame, so its dot jumped from place to place and read as a scatter of
// beads; the dash is where it has just been. Stepped a pixel at a time
// along the longer axis, so no pixel is lit twice.
fn speck_line(s: vec2<f32>, h: f32, d: i32, add: u32) {
    let dir = vec2<f32>(cos(h), sin(h));
    let len = min(P.streak * P.zoom, 48.0);
    let ax = abs(dir.x) >= abs(dir.y);
    let major = max(abs(dir.x), abs(dir.y));
    let n = max(i32(ceil(len * major)), 1);
    for (var j = 0; j <= n; j++) {
        let t = f32(j) / f32(n);
        let q = s - dir * (len * t);
        let dj = max(i32(round(f32(d) * (1.0 - 0.75 * t))), 1);
        for (var k = 0; k < dj; k++) {
            var qx = i32(floor(q.x)); var qy = i32(floor(q.y));
            if (ax) { qy += k - dj / 2; } else { qx += k - dj / 2; }
            if (qx >= 0 && qy >= 0 && qx < i32(P.sw) && qy < i32(P.sh)) { atomicAdd(&specks[u32(qy) * P.stride + u32(qx)], add); }
        }
    }
}

fn lay_streak(w: vec4<f32>, cnt: u32, kf: f32, lv: u32) {
    let dir = vec2<f32>(cos(w.z), sin(w.z));
    let m = clamp(i32(round(P.streak * kf)), 1, 12);
    let head = f32(cnt & 0xFFFFu);
    let cut = f32(cnt >> 16u);
    // Weights m + 1 - i for i = 0 (the walker) to m, summing to this.
    let sum = f32((m + 1) * (m + 2) / 2);
    for (var i = 0; i <= m; i++) {
        let f = f32(m + 1 - i) / sum;
        let p = w.xy - dir * (f32(i) / kf);
        let gx = i32(floor((p.x - f32(P.ox)) * kf));
        let gy = i32(floor((p.y - f32(P.oy)) * kf));
        if (gx < 0 || gy < 0 || gx >= i32(P.rw) || gy >= i32(P.rh)) { continue; }
        let add = u32(round(head * f)) | (u32(round(cut * f)) << 16u);
        if (add > 0u) { atomicAdd(&fgrid[u32(gy) * P.rw + u32(gx)], add); }
        // Its level (`lv`, the walker's `dcnt`) along the streak with the
        // same weights as its count (11-28): laid at the head alone, the
        // level over the streak's count made `prep`'s mean level up to
        // about 4 times too high round the head, crimson rims on orange
        // walkers. The share is rounded at random (a hash of the place), so
        // the level a cell gets is right on average: rounded to the
        // nearest, a level 1 walker's twelfth was 0 everywhere, and its
        // `head` multiple (as the count's) was 15 times too much, purple.
        let la = u32(floor(f32(lv) * f + fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453)));
        if (la > 0u && P.dense_at > 0u) { atomicAdd(&fgrid[P.fhalf + u32(gy) * P.rw + u32(gx)], la); }
    }
}

// **A condensed striker** (2026-11-20, the Enemy lane; the engine's
// `condense`, `Game::time_strikers`): a bead in the droplets' layer (the
// specks' third screen, layer 2), lit by the body's key light with its
// shadow as a droplet is, its radius by the walkers it holds (`cond`, 2
// to 4 with itself) and a slow pulse, its heat (deep orange to glowing
// gold, as a droplet cools) breathing with it. Where strikers bunch they
// read as hot cores in the body; as each is shot it shrinks a step.
// About 1.6 s a pulse at the run's 30 steps a second, each striker on its
// own phase so a crowd shimmers rather than blinks.
fn draw_striker(k: u32, s: vec2<f32>, cond: u32) {
    // Its own phase: a cheap mix of its slot (Knuth's multiplier).
    let ph = f32(state[0] % 48u) / 48.0 + f32((k * 2654435761u) >> 22u) / 1024.0;
    let beat = sin(6.2831853 * ph);
    // First try 0.22 + 0.09 a walker held, heat 11 +- 4: at zoom 12 a
    // striker read as a stray droplet, not a core (planet 2, 1:08).
    let rh = max(P.zoom * (0.30 + 0.14 * f32(min(cond, 4u))) * (1.0 + 0.12 * beat), 1.0);
    let h4 = u32(round(13.0 + 2.0 * beat));
    let l = normalize(LIGHT);
    let sh = -normalize(l.xy) * max(DROP_SHADOW * rh, 1.0);
    let pad = vec2<f32>(rh + 1.0);
    let lo = vec2<i32>(floor(s + min(sh, vec2<f32>(0.0)) - pad));
    let hi = vec2<i32>(ceil(s + max(sh, vec2<f32>(0.0)) + pad));
    for (var qy = max(lo.y, 0); qy <= min(hi.y, i32(P.sh) - 1); qy++) {
        for (var qx = max(lo.x, 0); qx <= min(hi.x, i32(P.sw) - 1); qx++) {
            let p = vec2<f32>(f32(qx) + 0.5, f32(qy) + 0.5);
            var v = 0u;
            if (distance(p, s) <= rh) {
                let o = (p - s) / rh;
                let n = normalize(vec3<f32>(o, sqrt(max(1.0 - dot(o, o), 0.0))));
                let f = u32(round(15.0 * clamp((dot(n, l) + 0.3) / 1.3, 0.0, 1.0)));
                v = (2u << 8u) | (h4 << 4u) | f;
            } else if (distance(p - sh, s) <= rh) {
                v = 1u << 8u;
            }
            if (v != 0u) { atomicMax(&specks[2u * P.shalf + u32(qy) * P.stride + u32(qx)], v); }
        }
    }
}

@compute @workgroup_size(256)
fn draw_specks(@builtin(global_invocation_id) gid: vec3<u32>) {
    let k = gid.x;
    if (k >= P.n_walk) { return; }
    var dw = 0u;
    if (P.dense_at > 0u) { dw = news[P.dense_at + k]; }
    if (P.lives != 0u && alive[k] < 0.0) {
        if ((dw & ABSORB_BIT) != 0u) { draw_absorbed(k, dw); }
        return;
    }
    let w = walkers[k];
    if (!(w.x >= 0.0 && w.y >= 0.0 && w.x < f32(P.ww) && w.y < f32(P.wh))) { return; }
    // A speck a walker, coloured by its news of food (C8, 2026-11-14): calm
    // (bits 0-9), leaning (10-19), bolting (20-31), the phases `panic_to`
    // in the engine steers by; it also counts the cut-off walkers a cell
    // for `prep`'s ashen fade. Each is a ramp of the walker's news age in
    // fifteenths, not a step at the lag (art director, 2026-11-14: a whole
    // piece crosses the lag within a tick or two, so a step snapped it from
    // gold to ash, then to red, at once). The ash runs from a third of the
    // lean before the lag to 4/3 lean past it (-1 s to +2 s at the 5 s lag
    // and 1.5 s lean), amber comes in over a third of the lean each side of
    // the lag, and red over a third each side of the lean's end; the fine
    // grid counts a walker 15 so its ash share keeps the ramp's steps.
    var lean = 0u;
    var bolt = 0u;
    var cnt = 15u;
    var cut = 0.0;
    // A mini-boss's member (2026-11-16): its lump + 1 in its word's bits
    // 25-27, when the game gives that lump a look. The engine spares members
    // withering and panic, so their news is not drawn (no ash, no amber or
    // red speck on a hunter crossing open ground); nor their condensing,
    // nor their ripeness (the engine keeps writing both): a member is the
    // lump's material and counts once, in `prep`'s body and its own count.
    let lump_k = (dw >> LUMP_SHIFT) & 7u;
    let member = P.n_lumps > 0u && lump_k != 0u && lump_k <= 4u && P.lumps[min(lump_k, 4u) - 1u].z >= 0.5;
    // A member of a buried body (`lump_here`'s `under`, Scott 12-02
    // 21:39Z: "It should disappear"): not in the sheet's count, so it is no
    // body and leaves no hole, and no bead; only its own count and its
    // lump's flag go in, for the heave and churn over it.
    let under = member && P.lump_bury[min(lump_k, 4u) - 1u] > 0.5;
    if (P.news_on == 1u && !member) {
        let heard = news[k];
        let now = state[0] + 1u;
        let age = f32(now - min(heard, now));
        let lag = f32(P.lag);
        let ln = max(f32(P.lean), 1.0);
        let a = smoothstep(lag - ln * 2.0 / 3.0, lag + ln * 4.0 / 3.0, age);
        let l = smoothstep(lag - ln / 3.0, lag + ln / 3.0, age);
        let b = smoothstep(lag + ln * 2.0 / 3.0, lag + ln * 4.0 / 3.0, age);
        cnt = 15u | (u32(round(a * 15.0)) << 16u);
        lean = u32(round(l * (1.0 - b) * 15.0));
        bolt = u32(round(b * 15.0));
        cut = l;
    }
    var add = select(1u, 0u, cut > 0.5) | (lean << 10u) | (bolt << 20u);
    // Condensing (`set_dense`, 11-14), all of it read off the walker's
    // word. A condensed walker is two walkers' worth: it counts twice in
    // the body and 15 in the fine grid's second half (`dcnt`), which
    // `prep` turns into the bronze's share. A ripening walker warms toward
    // it as its ripeness climbs (up to 4, about half the bronze at the
    // moment it condenses), so a body heats before it turns; one that
    // stops being ripe cools again. For 0.4 s after it condenses its speck
    // flares (`fresh`; 2 s at first read as noise, art director 11-14).
    var fresh = 0u;
    var dcnt = 0u;
    // A member is counted on its own (`FG_LUMP`, `prep`'s `lcb`), and its
    // lump's flag set in the cell (`FG_FLAGS`), so `prep` takes the look
    // of the lump that is there, not of the nearest centre.
    // A condensed striker (the engine's `condense`, 2026-11-20, the Enemy
    // lane): the walkers it holds (its word's top bits) count in the body
    // as walkers, so the slime's thickness is its mass; it is drawn as a
    // bead below. No bronze (the owner, 11-20: condensing's look "would
    // need to be much improved"; the old bronze read as a dead crust).
    var cond = 0u;
    if (member) {
        dcnt = 1u << FG_LUMP;
    } else if (P.dense_at > 0u) {
        if ((dw & DENSE_BIT) != 0u) {
            cond = 1u + min(dw >> 28u, 15u);
            cnt += 15u * (cond - 1u);
        } else if (P.ripe_at > 0u) {
            let r = clamp(f32(dw & 0xFFFFu) / f32(P.ripe_at), 0.0, 1.0);
            dcnt = u32(round(4.0 * r * r));
        } else {
            // **The slime's level** (2026-11-26, the engine's `GRADE_BITS`,
            // bits 12-14): summed a fine cell in the condensed bits, free
            // while nothing ripens (`ripe_at` 0, as the game runs), so
            // `prep` reads the mean level round the cell (`level_rgb`).
            dcnt = (dw >> 12u) & 7u;
        }
    }
    // The flare is calm brightness, which `base` lights as more walkers.
    add += fresh;
    // The walker in its fine cell for `prep`'s body (and, above bit 16,
    // counted cut off for its ashen fade); before the screen test, as
    // `prep` reads a rim past it.
    let kf = f32(P.fine);
    let gx = i32(floor((w.x - f32(P.ox)) * kf));
    let gy = i32(floor((w.y - f32(P.oy)) * kf));
    let streak = P.streak > 0.0 && !member && w.w == 0.0;
    // A streaking walker's level goes along its streak (`lay_streak`), not
    // at its head (below), when its level is laid at all.
    let lv_streak = streak && P.ripe_at == 0u && !member && cond == 0u;
    if (streak) { lay_streak(w, cnt, kf, select(0u, dcnt, lv_streak)); }
    if (gx >= 0 && gy >= 0 && gx < i32(P.rw) && gy < i32(P.rh)) {
        if (!streak && !under) { atomicAdd(&fgrid[u32(gy) * P.rw + u32(gx)], cnt); }
        // The Sleeper's crust: this walker dormant (low 16 bits) or awake
        // (high), for `dormant_share`.
        if (crust_look() && !member) {
            let dorm = ((life_words[k] >> 9u) & 3u) == 2u;
            atomicAdd(&fgrid[2u * P.fhalf + u32(gy) * P.rw + u32(gx)], select(1u << 16u, 1u, dorm));
        }
        // How fed it is (`fed_on`): its energy in 64ths over bits 8-31 and
        // a count in bits 0-7, for `prep`'s mean (the fed swell).
        if (fed_on() && !member && w.w == 0.0) {
            let fe = u32(round(clamp(alive[k], 0.0, 4.0) * 64.0));
            atomicAdd(&fgrid[2u * P.fhalf + u32(gy) * P.rw + u32(gx)], 1u | (fe << 8u));
        }
        if (dcnt > 0u && !lv_streak) { atomicAdd(&fgrid[P.fhalf + u32(gy) * P.rw + u32(gx)], dcnt); }
        // Its heading (the engine's walker word z) for the veins (`vein_mat`):
        // cos and sin each in 16 steps, 0 to 15, summed a fine cell over
        // bits 8-19 and 20-31, a count in bits 0-7, in the fourth block
        // (there only while the veins are on).
        if (P.veins > 0.0 && !member && w.w == 0.0) {
            let qc = u32(round((cos(w.z) + 1.0) * 7.5));
            let qs = u32(round((sin(w.z) + 1.0) * 7.5));
            atomicAdd(&fgrid[3u * P.fhalf + u32(gy) * P.rw + u32(gx)], 1u | (qc << 8u) | (qs << 20u));
        }
        if (member) { atomicOr(&fgrid[P.fhalf + u32(gy) * P.rw + u32(gx)], 1u << (FG_FLAGS + lump_k - 1u)); }
    }
    let s = vec2<f32>((w.x - P.cx) * P.zoom, (w.y - P.cy) * P.zoom);
    let px = i32(floor(s.x)); let py = i32(floor(s.y));
    if (px < 0 || py < 0 || px >= i32(P.sw) || py >= i32(P.sh)) { return; }
    // A walker an explosion threw (the engine's `fling`, 11-14) has 1 in
    // its fourth word while it flies: a hot speck, a pixel more each side
    // per 4 of zoom, so the fall shows as the mould itself in the air
    // and not only as the streak it lays. It counts 6 calm walkers a pixel
    // (the calm bits, 0-9, so it never reads as cut off).
    // Since the gun look (2026-11-15) it is a droplet drawn out along its
    // flight (its heading, the third word): a round head zoom / 4 pixels
    // across the radius and a tail that thins behind it over 0.8 of the
    // cells it flies a tick (the fourth word, from the engine's `fly`; at
    // least half a cell, at most three), so a fall or a shot's spray reads
    // as mould flying out, its frames joined into one motion, and not as a
    // spray of squares (the square was 2 zoom / 4 + 1 pixels a side: 13 x
    // 13 at zoom 24). A shot's spray droplet slows to a stop, so its tail
    // shortens as it lands.
    // The bold spray (11-15, the owner 21:37Z on the share A/B: "I see no
    // difference"): the droplets added 6 calm walkers a pixel, and a calm
    // walker's light falls to under 0.02 in the body (`base`), so over the
    // slime a droplet all but vanished and the two shares differed in 5 of
    // 30 frames. Now each droplet is drawn in its own screen of words (the
    // specks' third, `atomicMax` of a layer and a heat): a head zoom / 3.2
    // pixels across the radius and its tail, inside a dark rim zoom / 12
    // pixels wide (at least one), so it reads over the bright body and
    // the dark ground alike. A shot's spray droplet (the engine writes its
    // flight below 0) is a killed walker blown out: hot while it is fast
    // (white-hot until 11-18, now the slime's gold glowing), cooling to
    // deep orange as it slows to land. A blast's fall is living mould and
    // keeps its gold.
    // In the slime's material (Look A3, 2026-11-18): the dark rim was an
    // ink outline, a cartoon chip beside a body drawn with light (the
    // 11-17 review: "outlined shapes in a different style from the slime
    // they come from"). Now a droplet is a bead in the slime's gold, lit by
    // the body's key light with its tight wet glint, so its upper left
    // catches the light and its lower right falls darker, and where the rim
    // stood it casts a soft shadow down and away from the light onto what
    // is under it. The shaded limb and the shadow keep it apart from the
    // bright body as the rim did.
    if (P.mind_at != 0u && w.w == 0.0) { draw_mind(k, s); }
    if (cond > 0u && w.w == 0.0) { draw_striker(k, s, cond); }
    if (w.w != 0.0) {
        let spray = w.w < 0.0;
        let fl = abs(w.w);
        var rh = max(P.zoom / 3.2, 1.0);
        var len = max(clamp(0.8 * fl, 0.5, 3.0) * P.zoom, 2.0);
        // The Sporer's spores (`SlimeLook::Spores`, 11-21): a spore in
        // flight is a seed, not a shot, so it is a smaller round bead
        // with a short tail (`SPORE_HEAD`, `SPORE_TAIL`). At a droplet's
        // size and tail, the few hundred in flight at 1:00 on planet 5
        // read as a rain of tracers, the fight's own mark.
        if (spore_flying(k, w.w)) {
            rh = max(rh * SPORE_HEAD, 1.0);
            len = max(min(len, SPORE_TAIL * P.zoom), 1.0);
        }
        // A boss's member in the air (`lump_lift`: a leap, a mortar's
        // lob) swells toward the top of its arc, nearer the eye, so a
        // shell reads as going up over a wall and coming down (Scott 12-02
        // 23:24Z: the Siege's shell "doesn't look clearly like it's going
        // over the wall").
        if (member) { rh = rh * (1.0 + DROP_LIFT_SWELL * clamp(P.lump_lift[min(lump_k, 4u) - 1u], 0.0, 1.0)); }
        let dir = vec2<f32>(cos(w.z), sin(w.z));
        let tail = s - dir * len;
        let l = normalize(LIGHT);
        // The shadow: the droplet's own shape, put DROP_SHADOW head radii
        // away from the light (screen pixels; the light's own direction on
        // the ground), at least a pixel.
        let sh = -normalize(l.xy) * max(DROP_SHADOW * rh, 1.0);
        // Heat by its flight a tick: about 0.9 cells for the fastest
        // droplet as it leaves (`spray_reach` 7 over 0.45 s; its tail at
        // zoom 12 about 9 pixels), under 0.2 as the slowest lands.
        // Four bits: 0 a blast's living fall (gold), 1-15 a spray's heat
        // from landing to leaving.
        var heat = 0.0;
        if (spray) { heat = clamp((fl - 0.2) / 0.6, 0.0, 1.0); }
        // Its level (the engine's `GRADE_BITS`, kept while it flies, read
        // as the body's are above), bits 10-12, so the droplet is the
        // colour of the slime it came out of (`drop_rgb`).
        var lv = 0u;
        if (P.dense_at > 0u && P.ripe_at == 0u && (dw & DENSE_BIT) == 0u) { lv = (dw >> 12u) & 7u; }
        let pad = vec2<f32>(rh + 1.0);
        let lo = vec2<i32>(floor(min(s, tail) + min(sh, vec2<f32>(0.0)) - pad));
        let hi = vec2<i32>(ceil(max(s, tail) + max(sh, vec2<f32>(0.0)) + pad));
        for (var qy = max(lo.y, 0); qy <= min(hi.y, i32(P.sh) - 1); qy++) {
            for (var qx = max(lo.x, 0); qx <= min(hi.x, i32(P.sw) - 1); qx++) {
                let p = vec2<f32>(f32(qx) + 0.5, f32(qy) + 0.5);
                let t = clamp(dot(s - p, dir) / len, 0.0, 1.0);
                let r = rh * (1.0 - 0.7 * t);
                let on = s - dir * (t * len);
                let d = distance(p, on);
                // The layer: 2 the droplet (its heat in bits 4-7, the tail
                // cooler than the head; how squarely it faces the light in
                // bits 0-3), 1 its shadow.
                var v = 0u;
                if (d <= r) {
                    var h4 = 0u;
                    if (spray) { h4 = 1u + u32(round(14.0 * heat * (1.0 - 0.5 * t))); }
                    // A bead's normal: out from its axis, up by what is
                    // left of a sphere's radius.
                    let o = (p - on) / max(r, 0.5);
                    let n = normalize(vec3<f32>(o, sqrt(max(1.0 - dot(o, o), 0.0))));
                    let f = u32(round(15.0 * clamp((dot(n, l) + 0.3) / 1.3, 0.0, 1.0)));
                    v = (lv << 10u) | (2u << 8u) | (h4 << 4u) | f;
                    // A mini-boss's member in flight (a pouncer's leap, a
                    // mortar's shell) keeps its lump's colour (bit 13, its
                    // lump in bits 14-15): drawn in its level's colour, the
                    // whole leaping body read as orange slime flung along
                    // (the mini-boss look thread, 2026-12-02).
                    if (member) { v |= (1u << 13u) | ((lump_k - 1u) << 14u); }
                } else {
                    let ts = clamp(dot(s - (p - sh), dir) / len, 0.0, 1.0);
                    if (distance(p - sh, s - dir * (ts * len)) <= rh * (1.0 - 0.7 * ts)) { v = 1u << 8u; }
                }
                if (v != 0u) { atomicMax(&specks[2u * P.shalf + u32(qy) * P.stride + u32(qx)], v); }
            }
        }
        return;
    }
    // A mini-boss's member (2026-11-16) is drawn as itself, at every zoom:
    // a round dot in its lump's core colour (`base`, the specks' third
    // screen as layer 3, over the droplets), bright by its energy and
    // turning to its lump's hit colour by the hits it has taken. In a thick
    // body a calm speck's light is all but off, so members would not show
    // as ordinary specks. The word for `atomicMax`: hits on top (a hit
    // member's dot wins its pixel), then energy, the layer, the lump (bits
    // 4-5, for its fade and fill), the look.
    if (under) { return; }
    if (member) {
        let lk = min(u32(P.lumps[lump_k - 1u].z + 0.5), 15u);
        let hits = min(dw >> 28u, 15u);
        // Its energy (`alive`, with lives on) in eighths of `LUMP_FULL`:
        // a fed member burns bright, one run down far from food dims.
        var e8 = 8u;
        if (P.lives != 0u) { e8 = u32(round(8.0 * clamp(alive[k] / LUMP_FULL, 0.0, 1.0))); }
        let v = (hits << 14u) | (e8 << 10u) | (3u << 8u) | ((lump_k - 1u) << 4u) | lk;
        let r = max(P.zoom / 8.0, 0.6);
        let lo = vec2<i32>(floor(s - vec2<f32>(r + 1.0)));
        let hi = vec2<i32>(ceil(s + vec2<f32>(r + 1.0)));
        for (var qy = max(lo.y, 0); qy <= min(hi.y, i32(P.sh) - 1); qy++) {
            for (var qx = max(lo.x, 0); qx <= min(hi.x, i32(P.sw) - 1); qx++) {
                let p = vec2<f32>(f32(qx) + 0.5, f32(qy) + 0.5);
                if (distance(p, s) <= max(r, 0.71)) { atomicMax(&specks[2u * P.shalf + u32(qy) * P.stride + u32(qx)], v); }
            }
        }
        return;
    }
    // Living goo (11-28, the owner's "work on the transition between the
    // thick slime and the individual walker"): a loose walker, four or
    // fewer on the 3 x 3 cells round it (the look's byte 1), is joined to
    // each walker within 2.3 cells by a neck of film, so a few walkers are
    // beads on threads of the same goo, not dots in separate discs. This
    // walker lays its half of the neck, to the midpoint, into the fine grid
    // as a share of a walker that thins away from it; the other walker
    // lays the other half, so the two meet. A neck thins with its length,
    // to nothing at 2.3 cells, so one forms and breaks smoothly as walkers
    // part (at full weight to the cut-off, necks popped in and out). The
    // other end is the centre of the walker's cell (the view has no list
    // of walkers by place); the blur hides the half-cell error. Its level
    // goes with it, so a neck keeps the colour of the walkers it joins.
    // Not the old looks (8, 9), whose lone walkers are their own domes.
    var bead = false;
    if (P.slime_look != 8u && P.slime_look != 9u) {
        let cx0 = i32(floor(w.x)); let cy0 = i32(floor(w.y));
        var c9 = 0u;
        for (var dy = -1; dy <= 1; dy++) {
            for (var dx = -1; dx <= 1; dx++) { c9 += (look[cidx(cx0 + dx, cy0 + dy)] >> 8u) & 255u; }
        }
        bead = c9 <= 4u;
        if (bead) {
            var lvb = 0u;
            if (P.dense_at > 0u && P.ripe_at == 0u && (dw & DENSE_BIT) == 0u) { lvb = (dw >> 12u) & 7u; }
            for (var by = -2; by <= 2; by++) {
                for (var bx = -2; bx <= 2; bx++) {
                    if (bx == 0 && by == 0) { continue; }
                    let oc = (look[cidx(cx0 + bx, cy0 + by)] >> 8u) & 255u;
                    if (oc == 0u) { continue; }
                    let tgt = vec2<f32>(f32(cx0 + bx) + 0.5, f32(cy0 + by) + 0.5);
                    let dv = tgt - w.xy;
                    let dl = length(dv);
                    if (dl > BRIDGE_LEN || dl < 0.3) { continue; }
                    let fade = 1.0 - smoothstep(0.5 * BRIDGE_LEN, BRIDGE_LEN, dl);
                    let steps = max(i32(ceil(dl * 0.5 * kf * 1.5)), 1);
                    for (var j = 1; j <= steps; j++) {
                        let tt = f32(j) / f32(steps);
                        let p = w.xy + dv * (0.5 * tt);
                        let qx = i32(floor((p.x - f32(P.ox)) * kf));
                        let qy = i32(floor((p.y - f32(P.oy)) * kf));
                        if (qx < 0 || qy < 0 || qx >= i32(P.rw) || qy >= i32(P.rh)) { continue; }
                        let wgt = u32(round(3.0 * BRIDGE_W * fade * (1.0 - 0.5 * tt) / f32(steps)));
                        if (wgt > 0u) {
                            atomicAdd(&fgrid[u32(qy) * P.rw + u32(qx)], wgt);
                            let lw = u32(round(f32(lvb) * f32(wgt) / 15.0));
                            if (lw > 0u && P.dense_at > 0u) { atomicAdd(&fgrid[P.fhalf + u32(qy) * P.rw + u32(qx)], lw); }
                        }
                    }
                }
            }
        }
    }
    // A cut-off walker's speck grows with the zoom (a pixel a walker was
    // lost at zoom 6: 195 of them in a cut piece did not read), up to 4 x 4
    // pixels.
    // Every speck grows with the zoom, to zoom / 3 pixels up to 4 (calm
    // ones too since the owner's playtest, 11-14: lone walkers read dim);
    // from 3 pixels its corners are left off, so it is a dot, not a square.
    let d = clamp(i32(round(P.zoom / 3.0)), 1, 4);
    // A bead's speck is a dot even on a streaking look (the Sprawler):
    // its dash over the neck read as an orange tracer, not a drop.
    if (P.streak > 0.0 && !bead) { speck_line(s, w.z, d, add); return; }
    for (var dy = 0; dy < d; dy++) {
        for (var dx = 0; dx < d; dx++) {
            if (d >= 3 && (dx == 0 || dx == d - 1) && (dy == 0 || dy == d - 1)) { continue; }
            let qx = px + dx - d / 2; let qy = py + dy - d / 2;
            if (qx >= 0 && qy >= 0 && qx < i32(P.sw) && qy < i32(P.sh)) { atomicAdd(&specks[u32(qy) * P.stride + u32(qx)], add); }
        }
    }
}

// A flung walker's droplet (`draw_specks`, the bold spray, 11-15): a
// blast's living fall, and a shot's spray from fast (hot) to landing
// (cool). Since 11-18 a lit bead with a shadow, not a chip in a dark rim
// (`DROP_RIM` (34, 18, 6) at 0.8, a rim zoom / 12 pixels wide).
// The shadow: how far it falls from the droplet in head radii, and how
// much light it takes from what is under it.
const DROP_SHADOW: f32 = 0.9;
// A loose walker's neck to a neighbour (`draw_specks`, living goo,
// 11-28): its weight, in the fine grid's walker count (a walker is 15),
// over the half it lays, and the longest, in cells.
const BRIDGE_W: f32 = 5.0;
const BRIDGE_LEN: f32 = 2.3;
// A flying spore's head, a share of a droplet's, and its longest tail in
// cells (`SlimeLook::Spores`, 11-21).
const SPORE_HEAD: f32 = 0.8;
const SPORE_TAIL: f32 = 0.35;
// Whether walker `k`, its fourth word `fw`, is a spore in flight: with
// the Sporer's look, flying (`fw` above 0) and neither flung by a blast
// nor sown (the engine's life word, bits 13 and 15; `FLUNG`, `SOWN` in
// `engine.wgsl`), which needs the life words bound (`look_spare0`).
fn spore_flying(k: u32, fw: f32) -> bool {
    if (P.slime_look != 7u || P.look_spare0 == 0u || fw <= 0.0) { return false; }
    return (life_words[k] & 0xA000u) == 0u;
}
const DROP_SHADE: f32 = 0.5;
// The bead's shading: the body's curve (`shaded`, 1 + 1.25 (n.l - l.z),
// floor 0.3) made a bead a few pixels across mostly its dark limb, a
// brown pebble at zoom 6, so a gentler slope and a higher floor.
const DROP_SLOPE: f32 = 0.8;
const DROP_FLOOR: f32 = 0.55;
// A shot's spray: a killed walker blown out, the slime's gold while it is
// fast, glowing this share of the way to `DROP_HEAT` over its shading
// (so even the fastest keeps a shaded side), cooling to deep orange as it
// slows to land. A blast's fall is living mould: gold, no glow.
// (Tried 11-18 and not kept: the 11-15 white-hot (`DROP_HOT` (255, 246,
// 214)) at 0.6 and at 0.3 over a base a fifth to a third of the way to
// it: pale cream or grey-brown seeds, not the slime.)
const DROP_GLOW: f32 = 0.4;
const DROP_HEAT: vec3<f32> = vec3<f32>(255.0, 238.0, 180.0);
const DROP_GOLD: vec3<f32> = vec3<f32>(255.0, 196.0, 70.0);
const DROP_COOL: vec3<f32> = vec3<f32>(238.0, 118.0, 24.0);
// A droplet's colour before its light: the slime it came out of (Look A,
// 11-28). Until then every droplet was the plain slime's gold, so round a
// squad on a crimson or violet level (`level_rgb`, kept 11-28) or a lemon
// Swarmer the spray flew out as pale gold seeds, a second material beside
// the body. Now the plain gold and its cooling orange carry the species'
// hue as the body does (`species_hue` over `MOULD_GOLD`), and a droplet
// with a level takes that level's colour, lifted as `DROP_GOLD` is over
// the gold while it is fast and a quarter darker as it lands. A spray's
// heat glow (`DROP_GLOW`) stays on top in `base`, so a fresh one is still
// hot out of the hit.
fn drop_rgb(lv: f32, spray: bool, hh: f32) -> vec3<f32> {
    let sp = species_hue() / MOULD_GOLD;
    var fast = DROP_GOLD * sp;
    var slow = DROP_COOL * sp;
    if (lv > 0.0) {
        let b = level_rgb(lv);
        fast = min(b * (DROP_GOLD / MOULD_GOLD), vec3<f32>(255.0));
        slow = b * DROP_LAND;
    }
    if (!spray) { return min(fast, vec3<f32>(255.0)); }
    return min(mix(slow, fast, hh), vec3<f32>(255.0));
}
const DROP_LAND: f32 = 0.75;
// A boss member's droplet: its skin toward its core's light by this.
const DROP_LUMP_CORE: f32 = 0.35;
// Off the map in the shaded view: darker than any ground or rock.
const BACK: vec3<f32> = vec3<f32>(6.0, 8.0, 10.0);
// The micro-look's strength: the first cut (one) read only as a faint
// grain at zoom 12 over ground at about 40 in grey.
const PLAIN_AMP: f32 = 2.0;
const FILM_LIFT_A: f32 = 0.01;
const FILM_LIFT_B: f32 = 0.05;
const OFF_MAP_RGB: vec3<f32> = vec3<f32>(12.0, 13.0, 16.0);

// A measuring aid (off in the game): with it on, each shaded pixel is drawn
// as its class instead (red: 10 soil, 20 rock, 30 soft rock, 40 rubble,
// 50 crystal, 70 water, 80 off the map; green: the slime film's thickness
// x 255; blue: soft rock's health x 255), so a frame from a build with it
// registers every pixel of the same frame from the game's build. Used for
// the value-order tables (Reports/value-order-2026-11-15).
const DEBUG_ID: bool = false;
fn debug_id(x: f32, y: f32) -> vec3<f32> {
    if (x < 0.0 || y < 0.0 || x >= f32(P.ww) || y >= f32(P.wh)) { return vec3<f32>(80.0, 0.0, 0.0); }
    let g = ground[cidx(i32(floor(x)), i32(floor(y)))];
    let k = g & 15u;
    var cls = 10.0;
    if (k == ROCK) { cls = 20.0; } else if (k == WALL) { cls = 30.0; } else if (k == RUBBLE) { cls = 40.0; } else if (k == DOOR) { cls = 60.0; }
    else if (k == CRYSTAL) { cls = 50.0; } else if (k == WET) { cls = 70.0; }
    return vec3<f32>(cls, clamp(film_th(x, y), 0.0, 1.0) * 255.0, byte(g, 1u) * 255.0);
}

@compute @workgroup_size(16, 16)
fn base(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    if (x >= P.sw || y >= P.sh) { return; }
    var c = BACK;
    if (in_minimap(x, y)) {
        // A one-pixel frame round it, the world inside, the camera's view
        // as a white outline.
        if (x + 1u == P.mx || x == P.mx + P.mw || y + 1u == P.my || y == P.my + P.mh) {
            c = vec3<f32>(120.0, 126.0, 132.0);
        } else {
            let per = f32(P.ww) / f32(P.mw);
            let u = f32(x - P.mx);
            let v = f32(y - P.my);
            c = boxed(u * per, v * per, per, min(u32(ceil(per)), 4u));
            let s = f32(P.mw) / f32(P.ww);
            let x0 = P.cx * s;
            let y0 = P.cy * s;
            let x1 = (P.cx + f32(P.sw) / P.zoom) * s;
            let y1 = (P.cy + f32(P.sh) / P.zoom) * s;
            let inside = u + 1.0 >= x0 && u <= x1 && v + 1.0 >= y0 && v <= y1;
            let edge = abs(u - x0) < 1.0 || abs(u - x1) < 1.0 || abs(v - y0) < 1.0 || abs(v - y1) < 1.0;
            if (inside && edge) { c = vec3<f32>(235.0, 235.0, 235.0); }
        }
    } else {
        let wx = P.cx + f32(x) / P.zoom;
        let wy = P.cy + f32(y) / P.zoom;
        let fx = P.cx + (f32(x) + 0.5) / P.zoom;
        let fy = P.cy + (f32(y) + 0.5) / P.zoom;
        if (P.shade == 1u && P.look_zoom >= 1.0) {
            // Shaded from the fields, smooth between cells at any zoom.
            // On the screen's own zoom, not the drawn picture's (owner,
            // 12-03: "zooming out as far as possible, the slime turns all
            // yellow"): at World detail 50% zoom 1 is half a pixel a cell,
            // and the far view below took it, its slime the level's
            // colour, flat and unlit. `prep` covers the cells shown there
            // (`View::record_with`).
            // Where rock or a wall covers the pixel whole, its top is all
            // that shows: the ground under it is not shaded (performance
            // thread, 11-15: rock and the dark beyond the map's edge, which
            // is rock, were shaded and then painted over; at zoom 1 that is
            // most of the screen on a map smaller than it).
            let ta = terrain_at(fx, fy);
            let n = atomicExchange(&specks[y * P.stride + x], 0u);
            // Rock's outer cells blend into the scree at its foot
            // (`terrain_over`), so they take the ground's path too.
            let foot_px = ta.near && ta.t.wall < 0.5 && ta.t.face < 0.5 && ta.d < 1.8;
            if (ta.cov >= 1.0 && !foot_px) {
                speck_gem = 1.0;
                var top = terrain_top(ta);
                if (caves_lit()) { top = cave_rock(top, sky_at(fx, fy)); }
                c = door_over(top, fx, fy, false);
                // The specks' light needs the body count only where a
                // walker is.
                under_body = 0.0;
                under_lump = 0.0;
                if ((n & 1023u) != 0u) { let mu = mat_at(fx, fy); under_body = mu.body; under_lump = mu.lump; }
            } else {
                tree_i = y * P.stride + x;
                c = shaded(fx, fy, 0.75 / f32(P.fine));
                c = terrain_over(c, fx, fy);
                if (ta.near) { c = door_over(c, fx, fy, true); }
            }
            // Off the map: its own dark value, under any rock (the planet
            // review 11-15: cave rock was the backdrop's grey, so the map's
            // edge vanished). Off-world cells still stand as rock, so the
            // map is rimmed by rock that fades into the dark over a cell.
            let outside = max(max(-fx, fx - f32(P.ww)), max(-fy, fy - f32(P.wh)));
            if (outside > 0.0) { c = mix(c, OFF_MAP_RGB, smoothstep(0.0, 1.5, outside)); }
            // Each calm walker a point of light (owner's playtest, 11-14
            // 04:50Z: "single individual walkers should be brighter"). It
            // was 0.048 of white added a walker, so a lone explorer on bare
            // ground was a faint pixel. Now its light is a share of the way
            // to the speck colour that falls with the square of the walkers
            // a cell round it (from the wide count, `prep`): about 0.5 for a
            // walker alone (0.13 a cell under a 1.1-cell Gaussian), under
            // 0.02 in the body (1 a cell and up). A share falling linearly
            // with the wide count left the body's middle a starfield. So a
            // lone walker reads plainly and the dense body keeps a calm,
            // moving grain (its flow) without going white.
            var n0 = BODY_N;
            if (P.body_density > 0.0) { n0 = BODY_N * max(P.body_density / BODY_DENSITY, 0.05); }
            let dens = -log(max(1.0 - under_body, 0.004)) * n0 / 25.0;
            let per = 0.95 / (1.0 + (dens / 0.35) * (dens / 0.35));
            var lit = 1.0 - pow(1.0 - per, f32(n & 1023u));
            // Not on a crystal's faces unless the slime films it there
            // (polish review 11-23, finding 14: the Sprawler's dashes ran
            // over the crystals like scratches). The crystal stands above
            // the ground the walkers cross; where their film lies on it,
            // `shaded` already draws the slime over the faces (`speck_gem`).
            lit *= speck_gem;
            // Living goo (11-28): the speck is the light on a wet bead of the
            // slime's own colour, the colour here lifted, at 60% (it was
            // pale gold, 255, 222, 130, at 92%, the same over every slime and
            // level: over a red body a cream starfield, the layer audit's
            // fifth "filter"). The old looks keep their gold.
            let old_look = P.slime_look == 8u || P.slime_look == 9u;
            var own = min(c * 1.35 + vec3<f32>(38.0, 30.0, 18.0), vec3<f32>(255.0));
            if (old_look) { own = vec3<f32>(255.0, 222.0, 130.0); }
            // Over a mini-boss's body a streaking slime's dashes (the
            // Sprawler's) are all but off, the cut-off and bolting colours
            // below too (the owner, 12-02: "lots of tiny lines in some
            // frames"): when the slime round a boss was cut off from food,
            // its walkers' amber dashes crossed the body by the hundred and
            // hid it. Its own members still show as its dots.
            let off_boss = select(1.0, 1.0 - DASH_OFF_BOSS * clamp(under_lump, 0.0, 1.0), P.streak > 0.0);
            let dashes = P.slime_look == 1u && P.streak > 0.0;
            lit *= off_boss;
            c = mix(c, select(own, THREAD_RGB, dashes), lit * select(0.6, 0.92, old_look));
            // An absorbed walker's streak (`draw_absorbed`) takes its
            // warm-white outright, as the phases below do.
            let hot = atomicExchange(&specks[P.shalf + y * P.stride + x], 0u);
            c = mix(c, ABSORB_RGB, min(f32(hot) * 0.3, 0.9));
            // A flung walker's droplet (`draw_specks`, the bold spray): its
            // shadow on what is under it, then the droplet, lit by the
            // body's key light with the dense body's wet glint (`shaded`:
            // exponent 14 + 30 x 0.95), a spray's colour by its heat.
            let drop = atomicExchange(&specks[2u * P.shalf + y * P.stride + x], 0u);
            // A Mind status (`draw_mind`): its haze over the slime it holds,
            // and its walkers' own cores wherever they are.
            if (drop > 0u && drop < 256u) {
                let a = f32(drop) / 255.0;
                let on = max(smoothstep(0.05, 0.4, under_body), smoothstep(0.6, 0.9, a));
                c = mix(c, MIND_ROSE, MIND_TINT * a * on);
            }
            if ((drop >> 8u) == 1u) { c *= 1.0 - DROP_SHADE; }
            if (((drop >> 8u) & 3u) == 2u) {
                let h4 = (drop >> 4u) & 15u;
                var hh = 0.0;
                if (h4 > 0u) { hh = f32(h4 - 1u) / 14.0; }
                var dc = drop_rgb(f32((drop >> 10u) & 7u), h4 > 0u, hh);
                if (((drop >> 13u) & 1u) == 1u) {
                    let li = (drop >> 14u) & 3u;
                    let lk = u32(P.lumps[li].z + 0.5);
                    dc = mix(dc, mix(lump_skin(lk), lump_core(lk), DROP_LUMP_CORE), clamp(P.lump_fade[li], 0.0, 1.0));
                }
                let fl = f32(drop & 15u) / 15.0 * 1.3 - 0.3;
                let lz = normalize(LIGHT).z;
                let shade = clamp(1.0 + DROP_SLOPE * (fl - lz), DROP_FLOOR, 1.4);
                let spec = pow(max(fl, 0.0), 42.0) * 1.1;
                var lit = dc * shade + vec3<f32>(255.0, 250.0, 236.0) * spec;
                lit = mix(lit, DROP_HEAT, DROP_GLOW * hh * hh * (3.0 - 2.0 * hh));
                c = mix(c, min(lit, vec3<f32>(255.0)), 0.95);
            }
            // A mini-boss's member (`draw_specks`): its lump's core colour
            // (cyan as a leech drinks), white-hot by the hits it has taken,
            // going out with its lump's look as it fades.
            if (((drop >> 8u) & 3u) == 3u) {
                let lk = drop & 15u;
                let li = (drop >> 4u) & 3u;
                let hit = min(f32((drop >> 14u) & 15u) / 2.0, 1.0);
                let e = f32((drop >> 10u) & 15u) / 8.0;
                let mc = mix(lump_glow(lk, P.lump_fill[li]), lump_hit(lk), hit);
                c = mix(c, mc, mix(LUMP_SPECK * (0.3 + 0.7 * e), 0.95, hit) * clamp(P.lump_fade[li], 0.0, 1.0));
            }
            // Cut-off walkers' specks take their phase's colour outright
            // (added light was lost on the bright body: no pixel of a
            // bolting piece read red on the first film).
            c = mix(c, vec3<f32>(255.0, 178.0, 40.0), min(f32((n >> 10u) & 1023u) * (0.4 / 15.0), 0.75) * off_boss);
            // The bolt's share 0.6 a walker (was 0.5) since the living goo
            // (11-28): the speck under it is the slime's own colour, not the
            // warm pale gold, so at 0.5 a bolting walker on a greyed piece
            // read brick (173, 76, 59), not red.
            c = mix(c, vec3<f32>(235.0, 52.0, 40.0), min(f32(n >> 20u) * (0.6 / 15.0), 0.85) * off_boss);
            // The squads' energy shields over the slime and ground, under
            // the soldiers (drawn after, `draw_marks`).
            if (P.shield_at > 0u) { c = shield_px(c, fx, fy); }
            // Rock and walls only dim: the scent there is 0, and its lines
            // would trace their faces.
            if (P.scent_view != 0u) {
                if (ta.cov >= 1.0) { c *= 0.32; } else { c = scent_view(c, fx, fy); }
            }
            if (DEBUG_ID) { c = debug_id(fx, fy); }
        } else if (fx >= 0.0 && fy >= 0.0 && fx < f32(P.ww) && fy < f32(P.wh)) {
            if (P.zoom >= 1.0) {
                c = cell(fx, fy);
            } else {
                // Zoomed out: the mean of the cells under the pixel (up to
                // 4 x 4 samples), so thin tubes fade rather than flicker.
                let size = 1.0 / P.zoom;
                c = boxed(wx, wy, size, min(u32(ceil(size)), 4u));
            }
            if (P.scent_view != 0u && P.shade == 1u) { c = scent_view(c, fx, fy); }
        }
    }
    out[y * P.stride + x] = pack(c);
}

const DISC: u32 = 0u;
const RING: u32 = 1u;
const RECT: u32 = 2u;
const FRAME: u32 = 3u;
const BAR: u32 = 4u;
const GLYPH: u32 = 5u;
const LINE: u32 = 6u;
const SOLDIER: u32 = 7u;
const BUILDING: u32 = 8u;
const STREAK: u32 = 9u;
const FLASH: u32 = 10u;
const ANIMAL: u32 = 12u;

// ---- The soldier ----
//
// First drawn from shapes in the shader (shadow, pack, shoulders, arms,
// rifle, helmet, lit by the world's light). The owner compared it blind
// against the same design as an SVG sprite and picked the sprite (A,
// 2026-11-11 16:48Z), so the figure is now the sprite atlas; the shapes'
// code is in git history (commit 105c358). The shadow stays a shape here.

fn sd_ellipse(p: vec2<f32>, c: vec2<f32>, r: vec2<f32>) -> f32 {
    let q = (p - c) / r;
    return (length(q) - 1.0) * min(r.x, r.y);
}

fn cover(sd: f32, aa: f32) -> f32 { return clamp(0.5 - sd / aa, 0.0, 1.0); }

// One texel of the atlas, premultiplied.
fn texel(x: i32, y: i32) -> vec4<f32> {
    let c = atlas[u32(clamp(y, 0, 159)) * 3200u + u32(clamp(x, 0, 3199))];
    let a = f32(c >> 24u) / 255.0;
    return vec4<f32>(unpack(c) * a, a);
}

// Tile `k` (0 body, 1 helmet, 2 flash, 3 dead; 4-15 the buildings, each
// body then lamp: turret, lure, pump, outpost, siren, larder; 16 the
// turret's head; 17-22 the Armour looks, `skin_body`; 23-24 the fallen in
// slate and dark camo, `skin_dead`) at point `p` in radii
// (-2..2 across the tile), bilinear, from the 128 px or the 32 px row.
fn sprite(k: u32, p: vec2<f32>, small: bool) -> vec4<f32> {
    var size = 128.0; var oy = 0.0;
    if (small) { size = 32.0; oy = 128.0; }
    let u = (p.x + 2.0) / 4.0 * size - 0.5;
    let v = (p.y + 2.0) / 4.0 * size - 0.5;
    if (u < -1.0 || v < -1.0 || u > size || v > size) { return vec4<f32>(0.0); }
    let ox = f32(k) * size;
    let x0 = floor(u); let y0 = floor(v);
    let tx = u - x0; let ty = v - y0;
    let lo = size - 1.0;
    let ix0 = i32(ox + clamp(x0, 0.0, lo)); let ix1 = i32(ox + clamp(x0 + 1.0, 0.0, lo));
    let iy0 = i32(oy + clamp(y0, 0.0, lo)); let iy1 = i32(oy + clamp(y0 + 1.0, 0.0, lo));
    let inside = vec4<f32>(f32(x0 >= 0.0 && y0 >= 0.0), f32(x0 + 1.0 <= lo && y0 >= 0.0), f32(x0 >= 0.0 && y0 + 1.0 <= lo), f32(x0 + 1.0 <= lo && y0 + 1.0 <= lo));
    let a = mix(texel(ix0, iy0) * inside.x, texel(ix1, iy0) * inside.y, tx);
    let b = mix(texel(ix0, iy1) * inside.z, texel(ix1, iy1) * inside.w, tx);
    return mix(a, b, ty);
}

// Premultiplied `top` over premultiplied `under`.
fn pm_over(under: vec4<f32>, top: vec4<f32>) -> vec4<f32> {
    return top + under * (1.0 - top.w);
}

// The soldier: the owner's pick of an SVG sprite (2026-11-11 16:48Z, A over
// the shader-drawn figure of the first look), rotated to its facing, with
// the helmet tinted the team's colour, the muzzle flash while `flash` > 0
// and the dead pose; the shadow is cast in screen space by the world's
// light. Returns straight colour and alpha.
//
// Read at zoom 6 (art review 2026-11-14, rule 6: an olive figure on ochre
// slime was lost): a living soldier has a dark outline a constant
// OUTLINE pixels wide round its silhouette (body and helmet), which
// parts it from the gold slime, and a cream rim light on the edges that
// face the world's light, which parts it from the dark ground. The dead
// get neither and no shadow: a body lying on the ground in a pool of its
// blood (`blood_pool`; a flat grey shape until the owner's 11-18 playtest).
const OUTLINE: f32 = 1.5;
// Sprite colours are 0-255, as the atlas's texels (`texel`).
const RIM: vec3<f32> = vec3<f32>(250.0, 244.0, 222.0);
const INK: vec3<f32> = vec3<f32>(14.0, 13.0, 10.0);

// The living soldier's silhouette (body and helmet) at `p`, 0-1.
fn silhouette(p: vec2<f32>, small: bool) -> f32 {
    return max(sprite(skin_body(), p, small).w, sprite(skin_body() + 1u, p, small).w);
}

// Harvesting (art direction, the owner's playtest 11-14 04:53Z:
// "harvesting crystals could look way better"): `carry` 0-1 is the share
// of a full load the soldier holds, shown as cyan charge filling the pack
// on its back from the bottom (sprite frame) with a glow round it that
// grows with the load, so a carrier walking home is a light you can
// follow; `take` 0-1 is a pulse at its hands while it takes from a crystal
// this moment (`Game::last_takes`). Both are game state, not decoration.
// The pack is the body tile's rectangle at x -0.72..-0.30, y -0.42..0.42.
const CHARGE: vec3<f32> = vec3<f32>(92.0, 224.0, 232.0);
const CHARGE_HOT: vec3<f32> = vec3<f32>(220.0, 255.0, 255.0);

// The pool of blood under a fallen soldier (the owner's playtest,
// 2026-11-18 16:12Z: "When soliders die, the body on the floor looks
// really bad. You could create a better looking body or just a blood
// splotch"). At `p` in the body's frame (radii, +x the way it faced; the
// body lies along x), premultiplied: a lumpy pool centred under the chest
// that spreads from a quarter of its size at the fall to all of it as
// `grow` goes 0 to 1 (eased, so it spreads fast and slows), with a few
// drops flung past its edge from the start. Wet: dark at its rim, red
// inside, a soft glint on the side toward the world's light (`lp`, the
// light's direction on the ground turned into the body's frame). `seed` (0-255)
// turns its lobes and drops so no two pools match. All of it inside the
// soldier mark's box (2 radii each way).
const BLOOD: vec3<f32> = vec3<f32>(114.0, 14.0, 12.0);
const BLOOD_RIM: vec3<f32> = vec3<f32>(50.0, 4.0, 5.0);
const BLOOD_GLINT: vec3<f32> = vec3<f32>(214.0, 96.0, 84.0);
// The pool's radius at full spread, radii (1.2 times that along the body).
const POOL_R: f32 = 0.95;

fn blood_pool(p: vec2<f32>, grow: f32, seed: f32, aa: f32, lp: vec2<f32>) -> vec4<f32> {
    let g = 1.0 - (1.0 - clamp(grow, 0.0, 1.0)) * (1.0 - clamp(grow, 0.0, 1.0));
    let c = vec2<f32>(-0.3, 0.0);
    let stretch = vec2<f32>(1.2, 1.0);
    let q = (p - c) / stretch;
    let th = atan2(q.y, q.x);
    let s1 = seed * 0.0246;
    let wob = 1.0 + 0.14 * sin(3.0 * th + s1 * 9.0) + 0.09 * sin(5.0 * th + s1 * 23.0) + 0.05 * sin(8.0 * th + s1 * 41.0);
    let big = POOL_R * (0.25 + 0.75 * g);
    let dist = length(q) - big * wob;
    var a = cover(dist, aa);
    // The drops, flung as it fell: four, each at its own angle and reach.
    for (var i = 0u; i < 4u; i++) {
        let fi = f32(i);
        let h = fract(sin(seed * 12.9898 + fi * 78.233) * 43758.5453);
        let ang = seed * 0.137 + fi * 1.83 + h * 0.9;
        let at = c + vec2<f32>(cos(ang), sin(ang)) * stretch * POOL_R * (1.1 + 0.15 * h);
        a = max(a, cover(length(p - at) - (0.06 + 0.06 * h), aa));
    }
    if (a <= 0.0) { return vec4<f32>(0.0); }
    // Dark at the rim, red inside, by depth into the pool.
    var col = mix(BLOOD_RIM, BLOOD, clamp(-dist / (0.3 * big + 0.05), 0.0, 1.0));
    let gq = q - lp * 0.45 * big;
    let glint = exp(-dot(gq, gq) / (0.06 * big * big + 0.01));
    col = mix(col, BLOOD_GLINT, 0.35 * glint * clamp(-dist / 0.1, 0.0, 1.0));
    let alpha = a * 0.94;
    return vec4<f32>(col * alpha, alpha);
}

fn soldier(d: vec2<f32>, r: f32, ang: f32, team: vec3<f32>, flash: f32, dead: bool, carry: f32, take: f32) -> vec4<f32> {
    let aa = 1.0 / max(r, 1.0);
    let l = normalize(LIGHT);
    let ca = cos(ang); let sa = sin(ang);
    let s = d / r;
    let p = vec2<f32>(s.x * ca + s.y * sa, -s.x * sa + s.y * ca);
    // Under 12 px across the radius the 32 px tiles, so a small soldier is
    // averaged rather than aliased.
    let small = r < 12.0;
    if (dead) {
        // `flash` is how far its pool has spread, `carry` its seed
        // (`Marks::fallen`).
        let lp = vec2<f32>(l.x * ca + l.y * sa, -l.x * sa + l.y * ca);
        // Inked and rim-lit as the living are (exit test 2 pass, 11-21):
        // the body tile alone, sprite A's flat olive figure, read as a
        // cut-out beside the living skins' outlined, lit figures.
        let o = OUTLINE / r;
        var grown = 0.0;
        for (var i = 0u; i < 8u; i++) {
            let a = f32(i) * 0.785398;
            grown = max(grown, sprite(skin_dead(), p + vec2<f32>(cos(a), sin(a)) * o, small).w);
        }
        var body = sprite(skin_dead(), p, small);
        let ls = vec2<f32>(l.x, l.y) / r;
        let lq = vec2<f32>(ls.x * ca + ls.y * sa, -ls.x * sa + ls.y * ca);
        let rim = clamp(body.w - sprite(skin_dead(), p + lq * 1.2, small).w, 0.0, 1.0) * 0.6;
        body = vec4<f32>(mix(body.xyz, RIM * body.w, rim), body.w);
        let inked = pm_over(vec4<f32>(INK * grown, grown) * 0.85, body);
        let c = pm_over(blood_pool(p, flash, carry * 255.0, aa, normalize(lp)), inked);
        if (c.w <= 0.0) { return vec4<f32>(0.0); }
        return vec4<f32>(c.xyz / c.w, c.w);
    }
    let sh = sd_ellipse(s, vec2<f32>(-l.x, -l.y) * 0.32, vec2<f32>(0.78, 0.78));
    var out = vec4<f32>(0.0, 0.0, 0.0, 0.38 * cover(sh, aa * 2.5));
    // The outline: the silhouette grown by OUTLINE pixels (eight taps, in
    // the sprite's own frame so it turns with the figure).
    let o = OUTLINE / r;
    var grown = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let a = f32(i) * 0.785398;
        grown = max(grown, silhouette(p + vec2<f32>(cos(a), sin(a)) * o, small));
    }
    out = pm_over(out, vec4<f32>(INK * grown, grown));
    let body = sprite(skin_body(), p, small);
    out = pm_over(out, body);
    let h = sprite(skin_body() + 1u, p, small);
    out = pm_over(out, vec4<f32>(h.xyz * team / 255.0, h.w));
    // The rim: inside the silhouette, where one pixel toward the light
    // (screen space, turned into the sprite's frame) is outside it.
    let ls = vec2<f32>(l.x, l.y) / r;
    let lp = vec2<f32>(ls.x * ca + ls.y * sa, -ls.x * sa + ls.y * ca);
    let inside = max(body.w, h.w);
    let rim = clamp(inside - silhouette(p + lp * 1.2, small), 0.0, 1.0) * 0.75;
    out = vec4<f32>(mix(out.xyz, RIM * out.w, rim), out.w);
    if (carry > 0.0) {
        // The pack's charge, filled from its foot (+y) up, a hot core
        // where it is full.
        let inpack = p.x > -0.68 && p.x < -0.34 && abs(p.y) < 0.38;
        let level = 0.38 - 0.76 * carry;
        if (inpack && p.y >= level) {
            let c = mix(CHARGE, CHARGE_HOT, clamp(carry * 1.2 - 0.2, 0.0, 1.0) * 0.6);
            out = vec4<f32>(c, 1.0);
        }
        // The glow: light, so it adds; its reach grows with the load. Kept
        // inside the body's edge: each screen pixel shows one mark (the
        // highest that claims it), so a wide glow claimed a neighbour's
        // pixels and cut a dark bite out of it (first try, 0.06 + 0.12 *
        // carry, at the zoom 12 film).
        let q = vec2<f32>(clamp(p.x, -0.68, -0.34), clamp(p.y, -0.38, 0.38));
        let dd = length(p - q);
        let g = carry * exp(-dd * dd / (0.02 + 0.04 * carry)) * 0.6;
        out = vec4<f32>(out.xyz + CHARGE * g, min(out.w + g, 1.0));
    }
    if (take > 0.0) {
        // A pulse at the hands as charge comes in.
        let dh = length(p - vec2<f32>(0.66, 0.3));
        let g = take * exp(-dh * dh / 0.03);
        out = vec4<f32>(out.xyz + CHARGE_HOT * g, min(out.w + g, 1.0));
    }
    if (flash > 0.0) {
        let f = sprite(2u, p, small) * clamp(flash * 1.5, 0.0, 1.0);
        out = pm_over(out, f);
    }
    if (out.w <= 0.0) { return vec4<f32>(0.0); }
    return vec4<f32>(out.xyz / out.w, out.w);
}

// A building (`Marks::building`, the sprite atlas's tiles 4-15, drawn from
// src/world/sprites/buildings.svg in soldier A's style), with the soldier's
// cast shadow. What changes on it is the game's state, nothing else: it
// rises from its foot as it is built (the unbuilt part a faint ghost), it
// darkens and greys as its health goes, and its lamp is lit only while it
// works (a turret firing, a lure laying scent, a pump drawing charge, a
// siren while it is on).
// `pulse` 0-1 brightens the lamp for a moment: the larder's charge cells
// as a carrier banks its load (harvest look, 11-14).
//
// The turret (kind 0; owner's playtest 11-14 08:15Z: "turrets need to look
// better"): a base that stays put and a head (tile 16) turned to `facing`,
// the game's aim, so the gun points at what it shoots. `pulse` is its shot:
// the head kicks back along the barrels by up to 0.22 radii and the muzzle
// flash (its lamp tile) shows, both fading with the pulse. `state` lights
// the lamp on the head's back: 0 idle (dark, nothing in reach), 1 tracking
// (amber, mould in reach and food to fire), 2 dry (red, and the head
// greyed: the bank cannot pay for a shot). Every standing building gets
// the soldier's rim toward the light (#227).
fn turret_frame(q: vec2<f32>, ca: f32, sa: f32, recoil: f32) -> vec2<f32> {
    return vec2<f32>(q.x * ca + q.y * sa + recoil, -q.x * sa + q.y * ca);
}

// A mortar's tube (kind 7, the turrets thread 2026-11-17) at `h`, the
// head's frame (+x its facing, radii): a dark cradle, a short wide steel
// tube with its round mouth at the far end, the bore dark inside it, so
// from above it reads as a barrel tipped up at the sky. As shapes, crisp
// at any zoom. `recoil` slides the tube back into its cradle.
fn mortar_head(h: vec2<f32>, recoil: f32) -> vec4<f32> {
    let aa = 0.05;
    let cc = cover(length(h) - 0.44, aa);
    var out = vec4<f32>(STEEL_DARK * cc, cc);
    let c = vec2<f32>(0.22 - recoil, 0.0);
    let bx = abs(h - c) - vec2<f32>(0.46, 0.22);
    let dt = length(max(bx, vec2<f32>(0.0))) + min(max(bx.x, bx.y), 0.0) - 0.06;
    let ct = cover(dt, aa);
    let round = mix(STEEL, STEEL_DARK, clamp(abs(h.y) / 0.3, 0.0, 1.0) * 0.7);
    out = pm_over(out, vec4<f32>(round * ct, ct));
    let dm = length(h - vec2<f32>(0.66 - recoil, 0.0));
    let ring = cover(dm - 0.27, aa);
    out = pm_over(out, vec4<f32>(STEEL * 1.08 * ring, ring));
    let bore = cover(dm - 0.17, aa);
    out = pm_over(out, vec4<f32>(vec3<f32>(14.0, 13.0, 12.0) * bore, bore));
    return out;
}

// A sprayer's head (kind 8, the second turret body, 11-24): a squat tank
// behind, and in front a flat nozzle that flares wide toward its aim, its
// mouth a slot with three jets. It reads beside the turret's barrels and
// the mortar's round tube as a fan: wide and short.
fn sprayer_head(h: vec2<f32>, recoil: f32) -> vec4<f32> {
    let aa = 0.05;
    let cc = cover(length(h + vec2<f32>(0.08, 0.0)) - 0.4, aa);
    var out = vec4<f32>(STEEL_DARK * cc, cc);
    // The nozzle: a trapezoid from 0.16 wide at the tank to 0.5 at its
    // mouth, 0.8 long.
    let x0 = 0.05 - recoil;
    let x1 = 0.85 - recoil;
    let f = clamp((h.x - x0) / (x1 - x0), 0.0, 1.0);
    let half = mix(0.14, 0.5, f);
    let dn = max(max(x0 - h.x, h.x - x1), abs(h.y) - half);
    let cn = cover(dn, aa);
    let shade = mix(STEEL, STEEL_DARK, clamp(abs(h.y) / max(half, 0.01), 0.0, 1.0) * 0.6);
    out = pm_over(out, vec4<f32>(shade * cn, cn));
    // The mouth's slot and its three jets.
    let slot = max(abs(h.x - (x1 - 0.05)) - 0.045, abs(h.y) - 0.42);
    let cs = cover(slot, aa);
    out = pm_over(out, vec4<f32>(vec3<f32>(14.0, 13.0, 12.0) * cs, cs));
    for (var i = 0; i < 3; i++) {
        let j = length(h - vec2<f32>(x1 - 0.05, 0.28 * f32(i - 1))) - 0.06;
        let cj = cover(j, aa);
        out = pm_over(out, vec4<f32>(STEEL * 1.15 * cj, cj));
    }
    return out;
}

// A hunter's head (kind 9, the third turret body, 11-24): a round breech
// and one long thin barrel to the base's rim with a muzzle brake at its
// end, a scope along its left. It reads beside the turret's two barrels,
// the mortar's round tube and the sprayer's fan as a rifle: one long
// line. `recoil` slides the whole gun back.
fn hunter_head(h: vec2<f32>, recoil: f32) -> vec4<f32> {
    let aa = 0.05;
    let q = h + vec2<f32>(recoil, 0.0);
    let cc = cover(length(q + vec2<f32>(0.05, 0.0)) - 0.34, aa);
    let breech = mix(STEEL, STEEL_DARK, clamp(length(q) / 0.34, 0.0, 1.0) * 0.6);
    var out = vec4<f32>(breech * cc, cc);
    // The barrel: 0.11 wide from the breech to 0.92 radii out (the
    // building's quad ends at 1).
    let db = max(abs(q.x - 0.52) - 0.4, abs(q.y) - 0.055);
    let cb = cover(db, aa);
    out = pm_over(out, vec4<f32>(mix(STEEL * 1.1, STEEL_DARK, clamp(abs(q.y) / 0.06, 0.0, 1.0) * 0.5) * cb, cb));
    // Its muzzle brake, a short wider block at the end.
    let dm = max(abs(q.x - 0.88) - 0.07, abs(q.y) - 0.1);
    let cm = cover(dm, aa);
    out = pm_over(out, vec4<f32>(STEEL_DARK * cm, cm));
    // The scope: a slim tube on the barrel's left with a dark lens.
    let ds = max(abs(q.x - 0.18) - 0.24, abs(q.y - 0.17) - 0.06);
    let cs = cover(ds, aa);
    out = pm_over(out, vec4<f32>(STEEL_DARK * 1.2 * cs, cs));
    let dl = length(q - vec2<f32>(0.42, 0.17)) - 0.045;
    let cl = cover(dl, aa);
    out = pm_over(out, vec4<f32>(vec3<f32>(30.0, 60.0, 70.0) * cl, cl));
    return out;
}

// The building's own texels at `q` (radii): its tile, and a turret's head
// over its base (a mortar's tube over the turret's base).
fn building_body(k: u32, q: vec2<f32>, small: bool, turret: bool, ca: f32, sa: f32, recoil: f32, dry: bool, head_kind: u32) -> vec4<f32> {
    // A pump (tile 8) turns whole, its hose into its crystal (11-14).
    var body = sprite(k, select(q, turret_frame(q, ca, sa, 0.0), k == 8u), small);
    if (turret) {
        var head = sprite(16u, turret_frame(q, ca, sa, recoil), small);
        if (head_kind == 1u) { head = mortar_head(turret_frame(q, ca, sa, 0.0), recoil); }
        if (head_kind == 2u) { head = sprayer_head(turret_frame(q, ca, sa, 0.0), recoil); }
        if (head_kind == 3u) { head = hunter_head(turret_frame(q, ca, sa, 0.0), recoil); }
        if (dry) {
            let g = dot(head.xyz, vec3<f32>(0.3, 0.59, 0.11));
            head = vec4<f32>(mix(head.xyz, vec3<f32>(g), 0.75) * 0.8, head.w);
        }
        body = pm_over(body, head);
    }
    return body;
}

const LAMP_TRACK: vec3<f32> = vec3<f32>(255.0, 190.0, 80.0);
const LAMP_DRY: vec3<f32> = vec3<f32>(240.0, 64.0, 52.0);
const LAMP_IDLE: vec3<f32> = vec3<f32>(70.0, 72.0, 60.0);
const CALL_RED: vec3<f32> = vec3<f32>(255.0, 90.0, 60.0);
const BITE_HOT: vec3<f32> = vec3<f32>(235.0, 40.0, 48.0);

// ---- The pump's rig (kind 6, `Marks::pump_rig`, 2026-11-15) ----
//
// The owner (2026-11-15): a pump "should probably just change the whole
// appearance of the crystal like you've built some sort of structure
// around it". Drawn round the crystal, not over it, so the crystal's own
// charge (the simulation, dimming as it is pumped) stays in sight: a
// steel hexagon just outside the crystal's pointy-top hexagon, a pylon at
// each corner with a lamp, and three struts to the pump head in the middle
// (a building sprite, kind 2, drawn over it). Shapes at screen resolution,
// so crisp at any zoom (owner, 11-14: play is zoomed in). What changes is
// the game's state: it is laid corner by corner clockwise from the top as
// it is built (the rest a faint plan), darkens as it is hurt, and the
// struts' charge lines and the lamps glow by its draw this frame
// (`pulse`, `Building::drew` of its full draw). Its level (1-3, `state`
// 0-2) adds an inner ring a level.
//
// Sizes are shares of the rig's radius R (twice the mark's half): the
// crystal is 1/1.3 of R (`pump_rig_r` in the window).
fn sd_hex_pointy(p: vec2<f32>, rc: f32) -> f32 {
    // iq's hexagon with x and y swapped, so a corner is at the top.
    let k = vec3<f32>(-0.8660254, 0.5, 0.57735027);
    let ri = rc * 0.8660254;
    var q = abs(vec2<f32>(p.y, p.x));
    q -= 2.0 * min(dot(k.xy, q), 0.0) * k.xy;
    q -= vec2<f32>(clamp(q.x, -k.z * ri, k.z * ri), ri);
    return length(q) * sign(q.y);
}

fn sd_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a; let ba = b - a;
    let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
    return length(pa - ba * h);
}

const STEEL: vec3<f32> = vec3<f32>(150.0, 160.0, 170.0);
const STEEL_DARK: vec3<f32> = vec3<f32>(70.0, 78.0, 88.0);

fn pump_rig(d: vec2<f32>, r: f32, built: f32, health: f32, working: bool, pulse: f32, level: u32) -> vec4<f32> {
    let big = 2.0 * r;
    let p = d / big;
    let aa = 1.0 / big;
    let l = normalize(LIGHT);
    // Clockwise from the top: 0 at the top corner, 1 all the way round.
    let turn = fract(atan2(p.x, -p.y) / 6.2831853 + 1.0);
    let laid = turn <= built;
    let f = 0.84;
    let t = max(0.04, 1.6 * aa);
    // The frame (and an inner ring a level), the pylons, the struts.
    var sd_frame = abs(sd_hex_pointy(p, f)) - t;
    for (var i = 1u; i <= min(level, 2u); i++) {
        sd_frame = min(sd_frame, abs(sd_hex_pointy(p, f - 0.07 * f32(i))) - 0.45 * t);
    }
    var sd_pylon = 1e9;
    var sd_lamp = 1e9;
    var sd_strut = 1e9;
    var sd_core = 1e9;
    let hub = 0.27;
    for (var i = 0u; i < 6u; i++) {
        let a = -1.5707963 + 1.0471976 * f32(i);
        let c = vec2<f32>(cos(a), sin(a)) * f;
        sd_pylon = min(sd_pylon, length(p - c) - max(0.085, 2.5 * aa));
        sd_lamp = min(sd_lamp, length(p - c) - max(0.035, 1.2 * aa));
        if (i % 2u == 0u) {
            let e = vec2<f32>(cos(a), sin(a)) * hub;
            sd_strut = min(sd_strut, sd_seg(p, c, e) - max(0.022, 1.2 * aa));
            sd_core = min(sd_core, sd_seg(p, c, e) - max(0.008, 0.5 * aa));
        }
    }
    let solid = min(min(sd_frame, sd_pylon), sd_strut);
    // The frame's shadow, cast away from the light.
    let sh = abs(sd_hex_pointy(p + vec2<f32>(l.x, l.y) * 0.035, f)) - t;
    var out = vec4<f32>(0.0, 0.0, 0.0, 0.3 * cover(sh, aa * 2.0) * select(0.0, 1.0, laid && built > 0.0));
    // A dark outline a pixel and a half round the steel, so it parts from
    // slime and ground alike (the buildings' rule, #227).
    let ink = cover(solid - OUTLINE * aa, aa);
    let body = cover(solid, aa);
    // Steel lit from the light's side: brighter where the surface faces it.
    let lit = 0.82 + 0.3 * clamp(dot(normalize(p + vec2<f32>(1e-5)), -vec2<f32>(l.x, l.y)), -1.0, 1.0);
    var steel = STEEL * lit;
    if (sd_strut < min(sd_frame, sd_pylon)) { steel = mix(STEEL_DARK, STEEL, 0.55) * lit; }
    let grey = dot(steel, vec3<f32>(0.3, 0.59, 0.11));
    let hurt = 1.0 - health;
    steel = mix(steel, vec3<f32>(grey), 0.6 * hurt) * (1.0 - 0.45 * hurt);
    if (laid) {
        out = pm_over(out, vec4<f32>(INK * ink, ink));
        out = pm_over(out, vec4<f32>(steel * body, body));
        if (built >= 1.0) {
            // Charge in the struts and the lamps, by the draw.
            let g = select(0.0, clamp(0.25 + 0.75 * pulse, 0.0, 1.0), working);
            let core = cover(sd_core, aa) * g;
            out = pm_over(out, vec4<f32>(CHARGE * core, core));
            let lamp = cover(sd_lamp, aa);
            let lc = mix(LAMP_IDLE, CHARGE_HOT, g);
            out = pm_over(out, vec4<f32>(lc * lamp, lamp));
            let halo = exp(-max(sd_lamp, 0.0) * max(sd_lamp, 0.0) / 0.0012) * 0.6 * g * (1.0 - lamp);
            out = vec4<f32>(out.xyz + CHARGE * halo, min(out.w + halo, 1.0));
        }
    } else {
        // The plan: a cream line round the steel to come, faint inside.
        let edge = clamp(ink - body, 0.0, 1.0) * 0.8;
        out = pm_over(out, vec4<f32>(RIM * edge, edge));
        out = pm_over(out, vec4<f32>(steel * body * 0.25, body * 0.25));
    }
    if (out.w <= 0.0) { return vec4<f32>(0.0); }
    return vec4<f32>(out.xyz / out.w, out.w);
}

// A building's cast shadow (`building`): how far it falls in the
// building's radii, toward the far tap 1.6 times that, and how dark.
const BUILD_CAST: f32 = 0.22;
const BUILD_SHADOW: f32 = 0.5;
fn building(d: vec2<f32>, r: f32, kind: u32, built: f32, health: f32, working: bool, pulse: f32, facing: f32, state: u32) -> vec4<f32> {
    if (kind == 6u) { return pump_rig(d, r, built, health, working, pulse, state); }
    let aa = 1.0 / max(r, 1.0);
    let l = normalize(LIGHT);
    let p = d / r;
    let small = r < 12.0;
    let mortar = kind == 7u;
    // The sprayer (kind 8, 11-24): the turret's base under a fan nozzle.
    let sprayer = kind == 8u;
    // The hunter (kind 9, 11-24): the turret's base under a long barrel.
    let hunter = kind == 9u;
    let head_kind = select(select(select(0u, 1u, mortar), 2u, sprayer), 3u, hunter);
    let k = select(4u + 2u * min(kind, 5u), 4u, mortar || sprayer || hunter);
    let turret = kind == 0u || mortar || sprayer || hunter;
    let ca = cos(facing); let sa = sin(facing);
    let recoil = select(0.0, pulse * 0.22, turret);
    let dry = turret && state == 2u && built >= 1.0;
    var body = building_body(k, p, small, turret, ca, sa, recoil, dry, head_kind);
    // The silhouette's edge, OUTLINE pixels out (eight taps): a dark
    // outline round a standing building, as round a soldier, so it parts
    // from the slime (art review 2026-11-14), and the cream line of a
    // ghost's plan.
    let o = OUTLINE / r;
    var grown = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let a = f32(i) * 0.785398;
        grown = max(grown, building_body(k, p + vec2<f32>(cos(a), sin(a)) * o, small, turret, ca, sa, recoil, false, head_kind).w);
    }
    let edge = clamp(grown - body.w, 0.0, 1.0);
    // Built from the foot (screen down) up (owner's playtest 2026-11-12:
    // "a faint building ... that fills in as it builds"). Above the line
    // the plan: the body faint and its outline cream, so a ghost reads on
    // the dark ground too (11-14: a ghost's faint dark body was lost
    // there). Below it the risen part at nearly full colour, with a cream
    // seam where it is rising, so the progress is in the sprite itself.
    let line = 1.1 - 2.2 * built;
    let up = p.y >= line;
    if (built < 1.0) {
        if (!up) { body = body * 0.22; } else { body = body * 0.85; }
    }
    // Hurt (art review 2026-11-14: buildings show their state in the
    // sprite): darker and greyer with the health gone, and scorched, a
    // share of its texels charred about half the health lost.
    let grey = dot(body.xyz, vec3<f32>(0.3, 0.59, 0.11));
    // A ghost's low health is its progress, shown by the seam instead.
    let hurt = select(0.0, 1.0 - health, built >= 1.0);
    body = vec4<f32>(mix(body.xyz, vec3<f32>(grey), 0.6 * hurt) * (1.0 - 0.45 * hurt), body.w);
    let cellp = floor(p * 9.0);
    let n = fract(sin(dot(cellp, vec2<f32>(12.9898, 78.233))) * 43758.5453);
    if (n < 0.55 * hurt) { body = vec4<f32>(body.xyz * 0.3, body.w); }
    // Its shadow (Look C, 11-21: a building on the slime or bright
    // ground read as pasted on, its shadow a disc as wide as its box at
    // 0.32 that the slime's glow washed out). Now its own silhouette cast
    // away from the light, two taps along the light for a soft far edge,
    // darker (`BUILD_SHADOW`), over the old disc kept faint as the contact
    // shadow at its foot. One more sprite read a tap, in building boxes
    // only.
    let lo = vec2<f32>(l.x, l.y);
    let thrown = 0.5 * (building_body(k, p + lo * BUILD_CAST, small, turret, ca, sa, recoil, false, head_kind).w
        + building_body(k, p + lo * (BUILD_CAST * 1.6), small, turret, ca, sa, recoil, false, head_kind).w);
    let sh = sd_ellipse(p, vec2<f32>(-l.x, -l.y) * 0.3, vec2<f32>(1.0, 1.0));
    let foot = 0.18 * cover(sh, aa * 2.5);
    var out = vec4<f32>(0.0, 0.0, 0.0, max(BUILD_SHADOW * thrown, foot) * max(built, 0.3));
    if (built >= 1.0) {
        out = pm_over(out, vec4<f32>(INK * edge, edge));
    } else if (!up) {
        out = pm_over(out, vec4<f32>(RIM * edge * 0.7, edge * 0.7));
    } else {
        out = pm_over(out, vec4<f32>(INK * edge, edge));
    }
    out = pm_over(out, body);
    if (built >= 1.0) {
        // The rim: inside the silhouette, where a pixel toward the light
        // is outside it (the soldier's, #227).
        let lp = vec2<f32>(l.x, l.y) / r * 1.2;
        let rim = clamp(body.w - building_body(k, p + lp, small, turret, ca, sa, recoil, false, head_kind).w, 0.0, 1.0) * 0.6;
        out = vec4<f32>(mix(out.xyz, RIM * out.w, rim), out.w);
    }
    if (built < 1.0) {
        let seam = clamp(1.0 - abs(p.y - line) * r / 1.2, 0.0, 1.0) * max(body.w, edge);
        out = pm_over(out, vec4<f32>(RIM * seam, seam));
    }
    if (turret) {
        if (built >= 1.0) {
            let ph = turret_frame(p, ca, sa, recoil);
            // The lamp on the head's back.
            let lc = select(select(LAMP_IDLE, LAMP_TRACK, state == 1u), LAMP_DRY, state == 2u);
            let dl = length(ph - vec2<f32>(-0.46, 0.0));
            let la = cover(dl - 0.11, aa * 2.0);
            out = pm_over(out, vec4<f32>(lc * la, la));
            if (state != 0u) {
                let g = exp(-dl * dl / 0.02) * 0.5;
                out = vec4<f32>(out.xyz + lc * g * out.w, out.w);
            }
            if (pulse > 0.0 && !mortar) {
                out = pm_over(out, sprite(k + 1u, ph, small) * clamp(pulse * 1.5, 0.0, 1.0));
            }
            if (pulse > 0.0 && mortar) {
                // A shell leaving: the bore flares, then smokes.
                let dm = length(turret_frame(p, ca, sa, 0.0) - vec2<f32>(0.66 - recoil, 0.0));
                let g = pulse * exp(-dm * dm / 0.03);
                out = vec4<f32>(out.xyz + vec3<f32>(255.0, 214.0, 150.0) * g * out.w, out.w);
            }
        }
    } else {
        let ps = select(p, turret_frame(p, ca, sa, 0.0), k == 8u);
        if (working && built >= 1.0) { out = pm_over(out, sprite(k + 1u, ps, small)); }
        if (pulse > 0.0 && built >= 1.0) {
            let lamp = sprite(k + 1u, ps, small);
            // A store (the larder, an outpost) flares charge cyan as a load
            // is banked; a siren red as it calls (11-14: it went white-cyan
            // in the store's colours), its lamp less blown out.
            let store = kind == 3u || kind == 5u;
            let tint = select(CALL_RED, CHARGE, store);
            let g = pulse * select(0.8, 1.5, store);
            out = vec4<f32>(out.xyz + lamp.xyz * g, min(out.w + lamp.w * g, 1.0));
            // A halo round the lit cells.
            let lit = sprite(k + 1u, ps * 0.8, true).w;
            out = vec4<f32>(out.xyz + tint * lit * pulse * 0.5, min(out.w + lit * pulse * 0.5, 1.0));
            // The whole store washed in charge light, on the body only (no
            // new alpha, so it claims no neighbour's pixels): the lit cells
            // alone were a few pixels at zoom 12 and lost under the carriers
            // walking in (first film, 11-14).
            let wash = pulse * exp(-dot(p, p) / 0.6) * 0.45;
            out = vec4<f32>(out.xyz + tint * wash * out.w, out.w);
        }
    }
    if (out.w <= 0.0) { return vec4<f32>(0.0); }
    return vec4<f32>(out.xyz / out.w, out.w);
}

fn building_at(b: u32, d: vec2<f32>, r: f32) -> vec4<f32> {
    let extra = marks[b + 11u];
    return building(d, r, u32(bitcast<f32>(marks[b + 9u])), f32(extra & 255u) / 255.0, f32((extra >> 8u) & 255u) / 255.0, (extra & 65536u) != 0u, f32((extra >> 17u) & 255u) / 255.0, bitcast<f32>(marks[b + 8u]), (extra >> 25u) & 3u);
}

// Marks claim pixels: each covered pixel keeps the highest mark index that
// covers it (`atomicMax`), so a later mark is drawn over an earlier one
// whatever order the workgroups run in (a bar over its unit's disc, a ring
// over both); `compose` then colours each claimed pixel from its mark.
fn claim(x: i32, y: i32, k: u32, minimap_ok: bool) {
    if (x < 0 || y < 0 || u32(x) >= P.sw || u32(y) >= P.sh) { return; }
    if (!minimap_ok && in_minimap(u32(x), u32(y))) { return; }
    atomicMax(&top[u32(y) * P.stride + u32(x)], k + 1u);
}

fn to_screen(x: f32, y: f32) -> vec2<f32> {
    return vec2<f32>((x - P.cx) * P.zoom, (y - P.cy) * P.zoom);
}

fn anchor(b: u32) -> vec2<f32> {
    return to_screen(bitcast<f32>(marks[b]), bitcast<f32>(marks[b + 1u])) + vec2<f32>(bitcast<f32>(marks[b + 2u]), bitcast<f32>(marks[b + 3u]));
}

// A mark's half-extents in pixels.
fn half(b: u32) -> vec2<f32> {
    var h = vec2<f32>(bitcast<f32>(marks[b + 4u]), bitcast<f32>(marks[b + 5u]));
    if ((marks[b + 10u] & 1u) != 0u) { h = max(h * P.zoom, vec2<f32>(2.0)); }
    if (marks[b + 6u] == ANIMAL) { h = h * an_far(b, h.x); }
    return h;
}

// **Animals at play zoom** (12-12, round 6, after the adversarial review:
// at zoom 6 the new grazer animals were a few pixels, the hoppers lost in
// the grass, ground birds dark ticks). Zoomed out past where an animal
// reads, it is drawn bigger than its size, up to 1.4 times, so its shape
// still shows: until its box reaches 24 pixels from its middle for a
// grazer, 18 for a heron, 15 for a ground bird. The meadow's shell, a
// plain lit dome that read at zoom 6 already, only to 1.2 (at 1.4 it stood
// as big as the trees). At zoom 6 a grown grazer (2.4-3.1 cells) gets
// 1.3-1.4, a ground bird (2) 1.25, a heron (2.2-2.7) 1.1-1.4; by zoom 10
// each is its own size (a ground bird by 8). Its place, and what the game reads, are unchanged; claim
// box, shadow and drawing all take the same size (`half`), and the
// window's cull reaches 2 sizes out (`draw.rs`).
fn an_far(b: u32, px: f32) -> f32 {
    let kind = marks[b + 11u] & 15u;
    var most = 0.0;
    var cap = 1.4;
    if (kind == AN_GRAZER) {
        most = 24.0;
        if ((marks[b + 8u] & 255u) == 0u) { cap = 1.2; }
    }
    if (kind == AN_WADER) { most = 18.0; }
    if (kind == AN_FORAGER) { most = 15.0; }
    return clamp(most / max(px, 1.0), 1.0, cap);
}

// Each mark gets SPLIT workgroups (wg.x), which share its box (or line)
// between them. One 64-thread workgroup a mark walked a big mark's whole
// box alone: one 480-pixel ring cost the view 0.7 ms on the GTX 1070 (the
// camera thread, 2026-11-11). Small marks leave the extra groups idle.
const SPLIT: u32 = 16u;

// Whether a later mark, drawn over mark k, has claimed the pixel already:
// k's claim there would lose (`claim` keeps the highest), so its shape is
// not worked out there. The marks run last first (wg.y counts down from
// the top mark), so in a crowd most of a soldier's box under the soldiers
// drawn over it is passed by. The claims, and so the picture, are the same
// whatever order the workgroups run in; only the work changes (soldier-cap
// thread, 2026-12-02: 800 soldiers' figures were most of the view's time).
fn under(x: f32, y: f32, k: u32) -> bool {
    return atomicLoad(&top[u32(y) * P.stride + u32(x)]) > k + 1u;
}

@compute @workgroup_size(64)
fn draw_marks(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_index) li: u32) {
    if (wg.y >= P.n_marks) { return; }
    let k = P.n_marks - 1u - wg.y;
    let t0 = li + 64u * wg.x;
    let b = k * 12u;
    let s = anchor(b);
    let shape = marks[b + 6u];
    let col2 = marks[b + 8u];
    let fill = bitcast<f32>(marks[b + 9u]);
    let flags = marks[b + 10u];
    let extra = marks[b + 11u];
    // A dot on the minimap: four threads, a 2 x 2 dot.
    if ((flags & 2u) != 0u && P.mw > 0u && wg.x == 0u && li < 4u) {
        let ms = f32(P.mw) / f32(P.ww);
        let mx = i32(f32(P.mx) + bitcast<f32>(marks[b]) * ms) + i32(li & 1u);
        let my = i32(f32(P.my) + bitcast<f32>(marks[b + 1u]) * ms) + i32(li >> 1u);
        if (mx < i32(P.mx + P.mw) && my < i32(P.my + P.mh)) { claim(mx, my, k, true); }
    }
    if (shape == LINE) {
        let e = to_screen(bitcast<f32>(marks[b + 4u]), bitcast<f32>(marks[b + 5u]));
        let len = distance(s, e);
        let n = u32(ceil(len));
        let dash = u32(max(fill, 0.0));
        // `extra` > 1: a pen that many pixels square (`Marks::stroke`; the
        // squad's planned path, 2026-11-28), so a path reads at 4K without
        // a mark for each pixel of width. 0 and 1 are the one-pixel line.
        let wd = clamp(extra, 1u, 12u);
        let sq = wd * wd;
        let lo = i32(wd / 2u);
        for (var j = t0; j < (n + 1u) * sq; j += 64u * SPLIT) {
            let i = j / sq;
            if (dash > 0u && (i / dash) % 2u == 1u) { continue; }
            let r = j % sq;
            let p = mix(s, e, f32(i) / f32(max(n, 1u)));
            claim(i32(floor(p.x)) + i32(r % wd) - lo, i32(floor(p.y)) + i32(r / wd) - lo, k, false);
        }
        return;
    }
    if (shape == STREAK) {
        let e = to_screen(bitcast<f32>(marks[b + 4u]), bitcast<f32>(marks[b + 5u]));
        let rr = 3.0 * fill;
        let lo = max(min(s, e) - vec2<f32>(rr), vec2<f32>(0.0));
        let hi = min(max(s, e) + vec2<f32>(rr), vec2<f32>(f32(P.sw) - 1.0, f32(P.sh) - 1.0));
        if (hi.x < lo.x || hi.y < lo.y) { return; }
        let w = u32(hi.x - lo.x) + 1u;
        let total = w * (u32(hi.y - lo.y) + 1u);
        for (var j = t0; j < total; j += 64u * SPLIT) {
            let q = floor(lo) + vec2<f32>(f32(j % w), f32(j / w));
            if (under(q.x, q.y, k)) { continue; }
            if (streak_at(b, q + vec2<f32>(0.5)).x > 0.004) { claim(i32(q.x), i32(q.y), k, false); }
        }
        return;
    }
    if (shape == FLASH) {
        // A muzzle flash's jets reach about its length from the mouth.
        let rr = 1.35 * half(b).x + 4.0;
        let lo = max(s - vec2<f32>(rr), vec2<f32>(0.0));
        let hi = min(s + vec2<f32>(rr), vec2<f32>(f32(P.sw) - 1.0, f32(P.sh) - 1.0));
        if (hi.x < lo.x || hi.y < lo.y) { return; }
        let w = u32(hi.x - lo.x) + 1u;
        let total = w * (u32(hi.y - lo.y) + 1u);
        for (var j = t0; j < total; j += 64u * SPLIT) {
            let q = floor(lo) + vec2<f32>(f32(j % w), f32(j / w));
            if (under(q.x, q.y, k)) { continue; }
            let g = flash_at(b, q + vec2<f32>(0.5));
            if (g.x > 0.004 || g.y > 0.0) { claim(i32(q.x), i32(q.y), k, false); }
        }
        return;
    }
    if (shape == ANIMAL) {
        // The body's reach and its shadow's, down the light: the box
        // round both, or round the one part the mark draws.
        let hh = half(b);
        // a raptor's fingers reach 1.35 body lengths out, a wader's legs
        // 0.95 behind and its wings 1.45 across, flying, and its bill
        // 1.45 ahead, standing (its side-view shadow about 1.6 down the
        // light, within its shadow's reach); every other animal within
        // 1.15 (the grazers had 1.3 from 12-12 to the review: none
        // reaches past 0.8)
        let ak = extra & 15u;
        // The barrens' strider's shadow is its side view with the head
        // held up, 1.95 body lengths down the light: the box reaches that
        // way only (square round it, the box was 3.9 lengths across).
        let strider = ak == AN_GRAZER && (marks[b + 8u] & 255u) == 1u;
        let rr = select(select(1.15, 1.4, ak == AN_RAPTOR), 1.7, ak == AN_WADER) * hh.x + 3.0;
        let down = -normalize(LIGHT.xy);
        let off = down * (hh.y + select(0.0, 0.85 * hh.x, strider));
        var a0 = s;
        var a1 = s + off;
        if ((extra & AN_SHADOW_ONLY) != 0u && !strider) { a0 = a1; }
        if ((extra & AN_BODY_ONLY) != 0u) { a1 = a0; }
        let lo = max(floor(min(a0, a1) - vec2<f32>(rr)), vec2<f32>(0.0));
        let hi = min(ceil(max(a0, a1) + vec2<f32>(rr)), vec2<f32>(f32(P.sw) - 1.0, f32(P.sh) - 1.0));
        if (hi.x < lo.x || hi.y < lo.y) { return; }
        let w = u32(hi.x - lo.x) + 1u;
        let total = w * (u32(hi.y - lo.y) + 1u);
        for (var j = t0; j < total; j += 64u * SPLIT) {
            let q = lo + vec2<f32>(f32(j % w), f32(j / w));
            if (under(q.x, q.y, k)) { continue; }
            let f = animal_at(b, q + vec2<f32>(0.5) - s, vec3<f32>(0.0), u32(q.x), u32(q.y));
            if (f.a > 0.004 || f.shade > 0.004) { claim(i32(q.x), i32(q.y), k, false); }
        }
        return;
    }
    let h = half(b);
    var x0 = floor(s.x - h.x);
    var y0 = floor(s.y - h.y);
    var x1 = ceil(s.x + h.x);
    var y1 = ceil(s.y + h.y);
    if (shape == SOLDIER || shape == BUILDING) {
        // Rifle, barrels and flash reach past the radius.
        x0 = floor(s.x - 2.0 * h.x); x1 = ceil(s.x + 2.0 * h.x);
        y0 = floor(s.y - 2.0 * h.x); y1 = ceil(s.y + 2.0 * h.x);
        // A head (`Marks::soldier_head`) is the helmet alone, within
        // half a radius of the middle at any facing.
        if (shape == SOLDIER && (extra & HEAD_ONLY) != 0u) {
            x0 = floor(s.x - 0.5 * h.x); x1 = ceil(s.x + 0.5 * h.x);
            y0 = floor(s.y - 0.5 * h.x); y1 = ceil(s.y + 0.5 * h.x);
        }
    }
    if (shape == GLYPH) {
        x0 = floor(s.x);
        y0 = floor(s.y);
        x1 = x0 + 5.0 * h.x - 1.0;
        y1 = y0 + 7.0 * h.x - 1.0;
    }
    // Clipped to the screen first, so a big mark zoomed in costs no more
    // than the screen.
    x0 = max(x0, 0.0);
    y0 = max(y0, 0.0);
    x1 = min(x1, f32(P.sw) - 1.0);
    y1 = min(y1, f32(P.sh) - 1.0);
    if (x1 < x0 || y1 < y0) { return; }
    let w = u32(x1 - x0) + 1u;
    let total = w * (u32(y1 - y0) + 1u);
    for (var j = t0; j < total; j += 64u * SPLIT) {
        let qx = x0 + f32(j % w);
        let qy = y0 + f32(j / w);
        if (under(qx, qy, k)) { continue; }
        let d = vec2<f32>(qx + 0.5, qy + 0.5) - s;
        var on = false;
        if (shape == DISC) {
            on = length(d) <= h.x;
        } else if (shape == RING) {
            // `fill` pixels wide (`Marks::ring_thin`), else 1.5.
            let r = length(d);
            var wide = 1.5;
            if (fill > 0.0) { wide = fill; }
            on = r <= h.x && r >= h.x - wide;
        } else if (shape == RECT || shape == BAR) {
            on = abs(d.x) <= h.x && abs(d.y) <= h.y;
        } else if (shape == FRAME) {
            on = abs(d.x) <= h.x + 0.5 && abs(d.y) <= h.y + 0.5 && (abs(d.x) >= h.x - 0.5 || abs(d.y) >= h.y - 0.5);
        } else if (shape == SOLDIER) {
            on = soldier_at(b, d, h.x).w > 0.004;
        } else if (shape == BUILDING) {
            on = building_at(b, d, h.x).w > 0.004;
        } else if (shape == STAR) {
            let f = star_at(b, d);
            on = f.a > 0.004 || max(f.add.x, max(f.add.y, f.add.z)) > 0.6;
        } else if (shape == GLYPH) {
            let gx = u32(floor((qx - floor(s.x)) / h.x));
            let gy = u32(floor((qy - floor(s.y)) / h.x));
            if (gx < 5u && gy < 7u) {
                let bit = gy * 5u + gx;
                if (bit < 32u) { on = ((col2 >> bit) & 1u) == 1u; } else { on = ((extra >> (bit - 32u)) & 1u) == 1u; }
            }
        }
        if (on) { claim(i32(qx), i32(qy), k, false); }
    }
}

// A streak (`Marks::streak`): something bright in flight drawn along the
// way it moved this frame, as Noita draws a fast particle along its
// velocity (`draw_as_long`). The anchor is its head, (hw, hh) its tail in
// world cells, `fill` its core's radius in pixels. Returns (glow, core) at
// screen point p: a halo three cores wide and a hot core, both brightest
// at the head and gone at the tail, added to the world (light, not paint).
fn streak_at(b: u32, p: vec2<f32>) -> vec2<f32> {
    let head = anchor(b);
    let tail = to_screen(bitcast<f32>(marks[b + 4u]), bitcast<f32>(marks[b + 5u]));
    let r = max(bitcast<f32>(marks[b + 9u]), 0.5);
    let ab = head - tail;
    let l2 = max(dot(ab, ab), 1e-6);
    let t = clamp(dot(p - tail, ab) / l2, 0.0, 1.0);
    let d = distance(p, tail + ab * t);
    let along = t * t;
    let halo = exp(-(d * d) / (2.0 * r * r * 2.2)) * along;
    // The core tapers from its full radius at the head to under half at
    // the tail, a comet rather than a rod (gun look, 2026-11-15; before,
    // the same width all along read as a flat dash at zoom 24).
    let rc = r * mix(0.45, 1.0, t);
    let core = clamp(rc - d + 0.5, 0.0, 1.0) * mix(0.35, 1.0, along);
    return vec2<f32>(select(halo, 0.0, d > 3.0 * r), core);
}

// One flame jet of a muzzle flash, in the flash's frame `q` (pixels, +x
// out of the barrel): from the barrel's mouth at angle `a`, `len` pixels
// long, `w` pixels across the radius at its root, tapering to a point.
// Returns (glow, core) as `streak_at`.
fn jet(q: vec2<f32>, a: f32, len: f32, w: f32) -> vec2<f32> {
    let dir = vec2<f32>(cos(a), sin(a));
    let t = dot(q, dir);
    if (t > len + 3.0 * w) { return vec2<f32>(0.0); }
    let tt = clamp(t / max(len, 1.0), 0.0, 1.0);
    var dd = abs(q.x * dir.y - q.y * dir.x);
    if (t < 0.0) { dd = length(q); }
    if (t > len) { dd = distance(q, dir * len); }
    let fall = 1.0 - tt;
    let r = w * pow(fall, 0.6) + 0.35;
    let halo = exp(-(dd * dd) / (2.0 * 4.8 * w * w)) * fall;
    let core = clamp(r - dd + 0.5, 0.0, 1.0) * mix(0.55, 1.0, fall);
    return vec2<f32>(halo, core);
}

// A muzzle flash (`Marks::muzzle_flash`, gun look 2026-11-15): a white-hot
// ball at the barrel's mouth and flame jets out of it, shaped by the gun
// (a rifle's long jet and two side tongues, a carbine's short fat burst,
// a long gun's long thin jet with its brake venting sideways, a
// scattergun's fan of five), each shot's lengths and angles varied by its
// seed. It shrinks and dims as `left` burns down. Light, as a streak.
// Before, a flat orange oval (the sprite's flash tile) sat at the barrel
// for the flash's 0.07 s, the same every shot.
fn flash_at(b: u32, p: vec2<f32>) -> vec2<f32> {
    let len = half(b).x;
    let ang = bitcast<f32>(marks[b + 9u]);
    let ex = marks[b + 11u];
    let kind = ex & 3u;
    let seed = f32((ex >> 2u) & 255u);
    let left = f32((ex >> 10u) & 255u) / 255.0;
    let d = p - anchor(b);
    if (dot(d, d) > 1.7 * len * len + 16.0) { return vec2<f32>(0.0); }
    let ca = cos(ang); let sa = sin(ang);
    let q = vec2<f32>(d.x * ca + d.y * sa, -d.x * sa + d.y * ca);
    let l = len * (0.45 + 0.55 * left);
    let w = max(l * 0.12, 0.8);
    let h1 = hash2(vec2<f32>(seed, 1.7)); let h2 = hash2(vec2<f32>(seed, 5.3));
    let h3 = hash2(vec2<f32>(seed, 9.1)); let h4 = hash2(vec2<f32>(seed, 13.9));
    // The ball at the barrel's mouth.
    let rb = w * 1.15;
    let db = length(q);
    var g = vec2<f32>(0.8 * exp(-(db * db) / (2.0 * 1.6 * rb * rb)), clamp(rb - db + 0.5, 0.0, 1.0));
    var j = vec2<f32>(0.0);
    if (kind == 3u) {
        // The scattergun's fan, one jet a pellet's worth of it.
        for (var i = 0u; i < 5u; i++) {
            let hi = hash2(vec2<f32>(seed, 20.0 + f32(i)));
            let a = (f32(i) - 2.0) * 0.24 + (hi - 0.5) * 0.14;
            let jj = jet(q, a, l * (0.55 + 0.3 * hi), w * 0.85);
            j = vec2<f32>(j.x + jj.x, max(j.y, jj.y));
        }
    } else {
        var fwd = vec2<f32>(1.0, 1.0);
        var side = vec3<f32>(0.95, 0.38, 0.7);
        if (kind == 1u) { fwd = vec2<f32>(0.72, 1.25); side = vec3<f32>(1.15, 0.46, 0.85); }
        if (kind == 2u) { fwd = vec2<f32>(1.0, 0.75); side = vec3<f32>(1.5, 0.3, 0.55); }
        let f0 = jet(q, (h1 - 0.5) * 0.12, l * fwd.x * (0.85 + 0.3 * h2), w * fwd.y);
        let fa = side.x + (h3 - 0.5) * 0.25;
        let s1 = jet(q, fa, l * side.y * (0.75 + 0.5 * h4), w * side.z);
        let s2 = jet(q, -fa, l * side.y * (0.75 + 0.5 * h1), w * side.z);
        j = vec2<f32>(f0.x + s1.x + s2.x, max(f0.y, max(s1.y, s2.y)));
    }
    g = vec2<f32>(min(g.x + 0.8 * j.x, 1.0), max(g.y, j.y));
    return vec2<f32>(g.x * sqrt(left), g.y * (0.35 + 0.65 * left));
}

// ---- Starfall and boss cores (the visual pass, 2026-11-21) ----
//
// One mark shape (`STAR`, `Marks::star`) for everything a fall and a core
// show, each a picture of the game's own drop (`starfall.rs`): what kind
// it is in `extra` bits 0-3, a seed in bits 4-11, two shares in bits
// 12-19 and 20-27, `fill` a third. Before (#573 to #622), discs and
// rings: an orange disc and a pink one on the ground, a shadow disc and a
// ring for a fall, a bar for what was taken; the owner asked for an
// artist's pass (2026-11-21 03:36Z). Painted where it is matter (the
// shadow, the rock, the gem, the dial), added as light where it burns
// (the meteor, the molten cracks, the heart, the impact), as `streak_at`.
//
// - TARGET: the fall's shadow, growing and darkening as it comes, inside
//   a dashed warning ring at the kill radius (`StarRules::kill_r`, which
//   hurts a soldier: the only red here, art direction rule 3) with four
//   ticks that close onto it as the ore comes. `fill` how near (0-1).
// - METEOR: the ore coming in, a white-hot head and a trail that cools
//   from gold to ember red to smoke, sparks shed along it. The anchor is
//   the trail's middle; `fill` the head's radius in pixels.
// - ORE: a lump of cut dark rock with molten cracks, white-gold as it
//   lands, cooling through orange to dull red as its life runs out
//   (`fill` its warmth), gold flecks glinting in it.
// - CORE: a broken boss's heart, a cut crimson gem with a heart in it
//   that beats faster as its life runs out (`fill`); cracks show in its
//   last third; bits 12-19 the beat, 20-27 what is left in it.
// - DIAL: where to stand to collect (the soldiers' reach,
//   `StarRules::reach`), a dashed ring that fills gold clockwise from the
//   top with what the squad took (`fill`) and dark from the other side
//   with what the slime ate (bits 12-19); brighter and closer dashed
//   while soldiers stand in it (bit 20). It replaces the bar under the
//   number, and is drawn over the drop (only its band claims pixels).
// - MINE (2026-11-22; until then a laid mine was not drawn at all, and
//   the owner "placed a mine and saw nothing"): a squat olive casing with
//   a lit bevel, a steel pressure cap and four bolts, its shadow, and an
//   amber lamp that blinks (bits 12-19 its phase) faster and whiter as
//   slime gathers in its reach (bits 20-27, walkers there over the
//   trigger, `Kit::mine_near`), inside a faint dashed ring at the trigger
//   reach (`mine_r`), the mark's half over 1.3. Laying it (bits 4-11,
//   the seed's place, 0-255 how far through the 0.6 s lay) the ring
//   sweeps in from a quarter bigger, bright, the casing drops in and
//   the lamp burns steady: the cue that it is down. `fill` the casing's
//   radius over the mark's half.
// - BURST: a ring of light out to the radius and sparks thrown along it,
//   gone in under a second (`fill` how far through): the ore's impact (to
//   the kill radius: never bigger than its damage), a core breaking out of
//   its boss, a drop cashed (in gold).
const STAR: u32 = 11u;
const STAR_TARGET: u32 = 0u;
const STAR_METEOR: u32 = 1u;
const STAR_ORE: u32 = 2u;
const STAR_CORE: u32 = 3u;
const STAR_DIAL: u32 = 4u;
const STAR_BURST: u32 = 5u;
const STAR_MINE: u32 = 6u;
// A laid mine's casing (your team's olive, art direction rule 3) in
// shadow and lit, its pressure cap's worn steel, and its lamp's amber
// (the mine tool's own colour) going white-hot as slime gathers on it.
const MINE_DARK: vec3<f32> = vec3<f32>(22.0, 25.0, 15.0);
const MINE_LIT: vec3<f32> = vec3<f32>(156.0, 164.0, 104.0);
const MINE_CAP: vec3<f32> = vec3<f32>(168.0, 160.0, 128.0);
const MINE_LAMP: vec3<f32> = vec3<f32>(255.0, 176.0, 48.0);
const MINE_HOT: vec3<f32> = vec3<f32>(255.0, 246.0, 220.0);
// The lumps' light, from the upper left as the soldiers' (x, y, up).
const STAR_SUN: vec3<f32> = vec3<f32>(-0.55, -0.7, 0.75);
// The ore's rock, in shadow and lit.
const ORE_ROCK_DARK: vec3<f32> = vec3<f32>(32.0, 25.0, 22.0);
const ORE_ROCK_LIT: vec3<f32> = vec3<f32>(132.0, 108.0, 82.0);
// Its cracks from hot to cold: white gold, orange, dull ember.
const ORE_HOT: vec3<f32> = vec3<f32>(255.0, 240.0, 190.0);
const ORE_WARM: vec3<f32> = vec3<f32>(255.0, 150.0, 40.0);
const ORE_COOL: vec3<f32> = vec3<f32>(150.0, 34.0, 12.0);
// The gold flecks in it.
const ORE_GOLD: vec3<f32> = vec3<f32>(255.0, 222.0, 120.0);
// The core's gem, in shadow and lit, its top face and its heart.
const CORE_DARK: vec3<f32> = vec3<f32>(62.0, 6.0, 18.0);
const CORE_LIT: vec3<f32> = vec3<f32>(226.0, 52.0, 82.0);
const CORE_TABLE: vec3<f32> = vec3<f32>(255.0, 150.0, 170.0);
const CORE_HEART: vec3<f32> = vec3<f32>(255.0, 90.0, 120.0);
// What the slime ate, on the dial.
const DIAL_EATEN: vec3<f32> = vec3<f32>(96.0, 28.0, 24.0);

struct StarPx { paint: vec3<f32>, a: f32, add: vec3<f32> }

fn star_none() -> StarPx {
    var o: StarPx;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.add = vec3<f32>(0.0);
    return o;
}

fn star_hash(i: f32, s: f32) -> f32 { return hash2(vec2<f32>(i * 17.13 + s * 3.7, s * 1.31 + i * 0.71 + 5.0)); }

// The two nearest seed points' distances (F1, F2) of a cell noise at p.
fn star_cells(p: vec2<f32>, s: f32) -> vec2<f32> {
    let i = floor(p);
    var f1 = 9.0;
    var f2 = 9.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = i + vec2<f32>(f32(x), f32(y));
            let q = c + vec2<f32>(hash2(c + vec2<f32>(s, 0.0)), hash2(c + vec2<f32>(0.0, s + 7.0))) * 0.8 + 0.1;
            let dd = distance(p, q);
            if (dd < f1) { f2 = f1; f1 = dd; } else if (dd < f2) { f2 = dd; }
        }
    }
    return vec2<f32>(f1, f2);
}

// A cut lump's outline: `n` flat faces round, each pushed out by its own
// share of `rough`; returns pixels inside the edge (negative outside) and
// the face's middle angle.
fn star_cut(d: vec2<f32>, rb: f32, n: f32, rough: f32, s: f32) -> vec2<f32> {
    let tau = 6.2831853;
    let ang = atan2(d.y, d.x) + s;
    let k0 = floor(ang / tau * n + 0.5);
    // The nearest face and its two neighbours, the nearest plane of the
    // three (the nearest face's alone, each pushed out its own way, left
    // spikes where two met).
    var inside = 1e9;
    var fa = k0 * tau / n;
    for (var j = -1; j <= 1; j++) {
        let k = k0 + f32(j);
        let a = k * tau / n;
        let push = 1.0 + rough * (star_hash(k - n * floor(k / n), s) - 0.5);
        let e = rb * push - length(d) * cos(ang - a);
        if (e < inside) { inside = e; fa = a; }
    }
    return vec2<f32>(inside, fa - s);
}

fn star_at(b: u32, d: vec2<f32>) -> StarPx {
    let ex = marks[b + 11u];
    let kind = ex & 15u;
    let s = f32((ex >> 4u) & 255u);
    let p1 = f32((ex >> 12u) & 255u) / 255.0;
    let p2 = f32((ex >> 20u) & 255u) / 255.0;
    let a0 = bitcast<f32>(marks[b + 9u]);
    let col = unpack(marks[b + 7u]);
    let col2 = unpack(marks[b + 8u]);
    let h = half(b).x;
    let r = length(d);
    let tau = 6.2831853;
    let sun = normalize(STAR_SUN);
    var o = star_none();
    if (kind == STAR_TARGET) {
        let w = a0;
        let big = h / 1.4;
        // The shadow: soft, growing and darkening as the fall comes.
        let rs = big * (0.3 + 0.7 * w);
        o.paint = vec3<f32>(6.0, 4.0, 10.0);
        o.a = (0.16 + 0.5 * w * w) * (1.0 - smoothstep(rs * 0.45, rs, r));
        // The warning ring at the kill radius, sixteen dashes turning as
        // it comes, and four ticks closing onto it.
        let wide = 1.3 + 0.9 * w;
        let ring = clamp(wide - abs(r - big + 0.5 * wide) + 0.5, 0.0, 1.0);
        let ang = atan2(d.y, d.x);
        let dash = step(0.38, fract(ang / tau * 16.0 + 1.5 * w));
        var line = ring * dash * (0.4 + 0.6 * w);
        let da = (fract((ang - tau / 8.0) / (tau / 4.0) + 0.5) - 0.5) * (tau / 4.0);
        let along = r * cos(da);
        let across = abs(r * sin(da));
        let at = big * (1.06 + 0.3 * (1.0 - w));
        let tick = step(at, along) * step(along, at + 0.22 * big) * clamp(1.2 + 0.6 * w - across, 0.0, 1.0);
        line = max(line, tick * (0.55 + 0.45 * w));
        o.paint = mix(o.paint, col, line);
        o.a = max(o.a, line);
        // The ground lit by the fireball in its last seconds.
        let lit = smoothstep(0.6, 1.0, w);
        o.add = col2 * 0.35 * lit * lit * exp(-(r * r) / (2.0 * 0.36 * big * big));
        return o;
    }
    if (kind == STAR_METEOR) {
        let rc = max(a0, 0.8);
        let dir = normalize(vec2<f32>(0.55, -1.0));
        let lt = max(h - 4.0 * rc, 1.0);
        // From the head (at the far end from the tail) along the trail.
        let q = d + dir * lt;
        let t = dot(q, dir);
        let side = q.x * dir.y - q.y * dir.x;
        let u = clamp(t / (2.0 * lt), 0.0, 1.0);
        let ph = p1;
        let wob = (vnoise(vec2<f32>(t * 0.07 + s, ph * 6.0)) - 0.5) * rc * 1.6 * u;
        var ac = abs(side - wob);
        if (t < 0.0) { ac = length(q); }
        let width = rc * mix(1.0, 0.3, u);
        let fade = 1.0 - u;
        let core = clamp(width - ac + 0.5, 0.0, 1.0) * pow(fade, 1.3);
        let glow = exp(-(ac * ac) / (2.0 * 5.0 * width * width)) * pow(fade, 1.8);
        var ramp = mix(col2, col, smoothstep(0.0, 0.3, u));
        ramp = mix(ramp, vec3<f32>(120.0, 24.0, 10.0), smoothstep(0.3, 0.8, u));
        let hl = length(q);
        let head = clamp(rc * 1.1 - hl + 0.5, 0.0, 1.0);
        let halo = exp(-(hl * hl) / (2.0 * 2.25 * rc * rc));
        o.add = vec3<f32>(255.0, 250.0, 235.0) * head + col2 * halo * 0.7 + ramp * (core * 0.9 + glow * 0.5);
        // Smoke where the trail cools, in front of nothing (no light).
        let smoke = smoothstep(0.35, 1.0, u) * (1.0 - smoothstep(0.9, 1.0, u)) * exp(-(ac * ac) / (2.0 * 4.0 * rc * rc)) * vnoise(vec2<f32>(t * 0.12 - ph * 9.0, side * 0.2 + s));
        o.paint = vec3<f32>(36.0, 32.0, 36.0);
        o.a = 0.45 * smoke;
        // Sparks shed along the trail, drifting off it as they fall back.
        for (var i = 0; i < 7; i++) {
            let fi = f32(i);
            let st = fract(star_hash(fi, s) + ph * (0.8 + 0.4 * star_hash(fi + 9.0, s)));
            let off = (star_hash(fi + 3.0, s) - 0.5) * rc * 5.0 * st;
            let sp = -dir * lt + dir * (st * lt * 1.6) + vec2<f32>(dir.y, -dir.x) * off;
            let sd = distance(d, sp);
            let spark = clamp(1.3 - sd, 0.0, 1.0) * (1.0 - st);
            o.add += mix(col2, col, st) * spark * 1.4;
        }
        return o;
    }
    if (kind == STAR_ORE) {
        let heat = a0;
        let rb = h / 2.0;
        // Its shadow on the ground, down and right.
        let sh = star_cut(d - vec2<f32>(0.12, 0.18) * rb, rb, 7.0, 0.35, s);
        let cut = star_cut(d, rb, 7.0, 0.35, s);
        let body = clamp(cut.x + 0.5, 0.0, 1.0);
        let shadow = clamp(sh.x + 0.5, 0.0, 1.0) * (1.0 - body) * 0.55;
        // Its heat ramp: white gold, orange, ember, out.
        var hc = mix(ORE_COOL * 0.25, ORE_COOL, smoothstep(0.0, 0.33, heat));
        hc = mix(hc, ORE_WARM, smoothstep(0.33, 0.66, heat));
        hc = mix(hc, ORE_HOT, smoothstep(0.66, 1.0, heat));
        // The glow round it while it is hot.
        // (Gone by a radius out, inside the mark's box: past it the box's
        // square edge showed.)
        let outr = max(r - rb, 0.0);
        let halo = exp(-(outr * outr) / (2.0 * 0.16 * rb * rb)) * (1.0 - smoothstep(0.5 * rb, 0.95 * rb, outr)) * (1.0 - body);
        o.add = hc * halo * heat * 0.55;
        o.paint = vec3<f32>(4.0, 3.0, 3.0);
        o.a = shadow;
        if (body <= 0.0) { return o; }
        // Cut faces: a top face in the middle, sloping faces round it.
        let rr = clamp(r / rb, 0.0, 1.0);
        var n = vec3<f32>(0.0, 0.0, 1.0);
        let face = star_cut(d, rb * 0.48, 5.0, 0.4, s + 1.7).x;
        if (face < 0.0) {
            let slope = 0.55 + 0.6 * rr;
            n = normalize(vec3<f32>(cos(cut.y) * slope, sin(cut.y) * slope, 1.0));
        }
        let lam = clamp(dot(n, sun), 0.0, 1.0);
        var rock = mix(ORE_ROCK_DARK, ORE_ROCK_LIT, lam);
        // A thin lit rim on the faces toward the light, an edge round the top.
        let rim = (1.0 - smoothstep(0.0, 1.6, cut.x)) * clamp(dot(vec2<f32>(cos(cut.y), sin(cut.y)), sun.xy) * 1.4, 0.0, 1.0);
        rock = mix(rock, ORE_ROCK_LIT * 1.25, rim * 0.6);
        let edge = 1.0 - smoothstep(0.0, 1.2, abs(face));
        rock = rock * (1.0 - 0.35 * edge);
        // Molten cracks between a few big cells of the rock, a hot thin
        // seam in a wider glow, widest in the middle and closing as it
        // cools (the rim's cells are whole rock).
        let cells = star_cells(d / (rb * 0.75) + vec2<f32>(s * 0.37, s * 0.21), s);
        let gap = (cells.y - cells.x) * rb * 0.75;
        let wide = (0.4 + 1.1 * heat) * (1.2 - rr) * clamp(rb / 14.0, 0.6, 1.6);
        let live = smoothstep(0.02, 0.15, heat) * (1.0 - smoothstep(0.75, 0.95, rr));
        let seam = (1.0 - smoothstep(wide * 0.5, wide, gap)) * live;
        let glow = exp(-(gap * gap) / (2.0 * 4.0 * wide * wide)) * live;
        let deep = mix(ORE_COOL, ORE_WARM, smoothstep(0.4, 1.0, heat));
        o.paint = mix(mix(rock, deep * 0.55, glow * 0.6), hc, seam);
        o.add = hc * seam * heat * 0.35 + deep * glow * heat * 0.3;
        // Gold flecks glinting in turn.
        for (var i = 0; i < 5; i++) {
            let fi = f32(i);
            let fa = tau * star_hash(fi, s + 2.0);
            let fp = vec2<f32>(cos(fa), sin(fa)) * rb * (0.2 + 0.55 * star_hash(fi + 5.0, s));
            let q = abs(d - fp);
            let glint = pow(max(sin(tau * (p1 + star_hash(fi + 11.0, s))), 0.0), 10.0);
            let fleck = clamp(1.0 - length(q) / 1.4, 0.0, 1.0);
            let star = (1.0 - smoothstep(0.0, 1.0, min(q.x, q.y))) * (1.0 - smoothstep(0.0, 1.5 + 0.12 * rb, max(q.x, q.y)));
            o.paint = mix(o.paint, ORE_GOLD * 0.8, fleck * 0.8);
            o.add += ORE_GOLD * star * glint * 0.9;
        }
        o.a = max(body, shadow);
        if (body < 1.0) { o.paint = mix(vec3<f32>(4.0, 3.0, 3.0), o.paint, body / max(o.a, 1e-3)); }
        return o;
    }
    if (kind == STAR_CORE) {
        let life = a0;
        let beat = p1;
        let full = p2;
        let rb = h / 2.2;
        // A gem a little taller than wide.
        let e = vec2<f32>(d.x, d.y / 1.18);
        let sh = star_cut(e - vec2<f32>(0.12, 0.2) * rb, rb, 6.0, 0.0, s);
        let cut = star_cut(e, rb, 6.0, 0.0, s);
        let body = clamp(cut.x + 0.5, 0.0, 1.0);
        let shadow = clamp(sh.x + 0.5, 0.0, 1.0) * (1.0 - body) * 0.5;
        // Its beat: a strong pulse and a softer one after.
        let q0 = beat / 0.07;
        let q1 = (beat - 1.0) / 0.07;
        let q2 = (beat - 0.2) / 0.07;
        let b1 = exp(-q0 * q0) + exp(-q1 * q1);
        let b2 = 0.6 * exp(-q2 * q2);
        let thump = clamp(b1 + b2, 0.0, 1.0);
        let strength = 0.3 + 0.7 * full;
        let outr = max(r - rb, 0.0);
        let halo = exp(-(outr * outr) / (2.0 * 0.16 * rb * rb)) * (1.0 - smoothstep(0.5 * rb, 1.1 * rb, outr)) * (1.0 - body);
        o.add = col * halo * (0.25 + 0.55 * thump) * strength;
        o.paint = vec3<f32>(4.0, 2.0, 3.0);
        o.a = shadow;
        if (body <= 0.0) { return o; }
        let rr = clamp(length(e) / rb, 0.0, 1.0);
        let face = star_cut(e, rb * 0.5, 6.0, 0.0, s).x;
        var n = vec3<f32>(0.0, 0.0, 1.0);
        if (face < 0.0) { n = normalize(vec3<f32>(cos(cut.y) * 0.9, sin(cut.y) * 0.9, 1.0)); }
        let lam = clamp(dot(n, sun), 0.0, 1.0);
        var gem = mix(CORE_DARK, CORE_LIT, lam);
        if (face >= 0.0) { gem = mix(CORE_LIT, CORE_TABLE, 0.35 + 0.4 * thump); }
        // Its facets' edges: the top face's rim, and the seams between
        // the sloping faces.
        let ang = atan2(e.y, e.x) + s;
        let seam = abs(fract(ang / tau * 6.0) - 0.5) * tau / 6.0 * length(e);
        let lines = max(1.0 - smoothstep(0.0, 1.1, abs(face)), (1.0 - smoothstep(0.0, 0.9, seam)) * step(face, 0.0));
        gem = gem * (1.0 - 0.45 * lines);
        // Cracks in its last third, darkening as it runs out.
        let dying = 1.0 - smoothstep(0.0, 0.33, life);
        if (dying > 0.0) {
            let cells = star_cells(e / (rb * 0.5), s + 3.0);
            let crack = 1.0 - smoothstep(0.03, 0.08, cells.y - cells.x);
            gem = mix(gem, vec3<f32>(20.0, 4.0, 8.0), crack * dying * 0.85);
        }
        o.paint = gem;
        // The heart inside, beating, and a glint on its upper left.
        let heart = exp(-(rr * rr) / (2.0 * 0.18)) * (0.25 + 0.75 * thump) * strength;
        let gl = distance(d, vec2<f32>(-0.38, -0.45) * rb);
        let glint = clamp(1.0 - gl / max(0.16 * rb, 1.2), 0.0, 1.0);
        o.add = CORE_HEART * heart * 0.8 + vec3<f32>(255.0, 235.0, 240.0) * glint * 0.8;
        o.a = max(body, shadow);
        if (body < 1.0) { o.paint = mix(vec3<f32>(4.0, 2.0, 3.0), o.paint, body / max(o.a, 1e-3)); }
        return o;
    }
    if (kind == STAR_DIAL) {
        let took = a0;
        let ate = p1;
        let on = p2 > 0.5;
        let wide = clamp(0.045 * h, 1.6, 3.2);
        let mid = h - 1.0 - 0.5 * wide;
        let band = clamp(0.5 * wide + 0.5 - abs(r - mid), 0.0, 1.0);
        let ink = clamp(0.5 * wide + 1.5 - abs(r - mid), 0.0, 1.0);
        // Clockwise from the top.
        let at = fract(atan2(d.x, -d.y) / tau + 1.0);
        let seg = fract(at * 24.0);
        let gap = select(0.2, 0.1, on);
        let dash = smoothstep(0.0, 0.04, seg - gap * 0.5) * smoothstep(0.0, 0.04, 1.0 - gap * 0.5 - seg);
        var c = col;
        var a = select(0.5, 0.9, on);
        if (at < took) { c = vec3<f32>(255.0, 214.0, 90.0); a = 1.0; }
        else if (at > 1.0 - ate) { c = DIAL_EATEN; a = 0.9; }
        o.paint = mix(vec3<f32>(12.0, 9.0, 8.0), c, band * dash);
        o.a = max(ink * 0.45 * dash, band * dash * a);
        return o;
    }
    if (kind == STAR_BURST) {
        let k = clamp(a0, 0.0, 1.0);
        let left = 1.0 - k;
        // A flash in the middle.
        let fr = max(0.35 * h * (0.6 + 0.4 * k), 1.0);
        o.add = col2 * pow(left, 3.0) * exp(-(r * r) / (2.0 * fr * fr)) * 1.4;
        // The ring of light out to the radius.
        let rr = h * (0.15 + 0.85 * sqrt(k));
        let w = 1.0 + 0.1 * h * left;
        let qr = (r - rr) / w;
        o.add += col * exp(-qr * qr) * pow(left, 1.5);
        // Sparks thrown out along it.
        for (var i = 0; i < 12; i++) {
            let fi = f32(i);
            let fa = tau * (fi + star_hash(fi, s)) / 12.0;
            let dir = vec2<f32>(cos(fa), sin(fa));
            let far = h * (0.5 + 0.5 * star_hash(fi + 4.0, s)) * (1.0 - pow(left, 2.2));
            let len = 0.14 * h * left + 1.0;
            let tt = clamp(dot(d, dir) - (far - len), 0.0, len);
            let sd = distance(d, dir * (far - len + tt));
            let spark = clamp(1.2 - sd, 0.0, 1.0) * left;
            o.add += mix(col2, col, k) * spark * 1.3;
        }
        return o;
    }
    if (kind == STAR_MINE) {
        let lay = clamp(s / 255.0, 0.0, 1.0);
        let settle = 1.0 - (1.0 - lay) * (1.0 - lay);
        let fresh = 1.0 - settle;
        let near = p2;
        // The trigger reach: twenty dashes, faint while it waits, bolder
        // and closer dashed as slime gathers, sweeping in as it is laid.
        let reach = h / 1.3 * (1.0 + 0.25 * fresh);
        let wide = 1.4 + 1.6 * fresh + 0.8 * near;
        let band = clamp(0.5 * wide + 0.5 - abs(r - reach), 0.0, 1.0);
        let at = fract(atan2(d.x, -d.y) / tau + 1.0 + 0.04 * near);
        let seg = fract(at * 20.0);
        let gap = 0.42 - 0.2 * near;
        let dash = smoothstep(0.0, 0.06, seg - gap * 0.5) * smoothstep(0.0, 0.06, 1.0 - gap * 0.5 - seg);
        let ink = clamp(0.5 * wide + 1.5 - abs(r - reach), 0.0, 1.0) * dash;
        let ring = band * dash * (0.42 + 0.45 * near + 0.5 * fresh);
        o.paint = mix(vec3<f32>(10.0, 8.0, 4.0), col, band);
        o.a = max(ink * 0.3 * (0.6 + 0.4 * near + fresh), ring);
        o.add = col2 * band * dash * fresh * 0.9;
        // The casing, dropping in from a third bigger as it is laid.
        let rb = max(a0 * h, 4.0) * (1.0 + 0.35 * fresh);
        let lift = 0.5 * rb * fresh;
        let e = d + vec2<f32>(0.0, lift);
        let sh = length(d - vec2<f32>(0.18, 0.26) * rb);
        let shadow = (1.0 - smoothstep(rb * 0.8, rb * 1.15, sh)) * (0.6 - 0.35 * fresh);
        let re = length(e);
        let body = clamp(rb - re + 0.5, 0.0, 1.0);
        if (shadow > 0.0 && body < 1.0) {
            let sa = shadow * (1.0 - body);
            o.paint = mix(o.paint, vec3<f32>(4.0, 4.0, 2.0), sa / max(o.a + sa, 1e-3));
            o.a = max(o.a, sa);
        }
        // The lamp's halo on the ground round it, light (added).
        let blink = p1;
        let q = (fract(blink + 0.5) - 0.5) / 0.09;
        let flash = max(exp(-q * q), fresh);
        let on = 0.3 + 0.7 * flash;
        let lamp_c = mix(MINE_LAMP, MINE_HOT, near * near);
        let lr = max(0.17 * rb, 1.3);
        let ld = length(e + vec2<f32>(0.0, 0.0));
        let glow_r = rb * (1.4 + 0.8 * near);
        o.add += lamp_c * exp(-(ld * ld) / (2.0 * glow_r * glow_r)) * on * (0.22 + 0.25 * near) * (1.0 - body);
        if (body <= 0.0) { return o; }
        // Its faces: a bevel round the edge sloping out, a flat top, and a
        // raised cap in the middle.
        let rr = re / rb;
        var n = vec3<f32>(0.0, 0.0, 1.0);
        let dir = e / max(re, 1e-3);
        if (rr > 0.74) { n = normalize(vec3<f32>(dir * 1.1, 1.0)); }
        let capr = 0.42;
        if (rr < capr && rr > capr - 0.12) { n = normalize(vec3<f32>(dir * 0.7, 1.0)); }
        let lam = clamp(dot(n, normalize(STAR_SUN)), 0.0, 1.0);
        var c = mix(MINE_DARK, MINE_LIT, lam);
        if (rr < capr) { c = mix(MINE_DARK * 1.4, MINE_CAP, lam); }
        // A dark seam where the bevel meets the top and round the cap.
        let seam = max(1.0 - smoothstep(0.0, 0.9, abs(re - 0.74 * rb)), 1.0 - smoothstep(0.0, 0.8, abs(re - capr * rb)));
        c = c * (1.0 - 0.5 * seam);
        // A cream rim along its lit edge and a dark one along the other, so
        // the casing stands off any ground (your units high-contrast, art
        // direction rule 2).
        let edge = 1.0 - smoothstep(0.0, 1.4, rb - re);
        let side = dot(dir, normalize(STAR_SUN.xy));
        c = mix(c, mix(vec3<f32>(8.0, 8.0, 4.0), vec3<f32>(236.0, 224.0, 176.0), smoothstep(-0.2, 0.6, side)), edge * 0.85);
        // Four bolts on the top, lit from the upper left.
        for (var i = 0; i < 4; i++) {
            let ba = tau * (f32(i) + 0.5) / 4.0;
            let bp = vec2<f32>(cos(ba), sin(ba)) * rb * 0.58;
            let bd = length(e - bp);
            let br = max(0.08 * rb, 0.8);
            let bolt = clamp(br - bd + 0.5, 0.0, 1.0);
            let blit = clamp(0.5 - dot(e - bp, vec2<f32>(0.6, 0.8)) / max(br, 1e-3) * 0.5, 0.0, 1.0);
            c = mix(c, mix(MINE_DARK, MINE_CAP, blit), bolt);
        }
        // The lamp in the cap's middle, and its glint.
        let lamp = clamp(lr - ld + 0.5, 0.0, 1.0);
        c = mix(c, mix(lamp_c * 0.35, lamp_c, on), lamp);
        o.paint = mix(o.paint, c, body / max(max(o.a, body), 1e-3));
        o.a = max(o.a, body);
        o.add += lamp_c * on * (lamp * 0.9 + exp(-(ld * ld) / (2.0 * 2.0 * lr * lr)) * 0.6);
        return o;
    }
    return o;
}

// A soldier mark that draws only the figure's helmet (`Marks::soldier_head`,
// `extra` bit 25): every living soldier's head again, above every body, so
// in a packed squad each one shows its white dome and can be counted (the
// brief's "space the squad so 40 soldiers can be counted"; a squad draining
// a crystal stands 0.69 of elbow room apart, and a later figure's shoulders
// covered an earlier one's head). The pixels are the whole figure's own
// where its helmet is, so a soldier standing alone looks as it did.
const HEAD_ONLY: u32 = 1u << 25u;

// **The soldiers' Armour looks** (owner, 2026-11-19 14:41Z: "our base
// soldier should be olive that upgraded to slate that upgrades to heavy",
// then 15:11Z "Replace heavy with dark camo"; `Marks::dress_since`, `extra`
// bits 27-28): 0 olive, 1 slate, 2 dark camo,
// each its body tile then its helmet (`src/world/sprites/cut.py`, from the
// owner's image-model sheet). Sprite A (tiles 0 and 1, the owner's pick of
// 11-11) drew every living soldier to then; its dead body (tile 3) still
// draws the fallen. Set per mark in `soldier_at`, read by `soldier`,
// `silhouette` and the helmet masks.
var<private> SKIN: u32 = 0u;
const SKIN_SHIFT: u32 = 27u;
fn skin_body() -> u32 { return 17u + 2u * min(SKIN, 2u); }
// The fallen in the look they wore: olive is sprite A's fallen (tile 3),
// slate and dark camo its recolours (23, 24; `cut.py`, `fallen`).
fn skin_dead() -> u32 { return select(22u + min(SKIN, 2u), 3u, SKIN == 0u); }
fn soldier_at(b: u32, d: vec2<f32>, r: f32) -> vec4<f32> {
    let extra = marks[b + 11u];
    SKIN = (extra >> SKIN_SHIFT) & 3u;
    let ang = bitcast<f32>(marks[b + 9u]);
    var f = soldier(d, r, ang, unpack(marks[b + 7u]), f32(extra & 255u) / 255.0, (extra & 256u) != 0u, f32((extra >> 9u) & 255u) / 255.0, f32((extra >> 17u) & 255u) / 255.0);
    if ((extra & HEAD_ONLY) != 0u) {
        // The helmet grown by OUTLINE pixels: there the head shows its own
        // figure whole (helmet, and round it a ring of its own shoulders
        // or ink), since this mark is the pixel's only one; with the
        // helmet's own soft edge as the alpha, its fringe showed the
        // ground through a lone soldier's body (a dark ring, 88 of 255).
        let s = d / r;
        let p = vec2<f32>(s.x * cos(ang) + s.y * sin(ang), -s.x * sin(ang) + s.y * cos(ang));
        let small = r < 12.0;
        var head = sprite(skin_body() + 1u, p, small).w;
        for (var i = 0u; i < 8u; i++) {
            let a = f32(i) * 0.785398;
            head = max(head, sprite(skin_body() + 1u, p + vec2<f32>(cos(a), sin(a)) * OUTLINE / r, small).w);
        }
        if (head <= 0.004) { return vec4<f32>(0.0); }
    }
    // A bite (`Marks::soldier_bitten`, 11-14): the figure flushes blood
    // red, fading with the flinch, on the body only (no new alpha). Until
    // 11-18 only the side toward its aim flushed, in the slime's orange: the
    // aim is not where the bite came from (the walkers within its touch,
    // all round it), so its rifle arm reddened.
    // The helmet stays white, so a squad can still be counted by its heads.
    let w = marks[b + 8u];
    let bite = f32(w & 255u) / 255.0;
    if (bite > 0.0 && f.w > 0.0) {
        let s = d / r;
        let p = vec2<f32>(s.x * cos(ang) + s.y * sin(ang), -s.x * sin(ang) + s.y * cos(ang));
        let helmet = sprite(skin_body() + 1u, p, r < 12.0).w;
        f = vec4<f32>(mix(f.xyz, BITE_HOT, bite * 0.45 * (1.0 - helmet)), f.w);
    }
    // Asleep in its own gas (`Marks::doze_since`, `Rules::doze`, 11-19):
    // the body takes the gas's lavender by the cloud's level at its feet,
    // so a squad gassed with the slime reads as gassed, and it clears as
    // the cloud thins; while it is out (it neither fires nor walks) the
    // figure dims too. The helmet stays white, so the squad can still be
    // counted.
    let tint = f32(w >> 24u) / 255.0;
    if (tint > 0.0 && f.w > 0.0) {
        let s = d / r;
        let p = vec2<f32>(s.x * cos(ang) + s.y * sin(ang), -s.x * sin(ang) + s.y * cos(ang));
        let helmet = sprite(1u, p, r < 12.0).w;
        var body = mix(f.xyz, DOZE_TINT, tint * DOZE_MAX);
        if ((extra & DOZE_OUT) != 0u) { body = body * DOZE_DIM; }
        // Healing (`Marks::heal_since`, the Glow look, 12-04): the same
        // byte, lit mint from within by the health a second it gains.
        if ((extra & HEAL_LIT) != 0u) { body = mix(f.xyz, HEAL_TINT, tint * HEAL_MAX) + HEAL_ADD * tint; }
        f = vec4<f32>(mix(body, f.xyz, helmet), f.w);
    }
    return f;
}
// The sleep gas's lavender (the gas tool's colour in the window's
// `draw.rs`), how far toward it the deepest cloud takes a body, and how
// much an asleep figure dims.
const DOZE_TINT: vec3<f32> = vec3<f32>(176.0, 156.0, 255.0);
const DOZE_MAX: f32 = 0.6;
const DOZE_DIM: f32 = 0.78;
const DOZE_OUT: u32 = 1u << 26u;
// A healing figure's mint (`Marks::heal_since`): how far its body goes
// toward it and the light added over that, at the fast rate.
const HEAL_LIT: u32 = 1u << 29u;
const HEAL_TINT: vec3<f32> = vec3<f32>(150.0, 255.0, 190.0);
const HEAL_MAX: f32 = 0.22;
const HEAL_ADD: vec3<f32> = vec3<f32>(10.0, 34.0, 20.0);

// **The slime on a soldier** (the owner, 2026-11-18 18:04Z: "When the
// slime is attacking/damagin my soliders, I cannot really tell. It just
// looks like walkers are running past them"). The walkers that bite a
// soldier are the ones within its touch (`squad::read`, `Rules::touch`),
// and its figure, 1.15 touches across the radius, covered every one of
// them: the slime showed only round it, flowing past. Now where biting
// slime lies (a bite zone, `bite_share`, in its crimson), it is drawn over
// the figure, its own pixel as the world drew it, by how thick it is
// there: a soldier wading in is slime to the waist, its helmet clear (the
// head marks are drawn above, untouched), and one the slime has left is
// clean at once. A soldier not bitten, and the fallen, look as they did.
// What it covers is the slime that bites, so it is never bigger than the
// damage.
const SLIME_ON_TH: vec2<f32> = vec2<f32>(0.02, 0.2);
const SLIME_ON_MAX: f32 = 0.85;
fn slime_on(b: u32, d: vec2<f32>, r: f32, x: u32, y: u32) -> f32 {
    let extra = marks[b + 11u];
    if ((extra & (256u | HEAD_ONLY)) != 0u) { return 0.0; }
    let fx = P.cx + (f32(x) + 0.5) / P.zoom;
    let fy = P.cy + (f32(y) + 0.5) / P.zoom;
    let cover = smoothstep(SLIME_ON_TH.x, SLIME_ON_TH.y, film_th(fx, fy)) * bite_share(fx, fy);
    if (cover <= 0.0) { return 0.0; }
    // Within the touch (the figure's 1 / 1.15 of its radius), its edge
    // soft over a pixel or two.
    let touch = r / 1.15;
    let inside = 1.0 - smoothstep(touch - 1.5, touch + 0.5, length(d));
    return SLIME_ON_MAX * cover * inside;
}

// A soldier under a tree is under its crown (the trees thread, 2026-12-04;
// the owner's card 08:09Z, solid trunks and a canopy that hides the squad):
// the world's pixel, the crown's leaves (or a bare tree's limbs) and
// whatever lies on them, is laid back over the figure at this share of the
// crown's cover, so a squad walking a grove is seen through the leaves and
// reads as under the trees, not standing on them (drawn over the crowns,
// it walked on a hedge). Half, so every soldier is still counted at zoom 6.
const CANOPY_OVER: f32 = 0.5;
fn canopy_on(x: u32, y: u32) -> f32 {
    if (P.plant_at == 0u) { return 0.0; }
    tree_ground = false;
    let tp = tree_px(P.cx + (f32(x) + 0.5) / P.zoom, P.cy + (f32(y) + 0.5) / P.zoom);
    tree_ground = true;
    return CANOPY_OVER * tp.cover;
}

// **Wildlife** (Scott 2026-12-05 01:58Z: "let's consider adding fauna in
// addition to our Flora"; his card 12-08 20:42Z, all three at once): shell
// grazers, small birds and river fish, `world::fauna`'s animals, drawn as
// the mock-up drew them (`Reports/fauna-2026-12-05/`, `raw/fauna.py`,
// five adversarial reviews): the same shapes, colours and shadows, laid on
// the lit world pixel. `Marks::animal`: `extra` the kind, `colour` four
// shares, `fill` the heading, `hw` the size, `hh` the shadow's reach.
const AN_GRAZER: u32 = 0u;
const AN_BIRD: u32 = 1u;
const AN_FORAGER: u32 = 2u;
const AN_FISH: u32 = 3u;
const AN_RAPTOR: u32 = 4u;
const AN_WADER: u32 = 5u;
const AN_LIZARD: u32 = 6u;
const BIRD_WING: vec3<f32> = vec3<f32>(72.0, 61.0, 49.0);
const BIRD_TIP: vec3<f32> = vec3<f32>(30.0, 26.0, 22.0);
const BIRD_EDGE: vec3<f32> = vec3<f32>(88.0, 76.0, 62.0);
const BIRD_BACK: vec3<f32> = vec3<f32>(48.0, 40.0, 32.0);
const BIRD_HEAD: vec3<f32> = vec3<f32>(40.0, 34.0, 28.0);
const SHELL: vec3<f32> = vec3<f32>(100.0, 90.0, 66.0);
const SHELL_LIT: vec3<f32> = vec3<f32>(170.0, 160.0, 128.0);
const SHELL_ALARM: vec3<f32> = vec3<f32>(226.0, 214.0, 190.0);
const GRAZER_LEG: vec3<f32> = vec3<f32>(44.0, 38.0, 32.0);
const GRAZER_HEAD: vec3<f32> = vec3<f32>(62.0, 54.0, 44.0);
const GRAZER_FEELER: vec3<f32> = vec3<f32>(70.0, 60.0, 50.0);
// An animal at a pixel: its paint (premultiplied) and cover, and how much
// its shadow darkens the ground under it.
struct Beast { paint: vec3<f32>, a: f32, shade: f32 }
// Distance to an ellipse's edge (negative inside), radii `r`: the usual
// close estimate.
fn an_ell(q: vec2<f32>, r: vec2<f32>) -> f32 {
    let k0 = length(q / r);
    let k1 = length(q / (r * r));
    if (k1 < 1e-6) { return -min(r.x, r.y); }
    return k0 * (k0 - 1.0) / k1;
}
fn an_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    return distance(p, a + ab * t);
}
// Paint `col` over what is under it, covering `cov` of the pixel.
fn an_over(b: Beast, col: vec3<f32>, cov: f32) -> Beast {
    var o = b;
    o.paint = col * cov + b.paint * (1.0 - cov);
    o.a = cov + b.a * (1.0 - cov);
    return o;
}
// A one-pixel antialiased edge, and a soft one for shadows (the mock-up
// blurred them about a pixel).
fn an_cov(sd: f32) -> f32 { return clamp(0.5 - sd, 0.0, 1.0); }
fn an_soft(sd: f32) -> f32 { return 1.0 - smoothstep(-1.4, 1.4, sd); }
// Distance to a shape symmetric about its heading, given as the first
// `n` corners of its upper half (`pts`, from the nose round to the
// axis): inside negative. The closing edge along the axis is inside the
// whole shape, so it is no edge.
fn an_half(q: vec2<f32>, pts: ptr<function, array<vec2<f32>, 11>>, n: u32) -> f32 {
    let p = vec2<f32>(q.x, max(abs(q.y), 1e-4));
    var d = 1e9;
    var inside = false;
    for (var i = 0u; i < n; i++) {
        let a = (*pts)[i];
        let b = (*pts)[(i + 1u) % n];
        if (i + 1u < n) { d = min(d, an_seg(p, a, b)); }
        if ((a.y > p.y) != (b.y > p.y)) {
            let x = a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x);
            if (p.x < x) { inside = !inside; }
        }
    }
    return select(d, -d, inside);
}
// The bird's outline from above: a short body, two broad wings with a
// curved trailing edge and a fanned tail; the span breathes with the
// wingbeat and folds to under half between bursts (`fauna.py`'s
// `bird_shape`).
fn an_bird_pts(size: f32, flap: f32, fold: f32) -> array<vec2<f32>, 11> {
    // Round 2 (12-12): a bird's wing, not a moth's: long, narrow and
    // pointed (the chord a quarter of the body), swept back more on the
    // upstroke, and folded to a dart along the body between bursts.
    let span = 0.9 * size * (1.0 + 0.2 * flap) * mix(1.0, 0.3, fold);
    let s = 0.16 - 0.14 * flap + 0.3 * fold;
    return array<vec2<f32>, 11>(
        vec2<f32>(0.5 * size, 0.0), vec2<f32>(0.4 * size, 0.055 * size), vec2<f32>(0.2 * size, 0.085 * size),
        vec2<f32>((0.13 - 0.25 * s) * size, 0.5 * span), vec2<f32>((-0.08 - 0.95 * s) * size, span),
        vec2<f32>((-0.15 - 0.8 * s) * size, 0.84 * span), vec2<f32>((-0.12 - 0.35 * s) * size, 0.42 * span),
        vec2<f32>(-0.12 * size, 0.08 * size), vec2<f32>(-0.3 * size, 0.06 * size), vec2<f32>(-0.56 * size, 0.11 * size),
        vec2<f32>(-0.53 * size, 0.0));
}
// The fish: slim, widest a third back, a narrow wrist and a forked tail,
// `len` long.
fn an_fish_pts(len: f32) -> array<vec2<f32>, 11> {
    return array<vec2<f32>, 11>(
        vec2<f32>(0.5, 0.0) * len, vec2<f32>(0.42, 0.055) * len, vec2<f32>(0.26, 0.09) * len,
        vec2<f32>(0.05, 0.085) * len, vec2<f32>(-0.18, 0.055) * len, vec2<f32>(-0.36, 0.022) * len,
        vec2<f32>(-0.42, 0.018) * len, vec2<f32>(-0.62, 0.12) * len, vec2<f32>(-0.53, 0.0) * len,
        vec2<f32>(0.0), vec2<f32>(0.0));
}
fn an_local(d: vec2<f32>, hd: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(dot(d, hd), d.x * -hd.y + d.y * hd.x);
}
// A body bent into a turn (`a` radians a body length `L`): a point `x`
// ahead of its middle (or of `ahead` lengths ahead, when that is 0 or
// more) turned about the middle by `a x / L`, toward +y when `a` is
// positive; the shape is drawn in the unbent frame this returns.
fn an_bend(q: vec2<f32>, L: f32, a: f32, ahead: f32) -> vec2<f32> {
    var x = q.x;
    if (ahead >= 0.0) { x = max(q.x - ahead * L, 0.0); }
    let th = a * x / max(L, 1.0);
    let c = cos(th);
    let s = sin(th);
    return vec2<f32>(c * q.x + s * q.y, -s * q.x + c * q.y);
}
// Mark `b` at `d` pixels from its anchor; `world` the lit world under it
// (a fish is the water's own colour, darker), (`x`, `y`) the pixel.
// An animal's mark, all of it or its shadow or body alone (`extra` bits
// 8-9, `Marks::animal`: a bird in the air is drawn as its shadow under the
// squad and its body over everything), faded by `extra`'s bits 16-23.
const AN_SHADOW_ONLY: u32 = 256u;
const AN_BODY_ONLY: u32 = 512u;
fn animal_at(b: u32, d: vec2<f32>, world: vec3<f32>, x: u32, y: u32) -> Beast {
    let extra = marks[b + 11u];
    var o = animal_whole(b, d, world, x, y);
    let fade = f32((extra >> 16u) & 255u) / 255.0;
    if ((extra & AN_SHADOW_ONLY) != 0u) { o.a = 0.0; o.paint = vec3<f32>(0.0); }
    if ((extra & AN_BODY_ONLY) != 0u) { o.shade = 0.0; }
    o.a *= fade; o.paint *= fade; o.shade *= fade;
    return o;
}

// How much of the slime's film lies over a pixel, as `slime_on` reads it
// for a soldier: an animal caught at the slime's edge is under it.
fn an_slime(x: u32, y: u32) -> f32 {
    let fx = P.cx + (f32(x) + 0.5) / P.zoom;
    let fy = P.cy + (f32(y) + 0.5) / P.zoom;
    return smoothstep(SLIME_ON_TH.x, SLIME_ON_TH.y, film_th(fx, fy)) * bite_share(fx, fy);
}

// **Grazers, round 2** (Scott 2026-12-12 04:01Z: "improve wildlife
// visuals, animation, and variety"). Today's shell was flat fills with
// two straight bars and stick legs: at zoom 12 a clip-art tick, at zoom 6
// a pale speck. Now the shell is a lit dome (its normal from the
// ellipsoid, the game's one key light, top left), its plates overlapping
// front over back (a lit lip, a shadow behind each seam), a skirt that
// darkens where the dome meets the ground, a wet glint; tapered, jointed
// legs whose feet stand on the ground through a stride and swing between;
// a head that crops the grass in bites and turns, its feelers sweeping.
// Each planet's grazers are their own kind (`an_kin`), from its biome.
fn an_hash(n: u32) -> f32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    return f32(x) / 4294967295.0;
}
// A segment's distance and how far along it (0 at `a`).
fn an_seg_t(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> vec2<f32> {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    return vec2<f32>(distance(p, a + ab * t), t);
}
// A grazer kind: its shell's colour, its seams' and markings', its legs';
// how many plates, how high a keel down its spine, its spots, its pale
// bands, the spines round its skirt, its gloss, the knobs on its plates,
// and how wide it is for its length.
struct Kin {
    shell: vec3<f32>, seam: vec3<f32>, mark: vec3<f32>, leg: vec3<f32>,
    plates: f32, keel: f32, spots: f32, bands: f32,
    spines: f32, gloss: f32, knobs: f32, wide: f32,
}
fn an_kin(k: u32) -> Kin {
    var o: Kin;
    // meadow: the plated tan grazer (today's colours, lit)
    o.shell = vec3<f32>(140.0, 128.0, 98.0); o.seam = vec3<f32>(60.0, 52.0, 40.0);
    o.mark = vec3<f32>(172.0, 160.0, 128.0); o.leg = vec3<f32>(50.0, 43.0, 35.0);
    o.plates = 4.0; o.keel = 0.0; o.spots = 0.0; o.bands = 0.25;
    o.spines = 0.0; o.gloss = 0.25; o.knobs = 0.0; o.wide = 0.78;
    if (k == 1u) {
        // barrens: a pale, heavy dune crawler, a keel and a spiny skirt
        o.shell = vec3<f32>(160.0, 146.0, 116.0); o.seam = vec3<f32>(78.0, 66.0, 50.0);
        o.mark = vec3<f32>(176.0, 164.0, 134.0); o.leg = vec3<f32>(70.0, 60.0, 48.0);
        o.plates = 5.0; o.keel = 0.7; o.bands = 0.0; o.spines = 1.0; o.gloss = 0.1; o.wide = 0.86;
    } else if (k == 2u) {
        // fen: a dark, glossy bog shell, pale spots
        o.shell = vec3<f32>(92.0, 96.0, 70.0); o.seam = vec3<f32>(34.0, 36.0, 28.0);
        o.mark = vec3<f32>(150.0, 146.0, 112.0); o.leg = vec3<f32>(36.0, 36.0, 28.0);
        o.plates = 3.0; o.spots = 1.0; o.bands = 0.0; o.gloss = 0.9; o.wide = 0.82;
    } else if (k == 3u) {
        // valley: a rufous river shell with a pale rim
        o.shell = vec3<f32>(140.0, 114.0, 86.0); o.seam = vec3<f32>(56.0, 42.0, 32.0);
        o.mark = vec3<f32>(168.0, 146.0, 112.0); o.leg = vec3<f32>(52.0, 38.0, 30.0);
        o.plates = 4.0; o.keel = 0.3; o.bands = 0.0; o.gloss = 0.45; o.wide = 0.74;
    } else if (k == 4u) {
        // jungle: a small dark shell barred in cream
        o.shell = vec3<f32>(78.0, 64.0, 52.0); o.seam = vec3<f32>(30.0, 24.0, 20.0);
        o.mark = vec3<f32>(168.0, 156.0, 124.0); o.leg = vec3<f32>(34.0, 28.0, 24.0);
        o.plates = 5.0; o.bands = 1.0; o.gloss = 0.6; o.wide = 0.7;
    } else if (k == 5u) {
        // highlands: a slate crag shell, knobbed
        o.shell = vec3<f32>(130.0, 130.0, 124.0); o.seam = vec3<f32>(50.0, 50.0, 48.0);
        o.mark = vec3<f32>(132.0, 132.0, 124.0); o.leg = vec3<f32>(44.0, 44.0, 42.0);
        o.plates = 3.0; o.keel = 0.4; o.bands = 0.0; o.knobs = 1.0; o.gloss = 0.15; o.wide = 0.84;
    }
    return o;
}
// The nearest scute middle to a point on the shell (`uv` the shell's
// own coordinates, -1 to 1 each way; `r` its radii, px): x the distance
// to the groove (half the gap between the nearest two middles, px), y how
// far from the nearest middle as a share of its scute, z which scute.
fn an_scutes(uv: vec2<f32>, r: vec2<f32>, L: f32) -> vec3<f32> {
    var m = array<vec2<f32>, 9>(
        vec2<f32>(0.55, 0.0), vec2<f32>(0.05, 0.0), vec2<f32>(-0.48, 0.0),
        vec2<f32>(0.32, 0.6), vec2<f32>(-0.18, 0.66), vec2<f32>(-0.62, 0.42),
        vec2<f32>(0.32, -0.6), vec2<f32>(-0.18, -0.66), vec2<f32>(-0.62, -0.42));
    let rr = length(uv);
    var d1 = 1e9; var d2 = 1e9; var k1 = 0u;
    if (rr > 0.86) {
        // the marginal ring: scutes by angle round the skirt
        let ang = atan2(uv.y, uv.x) / 6.2831853 * 14.0;
        let f = fract(ang);
        let g = min(f, 1.0 - f) * 6.2831853 / 14.0 * length(r * normalize(uv));
        let gr = (rr - 0.86) * min(r.x, r.y);
        return vec3<f32>(min(g, gr), abs(f - 0.5) * 2.0, 20.0 + floor(ang));
    }
    for (var k = 0u; k < 9u; k++) {
        let d = length((uv - m[k]) * r);
        if (d < d1) { d2 = d1; d1 = d; k1 = k; } else if (d < d2) { d2 = d; }
    }
    let rim = (0.86 - rr) * min(r.x, r.y);
    return vec3<f32>(min(0.5 * (d2 - d1), rim), d1 / (0.28 * L), f32(k1));
}
// **A different grazer on each planet** (Scott 2026-12-12 06:33Z: "I
// meant make new creatures. they could all have similar behavior
// (grazer), but different body shape, walking animation, maybe movement
// differences", "actual different animals"). The meadow keeps the shell
// grazer (his favourite, 12-05); the other five are their own animals,
// each with its own body plan and gait on the same herd rules:
// the barrens' strider (a tall long-necked browser in reticulated
// patches, pacing; its shadow is its side view), the fen's bog newt (a
// long flat six-legged body that wriggles as it walks and swims), the
// valley's hopper (bounds in hops, big hind feet, long ears, a pale scut
// that flashes when it is frightened), the jungle's rooter (a tapir-like
// barrel with a pale saddle and a snout that sweeps the ground; striped
// young), and the highlands' yak (a shaggy plodder, a
// shaggy skirt that sways over its hooves, wide horns).
struct Gz {
    moving: f32, head: f32, alarm: f32, ph: f32, p3: f32, wet: f32, tuck: f32,
    t: f32, calm: f32, bite: f32, yaw: f32, young: f32, seed: f32, fine: f32,
}
// A leg in two pieces, hip to knee to foot, tapering.
fn an_leg2(q: vec2<f32>, a: vec2<f32>, k: vec2<f32>, f: vec2<f32>, w1: f32, w2: f32) -> f32 {
    let s1 = an_seg_t(q, a, k);
    let s2 = an_seg_t(q, k, f);
    return min(s1.x - mix(w1, 0.8 * w1, s1.y), s2.x - mix(0.8 * w1, w2, s2.y));
}
// Where a foot is in its stride: x from 1 (forward, just set down) to -1
// (back, about to lift) over the stance share of the cycle, then swung
// forward; y how high it is lifted.
fn an_stride(ph: f32, stance: f32) -> vec2<f32> {
    if (ph < stance) { return vec2<f32>(1.0 - 2.0 * ph / stance, 0.0); }
    let w = (ph - stance) / (1.0 - stance);
    return vec2<f32>(-1.0 + 2.0 * w, sin(w * 3.14159265));
}
fn an_smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

// The barrens: the strider, a tall long-necked browser. From above its
// long legs stand straight down under it and barely show; its shadow is
// its side view (the sun about as high as it is far, so a shadow falls
// about as long as the thing is tall): four long legs swinging in a pace
// (both legs of a side together), the body up on them, the neck rising
// to the head. First drawn with leg shadows a body length long and no
// neck in the shadow: from above it read as a patterned slug with a
// matchstick, its legs lost. Its neck reaches out and down to browse
// (long from above, low in the shadow) and stands up when it is alert
// (short from above, tall in the shadow); the neck swings with each
// stride. Reticulated patches on the body and up the neck.
fn an_retic(q: vec2<f32>, L: f32, seed: f32) -> f32 {
    // the nearest two patch middles on a jittered grid: 1 inside a dark
    // patch, 0 on the pale net between them
    let pp = q / (0.11 * L) + vec2<f32>(seed * 13.0, seed * 7.0);
    let cell = floor(pp);
    var d1 = 9.0; var d2 = 9.0;
    for (var j = -1; j <= 1; j++) {
        for (var i2 = -1; i2 <= 1; i2++) {
            let c = cell + vec2<f32>(f32(i2), f32(j));
            let h = vec2<f32>(an_hash(u32(c.x + 500.0) * 73u + u32(c.y + 500.0) * 19u), an_hash(u32(c.x + 500.0) * 31u + u32(c.y + 500.0) * 97u));
            let dd = length(pp - c - 0.2 - 0.6 * h);
            if (dd < d1) { d2 = d1; d1 = dd; } else if (dd < d2) { d2 = dd; }
        }
    }
    return smoothstep(0.08, 0.2, d2 - d1);
}
fn an_strider(q: vec2<f32>, hd: vec2<f32>, L: f32, g: Gz) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    // a shadow's shift per pixel of height, down the light (|xy| / z:
    // it was z / |xy|, 4% short, until the 12-12 review)
    let sh = an_local(-normalize(LIGHT.xy), hd) * (length(LIGHT.xy) / LIGHT.z);
    let up = max(max(g.head, 0.7 * g.alarm), g.tuck);
    // how high its back stands
    let hb = 0.75 * L;
    let bc = vec2<f32>(-0.08 * L, 0.0);
    let br = vec2<f32>(0.28 * L, 0.14 * L);
    let w = max(0.032 * L, 0.7);
    // the legs: hips and shoulders under the body's corners, feet on the
    // ground a stride either way; from above only the hooves show
    var legs = 1e9;
    var hooves = 1e9;
    for (var i = 0u; i < 4u; i++) {
        let front = i < 2u;
        let side = select(-1.0, 1.0, (i & 1u) == 0u);
        let st = an_stride(fract(g.p3 + select(0.5, 0.0, side > 0.0)), 0.6);
        let top = bc + vec2<f32>(select(-0.22, 0.2, front) * L, side * 0.08 * L);
        let ft = top + vec2<f32>(st.x * 0.24 * L * g.moving, side * 0.02 * L);
        let lift = st.y * 0.12 * L * g.moving;
        legs = min(legs, an_seg(q, top + sh * hb, ft + sh * lift) - mix(w, 0.75 * w, 0.5));
        hooves = min(hooves, length(q - ft) - 1.1 * w);
    }
    // the neck and head: out and down to browse, up when alert; the
    // neck nods forward with each stride
    let nod = 0.05 * L * sin(g.p3 * 12.566371) * g.moving;
    let reachn = mix(0.44, 0.16, up) * L + nod;
    let nb = bc + vec2<f32>(0.24 * L, 0.0);
    let ndir = vec2<f32>(cos(g.yaw), sin(g.yaw));
    let hc = nb + ndir * (reachn + 0.03 * L * g.bite);
    let zn = hb + 0.12 * L;
    let zh = hb + mix(-0.25, 0.95, up) * L - 0.6 * nod;
    let tail = bc - vec2<f32>(br.x, 0.0);
    let tt = tail + vec2<f32>(-0.06 * L, 0.04 * L * sin(g.t * 2.3));
    let sd = min(min(min(an_ell(q - bc - sh * (hb + 0.08 * L), br * vec2<f32>(1.0, 0.85)), legs),
        min(an_seg(q, nb + sh * zn, hc + sh * zh) - 0.05 * L,
            an_ell(an_local(q - hc - sh * zh, ndir) - vec2<f32>(0.02 * L, 0.0), vec2<f32>(0.09 * L, 0.04 * L)))),
        an_seg(q, tail + sh * hb, tt + sh * (hb - 0.3 * L)) - 0.6 * w);
    // (darker when small: at zoom 6 the long shadow is what says a tall
    // animal stands there, and at 0.55 it was lost on the dark ground)
    o.shade = mix(0.72, 0.55, g.fine) * an_soft(sd) * (1.0 - 0.8 * g.wet);
    let net = vec3<f32>(214.0, 194.0, 152.0);
    let blot = vec3<f32>(150.0, 92.0, 52.0);
    o = an_over(o, vec3<f32>(52.0, 40.0, 30.0), an_cov(hooves));
    // the tail, a thin switch with a dark tuft
    o = an_over(o, blot * 0.7, an_cov(an_seg(q, tail, tt) - 0.4 * w));
    o = an_over(o, vec3<f32>(40.0, 30.0, 24.0), an_cov(length(q - tt) - max(0.025 * L, 0.6)));
    // the body: a long lit dome, wider at the shoulders, in patches
    let e = an_ell(q - bc, br * vec2<f32>(1.0, mix(0.86, 1.1, clamp((q.x - bc.x) / br.x * 0.5 + 0.5, 0.0, 1.0))));
    if (e < 1.0) {
        let uv = (q - bc) / br;
        let z = sqrt(max(1.0 - dot(uv, uv), 0.0));
        let n = normalize(vec3<f32>(uv.x / br.x, uv.y / br.y, z / (0.8 * br.y)));
        // (the patches a few pixels across shimmer as it walks: small,
        // the body takes their mean tone; the 12-12 review)
        var pat = 0.42;
        if (g.fine > 0.0) { pat = mix(0.42, 0.95 * an_retic(q, L, g.seed), g.fine); }
        let c = mix(net, blot, pat);
        o = an_over(o, c * (0.5 + 0.62 * max(dot(n, ll), 0.0)), an_cov(e));
    }
    // the neck, lit round, patched, a dark mane down its top
    let ns = an_seg_t(q, nb, hc);
    let nw = max(0.055 * L * (1.0 - 0.35 * ns.y), 0.8);
    if (ns.x < nw + 1.0) {
        let across = dot(q - mix(nb, hc, ns.y), vec2<f32>(-ndir.y, ndir.x));
        let nn = normalize(vec3<f32>(0.0, clamp(across / nw, -1.0, 1.0), 1.0));
        // the patches in the neck's own frame (along it, across it), so
        // they ride it as it swings (in the body's they slid over it),
        // and only near it: worked out over the whole box they cost a
        // second patch net a pixel (the 12-12 review)
        var pat = 0.38;
        if (g.fine > 0.0) { pat = mix(0.38, 0.85 * an_retic(vec2<f32>(ns.y * distance(nb, hc) + 3.0 * L, across), L, g.seed), g.fine); }
        let nc = mix(mix(net, blot, pat), vec3<f32>(70.0, 46.0, 30.0), (1.0 - smoothstep(0.05 * nw, 0.3 * nw, abs(across))) * 0.8 * g.fine);
        o = an_over(o, nc * (0.55 + 0.6 * max(dot(an_rot3(nn, ndir), ll), 0.0)), an_cov(ns.x - nw));
    }
    // the head: a long tapered muzzle forward, two dark horns and two
    // ears behind
    let hq = an_local(q - hc, ndir);
    for (var s = 0u; s < 2u; s++) {
        let side = select(-1.0, 1.0, s == 0u);
        o = an_over(o, net * 0.85, an_cov(an_seg(hq, vec2<f32>(-0.03 * L, side * 0.03 * L), vec2<f32>(-0.05 * L, side * 0.085 * L)) - max(0.016 * L, 0.5)));
        o = an_over(o, vec3<f32>(56.0, 40.0, 30.0), an_cov(distance(hq, vec2<f32>(-0.045 * L, side * 0.03 * L)) - max(0.018 * L, 0.55)));
    }
    let hs = an_seg_t(hq, vec2<f32>(-0.03 * L, 0.0), vec2<f32>(0.11 * L, 0.0));
    let hw = max(mix(0.04, 0.022, hs.y) * L, 0.7);
    let hn = normalize(vec3<f32>(0.3 * hs.y, clamp(hq.y / hw, -1.0, 1.0), 1.0));
    o = an_over(o, mix(net, blot, 0.25) * (0.6 + 0.5 * max(dot(an_rot3(hn, ndir), ll), 0.0)), an_cov(hs.x - hw));
    return o;
}
// A normal turned from a part's own frame (x along `d`) to the body's.
fn an_rot3(n: vec3<f32>, d: vec2<f32>) -> vec3<f32> {
    return vec3<f32>(d.x * n.x - d.y * n.y, d.y * n.x + d.x * n.y, n.z);
}

// The fen: the bog newt.
fn an_newt_bend(x: f32, L: f32, g: Gz, swim: f32) -> f32 {
    let s = (0.5 * L - x) / L;
    let a = 0.055 * L * max(g.moving, 0.35 * swim) * (1.0 + 0.8 * swim);
    let tail = max(-0.2 * L - x, 0.0) / (0.65 * L);
    return a * sin(g.ph - 6.2831853 * 0.75 * s) * smoothstep(0.05, 0.5, s) + 0.08 * L * sin(g.t * 0.6) * tail * tail * (1.0 - g.moving);
}
fn an_newt_sd(p: vec2<f32>, L: f32) -> f32 {
    var d = an_ell(p - vec2<f32>(0.4 * L, 0.0), vec2<f32>(0.13 * L, 0.12 * L));
    d = an_smin(d, an_ell(p - vec2<f32>(0.04 * L, 0.0), vec2<f32>(0.36 * L, 0.12 * L)), 0.04 * L);
    let tl = an_seg_t(p, vec2<f32>(-0.22 * L, 0.0), vec2<f32>(-0.86 * L, 0.0));
    return an_smin(d, tl.x - mix(0.085 * L, 0.012 * L, tl.y), 0.03 * L);
}
fn an_newt(q: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, L: f32, g: Gz) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    let swim = smoothstep(0.25, 0.6, g.wet);
    let pw = vec2<f32>(q.x, q.y - an_newt_bend(q.x, L, g, swim));
    let pws = vec2<f32>(qs.x, qs.y - an_newt_bend(qs.x, L, g, swim));
    o.shade = 0.3 * an_soft(an_newt_sd(pws, L)) * (1.0 - 0.85 * g.wet);
    // four splayed legs, stepping in diagonal pairs; swimming, folded
    // back (six, the first try, with the pale gloss read as a silverfish
    // or a centipede; the 12-12 review)
    let skin = vec3<f32>(40.0, 44.0, 34.0);
    let w = max(0.036 * L, 0.7);
    var legd = 1e9;
    for (var i = 0u; i < 4u; i++) {
        let row = f32(i / 2u) * 2.0;
        let side = select(-1.0, 1.0, (i & 1u) == 0u);
        let ax = (0.26 - 0.23 * row) * L;
        let pair = ((i / 2u) + (i & 1u)) % 2u == 0u;
        let st = an_stride(fract(g.p3 + select(0.5, 0.0, pair)), 0.6);
        let bend = an_newt_bend(ax, L, g, swim);
        let hip = vec2<f32>(ax, side * 0.09 * L + bend);
        let fold = max(swim, g.tuck);
        let el = hip + mix(vec2<f32>(0.02 * L, side * 0.13 * L), vec2<f32>(-0.08 * L, side * 0.06 * L), fold);
        let ft = el + mix(vec2<f32>((0.08 * st.x * g.moving + select(-0.03, 0.05, row < 1.0)) * L, side * 0.06 * L), vec2<f32>(-0.1 * L, side * 0.01 * L), fold);
        legd = min(legd, an_leg2(q, hip, el, ft, w, 0.8 * w));
        // splayed toes
        for (var k = 0u; k < 3u; k++) {
            let ta = (f32(k) - 1.0) * 0.6;
            let td = normalize(ft - el);
            let tdir = vec2<f32>(td.x * cos(ta) - td.y * sin(ta), td.x * sin(ta) + td.y * cos(ta));
            legd = min(legd, an_seg(q, ft, ft + tdir * 0.05 * L) - 0.5 * w);
        }
    }
    o = an_over(o, skin * 0.8, an_cov(legd) * (1.0 - 0.7 * swim));
    let d = an_newt_sd(pw, L);
    if (d < 1.0) {
        // flat and round across, wet and glossy
        let wy = select(0.12 * L, 0.085 * L * (1.0 - 0.8 * clamp((-0.22 * L - pw.x) / (0.64 * L), 0.0, 1.0)), pw.x < -0.22 * L);
        let n = normalize(vec3<f32>(0.0, clamp(pw.y / max(wy, 0.5), -1.0, 1.0), 1.6));
        let dif = max(dot(n, ll), 0.0);
        var c = skin;
        // two rows of bold yellow blotches down the back, each newt its
        // own (a fire salamander's warning: small and dull they were lost)
        let cell = floor(pw.x / (0.11 * L));
        let fx = fract(pw.x / (0.11 * L)) - 0.5;
        let rnd = an_hash(u32(cell + 50.0) * 37u + u32(g.seed * 211.0) + select(0u, 7u, pw.y > 0.0));
        let sp = length(vec2<f32>(fx * 0.11 * L, abs(pw.y) - 0.05 * L));
        let spot = step(0.45, rnd) * an_cov(sp - (0.03 + 0.014 * rnd) * L) * step(-0.62 * L, pw.x) * step(pw.x, 0.34 * L);
        c = mix(c, vec3<f32>(222.0, 178.0, 52.0), spot * mix(0.75, 1.0, g.fine));
        // the orange belly showing at its flanks: near-black on the fen's
        // dark ground, only the blotches showed at zoom 6, a dotted line
        // (round 6, 12-12); the rim gives the body its outline
        let rim = 1.0 - smoothstep(0.0, max(0.9, 0.035 * L), -d);
        c = mix(c, vec3<f32>(196.0, 100.0, 38.0), rim * 0.85);
        // bulging eyes at the head's corners, a wide mouth line
        let hq = pw - vec2<f32>(0.42 * L, 0.0);
        let eye = length(vec2<f32>(hq.x, abs(hq.y) - 0.1 * L)) - 0.035 * L;
        c = mix(c, vec3<f32>(22.0, 22.0, 18.0), an_cov(eye) * g.fine);
        var col = c * (0.5 + 0.65 * dif);
        // the gloss of wet skin
        let hv = normalize(ll + vec3<f32>(0.0, 0.0, 1.0));
        col = col + vec3<f32>(60.0, 64.0, 52.0) * pow(max(dot(n, hv), 0.0), 40.0) * (0.35 + 0.65 * g.wet);
        o = an_over(o, col, an_cov(d));
    }
    return o;
}

// The valley: the hopper.
fn an_hopper(q0: vec2<f32>, hd: vec2<f32>, L: f32, g: Gz) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    let sl = an_local(-normalize(LIGHT.xy), hd);
    // Bounds: two fifths of each cycle on the ground crouched, the rest
    // in the air stretched out. Its place in the game moves the same way
    // (`step_grazers`' pace by kind: nearly still while its feet are
    // down, quick in the air). `moving` is its will to go, not its
    // speed (`Grazer::bound`): by its speed, nearly 0 between hops, each
    // bound lifted late and low.
    let go = smoothstep(0.1, 0.3, g.moving);
    let u = g.p3;
    let air = select(0.0, sin(3.14159265 * (u - 0.4) / 0.6), u >= 0.4) * go;
    let stretch = 1.0 + 0.2 * air;
    let up = 1.0 + 0.07 * air;
    let q = vec2<f32>(q0.x / (stretch * up), q0.y / up);
    // its shadow parts from it in a bound
    let qs = q0 - sl * (0.05 * L + 0.4 * L * air);
    let sd = min(an_ell(qs - vec2<f32>(-0.06 * L, 0.0), vec2<f32>(0.3 * L * stretch, 0.19 * L)), an_ell(qs - vec2<f32>(0.3 * L, 0.0), vec2<f32>(0.1 * L, 0.08 * L)));
    o.shade = (0.4 - 0.15 * air) * an_soft(sd - 0.04 * L * air) * (1.0 - 0.8 * g.wet);
    // (first a warm tan, the valley's straw's own value: at zoom 6 it
    // was lost in the grass; the 12-12 review. Now a dark grey-brown
    // with the pale rim and scut standing out round it.)
    let fur = vec3<f32>(104.0, 82.0, 62.0);
    let pale = vec3<f32>(200.0, 190.0, 168.0);
    let dark = vec3<f32>(50.0, 38.0, 28.0);
    // the big hind feet: by the rump on the ground, thrust out behind in
    // the air; the small forepaws reach ahead
    let crouch = 1.0 - air;
    for (var s = 0u; s < 2u; s++) {
        let side = select(-1.0, 1.0, s == 0u);
        let hf = mix(vec2<f32>(-0.42 * L, side * 0.12 * L), vec2<f32>(-0.12 * L, side * 0.19 * L), crouch);
        let fd = an_ell(an_local(q - hf, normalize(vec2<f32>(1.0, side * 0.15 * crouch))), vec2<f32>(0.16 * L, 0.045 * L));
        o = an_over(o, fur * 0.7, an_cov(fd) * (1.0 - g.wet));
        let fp = mix(vec2<f32>(0.36 * L, side * 0.06 * L), vec2<f32>(0.2 * L, side * 0.1 * L), crouch);
        o = an_over(o, fur * 0.75, an_cov(an_ell(q - fp, vec2<f32>(0.05 * L, 0.03 * L))) * (1.0 - g.wet));
    }
    // the body: a round rump and a narrower chest
    let rump = an_ell(q - vec2<f32>(-0.1 * L, 0.0), vec2<f32>(0.24 * L, 0.2 * L));
    let chest = an_ell(q - vec2<f32>(0.12 * L, 0.0), vec2<f32>(0.17 * L, 0.13 * L));
    let bd = an_smin(rump, chest, 0.06 * L);
    if (bd < 1.0) {
        let c0 = select(vec2<f32>(0.12 * L, 0.0), vec2<f32>(-0.1 * L, 0.0), rump < chest);
        let r0 = select(vec2<f32>(0.17 * L, 0.13 * L), vec2<f32>(0.24 * L, 0.2 * L), rump < chest);
        let uv = (q - c0) / r0;
        let z = sqrt(max(1.0 - dot(uv, uv), 0.0));
        let n = normalize(vec3<f32>(uv.x / r0.x, uv.y / r0.y, z / (0.8 * r0.y)));
        var c = mix(fur, dark, 0.35 * smoothstep(0.06 * L, 0.0, abs(q.y)) * smoothstep(-0.3 * L, 0.0, q.x));
        // pale flanks round the edge
        c = mix(c, pale, 0.6 * smoothstep(0.7, 1.0, length(uv)));
        o = an_over(o, c * (0.55 + 0.6 * max(dot(n, ll), 0.0)), an_cov(bd));
    }
    // the scut: a pale puff, raised and flashing when it is frightened
    let scut = distance(q, vec2<f32>(-0.34 * L - 0.03 * L * g.alarm, 0.0)) - (0.055 + 0.03 * g.alarm) * L;
    o = an_over(o, mix(pale, vec3<f32>(206.0, 198.0, 180.0), g.alarm), an_cov(scut));
    // the head, nodding to crop; the long ears laid back along the
    // back, up and spread when it is alert
    let hc = vec2<f32>(0.32 * L + 0.03 * L * g.bite, 0.0);
    let hq = an_local(q - hc, vec2<f32>(cos(g.yaw), sin(g.yaw)));
    for (var s = 0u; s < 2u; s++) {
        let side = select(-1.0, 1.0, s == 0u);
        // (cornered, `tuck`, it freezes flat, ears pressed down its back)
        let up_e = max(g.head, g.alarm) * (1.0 - g.tuck);
        let ec = mix(vec2<f32>(-0.14 * L, side * 0.045 * L), vec2<f32>(-0.06 * L, side * 0.08 * L), up_e);
        let er = mix(vec2<f32>(0.14 * L, 0.032 * L), vec2<f32>(0.08 * L, 0.035 * L), up_e);
        let eq = an_local(hq - ec, normalize(vec2<f32>(1.0, -side * mix(0.12, 0.5, up_e))));
        let ed = an_ell(eq, er);
        o = an_over(o, mix(fur * 0.9, dark, smoothstep(0.3 * er.x, er.x, -eq.x)), an_cov(ed));
    }
    let hn = normalize(vec3<f32>(hq / (0.1 * L), 1.0));
    o = an_over(o, fur * (0.6 + 0.5 * max(dot(hn, ll), 0.0)), an_cov(an_ell(hq - vec2<f32>(0.02 * L, 0.0), vec2<f32>(0.11 * L, 0.085 * L))));
    let eye = length(vec2<f32>(hq.x - 0.03 * L, abs(hq.y) - 0.065 * L)) - 0.022 * L;
    o = an_over(o, vec3<f32>(20.0, 16.0, 14.0), an_cov(eye) * g.fine);
    return o;
}

// The jungle: the rooter.
fn an_rooter(q0: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, L: f32, g: Gz) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    // it rolls a little with its trot
    let roll = 0.025 * L * sin(g.ph) * g.moving;
    let q = q0 - vec2<f32>(0.0, roll);
    let br = vec2<f32>(0.38 * L, 0.2 * L);
    let bc = vec2<f32>(-0.06 * L, 0.0);
    o.shade = 0.42 * an_soft(an_ell(qs - bc, br + vec2<f32>(0.06 * L, 0.02 * L))) * (1.0 - 0.85 * g.wet);
    // (12-17: the coat lifted from 48,42,40 and given a sheen and a pale
    // rim; as near black as it was, under the jungle's leaves only the
    // saddle showed, a pale pill with no animal round it)
    let dark = select(vec3<f32>(66.0, 58.0, 56.0), vec3<f32>(92.0, 70.0, 50.0), g.young > 0.5);
    let saddle = select(vec3<f32>(150.0, 144.0, 132.0), vec3<f32>(176.0, 160.0, 120.0), g.young > 0.5);
    // short legs: the feet peep out at the sides in a trot
    for (var i = 0u; i < 4u; i++) {
        let side = select(-1.0, 1.0, (i & 1u) == 0u);
        let fx = select(-0.24, 0.16, i < 2u);
        let pair = (i == 0u) || (i == 3u);
        let st = an_stride(fract(g.p3 + select(0.5, 0.0, pair)), 0.55);
        let ft = vec2<f32>(fx * L + st.x * 0.1 * L * g.moving, side * (0.19 - 0.06 * g.tuck) * L);
        o = an_over(o, dark * 0.8, an_cov(an_ell(q - ft, vec2<f32>(0.055 * L, 0.04 * L))) * (1.0 - g.wet));
    }
    // the snout: sweeping the ground as it roots, curled up when alert
    let sw = g.yaw * 1.6 + 0.25 * sin(g.t * 3.1) * g.calm;
    let s0 = vec2<f32>(0.44 * L, 0.0);
    let sdir = vec2<f32>(cos(sw), sin(sw));
    let s1 = s0 + sdir * (0.13 * L + 0.07 * L * (1.0 - g.head) + 0.03 * L * g.bite);
    let sn = an_seg_t(q, s0, s1);
    o = an_over(o, dark * (0.9 + 0.3 * sn.y), an_cov(sn.x - max(0.04 * L * (1.0 - 0.3 * sn.y), 0.5)));
    // the head, a wedge, and small round ears
    let hc = vec2<f32>(0.34 * L, 0.0);
    let he = an_ell(q - hc, vec2<f32>(0.14 * L, 0.11 * L));
    for (var s = 0u; s < 2u; s++) {
        let side = select(-1.0, 1.0, s == 0u);
        let ear = distance(q, vec2<f32>(0.27 * L, side * 0.11 * L)) - 0.048 * L;
        o = an_over(o, mix(dark * 1.2, saddle, 0.5 * smoothstep(-0.02 * L, 0.0, ear)), an_cov(ear));
    }
    let hn = normalize(vec3<f32>((q - hc) / vec2<f32>(0.14 * L, 0.11 * L), 1.0));
    o = an_over(o, dark * (0.6 + 0.55 * max(dot(hn, ll), 0.0)), an_cov(he));
    // the barrel: dark fore and aft, a pale saddle over its back half
    // (the young brown with cream stripes and spots)
    let e = an_ell(q - bc, br);
    if (e < 1.0) {
        let uv = (q - bc) / br;
        let z = sqrt(max(1.0 - dot(uv, uv), 0.0));
        let n = normalize(vec3<f32>(uv.x / br.x * 0.6, uv.y / br.y, z / (0.75 * br.y)));
        var c = dark;
        if (g.young > 0.5) {
            let stripe = smoothstep(0.3, 0.45, abs(fract(uv.y * 3.2 + 0.15 * sin(uv.x * 9.0 + g.seed * 6.0)) - 0.5));
            c = mix(c, saddle, 0.75 * stripe * mix(0.5, 1.0, g.fine));
        } else {
            c = mix(c, saddle, smoothstep(0.12, -0.02, uv.x) * smoothstep(-0.88, -0.7, uv.x) * smoothstep(1.0, 0.85, abs(uv.y)));
        }
        // a sleek coat: a sheen along the lit side of the back
        let sheen = pow(max(dot(reflect(-ll, n), vec3<f32>(0.0, 0.0, 1.0)), 0.0), 6.0);
        // and a pale rim of hair at its edge, so the dark body has an outline
        let rim = smoothstep(0.72, 1.0, length(uv)) * (0.5 + 0.5 * max(dot(n.xy, ll.xy), 0.0));
        o = an_over(o, mix(c * (0.5 + 0.65 * max(dot(n, ll), 0.0)) + vec3<f32>(70.0, 72.0, 78.0) * sheen, vec3<f32>(128.0, 118.0, 104.0), 0.55 * rim), an_cov(e));
    }
    return o;
}

// The highlands: the yak, a shaggy plodder. From above: a
// broad shaggy body whose hair skirt hides its legs and sways as it
// walks, a hump of wool over its shoulders, a low dark face with wide
// horns curving forward, a tail tuft. Only its hooves show under the hair.
// (Its first form, a body of five humps on many short legs rippling down
// its length, read as a maggot at zoom 14.)
fn an_woolly(q: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, L: f32, g: Gz) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    let bc = vec2<f32>(-0.06 * L, 0.0);
    let br = vec2<f32>(0.36 * L, 0.22 * L);
    // the skirt's hem: shaggy, swaying with the plod
    let sway = 0.03 * L * sin(g.ph) * g.moving + 0.01 * L * sin(g.t * 1.3) * g.calm;
    let qh = q - vec2<f32>(0.0, sway * smoothstep(0.1 * L, -0.4 * L, q.x));
    let v = (qh - bc) / br;
    let a = atan2(v.y, v.x);
    // a boxy barrel (a rounded rectangle, not an ellipse: with pointed
    // ends and a jagged rim all round it read as a leaf), the fringe
    // ragged only down the sides and behind, where the hair hangs
    let hang = smoothstep(0.3, 0.7, abs(v.y)) + smoothstep(0.0, -0.8, v.x);
    let shag = min(hang, 1.0) * (0.06 * sin(a * 23.0 + g.seed * 9.0) + 0.045 * sin(a * 37.0 + 2.0 + g.seed * 4.0 + 0.9 * sin(g.ph)));
    // broad over the shoulders, narrower to the rump (an even oval with a
    // small dark head read as a beetle at zoom 12)
    let wide = mix(0.86, 1.12, smoothstep(-0.9, 0.5, v.x));
    let rimw = pow(pow(abs(v.x), 3.0) + pow(abs(v.y / wide), 3.0), 1.0 / 3.0);
    let body = (rimw - 1.0 - shag) * min(br.x, br.y);
    let vs = (qs - bc) / br;
    o.shade = 0.42 * an_soft((pow(pow(abs(vs.x), 3.0) + pow(abs(vs.y), 3.0), 1.0 / 3.0) - 1.05) * min(br.x, br.y)) * (1.0 - 0.85 * g.wet);
    // hooves under the hem
    for (var i = 0u; i < 4u; i++) {
        let side = select(-1.0, 1.0, (i & 1u) == 0u);
        let pair = (i == 0u) || (i == 3u);
        let st = an_stride(fract(g.p3 + select(0.5, 0.0, pair)), 0.6);
        let ft = bc + vec2<f32>(select(-0.22, 0.2, i < 2u) * L + st.x * 0.1 * L * g.moving, side * 0.23 * L);
        o = an_over(o, vec3<f32>(36.0, 32.0, 28.0), an_cov(an_ell(q - ft, vec2<f32>(0.04 * L, 0.03 * L))) * (1.0 - g.wet));
    }
    // the tail's tuft
    let tt = an_seg_t(q, bc - vec2<f32>(0.32 * L, 0.0), bc - vec2<f32>(0.46 * L, -sway * 2.0));
    o = an_over(o, vec3<f32>(70.0, 58.0, 46.0), an_cov(tt.x - 0.04 * L * (0.5 + tt.y)));
    // the head, low and swinging as it grazes; wide horns
    // cornered (`tuck`), it drops its head into the fringe, horns out
    let hc = vec2<f32>((0.36 - 0.06 * g.tuck) * L + 0.03 * L * g.bite, 0.0) + vec2<f32>(0.0, 0.06 * L) * g.yaw;
    for (var s = 0u; s < 2u; s++) {
        let side = select(-1.0, 1.0, s == 0u);
        // out from the poll, then round forward and in: first drawn
        // thin from a small dark head they read as loose brackets
        // (half again as wide since the 12-12 review: within the
        // shoulders' width they were lost against the wool)
        let h0 = hc + vec2<f32>(-0.04 * L, side * 0.05 * L);
        let h1 = h0 + vec2<f32>(-0.02 * L, side * 0.19 * L);
        let h2 = h1 + vec2<f32>(0.09 * L, side * 0.07 * L);
        let h3 = h2 + vec2<f32>(0.08 * L, -side * 0.035 * L);
        let hd2 = min(min(an_seg(q, h0, h1) - max(0.05 * L, 0.8), an_seg(q, h1, h2) - max(0.036 * L, 0.7)), an_seg(q, h2, h3) - max(0.02 * L, 0.55));
        let tip = smoothstep(0.12 * L, 0.0, distance(q, h3));
        let hl = 0.75 + 0.35 * clamp(dot(normalize(q - h1 + vec2<f32>(1e-3)), -normalize(LIGHT.xy)) * -1.0, -1.0, 1.0);
        o = an_over(o, mix(vec3<f32>(206.0, 196.0, 170.0) * hl, vec3<f32>(56.0, 50.0, 44.0), tip), an_cov(hd2));
    }
    let hq = q - hc;
    let hn = normalize(vec3<f32>(hq / vec2<f32>(0.11 * L, 0.085 * L), 1.0));
    // a dark face, a paler muzzle, a fringe of wool over the brow joining
    // the horns
    let face = mix(vec3<f32>(58.0, 46.0, 38.0), vec3<f32>(118.0, 100.0, 84.0), smoothstep(0.03 * L, 0.09 * L, hq.x));
    o = an_over(o, face * (0.6 + 0.6 * max(dot(hn, ll), 0.0)), an_cov(an_ell(hq, vec2<f32>(0.11 * L, 0.085 * L))));
    let fr = an_ell(hq + vec2<f32>(0.04 * L, 0.0), vec2<f32>(0.05 * L, 0.075 * L)) - 0.012 * L * sin(atan2(hq.y, hq.x + 0.04 * L) * 9.0);
    o = an_over(o, vec3<f32>(150.0, 126.0, 94.0) * (0.6 + 0.5 * max(dot(hn, ll), 0.0)), an_cov(fr));
    // the wool: a hump over the shoulders, the hair streaked down from the
    // spine, the hem's ends paler and lit
    if (body < 1.0) {
        let hump = exp(-dot((qh - vec2<f32>(0.1 * L, 0.0)) / (0.2 * L), (qh - vec2<f32>(0.1 * L, 0.0)) / (0.2 * L)));
        let z = sqrt(max(1.0 - rimw * rimw * 0.85, 0.05)) + 0.55 * hump;
        let n = normalize(vec3<f32>(v.x / br.x, v.y / br.y, z / (0.75 * br.y)));
        // the hair parts at the spine and falls out and a little back in
        // clumps of uneven shade, darker down the hanging sides. First
        // drawn as a whorl of curls (a hedgehog), then as even stripes
        // swept back from a dark spine (a feather, a trilobite).
        var c = mix(vec3<f32>(118.0, 96.0, 72.0), vec3<f32>(96.0, 76.0, 58.0), smoothstep(0.3, 0.95, abs(v.y)));
        c = mix(c, vec3<f32>(160.0, 136.0, 102.0), 0.4 * hump);
        let side = select(0u, 977u, qh.y > bc.y);
        // strands are lines of constant `s0`: along the back near the
        // spine, spreading out down the flanks towards the tail (across
        // the body they banded it into segments: a woodlouse)
        let s0 = abs(qh.y - bc.y) * exp((qh.x - bc.x) / (0.45 * L)) / max(0.016 * L, 0.7) + 0.3 * sin(qh.x / (0.05 * L) + g.seed * 6.0);
        let k0 = u32(floor(s0) + 400.0) + side + u32(g.seed * 5000.0);
        let clump = mix(an_hash(k0), an_hash(k0 + 1u), smoothstep(0.2, 0.8, fract(s0)));
        c = c * (1.0 + g.fine * (0.18 * clump - 0.09));
        o = an_over(o, c * (0.5 + 0.6 * max(dot(n, ll), 0.0)), an_cov(body));
    }
    return o;
}
fn an_grazer(b: u32, q0: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, sz: f32, world: vec3<f32>) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let sp = unpack(marks[b + 7u]) / 255.0;
    let p3 = f32(marks[b + 7u] >> 24u) / 255.0;
    let moving = sp.x; let head = sp.y; let alarm = sp.z; let ph0 = p3 * 6.2831853;
    let wet = f32(marks[b + 11u] >> 24u) / 255.0;
    let damp = f32((marks[b + 11u] >> 10u) & 63u) / 63.0;
    // its planet's kind, its own markings and how far it is drawn into
    // its shell (`Marks::animal`'s second colour)
    let c2 = marks[b + 8u];
    let kk = min(c2 & 255u, 5u);
    let id = (c2 >> 8u) & 255u;
    let tuck = f32((c2 >> 16u) & 255u) / 255.0;
    let seed = an_hash(id + 1013u);
    if (kk != 0u) {
        // each other planet's grazer is its own creature (06:33Z)
        var g: Gz;
        g.moving = moving; g.head = head; g.alarm = alarm; g.ph = ph0; g.p3 = p3;
        g.wet = wet; g.tuck = tuck; g.t = P.water_t + 37.0 * seed;
        g.calm = (1.0 - head) * (1.0 - moving) * (1.0 - tuck);
        g.bite = max(0.0, sin(g.t * 5.0)) * g.calm;
        g.yaw = 0.35 * sin(g.t * 0.8) * g.calm;
        g.young = f32((id >> 7u) & 1u); g.seed = seed; g.fine = smoothstep(12.0, 26.0, sz);
        if (kk == 1u) { return an_strider(q0, hd, sz, g); }
        if (kk == 2u) { return an_newt(q0, qs, hd, sz, g); }
        if (kk == 3u) { return an_hopper(q0, hd, sz, g); }
        if (kk == 4u) { return an_rooter(q0, qs, hd, sz, g); }
        return an_woolly(q0, qs, hd, sz, g);
    }
    let kin = an_kin(kk);
    let L = sz;
    let wd = kin.wide * sz;
    let t = P.water_t + 37.0 * seed;
    // The body rolls with the tripod gait: a little to the side of the
    // feet on the ground, the light sliding over the dome with it.
    // Drawn into its shell (`tuck`, the behaviour thread's fright pose):
    // legs and head in under the skirt, the shell sat down, still.
    let sway = sin(ph0) * moving * (1.0 - tuck);
    let q = q0 - vec2<f32>(0.0, 0.03 * L * sway);
    // Its shadow, softer than the shell and mostly lost in water.
    o.shade = (130.0 + 30.0 * tuck) / 255.0 * an_soft(an_ell(qs, vec2<f32>(0.6 * L, 0.6 * wd) * (1.0 - 0.1 * tuck))) * (1.0 - 0.85 * wet);
    // Legs: three a side, femur thick at the hip, the shin thinner to the
    // foot; a foot stands on the ground for six tenths of its stride
    // (sliding back under the body as it walks) and swings forward over
    // the rest, lifted. Alternate tripods.
    let wl = max(0.7, 0.1 * sz);
    var leg = 1e9;
    var knee = 1e9;
    for (var i = 0; i < 3; i++) {
        var fb = 0.3; var base = 0.36;
        if (i == 1) { fb = 0.0; base = 0.42; } else if (i == 2) { fb = -0.28; base = 0.38; }
        for (var s = 0; s < 2; s++) {
            let side = select(-1.0, 1.0, s == 1);
            let odd = ((i + s) % 2) == 1;
            let ph = fract(p3 + select(0.5, 0.0, odd));
            var stp = 0.0; var lift = 0.0;
            if (ph < 0.6) { stp = 1.0 - 2.0 * ph / 0.6; } else { let w = (ph - 0.6) / 0.4; stp = -1.0 + 2.0 * w; lift = sin(w * 3.14159265); }
            let swing = stp * 0.2 * L * moving * (1.0 - tuck);
            let root = vec2<f32>(fb * L, side * wd * 0.3);
            let reach = (base + 0.12 - 0.1 * lift * moving) * wd * (1.0 - 0.9 * tuck);
            let kn = root + vec2<f32>(swing * 0.5 + fb * L * 0.3, side * reach * 0.72);
            let ft = kn + vec2<f32>(swing * 0.5 + fb * L * 0.4, side * reach * 0.42);
            let a1 = an_seg_t(q, root, kn);
            let a2 = an_seg_t(q, kn, ft);
            leg = min(leg, min(a1.x - wl * mix(0.65, 0.5, a1.y), a2.x - wl * mix(0.5, 0.28, a2.y)));
            knee = min(knee, distance(q, kn) - 0.45 * wl);
        }
    }
    o = an_over(o, kin.leg, an_cov(leg) * (1.0 - wet));
    o = an_over(o, kin.leg * 1.5, an_cov(knee) * 0.6 * (1.0 - wet));
    // The head: cropping, it pokes forward in quick bites and sweeps
    // slowly side to side; alert, it is raised clear of the shell.
    let calm = (1.0 - head) * (1.0 - moving) * (1.0 - tuck);
    let bite = max(0.0, sin(t * 7.0)) * calm;
    let yaw = 0.35 * sin(t * 0.8) * calm;
    let neck = vec2<f32>(0.42 * L, 0.0);
    let hdir = vec2<f32>(cos(yaw), sin(yaw));
    let hr = 0.17 * sz;
    let hp = neck + hdir * (0.12 * L + 0.05 * L * head + 0.035 * L * bite) * (1.0 - tuck) - vec2<f32>(0.3 * L * tuck, 0.0);
    let hq = an_local(q - hp, hdir);
    // Feelers: two whips from the brow, long and still when alert, short
    // and sweeping the grass while it crops.
    let fl = mix(0.22, 0.42, head) * L * (1.0 - tuck);
    let fw = max(0.45, 0.035 * sz);
    var fe = 1e9;
    for (var s = 0; s < 2; s++) {
        let side = select(-1.0, 1.0, s == 1);
        let sw = 0.35 * sin(t * 2.3 + side * 1.7) * (1.0 - head) * (1.0 - tuck);
        let a = vec2<f32>(0.6 * hr, side * 0.45 * hr);
        let ang = side * (0.55 + sw);
        let mid = a + vec2<f32>(cos(ang), sin(ang)) * 0.55 * fl;
        let ang2 = ang - side * 0.4;
        let tip = mid + vec2<f32>(cos(ang2), sin(ang2)) * 0.45 * fl;
        fe = min(fe, min(an_seg(hq, a, mid), an_seg(hq, mid, tip)));
    }
    o = an_over(o, kin.leg * 1.2, an_cov(fe - 0.5 * fw));
    let he = an_ell(hq, vec2<f32>(hr * 1.05, hr * 0.9));
    let hn = normalize(vec3<f32>(hq.x / hr, hq.y / hr, 0.8));
    let lh = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    o = an_over(o, kin.leg * (0.85 + 0.8 * max(dot(hn, lh), 0.0)), an_cov(he));
    // eyes: two dark beads with a fleck of light
    let ey = vec2<f32>(0.3 * hr, 0.55 * hr);
    let eye = min(distance(hq, ey), distance(hq, vec2<f32>(ey.x, -ey.y))) - 0.13 * hr;
    o = an_over(o, vec3<f32>(18.0, 16.0, 13.0), an_cov(eye) * 0.8);
    // The shell: a dome with semi-axes a x b, height c.
    let a = 0.5 * L; let bb = 0.5 * wd; let c = 0.62 * bb;
    let ang = atan2(q.y / bb, q.x / a);
    let spike = kin.spines * 0.045 * L * pow(abs(sin(ang * 7.0)), 6.0) * smoothstep(0.85, 0.3, abs(cos(ang)));
    let e = an_ell(q, vec2<f32>(a, bb)) - spike;
    let cov = an_cov(e);
    if (cov <= 0.0) { return o; }
    let u = clamp(q.x / a, -1.0, 1.0);
    let v = clamp(q.y / bb, -1.0, 1.0);
    let r2 = min(u * u + v * v, 1.0);
    let z = sqrt(1.0 - r2);
    // Scutes, as on a tortoise: a row down the spine, a row each side,
    // and the marginal ring round the skirt, each a little domed, with
    // growth rings; the seams are shallow grooves between them (the
    // nearest two scute middles, `an_scutes`).
    let sc = an_scutes(vec2<f32>(u, v), vec2<f32>(a, bb), L);
    let groove = sc.x;
    let sr = sc.y;
    // The keel bends the normal across the spine; knobbed kinds raise
    // each scute's middle.
    var nx = u / a; var ny = v / bb;
    ny = ny + kin.keel * smoothstep(0.0, 0.12, abs(v)) * sign(v) * 0.9 / bb * z;
    let knob = kin.knobs * smoothstep(0.35, 0.0, sr) * step(sqrt(r2), 0.84);
    let n = normalize(vec3<f32>(nx, ny, z / c));
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd) + vec2<f32>(0.0, 0.25 * sway), LIGHT.z));
    let dif = max(dot(n, ll), 0.0);
    // each scute raised a little in its middle: lighter there, darker
    // into its grooves
    // The scutes' relief and grooves fade out on a small shell (zoom 6
    // and below), where their dark lines would only darken it into the
    // ground: there it reads by its lit dome.
    let fine = smoothstep(12.0, 26.0, sz);
    let rise = mix(1.0, mix(0.72, 1.06, smoothstep(0.0, 0.16 * L, groove)), fine);
    let wk = 1.0 - 0.3 * damp;
    var base = kin.shell * wk;
    // growth rings round each scute's middle
    let ring = 0.5 + 0.5 * cos(sr * 6.2831853 * 3.2);
    base = base * (1.0 - 0.1 * fine * ring * smoothstep(0.02 * L, 0.08 * L, groove));
    // markings: rays from each scute's middle (the jungle's), spots
    // (the fen's), each grazer its own
    if (kin.bands > 0.0) {
        base = mix(base, kin.mark, kin.bands * 0.85 * smoothstep(0.34, 0.2, sr) * step(sqrt(r2), 0.86));
    }
    if (kin.spots > 0.0) {
        var sd = 1e9;
        for (var k = 0u; k < 6u; k++) {
            let hu = an_hash(id * 131u + 17u * k);
            let hv = an_hash(id * 257u + 29u * k + 7u);
            let c0 = vec2<f32>((hu * 1.3 - 0.7), (hv * 1.4 - 0.7));
            sd = min(sd, length((vec2<f32>(u, v) - c0) * vec2<f32>(a, bb)) - (0.04 + 0.03 * hv) * L);
        }
        base = mix(base, kin.mark, an_cov(sd) * kin.spots * 0.8);
    }
    // the river shell's pale skirt
    base = mix(base, kin.mark, smoothstep(0.8, 0.9, sqrt(r2)) * select(0.0, 0.6, kk == 3u));
    let ao = mix(0.55 - 0.2 * tuck, 1.0, smoothstep(0.0, 0.45 + 0.2 * tuck, z));
    var col = base * (0.55 + 0.8 * dif) * rise * ao;
    col = col + kin.mark * 0.35 * knob * dif;
    // the gloss: a spot of the sky where the dome faces it; a wet shell
    // all gloss
    let hv3 = normalize(ll + vec3<f32>(0.0, 0.0, 1.0));
    let gl = clamp(kin.gloss + 0.9 * damp, 0.0, 1.2);
    col = col + vec3<f32>(235.0, 230.0, 215.0) * gl * 0.5 * pow(max(dot(n, hv3), 0.0), mix(16.0, 40.0, damp));
    // the grooves
    col = mix(col, kin.seam * ao, an_cov(groove - max(0.3, 0.018 * sz)) * mix(0.3, 0.75, fine));
    // Alarm: the shell's pale fringe flares at the tail (a real state,
    // the fear).
    if (alarm > 0.05) {
        col = mix(col, vec3<f32>(226.0, 214.0, 190.0), alarm * 0.75 * smoothstep(0.55, 0.85, -u) * smoothstep(0.6, 0.85, sqrt(r2)));
    }
    o = an_over(o, col, cov);
    if (wet > 0.0) {
        // From above, a dome in water shows its top: the waterline
        // closes in to just over half its radius at full depth, the shell
        // below it seen dim through the water.
        let lw = 1.0 - 0.45 * wet;
        let line = an_ell(q, vec2<f32>(a * lw, bb * lw));
        let skirt = smoothstep(-0.6, 0.6, line) * cov;
        o = an_over(o, mix(world, o.paint * 0.5, 0.25), skirt * min(1.0, 0.7 + 0.3 * wet));
        o = an_over(o, min(world * 1.5 + vec3<f32>(30.0), vec3<f32>(235.0)), an_cov(abs(line) - 0.45) * 0.55 * min(1.0, 2.0 * wet));
    }
    return o;
}

// A bird kind's plumage, by planet: its wing, primaries, wing bar,
// back and head (each biome its own bird; round 2, 12-12).
// `belly`: the underside, seen on the ground as the breast between the
// folded wings and the head (round 6, 12-12).
struct Plume { wing: vec3<f32>, tip: vec3<f32>, bar: vec3<f32>, back: vec3<f32>, head: vec3<f32>, belly: vec3<f32> }
fn an_plume(k: u32) -> Plume {
    var p: Plume;
    p.wing = vec3<f32>(88.0, 74.0, 58.0); p.tip = vec3<f32>(30.0, 26.0, 22.0); p.bar = vec3<f32>(156.0, 142.0, 114.0);
    p.back = vec3<f32>(62.0, 52.0, 42.0); p.head = vec3<f32>(44.0, 36.0, 30.0); p.belly = vec3<f32>(196.0, 174.0, 132.0);
    if (k == 1u) {
        p.wing = vec3<f32>(124.0, 110.0, 88.0); p.tip = vec3<f32>(52.0, 44.0, 36.0); p.bar = vec3<f32>(176.0, 164.0, 136.0);
        p.back = vec3<f32>(100.0, 88.0, 70.0); p.head = vec3<f32>(58.0, 50.0, 42.0); p.belly = vec3<f32>(214.0, 204.0, 178.0);
    } else if (k == 2u) {
        p.wing = vec3<f32>(42.0, 44.0, 42.0); p.tip = vec3<f32>(20.0, 20.0, 20.0); p.bar = vec3<f32>(180.0, 180.0, 170.0);
        p.back = vec3<f32>(34.0, 36.0, 34.0); p.head = vec3<f32>(24.0, 24.0, 22.0); p.belly = vec3<f32>(220.0, 218.0, 206.0);
    } else if (k == 3u) {
        p.wing = vec3<f32>(96.0, 82.0, 66.0); p.tip = vec3<f32>(30.0, 26.0, 22.0); p.bar = vec3<f32>(150.0, 138.0, 116.0);
        p.back = vec3<f32>(74.0, 58.0, 44.0); p.head = vec3<f32>(36.0, 34.0, 30.0); p.belly = vec3<f32>(200.0, 122.0, 70.0);
    } else if (k == 4u) {
        p.wing = vec3<f32>(56.0, 46.0, 38.0); p.tip = vec3<f32>(24.0, 20.0, 18.0); p.bar = vec3<f32>(172.0, 154.0, 112.0);
        p.back = vec3<f32>(44.0, 36.0, 30.0); p.head = vec3<f32>(22.0, 20.0, 18.0); p.belly = vec3<f32>(212.0, 180.0, 70.0);
    } else if (k == 5u) {
        p.wing = vec3<f32>(90.0, 92.0, 94.0); p.tip = vec3<f32>(30.0, 30.0, 32.0); p.bar = vec3<f32>(154.0, 156.0, 154.0);
        p.back = vec3<f32>(66.0, 68.0, 70.0); p.head = vec3<f32>(40.0, 40.0, 42.0); p.belly = vec3<f32>(218.0, 218.0, 212.0);
    }
    return p;
}
// **Soaring raptors** (Scott 2026-12-12 04:01Z, "improve wildlife
// visuals, animation, and variety"; `fauna/raptor.rs`): a few big birds
// circling high on the thermals. From above: broad wings, the hand split
// into five fingered primaries, a fanned tail, a small head out in front.
// Each wing is lit by its own tilt (the bank drops the inside wing, a
// wingbeat lifts both), so a circling bird's wings glint and darken in
// turn; a glide sweeps the hands back and closes the tail. Its shadow
// falls far down the light and softer the higher it flies. Each planet
// its own kind (`an_rap`), in earth tones and dark enough to read as a
// silhouette over grass at zoom 6.
struct Rap {
    wing: vec3<f32>, covert: vec3<f32>, tip: vec3<f32>, body: vec3<f32>,
    head: vec3<f32>, tail: vec3<f32>, bar: vec3<f32>, bars: f32, window: f32,
}
fn an_rap(k: u32) -> Rap {
    var r: Rap;
    // meadow: a red-tailed hawk. Round 6 (12-12): the first, a buzzard
    // with pale coverts, pale hand windows (seen from below on a real
    // buzzard, not from above) and a peach tail, washed to one mid-brown
    // plank, a moth at zoom 6; now dark brown with near-black hands, a
    // faint tawny covert bar, a tawny head, a brick-red tail (the highland
    // eagle has the golden head).
    r.wing = vec3<f32>(46.0, 34.0, 26.0); r.covert = vec3<f32>(112.0, 86.0, 60.0); r.tip = vec3<f32>(20.0, 17.0, 15.0);
    r.body = vec3<f32>(66.0, 48.0, 34.0); r.head = vec3<f32>(146.0, 112.0, 76.0);
    r.tail = vec3<f32>(156.0, 66.0, 38.0); r.bar = vec3<f32>(52.0, 34.0, 26.0); r.bars = 0.0; r.window = 0.0;
    if (k == 1u) {
        // barrens: a pale sand kite, barred tail
        r.wing = vec3<f32>(104.0, 88.0, 68.0); r.covert = vec3<f32>(170.0, 152.0, 120.0); r.tip = vec3<f32>(40.0, 34.0, 28.0);
        r.body = vec3<f32>(140.0, 122.0, 96.0); r.head = vec3<f32>(178.0, 164.0, 136.0);
        r.tail = vec3<f32>(136.0, 116.0, 88.0); r.bar = vec3<f32>(76.0, 62.0, 48.0); r.bars = 0.6; r.window = 0.2;
    } else if (k == 2u) {
        // fen: a marsh harrier, dark with a cream head
        r.wing = vec3<f32>(56.0, 42.0, 34.0); r.covert = vec3<f32>(98.0, 78.0, 58.0); r.tip = vec3<f32>(22.0, 20.0, 18.0);
        r.body = vec3<f32>(66.0, 50.0, 40.0); r.head = vec3<f32>(176.0, 162.0, 126.0);
        r.tail = vec3<f32>(104.0, 98.0, 86.0); r.bar = vec3<f32>(56.0, 52.0, 44.0); r.bars = 0.3; r.window = 0.0;
    } else if (k == 3u) {
        // valley: a river eagle, dark, its head and tail white
        r.wing = vec3<f32>(46.0, 36.0, 30.0); r.covert = vec3<f32>(84.0, 64.0, 48.0); r.tip = vec3<f32>(22.0, 18.0, 16.0);
        r.body = vec3<f32>(52.0, 40.0, 32.0); r.head = vec3<f32>(204.0, 198.0, 182.0);
        r.tail = vec3<f32>(196.0, 190.0, 176.0); r.bar = vec3<f32>(196.0, 190.0, 176.0); r.bars = 0.0; r.window = 0.0;
    } else if (k == 4u) {
        // jungle: a dark crested eagle, its tail barred pale
        r.wing = vec3<f32>(36.0, 32.0, 30.0); r.covert = vec3<f32>(66.0, 58.0, 48.0); r.tip = vec3<f32>(18.0, 16.0, 16.0);
        r.body = vec3<f32>(42.0, 36.0, 32.0); r.head = vec3<f32>(34.0, 30.0, 28.0);
        r.tail = vec3<f32>(40.0, 36.0, 32.0); r.bar = vec3<f32>(156.0, 146.0, 122.0); r.bars = 0.9; r.window = 0.3;
    } else if (k == 5u) {
        // highlands: a crag eagle, dark brown, a tawny nape
        r.wing = vec3<f32>(58.0, 44.0, 32.0); r.covert = vec3<f32>(110.0, 86.0, 58.0); r.tip = vec3<f32>(24.0, 20.0, 18.0);
        r.body = vec3<f32>(68.0, 52.0, 38.0); r.head = vec3<f32>(164.0, 126.0, 74.0);
        r.tail = vec3<f32>(82.0, 70.0, 58.0); r.bar = vec3<f32>(52.0, 44.0, 38.0); r.bars = 0.3; r.window = 0.15;
    }
    return r;
}
// One wing, on the side of `q` (`L` the body's length, px; `sf` how much
// of the span shows from above, its tilt's cosine; `sweep` 0-1 the hand
// swept back): x its distance (inside negative), y how much is finger, z
// how far across the wing from the trailing edge (0) to the leading (1),
// w how far out along the span (0 root, 1 the fingers' base).
fn an_rap_wing(q: vec2<f32>, L: f32, sf: f32, sweep: f32) -> vec4<f32> {
    let W = 1.3 * L * sf * (1.0 - 0.12 * sweep);
    var p = vec2<f32>(q.x, abs(q.y));
    let s = clamp(p.y / max(W, 1e-3), 0.0, 1.4);
    p.x = p.x + sweep * 0.3 * L * s * s;
    // the leading edge bows forward to the wrist and the hand tapers
    // back from it; the trailing edge bulges with the long secondaries
    // and curves in to the body
    var pts = array<vec2<f32>, 11>(
        vec2<f32>(0.16 * L, 0.0), vec2<f32>(0.17 * L, 0.08 * W), vec2<f32>(0.25 * L, 0.36 * W),
        vec2<f32>(0.26 * L, 0.55 * W), vec2<f32>(0.17 * L, 0.78 * W), vec2<f32>(0.07 * L, 0.9 * W),
        vec2<f32>(-0.13 * L, 0.88 * W), vec2<f32>(-0.26 * L, 0.66 * W), vec2<f32>(-0.31 * L, 0.36 * W),
        vec2<f32>(-0.23 * L, 0.08 * W), vec2<f32>(-0.23 * L, 0.0));
    var d = an_half(p, &pts, 11u);
    // the trailing edge's feather tips
    let cf = clamp((p.x + 0.31 * L) / (0.55 * L), 0.0, 1.0);
    d = d + 0.018 * L * smoothstep(0.25, 0.0, cf) * step(s, 0.86) * (0.5 + 0.5 * cos(p.y / (0.075 * L) * 6.2831853));
    // the fingers: four, fanned wide enough that the ground shows between
    // their ends at zoom 6 (round 6, 12-12: five close ones merged into a
    // blunt end, and the meadow's buzzard read as a moth)
    var fin = 1e9;
    for (var i = 0u; i < 4u; i++) {
        let f = f32(i);
        let a = mix(vec2<f32>(0.06 * L, 0.84 * W), vec2<f32>(-0.13 * L, 0.83 * W), (f + 0.5) / 4.0);
        let dir = normalize(vec2<f32>(mix(0.55, -0.8, f / 3.0) * mix(1.0, 0.4, sweep), 1.0));
        let len = (0.3 - 0.03 * (f - 1.2) * (f - 1.2)) * W * mix(1.0, 0.75, sweep);
        let st = an_seg_t(p, a, a + dir * len);
        fin = min(fin, st.x - max(0.03 * L * (1.0 - 0.5 * st.y), 0.5));
    }
    return vec4<f32>(min(d, fin), an_cov(fin) * (1.0 - an_cov(d + 0.5)), cf, s / 0.88);
}
fn an_rap_tail(q: vec2<f32>, L: f32, sweep: f32) -> f32 {
    // a short broad fan, spread wide circling (a narrow wedge read as a
    // pointer arrow, the valley's white one most of all), closed gliding
    let v = q - vec2<f32>(-0.18 * L, 0.0);
    let r = length(v);
    let ang = atan2(abs(v.y), -v.x);
    let spread = mix(0.62, 0.16, sweep);
    return max(r * sin(clamp(ang - spread, -1.5, 1.5)), r - mix(0.44, 0.5, sweep) * L);
}
// The tilt of the wing on `q`'s side, radians up: a slight V, the
// wingbeat lifting both, the bank dropping the inside one.
fn an_rap_tilt(q: vec2<f32>, beat: f32, roll: f32) -> f32 {
    let s = select(-1.0, 1.0, q.y > 0.0);
    return 0.1 + 0.5 * beat - s * 0.8 * roll;
}
fn an_raptor(b: u32, q: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, L: f32, sp: vec3<f32>, sweep: f32) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let extra = marks[b + 11u];
    let beat = sp.x * 2.0 - 1.0;
    let roll = (sp.y * 2.0 - 1.0) * 0.55;
    let alt = sp.z;
    if ((extra & AN_BODY_ONLY) == 0u) {
        // the shadow: the whole outline, softer the higher it flies
        let ws = an_rap_wing(qs, L, cos(an_rap_tilt(qs, beat, roll)), sweep).x;
        let sd = min(min(ws, an_rap_tail(qs, L, sweep)), an_ell(qs - vec2<f32>(0.02 * L, 0.0), vec2<f32>(0.36 * L, 0.13 * L)));
        let bw = 1.2 + 0.05 * L * alt;
        o.shade = (0.42 - 0.14 * alt) * (1.0 - smoothstep(-bw, bw, sd));
        if ((extra & AN_SHADOW_ONLY) != 0u) { return o; }
    }
    let rp = an_rap(min(marks[b + 8u] & 255u, 5u));
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    let fine = smoothstep(16.0, 34.0, L);
    let me = an_hash((marks[b + 8u] >> 8u) & 255u);
    // the tail
    let td = an_rap_tail(q, L, sweep);
    if (td < 1.0) {
        let tx = length(q - vec2<f32>(-0.18 * L, 0.0));
        let band = smoothstep(0.55, 0.85, 0.5 + 0.5 * cos(tx / (0.1 * L) * 6.2831853)) * step(0.16 * L, tx);
        var tc = mix(rp.tail, rp.bar, rp.bars * band * mix(0.5, 1.0, fine));
        // a dark band near its end, and the body's colour at its base
        tc = mix(tc, rp.bar, 0.6 * smoothstep(0.32 * L, 0.36 * L, tx) * smoothstep(0.42 * L, 0.39 * L, tx));
        tc = mix(rp.body, tc, smoothstep(0.12 * L, 0.24 * L, tx));
        // the feathers' ends
        let fa = atan2(q.y, -(q.x + 0.18 * L));
        tc = tc * (1.0 - 0.15 * fine * smoothstep(0.3, 0.45, abs(fract(fa / 0.16) - 0.5)) * step(0.2 * L, tx));
        let tn = normalize(vec3<f32>(0.0, -q.y / (0.3 * L) * 0.4 - sin(roll), 1.0));
        o = an_over(o, tc * (0.45 + 0.55 * max(dot(tn, ll), 0.0)), an_cov(td));
    }
    // the wing on this pixel's side, lit by its own tilt
    let e = an_rap_tilt(q, beat, roll);
    let w = an_rap_wing(q, L, cos(e), sweep);
    if (w.x < 1.0) {
        let side = select(-1.0, 1.0, q.y > 0.0);
        // the camber: the front faces forward, the back behind
        let nw = normalize(vec3<f32>(0.5 * (w.z - 0.55), -side * sin(e), cos(e)));
        let lit = 0.4 + 0.65 * max(dot(nw, ll), 0.0);
        // pale coverts in front, mottled; dark flight feathers behind;
        // the hand darkest
        let cov = smoothstep(0.52, 0.64, w.z) * smoothstep(0.86, 0.72, w.w);
        let mott = an_hash(u32(floor(q.x / max(0.06 * L, 1.0)) + 64.0) * 131u + u32(floor(abs(q.y) / max(0.06 * L, 1.0))) * 7u + u32(me * 97.0));
        var wc = mix(rp.wing, rp.covert * (0.85 + 0.3 * mott * fine), cov);
        wc = mix(wc, rp.tip, smoothstep(0.7, 0.95, w.w));
        // the pale window at the base of the primaries
        wc = mix(wc, rp.covert * 1.2, rp.window * smoothstep(0.62, 0.7, w.w) * smoothstep(0.9, 0.8, w.w) * smoothstep(0.55, 0.4, w.z));
        // the flight feathers' rows and the dark trailing edge
        let row = abs(fract(abs(q.y) / max(0.075 * L, 1.0)) - 0.5);
        wc = wc * (1.0 - 0.22 * fine * smoothstep(0.36, 0.48, row) * smoothstep(0.5, 0.3, w.z) * step(w.w, 0.88));
        wc = wc * (1.0 - 0.3 * smoothstep(0.12, 0.0, w.z));
        wc = mix(wc, rp.tip, w.y);
        // a lit leading edge
        wc = wc * (1.0 + 0.2 * smoothstep(0.88, 1.0, w.z) * (1.0 - w.y));
        o = an_over(o, wc * lit, an_cov(w.x));
    }
    // the body, rolled with the bank; the head and its hooked bill
    let bn = normalize(vec3<f32>(0.0, q.y / (0.13 * L) - sin(roll), 1.0));
    let bl = 0.45 + 0.6 * max(dot(bn, ll), 0.0);
    let bd = an_ell(q - vec2<f32>(0.0, 0.0), vec2<f32>(0.3 * L, 0.13 * L));
    let nape = smoothstep(0.08 * L, 0.24 * L, q.x);
    o = an_over(o, mix(rp.body, rp.head, nape * 0.8) * bl, an_cov(bd));
    let hc = vec2<f32>(0.31 * L, 0.0);
    let hn = normalize(vec3<f32>((q - hc) / (0.09 * L), 1.0));
    o = an_over(o, rp.head * (0.5 + 0.55 * max(dot(hn, ll), 0.0)), an_cov(an_ell(q - hc, vec2<f32>(0.1 * L, 0.082 * L))));
    let bill = an_seg_t(q, vec2<f32>(0.39 * L, 0.0), vec2<f32>(0.45 * L, 0.0));
    o = an_over(o, mix(vec3<f32>(186.0, 164.0, 96.0), vec3<f32>(40.0, 36.0, 30.0), smoothstep(0.5, 1.0, bill.y)), an_cov(bill.x - max(0.026 * L * (1.0 - 0.5 * bill.y), 0.45)));
    return o;
}
// **Waders** (Scott 2026-12-12 04:01Z, "improve wildlife visuals,
// animation, and variety"; `fauna/wader.rs`): long-legged birds standing
// in the shallows. From above, standing: a slim body, the wings folded
// over it, the neck up (short from above) or out low when it stalks and
// jabs, a dagger bill; the legs show only in its shadow, which falls a
// body length and more down the light with their two thin lines in it.
// Flying: broad, rounded, bowed wings beating slowly, the neck drawn in
// and the legs trailing past the tail. Each planet its own kind (`an_wad`).
struct Wad { back: vec3<f32>, wing: vec3<f32>, tip: vec3<f32>, neck: vec3<f32>, crown: vec3<f32>, bill: vec3<f32> }
fn an_wad(k: u32) -> Wad {
    var w: Wad;
    // meadow (and highlands): a grey heron, black flight feathers, a pale
    // neck and a dark crown stripe
    w.back = vec3<f32>(126.0, 130.0, 134.0); w.wing = vec3<f32>(110.0, 114.0, 120.0); w.tip = vec3<f32>(36.0, 38.0, 42.0);
    w.neck = vec3<f32>(190.0, 190.0, 184.0); w.crown = vec3<f32>(32.0, 32.0, 36.0); w.bill = vec3<f32>(192.0, 166.0, 90.0);
    if (k == 1u) {
        // barrens: a sand-grey heron
        w.back = vec3<f32>(150.0, 140.0, 122.0); w.wing = vec3<f32>(140.0, 130.0, 112.0); w.tip = vec3<f32>(58.0, 52.0, 44.0);
        w.neck = vec3<f32>(186.0, 178.0, 160.0); w.crown = vec3<f32>(70.0, 62.0, 52.0); w.bill = vec3<f32>(178.0, 154.0, 90.0);
    } else if (k == 2u) {
        // fen: a streaked brown bittern-heron
        w.back = vec3<f32>(116.0, 92.0, 64.0); w.wing = vec3<f32>(104.0, 84.0, 60.0); w.tip = vec3<f32>(54.0, 42.0, 30.0);
        w.neck = vec3<f32>(154.0, 130.0, 94.0); w.crown = vec3<f32>(46.0, 36.0, 26.0); w.bill = vec3<f32>(168.0, 148.0, 90.0);
    } else if (k == 3u) {
        // valley: an egret, all pale, a yellow bill
        w.back = vec3<f32>(184.0, 182.0, 172.0); w.wing = vec3<f32>(180.0, 178.0, 170.0); w.tip = vec3<f32>(168.0, 166.0, 158.0);
        w.neck = vec3<f32>(190.0, 188.0, 180.0); w.crown = vec3<f32>(184.0, 182.0, 174.0); w.bill = vec3<f32>(196.0, 166.0, 70.0);
    } else if (k == 4u) {
        // jungle: a slate heron with a rufous neck
        w.back = vec3<f32>(58.0, 62.0, 72.0); w.wing = vec3<f32>(50.0, 54.0, 62.0); w.tip = vec3<f32>(24.0, 26.0, 30.0);
        w.neck = vec3<f32>(126.0, 76.0, 54.0); w.crown = vec3<f32>(30.0, 30.0, 34.0); w.bill = vec3<f32>(92.0, 86.0, 72.0);
    }
    return w;
}
// The flying wing on `q`'s side (`W` its half span): x its distance, y
// how far across from the trailing edge (0) to the leading (1).
fn an_wad_wing(q: vec2<f32>, L: f32, W: f32) -> vec2<f32> {
    let p = vec2<f32>(q.x, abs(q.y));
    // broad and round-tipped, the trailing edge long (a heron's wing is
    // three quarters of its body across)
    var pts = array<vec2<f32>, 11>(
        vec2<f32>(0.14 * L, 0.0), vec2<f32>(0.16 * L, 0.1 * W), vec2<f32>(0.26 * L, 0.4 * W),
        vec2<f32>(0.24 * L, 0.7 * W), vec2<f32>(0.14 * L, 0.9 * W), vec2<f32>(-0.02 * L, 1.0 * W),
        vec2<f32>(-0.22 * L, 0.97 * W), vec2<f32>(-0.42 * L, 0.82 * W), vec2<f32>(-0.5 * L, 0.5 * W),
        vec2<f32>(-0.4 * L, 0.12 * W), vec2<f32>(-0.3 * L, 0.0));
    return vec2<f32>(an_half(p, &pts, 11u), clamp((p.x + 0.5 * L) / (0.76 * L), 0.0, 1.0));
}
// Its outline for the shadow and the body pass: the body, the neck to the
// head, the bill; and flying, the wings and the trailing legs.
fn an_wad_head(L: f32, neck: f32, jab: f32, fl: f32) -> vec2<f32> {
    return vec2<f32>(L * (0.3 + (0.14 + 0.3 * neck + 0.32 * jab) * (1.0 - fl)), 0.0);
}
fn an_wader(b: u32, q: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, L: f32, sp: vec3<f32>, fl: f32, offl: vec2<f32>) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let extra = marks[b + 11u];
    let neck = sp.x;
    let jab = sp.y;
    let ph = sp.z * 6.2831853;
    let wet = f32((extra >> 24u) & 255u) / 255.0;
    let e = 0.6 * sin(ph) * fl;
    let W = 1.45 * L * fl * cos(e);
    let hc = an_wad_head(L, neck, jab, fl);
    let flying = fl > 0.02;
    if ((extra & AN_BODY_ONLY) == 0u) {
        if (flying) {
            var sd = an_ell(qs, vec2<f32>(0.38 * L, 0.14 * L));
            let hs = vec2<f32>(L * (0.3 + (0.3 + 0.55 * neck + 0.3 * jab) * (1.0 - fl)), 0.0);
            sd = min(sd, an_seg(qs, vec2<f32>(0.25 * L, 0.0), hs) - 0.05 * L);
            sd = min(sd, an_seg(qs, hs, hs + vec2<f32>(0.34 * L, 0.0)) - 0.025 * L);
            sd = min(sd, an_wad_wing(qs, L, W).x);
            sd = min(sd, an_seg(vec2<f32>(qs.x, abs(qs.y)), vec2<f32>(-0.3 * L, 0.04 * L), vec2<f32>(-0.95 * L, 0.035 * L)) - 0.025 * L * fl);
            let bw = 0.9 + 0.03 * length(offl);
            o.shade = 0.34 * (1.0 - 0.5 * wet) * (1.0 - smoothstep(-bw, bw, sd));
        } else {
            // Standing, its shadow is its side view (as the strider's): the
            // two long legs from its feet up to the body, the body, and
            // the neck rising to the head, its bill out level (or down in
            // a jab). Before the 12-12 review it was the body seen from
            // above shifted off, the neck laid along its heading: a flat
            // sliver, no bird standing in the water.
            let sh = an_local(-normalize(LIGHT.xy), hd) * (length(LIGHT.xy) / LIGHT.z);
            // the back's height over the water it stands in
            let zb = 0.78 * L * (1.0 - 0.3 * wet);
            var sd = an_ell(q - sh * (zb + 0.05 * L), vec2<f32>(0.36 * L, 0.12 * L));
            sd = min(sd, an_ell(q - vec2<f32>(-0.05 * L, 0.0) - sh * (zb - 0.06 * L), vec2<f32>(0.26 * L, 0.09 * L)));
            let lw = max(0.022 * L, 0.6);
            for (var s = 0u; s < 2u; s++) {
                let side = select(-1.0, 1.0, s == 0u);
                let ft = vec2<f32>(0.0, side * 0.04 * L);
                sd = min(sd, an_seg(q, ft, ft * 0.5 + sh * (zb - 0.08 * L)) - lw);
            }
            // the neck up from the shoulders to the head, the head lower
            // and the bill down and ahead in a jab
            let sz0 = zb + 0.1 * L;
            let zh = zb + (0.14 + 0.5 * neck - 0.45 * jab) * L;
            let nb = vec2<f32>(0.22 * L, 0.0);
            sd = min(sd, an_seg(q, nb + sh * sz0, hc + sh * zh) - 0.045 * L);
            sd = min(sd, an_ell(q - hc - sh * zh, vec2<f32>(0.07 * L, 0.045 * L)));
            sd = min(sd, an_seg(q, hc + sh * zh, hc + vec2<f32>(0.37 * L, 0.0) + sh * (zh - (0.04 + 0.2 * jab) * L)) - max(0.02 * L, 0.5));
            o.shade = 0.48 * (1.0 - 0.45 * wet) * an_soft(sd);
        }
        if ((extra & AN_SHADOW_ONLY) != 0u) { return o; }
    }
    let wp = an_wad(min(marks[b + 8u] & 255u, 5u));
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    let fine = smoothstep(14.0, 30.0, L);
    // flying: the trailing legs, then the wings
    if (flying) {
        let lq = vec2<f32>(q.x, abs(q.y));
        let lg = an_seg_t(lq, vec2<f32>(-0.3 * L, 0.04 * L), vec2<f32>(-0.95 * L, 0.035 * L));
        o = an_over(o, vec3<f32>(40.0, 36.0, 30.0) * (0.8 + 0.3 * lg.y), an_cov(lg.x - max(0.022 * L, 0.45)) * smoothstep(0.3, 0.8, fl));
        let wg = an_wad_wing(q, L, W);
        if (wg.x < 1.0) {
            let side = select(-1.0, 1.0, q.y > 0.0);
            let nw = normalize(vec3<f32>(0.4 * (wg.y - 0.55), -side * sin(e), cos(e)));
            let lit = 0.45 + 0.65 * max(dot(nw, ll), 0.0);
            let s = abs(q.y) / max(W, 1e-3);
            // grey coverts in front, the flight feathers dark behind and
            // all across the hand
            var wc = mix(wp.tip, wp.wing, smoothstep(0.3, 0.42, wg.y) * smoothstep(0.74, 0.6, s));
            wc = mix(wc, wp.back, smoothstep(0.75, 0.95, wg.y) * smoothstep(0.5, 0.2, s) * 0.6);
            let row = abs(fract(abs(q.y) / max(0.07 * L, 1.0)) - 0.5);
            wc = wc * (1.0 - 0.15 * fine * smoothstep(0.36, 0.48, row) * smoothstep(0.45, 0.25, wg.y));
            o = an_over(o, wc * lit, an_cov(wg.x));
        }
    }
    // the body, the folded wings over it, their dark tips behind
    let bn = normalize(vec3<f32>(0.0, q.y / (0.14 * L), 1.0));
    let bl = 0.5 + 0.6 * max(dot(bn, ll), 0.0);
    let bd = an_ell(q, vec2<f32>(0.38 * L, 0.14 * L));
    var bc = mix(wp.back, wp.wing, smoothstep(0.03 * L, 0.1 * L, abs(q.y)) * (1.0 - fl));
    bc = mix(bc, wp.tip, smoothstep(-0.18 * L, -0.3 * L, q.x) * (1.0 - fl));
    // the fen's streaks
    if ((marks[b + 8u] & 255u) == 2u) {
        bc = bc * (1.0 - 0.18 * fine * smoothstep(0.3, 0.45, abs(fract(q.y / max(0.05 * L, 1.0)) - 0.5)));
    }
    o = an_over(o, bc * bl, an_cov(bd));
    // the neck and head, a crown stripe back from the eye; the bill
    let nk = an_seg_t(q, vec2<f32>(0.22 * L, 0.0), hc);
    o = an_over(o, wp.neck * (0.6 + 0.5 * max(dot(normalize(vec3<f32>(0.0, q.y / (0.05 * L), 1.0)), ll), 0.0)), an_cov(nk.x - 0.05 * L * (1.0 - 0.25 * nk.y)));
    let hq = q - hc;
    let hn = normalize(vec3<f32>(hq / (0.07 * L), 1.0));
    var hcol = wp.neck * (0.55 + 0.55 * max(dot(hn, ll), 0.0));
    hcol = mix(hcol, wp.crown, smoothstep(0.03 * L, 0.0, abs(hq.y)) * smoothstep(0.05 * L, -0.04 * L, hq.x) * fine);
    o = an_over(o, hcol, an_cov(an_ell(hq, vec2<f32>(0.075 * L, 0.055 * L))));
    let bill = an_seg_t(q, hc + vec2<f32>(0.05 * L, 0.0), hc + vec2<f32>(0.37 * L, 0.0));
    o = an_over(o, wp.bill * (0.85 + 0.2 * (1.0 - bill.y)), an_cov(bill.x - max(0.028 * L * (1.0 - bill.y), 0.4)));
    return o;
}
// **Rock lizards** (Scott 2026-12-12 04:01Z, "improve wildlife visuals,
// animation, and variety"; `fauna/lizard.rs`): on the rock's rim. From
// above: a flat head, a slim body, four splayed legs and a long tapering
// tail. Running, a wave swings the body and tail side to side and the
// legs paddle in diagonal pairs; basking, the tail lies curled to one side
// and the head turns. Each planet its own kind and pattern (`an_liz`).
struct Liz { base: vec3<f32>, mark: vec3<f32>, tail: vec3<f32>, pattern: u32 }
fn an_liz(k: u32) -> Liz {
    var z: Liz;
    // meadow: olive brown, pale spots
    z.base = vec3<f32>(96.0, 98.0, 62.0); z.mark = vec3<f32>(158.0, 156.0, 106.0); z.tail = z.base; z.pattern = 0u;
    if (k == 1u) {
        // barrens: sand, dark crossbands
        z.base = vec3<f32>(170.0, 148.0, 106.0); z.mark = vec3<f32>(92.0, 74.0, 52.0); z.tail = z.base; z.pattern = 1u;
    } else if (k == 2u) {
        // fen: dark olive, two yellow stripes
        z.base = vec3<f32>(62.0, 68.0, 46.0); z.mark = vec3<f32>(168.0, 158.0, 92.0); z.tail = z.base; z.pattern = 2u;
    } else if (k == 3u) {
        // valley: rust brown, a pale stripe down the back
        z.base = vec3<f32>(124.0, 88.0, 60.0); z.mark = vec3<f32>(178.0, 152.0, 112.0); z.tail = z.base; z.pattern = 3u;
    } else if (k == 4u) {
        // jungle: green, a blue-grey tail
        z.base = vec3<f32>(70.0, 100.0, 62.0); z.mark = vec3<f32>(120.0, 146.0, 96.0); z.tail = vec3<f32>(82.0, 98.0, 112.0); z.pattern = 0u;
    } else if (k == 5u) {
        // highlands: grey brown, dark chevrons
        z.base = vec3<f32>(120.0, 110.0, 96.0); z.mark = vec3<f32>(62.0, 56.0, 50.0); z.tail = z.base; z.pattern = 1u;
    }
    return z;
}
// How far the body and tail swing aside at `x` along it (`L` its length):
// the running wave, and basking, the tail's curl.
fn an_liz_bend(x: f32, L: f32, ph: f32, run: f32, curl: f32) -> f32 {
    let s = (0.42 * L - x) / L;
    let wave = 0.07 * L * run * sin(ph - 6.2831853 * 0.9 * s) * smoothstep(0.1, 0.45, s);
    let tail = max(-x, 0.0) / (0.58 * L);
    return wave + curl * (1.0 - run) * 0.32 * L * tail * tail;
}
fn an_liz_sd(pw: vec2<f32>, L: f32, look: f32) -> f32 {
    // the head turned about the neck
    let nk = vec2<f32>(0.29 * L, 0.0);
    let ca = cos(look); let sa = sin(look);
    let hp = pw - nk;
    let hq = vec2<f32>(ca * hp.x + sa * hp.y, -sa * hp.x + ca * hp.y);
    var d = an_ell(hq - vec2<f32>(0.065 * L, 0.0), vec2<f32>(0.08 * L, 0.05 * L));
    d = min(d, an_ell(pw - vec2<f32>(0.14 * L, 0.0), vec2<f32>(0.17 * L, 0.06 * L)));
    let tl = an_seg_t(pw, vec2<f32>(0.0, 0.0), vec2<f32>(-0.58 * L, 0.0));
    d = min(d, tl.x - mix(0.042 * L, 0.006 * L, tl.y));
    return d;
}
fn an_lizard(b: u32, q: vec2<f32>, qs: vec2<f32>, hd: vec2<f32>, L: f32, sp: vec3<f32>, p3: f32) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let ph = sp.x * 6.2831853;
    let run = sp.y;
    let curl = sp.z * 2.0 - 1.0;
    let look = (p3 * 2.0 - 1.0) * 0.6;
    // its shadow, close under it
    let pws = vec2<f32>(qs.x, qs.y - an_liz_bend(qs.x, L, ph, run, curl));
    o.shade = 0.3 * (1.0 - smoothstep(-1.0, 1.0, an_liz_sd(pws, L, look)));
    let zk = an_liz(min(marks[b + 8u] & 255u, 5u));
    let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
    let fine = smoothstep(14.0, 30.0, L);
    let pw = vec2<f32>(q.x, q.y - an_liz_bend(q.x, L, ph, run, curl));
    // the legs: splayed, front feet forward and hind back, paddling in
    // diagonal pairs when it runs
    for (var i = 0u; i < 4u; i++) {
        let front = i < 2u;
        let side = select(-1.0, 1.0, (i & 1u) == 0u);
        let ax = select(0.03 * L, 0.24 * L, front);
        let diag = select(0.0, 3.14159265, front != (side > 0.0));
        let sw = 0.07 * L * run * sin(ph + diag);
        let a = vec2<f32>(ax, side * 0.045 * L);
        let a2 = vec2<f32>(ax, a.y + an_liz_bend(ax, L, ph, run, curl));
        let el = a2 + vec2<f32>(select(-0.02, 0.02, front) * L + 0.4 * sw, side * 0.09 * L);
        let ft = el + vec2<f32>(select(-0.06, 0.06, front) * L + sw, side * 0.035 * L);
        let lw = max(0.018 * L, 0.5);
        let dl = min(an_seg(q, a2, el), an_seg(q, el, ft)) - lw;
        let toe = distance(q, ft) - max(0.022 * L, 0.5);
        o = an_over(o, zk.base * 0.72, an_cov(min(dl, toe)));
    }
    let d = an_liz_sd(pw, L, look);
    if (d < 1.0) {
        // round across: lit by the key light
        let wy = select(0.06 * L, 0.042 * L * (1.0 - 0.8 * clamp(-pw.x / (0.58 * L), 0.0, 1.0)), pw.x < 0.0);
        let n = normalize(vec3<f32>(0.0, clamp(pw.y / max(wy, 0.5), -1.0, 1.0), 1.0));
        let lit = 0.55 + 0.55 * max(dot(n, ll), 0.0);
        var c = mix(zk.base, zk.tail, smoothstep(0.0, -0.15 * L, pw.x));
        let u = pw / L;
        if (zk.pattern == 0u) {
            // pale spots
            let cell = floor(u * vec2<f32>(14.0, 30.0));
            let rnd = an_hash(u32(cell.x + 40.0) * 61u + u32(cell.y + 40.0) * 7u);
            let f = fract(u * vec2<f32>(14.0, 30.0)) - 0.5;
            c = mix(c, zk.mark, step(0.55, rnd) * smoothstep(0.35, 0.2, length(f)) * fine * step(-0.4, u.x));
        } else if (zk.pattern == 1u) {
            // bands across the back and tail
            // (bands under a pixel or two apart shimmered as it ran: small,
            // their mean tone; the 12-12 review)
            c = mix(c, zk.mark, 0.8 * mix(0.4, smoothstep(0.2, 0.32, abs(fract(u.x * 9.0) - 0.5)), fine) * step(u.x, 0.26));
        } else if (zk.pattern == 2u) {
            // two stripes along
            c = mix(c, zk.mark, 0.85 * smoothstep(0.012, 0.004, abs(abs(u.y) - 0.026)) * step(-0.35, u.x) * step(u.x, 0.36) * fine);
        } else {
            // one stripe down the back
            c = mix(c, zk.mark, 0.8 * smoothstep(0.018, 0.006, abs(u.y)) * step(-0.3, u.x) * step(u.x, 0.33) * mix(0.6, 1.0, fine));
        }
        // the eyes
        let nk = vec2<f32>(0.29 * L, 0.0);
        let ca = cos(look); let sa = sin(look);
        let hp = pw - nk;
        let hq = vec2<f32>(ca * hp.x + sa * hp.y, -sa * hp.x + ca * hp.y);
        c = mix(c, vec3<f32>(20.0, 18.0, 16.0), fine * an_cov(distance(vec2<f32>(hq.x, abs(hq.y)), vec2<f32>(0.08 * L, 0.03 * L)) - 0.012 * L));
        o = an_over(o, c * lit, an_cov(d));
    }
    return o;
}
fn animal_whole(b: u32, d: vec2<f32>, world: vec3<f32>, x: u32, y: u32) -> Beast {
    var o: Beast;
    o.paint = vec3<f32>(0.0); o.a = 0.0; o.shade = 0.0;
    let kind = marks[b + 11u] & 15u;
    let h = half(b);
    let sz = h.x;
    let ang = bitcast<f32>(marks[b + 9u]);
    let hd = vec2<f32>(cos(ang), sin(ang));
    let sp = unpack(marks[b + 7u]) / 255.0;
    let p3 = f32(marks[b + 7u] >> 24u) / 255.0;
    // Shadows fall away from the game's light, down and to the right.
    let sun = -normalize(LIGHT.xy);
    let off = sun * h.y;
    var q = an_local(d, hd);
    var qs = an_local(d - off, hd);
    // **Turning** (Scott 12-12 22:02Z: "The animals just rotating in place
    // around an axis central to there body doesn't look like realistic
    // turning"): an animal on the ground bends into a turn, its head
    // leading and its hind end swinging out the other way, while the game
    // walks it round or pivots it on its hind legs (`fauna.rs`,
    // `Drawn::bend`). Its space is bent: a point along the body turns
    // about its middle by `bend` times how far ahead it lies. The shell
    // grazer's shell is rigid, so only its neck and head turn; a
    // lizard's whole body whips round.
    let bend = (f32(marks[b + 8u] >> 24u) - 128.0) / 127.0;
    if (abs(bend) > 0.01) {
        var a = 0.0;
        var ahead = -1.0;
        if (kind == AN_GRAZER) {
            a = 0.8;
            if ((marks[b + 8u] & 255u) == 0u) { a = 1.6; ahead = 0.25; }
        }
        if (kind == AN_WADER) { a = 0.6; }
        if (kind == AN_LIZARD) { a = 1.4; }
        q = an_bend(q, sz, a * bend, ahead);
        qs = an_bend(qs, sz, a * bend, ahead);
    }
    if (kind == AN_GRAZER) { return an_grazer(b, q, qs, hd, sz, world); }
    if (kind == AN_RAPTOR) { return an_raptor(b, q, qs, hd, sz, sp, p3); }
    if (kind == AN_WADER) { return an_wader(b, q, qs, hd, sz, sp, p3, an_local(off, hd)); }
    if (kind == AN_LIZARD) { return an_lizard(b, q, qs, hd, sz, sp, p3); }
    if (kind == AN_BIRD) {
        // **Birds, round 2** (12-12): bigger (they read as moths at zoom
        // 9), each planet's own plumage (`an_plume`), and the wingbeat
        // read in the light as well as the span: a raised wing tilts its
        // face from the key light or toward it, so the two wings flicker
        // apart through each stroke; a pale bar along each wing, dark
        // primaries, a lit leading edge.
        let pl = an_plume(min(marks[b + 8u] & 255u, 5u));
        let flap = sp.x * 2.0 - 1.0;
        let fold = sp.y;
        let s2 = sz;
        var pts = an_bird_pts(s2, flap, fold);
        o.shade = sp.z * an_soft(an_half(qs, &pts, 11u));
        let bd = an_half(q, &pts, 11u);
        let qa = vec2<f32>(q.x, abs(q.y));
        let side = select(-1.0, 1.0, q.y > 0.0);
        let th = 0.75 * flap * (1.0 - fold);
        let nw = vec3<f32>(0.0, -side * sin(th), cos(th));
        let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
        let lit = 0.55 + 0.75 * max(dot(nw, ll), 0.0);
        // the inner wing the back's colour, the outer the wing's, the
        // primaries darkest at the tip; a faint pale bar at the wrist
        let span = max(pts[4].y, 1e-3);
        let outw = clamp(qa.y / span, 0.0, 1.0);
        var wc = mix(pl.back, pl.wing, smoothstep(0.25, 0.45, outw));
        wc = mix(wc, pl.tip, smoothstep(0.6, 0.85, outw));
        let le = an_seg_t(qa, pts[2], pts[4]);
        wc = mix(wc, pl.bar, 0.45 * smoothstep(0.02, 0.05, le.x / s2) * smoothstep(0.11, 0.07, le.x / s2) * smoothstep(0.3, 0.45, outw) * smoothstep(0.7, 0.55, outw));
        o = an_over(o, wc * lit, an_cov(bd));
        // body, head and beak
        let bn = normalize(vec3<f32>(0.0, q.y / (0.17 * s2), 1.0));
        let bl = 0.6 + 0.6 * max(dot(bn, ll), 0.0);
        o = an_over(o, pl.back * bl, an_cov(an_ell(q - vec2<f32>(-0.02 * s2, 0.0), vec2<f32>(0.46 * s2, 0.15 * s2))));
        o = an_over(o, pl.head * bl, an_cov(distance(q, vec2<f32>(0.42 * s2, 0.0)) - 0.12 * s2));
        o = an_over(o, pl.bar * 0.8, an_cov(an_seg(q, vec2<f32>(0.5 * s2, 0.0), vec2<f32>(0.6 * s2, 0.0)) - max(0.35, 0.03 * s2)));
        return o;
    }
    if (kind == AN_FORAGER) {
        // On open ground, in its planet's plumage. Round 6 (12-12): at zoom
        // 6 the round 2 bird, one brown lozenge narrowing to a point, read
        // as a tick or a seed. A bird that small reads by its bands down
        // its length, not its outline: a dark head, a pale breast (each
        // planet's own: buff, white, a robin's orange, gold), the folded
        // brown wings with a pale bar across and a dark split between
        // them, a dark squared tail standing out behind (a pointed rear is
        // a bug's abdomen). The head dips in bouts of pecks; a pale beak.
        let pl = an_plume(min(marks[b + 8u] & 255u, 5u));
        let s2 = sz;
        let peck = (sp.x * 0.25 - 0.1) * s2;
        let ll = normalize(vec3<f32>(an_local(LIGHT.xy, hd), LIGHT.z));
        // narrower toward the tail
        let nar = 1.0 - 0.4 * smoothstep(0.0, 0.4, -q.x / s2);
        let qt = vec2<f32>(q.x, q.y / nar);
        let hp = vec2<f32>(0.4 * s2 + peck, 0.0);
        // the tail: a fan from under the wings to a squared end
        let tw = mix(0.11, 0.06, clamp((q.x / s2 + 0.62) / 0.4, 0.0, 1.0)) * s2;
        let tail = max(abs(q.y) - tw, max(-0.62 * s2 - q.x, q.x + 0.2 * s2));
        let nars = 1.0 - 0.4 * smoothstep(0.0, 0.4, -qs.x / s2);
        let tws = mix(0.11, 0.06, clamp((qs.x / s2 + 0.62) / 0.4, 0.0, 1.0)) * s2;
        let shp = min(min(an_ell(vec2<f32>(qs.x, qs.y / nars), vec2<f32>(0.36 * s2, 0.21 * s2)),
            max(abs(qs.y) - tws, max(-0.62 * s2 - qs.x, qs.x + 0.2 * s2))), distance(qs, hp) - 0.14 * s2);
        o.shade = 130.0 / 255.0 * an_soft(shp);
        o = an_over(o, mix(pl.tip, pl.back, 0.35), an_cov(tail));
        // the body: its pale underside, seen as the breast
        let be = an_ell(qt, vec2<f32>(0.36 * s2, 0.21 * s2));
        let bn = normalize(vec3<f32>(q.x / (0.36 * s2), qt.y / (0.21 * s2), 0.9));
        let bl = 0.55 + 0.7 * max(dot(bn, ll), 0.0);
        o = an_over(o, pl.belly * min(bl, 1.0), an_cov(be));
        // the folded wings over the back, a pale bar across them, a pale
        // edge, the dark split down the middle, the dark primaries
        // crossing behind
        let wq = vec2<f32>(q.x + 0.1 * s2, qt.y);
        let wd = an_ell(wq, vec2<f32>(0.27 * s2, 0.205 * s2));
        let wc = an_cov(wd);
        o = an_over(o, mix(pl.back, pl.wing, smoothstep(0.02, 0.14, abs(q.y) / s2)) * bl, wc);
        let pale = mix(pl.bar, vec3<f32>(236.0, 230.0, 212.0), 0.3);
        o = an_over(o, pale * min(bl, 1.0), an_cov(abs(q.x + 0.02 * s2) - max(0.4, 0.022 * s2)) * an_cov(wd + 0.6) * 0.7);
        o = an_over(o, pl.bar * bl, an_cov(abs(wd) - max(0.3, 0.018 * s2)) * 0.4 * smoothstep(0.1, -0.2, q.x / s2));
        o = an_over(o, pl.tip, an_cov(abs(q.y) - max(0.25, 0.012 * s2)) * an_cov(wd + 0.8) * smoothstep(0.05, -0.1, q.x / s2) * 0.7);
        let cr = min(an_seg(q, vec2<f32>(-0.2 * s2, 0.08 * s2), vec2<f32>(-0.46 * s2, -0.03 * s2)), an_seg(q, vec2<f32>(-0.2 * s2, -0.08 * s2), vec2<f32>(-0.46 * s2, 0.03 * s2)));
        o = an_over(o, pl.tip * bl, an_cov(cr - 0.035 * s2));
        let hn = normalize(vec3<f32>((q - hp) / (0.14 * s2), 0.8));
        o = an_over(o, pl.head * (0.6 + 0.7 * max(dot(hn, ll), 0.0)), an_cov(distance(q, hp) - 0.14 * s2));
        o = an_over(o, mix(pl.bar, vec3<f32>(214.0, 196.0, 150.0), 0.5), an_cov(an_seg(q, hp + vec2<f32>(0.11 * s2, 0.0), hp + vec2<f32>(0.23 * s2, 0.0)) - max(0.4, 0.03 * s2)));
        return o;
    }
    // A fish: seen mostly by its shadow on the bed and by moving; its back
    // the water's own colour, darker and a touch greener, flashing silver
    // on a hard turn; only over open water, faded with depth. Round 2
    // (12-12): its beat is a wave running down the whole body, the head
    // barely moving and the tail most (before, only the tail bent), and
    // its two side fins scull, seen when it hovers.
    let amp = sp.x * 0.3;
    let ph = p3 * 6.2831853;
    let flash = sp.y;
    let clear = sp.z;
    let wx = P.cx + (f32(x) + 0.5) / P.zoom;
    let wy = P.cy + (f32(y) + 0.5) / P.zoom;
    let water = smoothstep(0.75, 1.0, water_share(wx, wy).x);
    if (water <= 0.0) { return o; }
    var pts = an_fish_pts(sz);
    let qb = an_fish_wave(q, sz, amp, ph);
    let qsb = an_fish_wave(qs, sz, amp, ph);
    let body = an_half(qb, &pts, 9u);
    // the fins: a little paddle each side behind the gills, swept back,
    // beating twice to the tail's once
    var fin = 1e9;
    for (var k = 0; k < 2; k++) {
        let side = select(-1.0, 1.0, k == 1);
        let a = (2.4 + 0.35 * sin(2.0 * ph + side)) * side;
        let fd = vec2<f32>(cos(a), sin(a));
        let fq = an_local(qb - vec2<f32>(0.2 * sz, side * 0.07 * sz), fd);
        fin = min(fin, an_ell(fq - vec2<f32>(0.07 * sz, 0.0), vec2<f32>(0.075 * sz, 0.028 * sz)));
    }
    o.shade = 150.0 / 255.0 * clear * water * an_soft(min(an_half(qsb, &pts, 9u), fin + 0.5));
    let back = mix(world * 0.42 + vec3<f32>(0.0, 4.0, 0.0), vec3<f32>(150.0, 160.0, 150.0), flash);
    o = an_over(o, back * 1.1, an_cov(fin) * 0.6 * clear * water);
    o = an_over(o, back, an_cov(body) * 0.92 * clear * water);
    // a darker line down its spine
    o = an_over(o, back * 0.75, an_cov(abs(qb.y) - 0.018 * sz) * an_cov(body + 0.04 * sz) * 0.8 * clear * water);
    return o;
}
// A fish's body bent by its beat: a wave from the nose (0) to past the
// tail, small at the head and growing to `amp` (a share of its length) at
// the tail, `ph` where it is in its beat.
fn an_fish_wave(q: vec2<f32>, len: f32, amp: f32, ph: f32) -> vec2<f32> {
    let s = clamp(0.5 - q.x / len, 0.0, 1.25);
    let env = pow(smoothstep(0.1, 1.12, s), 1.4);
    return q - vec2<f32>(0.0, 1.4 * amp * len * env * sin(ph - 6.2831853 * 0.9 * s));
}
// The leaves over an animal on the ground or in the water: the world's
// pixel laid back over it by the crowns' cover (the mock-up laid the
// frame's own leaves over it; a grazer walking into a grove goes under
// the crown's edge). Since 12-17 (rooters in thick jungle, the last
// open item of the wildlife looks) a tree's crown is laid back at half
// its cover, as over a soldier (`canopy_on`, `CANOPY_OVER`): at the full
// cover a herd under the jungle's trees was never seen, and deep in a
// crown it was not even drawn (`fauna.rs`).
// The jungle's canopy (the plant layer's tall kind, not the trees) over
// an animal on the ground under it: until the 12-12 review the jungle's
// rooters and ground birds walked on top of the crowns, pale saddles on
// the leaves. Laid back at half the canopy's cover, as the squad is under
// a tree (`CANOPY_OVER`), so a herd is glimpsed moving under the leaves
// (at the full cover the jungle's herds were never seen; at 0.7, round 5,
// little more at zoom 6). Only for the jungle's animals (their kind byte
// 4), so no other planet pays the read.
const AN_CANOPY: f32 = 0.5;
// A grazer pushing through the leaves parts them: the veil over it thins
// by up to half as it walks (its moving share), so a herd on the move
// shows under the canopy and a still one hides, as an animal in cover is
// seen by its moving.
fn an_parts(b: u32) -> f32 {
    if ((marks[b + 11u] & 15u) != AN_GRAZER) { return 1.0; }
    let moving = f32(marks[b + 7u] & 255u) / 255.0;
    return 1.0 - 0.5 * smoothstep(0.1, 0.8, moving);
}
fn an_canopy(b: u32, x: u32, y: u32) -> f32 {
    if (P.plant_at == 0u || (marks[b + 8u] & 255u) != 4u) { return 0.0; }
    let pp = plant_px(P.cx + (f32(x) + 0.5) / P.zoom, P.cy + (f32(y) + 0.5) / P.zoom);
    return AN_CANOPY * plant_cover(pp.d.y);
}

// Marks, then the overlay (premultiplied RGBA, screen-sized), over the
// world; each pixel's mark claim is cleared for the next frame.
@compute @workgroup_size(16, 16)
fn compose(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    if (x >= P.sw || y >= P.sh) { return; }
    let i = y * P.stride + x;
    var c = unpack(out[i]);
    let t = atomicExchange(&top[i], 0u);
    if (t > 0u) {
        let b = (t - 1u) * 12u;
        var col = marks[b + 7u];
        if (in_minimap(x, y)) {
            col = col | (255u << 24u);
        } else if (marks[b + 6u] == BAR) {
            // Left of the fill in the colour, right of it in the second.
            let h = half(b);
            let d = f32(x) + 0.5 - anchor(b).x;
            if (d + h.x > bitcast<f32>(marks[b + 9u]) * 2.0 * h.x) { col = marks[b + 8u]; }
        }
        if ((marks[b + 6u] == STREAK || marks[b + 6u] == FLASH) && !in_minimap(x, y)) {
            let pq = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5);
            var g = vec2<f32>(0.0);
            if (marks[b + 6u] == STREAK) { g = streak_at(b, pq); } else { g = flash_at(b, pq); }
            let a = f32(col >> 24u) / 255.0;
            c = c + unpack(col) * g.x * a + unpack(marks[b + 8u]) * g.y;
        } else if (marks[b + 6u] == SOLDIER && !in_minimap(x, y)) {
            let d = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5) - anchor(b);
            let f = soldier_at(b, d, half(b).x);
            let world = c;
            c = c * (1.0 - f.w) + f.xyz * f.w;
            c = mix(c, world, max(slime_on(b, d, half(b).x, x, y), canopy_on(x, y)) * f.w);
        } else if (marks[b + 6u] == STAR && !in_minimap(x, y)) {
            let f = star_at(b, vec2<f32>(f32(x) + 0.5, f32(y) + 0.5) - anchor(b));
            c = c * (1.0 - f.a) + f.paint * f.a + f.add;
        } else if (marks[b + 6u] == ANIMAL && !in_minimap(x, y)) {
            let d = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5) - anchor(b);
            let world = c;
            let f = animal_at(b, d, world, x, y);
            c = c * (1.0 - f.shade);
            c = c * (1.0 - f.a) + f.paint;
            // Birds in the air are over the crowns; the rest under them,
            // and under the slime's film where it reaches them.
            let ak = marks[b + 11u] & 15u;
            // (a wader in the air is drawn as two marks, as a bird)
            let up = ak == AN_BIRD || ak == AN_RAPTOR || (ak == AN_WADER && (marks[b + 11u] & (AN_SHADOW_ONLY | AN_BODY_ONLY)) != 0u);
            if (!up) { c = mix(c, world, max(max(canopy_on(x, y), an_slime(x, y)), an_canopy(b, x, y)) * an_parts(b)); }
        } else if (marks[b + 6u] == BUILDING && !in_minimap(x, y)) {
            let d = vec2<f32>(f32(x) + 0.5, f32(y) + 0.5) - anchor(b);
            let f = building_at(b, d, half(b).x);
            c = c * (1.0 - f.w) + f.xyz * f.w;
        } else {
            let a = f32(col >> 24u) / 255.0;
            c = c * (1.0 - a) + unpack(col) * a;
        }
    }
    if (P.overlay == 1u) {
        let o = overlay[y * P.sw + x];
        let oa = f32(o >> 24u) / 255.0;
        c = unpack(o) + c * (1.0 - oa);
    }
    out[i] = pack(c);
}

// Doors (owner 2026-11-30 22:04Z: "Lets go with B, except for the lattice
// where I like C but add the yellow black hazard stripes"; 20:51Z "why are
// they oval shapped instead of rectangle"). Each is its own rectangle
// along its wall's line from the door list (`View::set_doors`, after the
// lights in their buffer), drawn over the wall's smoothed cells, so its
// ends are square at any angle. Levels 1-4: a frame in the wall's own
// material holding a closed shutter, timber slats until the brick and
// steel from the concrete. Level 5: the wall ends in square piers round a
// paved gap with a lit beam along the wall's line. Both get yellow and
// black hazard stripes on the ground either side, under any slime.
// Before: the cells' own `DOOR` kind drew a timber grate on the map's grid,
// and round 8's per-level gates on the cells were rejected ("Total
// overhall").
const DOOR_WORDS: u32 = 128u; // 2 * MAX_LIGHTS vec4s
const DOOR_FRAME: f32 = 0.42;
const PIER: f32 = 0.9;
const APRON: f32 = 1.3;
const HAZARD_Y: vec3<f32> = vec3<f32>(201.0, 162.0, 39.0);
const HAZARD_K: vec3<f32> = vec3<f32>(27.0, 26.0, 23.0);
fn door_over(c0: vec3<f32>, x: f32, y: f32, ground_px: bool) -> vec3<f32> {
    let n = u32(lights[DOOR_WORDS].x);
    var c = c0;
    let aa = 1.0 / P.zoom;
    for (var k = 0u; k < n; k++) {
        let d0 = lights[DOOR_WORDS + 1u + 2u * k];
        let d1 = lights[DOOR_WORDS + 2u + 2u * k];
        let a = d0.xy; let b = d0.zw;
        let half = d1.x + 0.05; let lv = d1.y; let hp = d1.z;
        let ab = b - a;
        let len = length(ab);
        if (len < 1e-3) { continue; }
        let t = ab / len;
        let nrm = vec2<f32>(-t.y, t.x);
        let q = vec2<f32>(x, y) - 0.5 * (a + b);
        let u = dot(q, t);
        let v = dot(q, nrm);
        let hl = 0.5 * len;
        let au = abs(u); let av = abs(v);
        let future = lv >= 3.5;
        let reach = hl + select(0.0, PIER, future);
        if (au > reach + 0.1 || av > half + APRON + 0.1) { continue; }
        let wear = mix(0.45, 1.0, hp);
        // Inside the door.
        let din = min(hl - au, half - av);
        if (din > -aa) {
            let cov = clamp(0.5 + din / aa, 0.0, 1.0);
            var col: vec3<f32>;
            if (!future) {
                let fr = min(hl - au, half - av);
                let wallc = wall_rgb(lv);
                if (fr < DOOR_FRAME) {
                    // The frame: the wall's colour, a dark outer line, a lit
                    // inner one, a bolt at each corner.
                    col = wallc * 1.08;
                    col *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.07, fr));
                    col *= 1.0 + 0.3 * (1.0 - smoothstep(0.0, 0.05, abs(fr - DOOR_FRAME + 0.05)));
                    let bolt = length(vec2<f32>(hl - au, half - av) - vec2<f32>(0.2));
                    col *= 1.0 + 0.5 * (1.0 - smoothstep(0.06 - aa, 0.06 + aa, bolt));
                } else {
                    // The shutter: slats across the door a third of a cell
                    // apart, each with a dark gap and a lit lip.
                    let timber = vec3<f32>(92.0, 62.0, 36.0);
                    let steel = vec3<f32>(93.0, 102.0, 114.0);
                    let sl = mix(timber, steel, smoothstep(2.4, 2.8, lv));
                    let f = fract(u / 0.33);
                    let gap = 1.0 - smoothstep(0.06, 0.06 + aa / 0.33, min(f, 1.0 - f));
                    let lip = 1.0 - smoothstep(0.0, 0.12, abs(f - 0.12));
                    col = sl * (1.0 - 0.6 * gap) * (1.0 + 0.18 * lip);
                    // The frame's shadow on the shutter.
                    col *= 1.0 - 0.35 * (1.0 - smoothstep(DOOR_FRAME, DOOR_FRAME + 0.15, fr));
                }
            } else {
                // A paved gap: slabs in rows, a beam along the wall's line.
                let row = floor(u / 0.6);
                let off = select(0.0, 0.33, fract(row * 0.5) > 0.25);
                let cu = fract(u / 0.6); let cv = fract((v + 4.0) / 0.66 + off);
                let joint = 1.0 - smoothstep(0.04, 0.04 + aa / 0.6, min(min(cu, 1.0 - cu), min(cv, 1.0 - cv)));
                let tone = 0.9 + 0.2 * hash2(vec2<f32>(row, floor((v + 4.0) / 0.66 + off)));
                col = vec3<f32>(78.0, 68.0, 58.0) * tone * (1.0 - 0.45 * joint);
                // The piers' shadow on the sill.
                col *= 1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.35, hl - au));
                let beam = 1.0 - smoothstep(0.035 - aa, 0.035 + aa, av);
                let halo = exp(-av * av / 0.03);
                col = col + vec3<f32>(110.0, 175.0, 255.0) * 0.7 * halo + vec3<f32>(228.0, 242.0, 255.0) * beam;
                col = mix(col, vec3<f32>(228.0, 242.0, 255.0), beam * 0.6);
            }
            c = mix(c, col * wear, cov);
            continue;
        }
        // A pier at each end of a level-5 door: the wall cut square.
        if (future) {
            let dp = min(min(au - hl, reach - au), half - av);
            if (dp > -aa) {
                let cov = clamp(0.5 + dp / aa, 0.0, 1.0);
                var col = vec3<f32>(42.0, 50.0, 66.0);
                let e = min(min(au - hl, reach - au), half - av);
                col *= 1.0 - 0.45 * (1.0 - smoothstep(0.0, 0.06, e));
                col += vec3<f32>(70.0, 120.0, 200.0) * 0.6 * (1.0 - smoothstep(0.0, 0.05, abs(e - 0.14)));
                c = mix(c, col * wear, cov);
                continue;
            }
        }
        // The hazard stripes on the ground either side, under any slime.
        if (ground_px) {
            let da = min(hl - 0.25 - au, min(av - half - 0.12, half + APRON - av));
            if (da > -aa) {
                let cov = clamp(0.5 + da / aa, 0.0, 1.0);
                let st = fract((u + sign(v) * v) / 0.7);
                let k2 = smoothstep(0.5 - aa / 0.7, 0.5 + aa / 0.7, st) * (1.0 - smoothstep(1.0 - aa / 0.7, 1.0, st));
                let paint = mix(HAZARD_Y, HAZARD_K, k2) * (0.85 + 0.15 * vnoise(vec2<f32>(x, y) * 3.0));
                let body = mat_at(x, y).body;
                c = mix(c, paint * mix(0.6, 1.0, hp), 0.85 * cov * (1.0 - clamp(body * 2.0, 0.0, 1.0)));
            }
        }
    }
    return c;
}
