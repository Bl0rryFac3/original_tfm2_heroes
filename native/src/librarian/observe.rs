//! Read-only. Never call the action handlers from here.
use super::*;
pub(super) fn sample(s: &StableSim) {
    let t = s.tick();
    if t % 30 != 0 {
        return;
    }
    for j in 0..s.player_count() {
        let Some(p) = s.player_at(j) else { continue };
        if t % 60 == 0 {
            if let Some(data) = p.statistics_json("") {
                let d: serde_json::Value = serde_json::from_str(&data).unwrap_or_default();
                let mut values = String::new();
                for key in [
                    "kill",
                    "death",
                    "assist",
                    "cs",
                    "cs_jungle",
                    "deal",
                    "tank",
                    "obj_deal",
                    "tower_deal",
                    "serpen_secure",
                    "epic_secure",
                    "cc_time",
                    "deal_ap",
                    "heal",
                    "level",
                    "gold",
                ] {
                    values.push_str(&format!(" {}", d[key]));
                }
                tr!(s, "score {j} {}{values}", p.team());
            }
        }
        let Some(e) = p.champion() else { continue };
        let name = e.name().unwrap_or_default();
        if t == 120 {
            tr!(s, "line {} {} {:?} {name}", p.team(), e.id(), p.lane())
        }
        if name != HERO && p.lane() != Some(LaneV1::Jungle) {
            continue;
        }
        if t <= 9000 {
            let close = champions(s)
                .filter_map(|v| s.get_entity(v))
                .filter(|v| enemy(v, e.team()) && near(e.pos(), v.pos(), 110000))
                .map(|v| v.id())
                .collect::<Vec<_>>();
            if !close.is_empty() {
                tr!(s, "nearby {} {} {close:?}", p.team(), e.id());
            }
        }
        let (x, y) = e.pos();
        let (ba, q, w, r) = p.cooldowns().unwrap_or_default();
        let mut ready = [0; 4];
        for v in ids(s) {
            let Some(b) = s
                .get_entity(v)
                .filter(|b| enemy(b, e.team()) && s.is_visible(e.team(), v))
            else {
                continue;
            };
            for (i, (c, cd, level, d)) in [
                (Cast::Swipe, ba, 1, 25000),
                (Cast::Slam, q, 1, 28000),
                (Cast::Shelf, w, 3, 46000),
                (Cast::Cart, r, 5, 96000),
            ]
            .into_iter()
            .enumerate()
            {
                if cd == 0
                    && e.level() >= level
                    && eligible(b.kind(), c)
                    && near(e.pos(), b.pos(), d + (e.radius() + b.radius()) as u64)
                {
                    ready[i] = 1
                }
            }
        }
        tr!(s,"sample {} {} {:?} {name} {} {} {} {x} {y} {} {} {} {} {} {} {} {} {} {ba} {q} {w} {r} {}{}{}{} {}",p.team(),e.id(),p.lane(),e.level(),e.hp().0,e.hp().1,p.cs(),p.kills(),p.deaths(),p.assists(),p.gold(),e.stat().attack,e.stat().magic_power,e.attack_interval(),e.stat().move_speed,ready[0],ready[1],ready[2],ready[3],p.item_keys().join("+"));
    }
}
