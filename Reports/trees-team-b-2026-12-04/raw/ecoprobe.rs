//! Dev probe (trees team B): counts and a map picture of a planet's trees.
use slime_mould::mould::levelgen;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).cloned().unwrap_or("/tmp/tb/eco".into());
    let depths: Vec<u32> = args.get(2).map(|s| s.split(',').map(|v| v.parse().unwrap()).collect()).unwrap_or((1..=8).collect());
    let seed: u64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(1);
    std::fs::create_dir_all(&out).unwrap();
    for d in depths {
        let t0 = std::time::Instant::now();
        let m = levelgen::level(seed, d);
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        let (w, h) = (m.w, m.h);
        let mut img = image::RgbImage::new(w as u32, h as u32);
        for y in 0..h {
            for x in 0..w {
                let g = m.ground[y * w + x];
                let b = m.plants[y * w + x];
                let (k, dd) = slime_mould::mould::plants::unpack(b);
                let mut c = [70u8, 58, 44];
                if g & 0x08 != 0 { c = [90, 90, 95]; } else if g & 1 != 0 { c = [30, 50, 90]; } else if b != 0 {
                    let kc = match k { 0 => [80, 120, 60], 1 => [30, 80, 40], 2 => [120, 130, 70], _ => [130, 110, 60] };
                    for i in 0..3 { c[i] = (c[i] as f32 + (kc[i] as f32 - c[i] as f32) * dd) as u8; }
                }
                img.put_pixel(x as u32, y as u32, image::Rgb(c));
            }
        }
        let mut rs: Vec<f32> = m.items.trees.iter().filter(|t| t.form == 0 || t.form == 1 || t.form == 3 || t.form == 7).map(|t| t.r).collect();
        rs.sort_by(|a, b| a.total_cmp(b));
        if !rs.is_empty() { let q = |f: f32| rs[((rs.len() - 1) as f32 * f) as usize]; eprintln!("  late-kind radius q10 {:.1} q50 {:.1} q90 {:.1} max {:.1}", q(0.1), q(0.5), q(0.9), q(1.0)); }
        let mut forms = [0u32; 16];
        for t in &m.items.trees {
            forms[t.form as usize] += 1;
            let col = match t.form { 0 => [20, 140, 20], 1 => [10, 80, 60], 2 => [100, 170, 60], 3 => [0, 100, 0], 4 => [160, 150, 40], 5 => [200, 200, 200], 8 => [200, 230, 120], 9 => [60, 200, 100], 10 => [40, 60, 20], 11 => [0, 50, 30], _ => [180, 60, 160] };
            let r = t.r;
            for yy in (t.y - r).max(0.0) as usize..((t.y + r) as usize).min(h) {
                for xx in (t.x - r).max(0.0) as usize..((t.x + r) as usize).min(w) {
                    let dx = xx as f32 + 0.5 - t.x; let dy = yy as f32 + 0.5 - t.y;
                    if dx * dx + dy * dy < r * r { img.put_pixel(xx as u32, yy as u32, image::Rgb(col)); }
                }
            }
        }
        println!("planet {d} seed {seed}: {ms:.0} ms {}x{} {} trees forms {:?}", w, h, m.items.trees.len(), forms);
        img.save(format!("{out}/p{d}-s{seed}.png")).unwrap();
    }
}
