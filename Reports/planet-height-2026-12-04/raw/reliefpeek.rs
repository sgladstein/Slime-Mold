//! Scratch: the relief of planets 1-8 as hillshaded PNGs (not committed).
use slime_mould::mould::levelgen;
use slime_mould::mould::map::{G_ROCK, G_WET, HEIGHT_FULL};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let out = args.get(2).cloned().unwrap_or("/tmp/claude-0/pg/relief".into());
    for depth in 1..=8u32 {
        let t = std::time::Instant::now();
        let m = levelgen::level(seed, depth);
        let dt = t.elapsed();
        let t2 = std::time::Instant::now();
        let _ = levelgen::relief(&levelgen::planet(seed, depth), &m);
        println!("  relief alone {:?}", t2.elapsed());
        let (w, h) = (m.w, m.h);
        let hf = |x: usize, y: usize| m.height[y.min(h - 1) * w + x.min(w - 1)] as f32 / 65535.0 * HEIGHT_FULL;
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for v in &m.height { let v = *v as f32 / 65535.0 * HEIGHT_FULL; lo = lo.min(v); hi = hi.max(v); }
        let img = image::RgbImage::from_fn(w as u32, h as u32, |x, y| {
            let (x, y) = (x as usize, y as usize);
            let dx = (hf(x + 1, y) - hf(x.saturating_sub(1), y)) / 2.0;
            let dy = (hf(x, y + 1) - hf(x, y.saturating_sub(1))) / 2.0;
            let n = [-dx, -dy, 1.0f32];
            let l = (n[0] * n[0] + n[1] * n[1] + 1.0).sqrt();
            let lit = ((-0.42 * n[0] - 0.58 * n[1] + 0.70) / l).max(0.0);
            let e = (hf(x, y) - lo) / (hi - lo).max(1.0);
            let g = m.ground[y * w + x];
            let mut c = [60.0 + 120.0 * e, 70.0 + 100.0 * e, 50.0 + 80.0 * e];
            if g & G_ROCK != 0 { c = [150.0, 150.0, 155.0]; }
            else if g & G_WET != 0 { c = [40.0, 70.0, 140.0]; }
            let k = 0.35 + 0.9 * lit;
            image::Rgb([(c[0] * k).min(255.0) as u8, (c[1] * k).min(255.0) as u8, (c[2] * k).min(255.0) as u8])
        });
        if depth == 6 {
            let y = h / 2;
            let row: Vec<String> = (0..w).step_by(4).take(120).map(|x| format!("{}{:.0}", if m.ground[y * w + x] & G_ROCK != 0 { "R" } else { "" }, hf(x, y))).collect();
            println!("row {y}: {}", row.join(" "));
            img.save(format!("{out}/s{seed}-d{depth}-full.png")).unwrap();
        }
        let img = image::imageops::resize(&img, (w / 2) as u32, (h / 2) as u32, image::imageops::FilterType::Triangle);
        img.save(format!("{out}/s{seed}-d{depth}.png")).unwrap();
        let mut sl: Vec<f32> = Vec::new();
        for y in (1..h - 1).step_by(3) { for x in (1..w - 1).step_by(3) {
            if m.ground[y * w + x] & (G_ROCK | G_WET) != 0 { continue; }
            let dx = (hf(x + 1, y) - hf(x - 1, y)) / 2.0; let dy = (hf(x, y + 1) - hf(x, y - 1)) / 2.0;
            sl.push((dx * dx + dy * dy).sqrt());
        } }
        sl.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = |p: f32| sl[((sl.len() - 1) as f32 * p) as usize];
        println!("  slope p50 {:.3} p90 {:.3} p99 {:.3} max {:.3}", q(0.5), q(0.9), q(0.99), q(1.0));
        println!("depth {depth} {:?} {}x{} height {lo:.1}-{hi:.1} map cells, built in {dt:?}", levelgen::planet(seed, depth).biome, w, h);
    }
}
#[allow(dead_code)]
fn profile() {}
