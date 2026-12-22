//! What a run's shops offer, by how many bullet cards the run owns. Copy to
//! `examples/` to run it; `NOHARD=1` takes the planet that is not Hard where
//! the route forks. Prints counts over 3,000 run seeds.
use slime_mould::mould::rounds::{Card, Kind};
use slime_mould::mould::run::{family, Pick, Run};
use std::collections::BTreeMap;
fn main() {
    let n = 3000u64;
    // policy: 1 = like Scott (one bullet, buys flight cards), 2 = buys two bullets asap
    for policy in [1usize, 2] {
        // per step: shops, with any rule card, any carrier eligible
        let mut rule = BTreeMap::<u32, u32>::new();
        let mut fam = BTreeMap::<(u32, String), u32>::new();
        let mut names = BTreeMap::<(u32, String), u32>::new();
        let mut ever = BTreeMap::<u32, u32>::new();
        let mut rd = BTreeMap::<u32, u32>::new();
        let mut ever_ctl = BTreeMap::<u32, u32>::new();
        let mut hard = 0u32;
        for seed in 1..=n {
            let mut r = Run::new(seed * 7919);
            r.restock();
            let (mut seen, mut ctl) = (false, false);
            for step in 2..=12u32 {
                r.won(2);
                if r.over { break; }
                if r.choosing() {
                    // the Fair way where there is one, as the bot's Fair runs
                    let c = r.choices();
                    let k = if std::env::var("NOHARD").is_ok() { c.iter().find(|n| n.pip != slime_mould::mould::route::Pip::Hard).unwrap_or(&c[0]).k } else { c[(seed as usize + step as usize) % c.len()].k };
                    r.choose(k, false);
                }
                r.points = 100_000;
                if r.pip() == slime_mould::mould::route::Pip::Hard { hard += 1; }
                *rd.entry(step).or_default() += r.roll_depth();
                let offers = r.offers.clone();
                let hardnow = r.pip() == slime_mould::mould::route::Pip::Hard; let own_now = r.all_cards().iter().filter(|c| c.kind() == Kind::Payload).count(); let has_rule = offers.iter().any(|&c| family(c) == "rule");
                *rule.entry(step).or_default() += has_rule as u32;
                seen |= has_rule; if has_rule { *names.entry((900 + if hardnow {1} else {0} + 10 * own_now.min(2) as u32, "rule".into())).or_default() += 1; } *names.entry((800 + if hardnow {1} else {0} + 10 * own_now.min(2) as u32, "shops".into())).or_default() += 1;
                *ever.entry(step).or_default() += seen as u32;
                let is_ctl = |c: &Card| matches!(c, Card::Heave | Card::Pull | Card::Mist | Card::Bait | Card::Smother) || matches!(c, Card::Ammo(a) if matches!(a.shell.key(), "gas" | "bomb" | "blind" | "sour" | "spin" | "still" | "provoke" | "flare" | "dart"));
                ctl |= offers.iter().any(is_ctl);
                *ever_ctl.entry(step).or_default() += ctl as u32;
                for f in ["flight", "trail", "shape", "force", "rule"] {
                    *fam.entry((step, f.into())).or_default() += offers.iter().any(|&c| c.kind() != Kind::Payload && family(c) == f) as u32;
                }
                for c in &offers {
                    let k = match c { Card::Ammo(a) => format!("bullet:{}", a.shell.key()), c => c.name().into() };
                    *names.entry((step, k)).or_default() += 1;
                }
                // buy
                let own_b = r.all_cards().iter().filter(|c| c.kind() == Kind::Payload).count();
                if own_b < policy {
                    if let Some(i) = r.offers.iter().position(|c| c.kind() == Kind::Payload) { r.pick(Pick::Offer(i)); }
                }
                let own_b = r.all_cards().iter().filter(|c| c.kind() == Kind::Payload).count();
                if own_b < policy {
                    if let Some(i) = r.offers.iter().position(|c| c.kind() == Kind::Payload) { r.pick(Pick::Offer(i)); }
                }
                for want in [Card::Range, Card::Rate, Card::Split, Card::Pierce, Card::Seek] {
                    if let Some(i) = r.offers.iter().position(|&c| c == want) { if !r.all_cards().contains(&want) { r.pick(Pick::Offer(i)); } }
                }
            }
        }
        println!("policy: owns at most {policy} bullet(s); hard steps {hard}");
        for (s, k) in &rule {
            let f = |x: &str| 100.0 * *fam.get(&(*s, x.to_string())).unwrap_or(&0) as f32 / n as f32;
            println!("step {s}: roll_depth {:.1} | trigger/expire/multicast on offer {:.1}% , ever so far {:.1}% | control ever {:.1}% | flight {:.0} trail {:.0} shape {:.0} force {:.0}", rd[s] as f32 / n as f32, 100.0 * *k as f32 / n as f32, 100.0 * ever[s] as f32 / n as f32, 100.0 * ever_ctl[s] as f32 / n as f32, f("flight"), f("trail"), f("shape"), f("force"));
        }
        for own in 0..3u32 { for h in 0..2u32 { let a = *names.get(&(900 + h + 10*own, "rule".to_string())).unwrap_or(&0); let b = *names.get(&(800 + h + 10*own, "shops".to_string())).unwrap_or(&0); println!("owned bullets {own} hard {h}: {a}/{b}"); } }
        for s in [2u32, 5] {
            let mut v: Vec<_> = names.iter().filter(|(k, _)| k.0 == s).map(|(k, v)| (*v, k.1.clone())).collect();
            v.sort_by(|a, b| b.0.cmp(&a.0));
            println!(" step {s}: {}", v.iter().map(|(c, k)| format!("{k} {:.0}%", 100.0 * *c as f32 / n as f32)).collect::<Vec<_>>().join(", "));
        }
    }
}
