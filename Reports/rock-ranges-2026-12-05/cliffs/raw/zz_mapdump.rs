//! Scratch (not committed): dump a planet's ground as a PPM.
use slime_mould::mould::levelgen::{build, check, doors, planet, ATTEMPTS};
use slime_mould::mould::map::{G_ROCK, G_WET, SCARP_FACE};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, d): (u64, u32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let out = &a[3];
    let p = planet(seed, d);
    let at = std::env::var("ATT").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| (0..ATTEMPTS).find(|&k| check(&p, &build(&p, k)).is_empty()).unwrap_or(0));
    let m = build(&p, at);
    let probs = check(&p, &m);
    eprintln!("seed {seed} depth {d} attempt {at} {}x{} problems {:?} nests {:?}", m.w, m.h, probs, m.items.moulds.iter().map(|q| (q.0 as i32, q.1 as i32)).collect::<Vec<_>>());
    let rock = (0..m.w * m.h).filter(|&i| m.ground[i] & G_ROCK != 0 && !m.scarp.get(i).is_some_and(|&v| v & SCARP_FACE != 0)).count();
    eprintln!("ROCK {seed} {d} {at} {rock}");
    if std::env::var("QUICK").is_ok() { return; }
    eprintln!("landing {:?} doors {:?}", m.items.landing, doors(&p, &m));
    let (w, h) = (m.w, m.h);
    let mut f = std::fs::File::create(out).unwrap();
    write!(f, "P6\n{w} {h}\n255\n").unwrap();
    let mut buf = Vec::with_capacity(w * h * 3);
    for i in 0..w * h {
        let g = m.ground[i];
        let face = m.scarp.get(i).is_some_and(|&v| v & SCARP_FACE != 0);
        let c: [u8; 3] = if face { [230, 200, 40] } else if g & G_ROCK != 0 {
            let l = m.crag.get(i).copied().unwrap_or(0);
            if l > 0 { let v = (40.0 + (l as f32 / 1000.0) * 6.0).min(200.0) as u8; [v, v, v] } else { [210, 50, 50] }
        } else if g & G_WET != 0 { [70, 110, 200] } else { [228, 222, 205] };
        buf.extend_from_slice(&c);
    }
    for k in &m.items.crystals { let (x, y) = (k.x as usize, k.y as usize); for dy in 0..5 { for dx in 0..5 { let (xx, yy) = (x + dx - 2, y + dy - 2); if xx < w && yy < h { let j = (yy * w + xx) * 3; buf[j..j + 3].copy_from_slice(&[0, 200, 220]); } } } }
    for q in &m.items.moulds { let (x, y) = (q.0 as usize, q.1 as usize); for dy in 0..9 { for dx in 0..9 { let (xx, yy) = (x + dx - 4, y + dy - 4); if xx < w && yy < h { let j = (yy * w + xx) * 3; buf[j..j + 3].copy_from_slice(&[240, 140, 0]); } } } }
    f.write_all(&buf).unwrap();
}
