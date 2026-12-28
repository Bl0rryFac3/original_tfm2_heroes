//! Ace. All orders belong to the host. No wall clock or external state drives play.
use super::{champions, has, target, MOD};
use mod_api_stable::*;

const Q: &str = "ac_speed";
const W: &str = "ac_seams";
const R: &str = "ac_field";
const SLOW: &str = "ac_slow";

#[cfg(feature = "ace-trace")]
static LOG: std::sync::Mutex<()> = std::sync::Mutex::new(());
macro_rules! tr { ($s:expr,$($arg:tt)*)=>{ #[cfg(feature="ace-trace")] {
use std::io::Write;
let _lock=LOG.lock();
if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open("ace.log"){
let _=writeln!(f,"{} {} {} {} {}",$s.sim_origin().map_or(0,|o|o.kind),$s.seed(),$s.tick(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),format_args!($($arg)*));}
} } }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cast {
    Pitch,
    Hit,
    Play,
    Three,
    Perfect,
    Extra(bool),
}
pub fn register(m: &mut StableMod) {
    for (n, c) in [
        ("pitch", Cast::Pitch),
        ("contact", Cast::Hit),
        ("play", Cast::Play),
        ("three", Cast::Three),
        ("perfect", Cast::Perfect),
        ("extra", Cast::Extra(false)),
        ("extra_r", Cast::Extra(true)),
    ] {
        m.add_native_effect(format!("{MOD}:ac_{n}"), c);
    }
    m.add_native_passive(format!("{MOD}:ac_windup"), Windup::default());
}
fn fx(s: &mut StableSim, o: usize, v: usize, name: &str) {
    s.play_view_effect(name, o, &target(v), 0, 0, 0);
}
fn replace(s: &mut StableSim, o: usize, b: BuffV1) {
    s.entity_remove_buff(o, b.name());
    s.add_buff(o, &b);
}
fn sound(s: &mut StableSim, o: usize, v: usize, k: &str, line: bool) {
    if !matches!(
        s.sim_origin()
            .and_then(|x| SimOriginKindV1::from_code(x.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientReplay
                | SimOriginKindV1::ClientSpectate
        )
    ) {
        return;
    }
    let lock = format!("ac_gate_{k}");
    if has(s, o, &lock) {
        return;
    }
    if s.play_sfx(&format!("ac_{k}"), o, &target(v)) {
        s.add_buff(o, &BuffV1::timed(&lock, if k == "pop" { 5 } else { 12 }));
        tr!(s, "sfx {o} {k}");
    }
    if !line
        || has(s, o, "ac_actor")
        || (k == "pitch" && has(s, o, "ac_basic"))
        || champions(s).any(|i| {
            [
                "mg_voice_lock",
                "mt_voice_lock",
                "bm_voice_lock",
                "ac_voice_lock",
                "se_voice_lock",
                "bk_voice_lock",
                "lb_voice_lock",
                "am_voice_lock",
                "xe_voice_lock",
            ]
            .iter()
            .any(|n| has(s, i, n))
        })
    {
        return;
    }
    if s.play_sfx(&format!("ac_voice_{k}"), o, &target(o)) {
        s.add_buff(o, &BuffV1::timed("ac_voice_lock", 90));
        s.add_buff(o, &BuffV1::timed("ac_actor", 240));
        if k == "pitch" {
            s.add_buff(o, &BuffV1::timed("ac_basic", 600));
        }
        tr!(s, "line {o} {k}");
    }
}
fn packet(ad: usize, q: bool, r: bool, extra: bool) -> usize {
    let factor = if extra {
        if r {
            17689
        } else {
            13300
        }
    } else if !q {
        10000
    } else if r {
        13192
    } else {
        12400
    };
    (ad * factor + 5000) / 10000
}
fn shoot(
    s: &mut StableSim,
    o: usize,
    v: usize,
    pos: (u64, u64),
    team: usize,
    kind: &str,
    effect: &str,
    primary: bool,
) -> bool {
    s.spawn_projectile(
        kind,
        effect,
        &ProjectileSpawnV1 {
            caster_id: o,
            team,
            x: pos.0,
            y: pos.1,
            radius: 3000,
            speed: 6000,
            target_id: v,
            attack_type: if primary {
                AttackTypeV1::BaseAttack
            } else {
                AttackTypeV1::Skill
            }
            .code(),
            ..Default::default()
        },
    )
}
fn choose(mut choices: Vec<(u64, usize)>) -> Vec<(u64, usize)> {
    choices.retain(|(d, _)| *d <= 30_000u64.pow(2));
    choices.sort_unstable();
    choices.truncate(2);
    choices
}
fn split_targets(s: &StableSim, team: usize, v: usize) -> Vec<(u64, usize)> {
    choose(
        champions(s)
            .filter_map(|id| {
                let e = s.get_entity(id)?;
                (id != v
                    && e.team() != team
                    && e.is_alive()
                    && e.is_targetable()
                    && s.is_visible(team, id))
                .then(|| (s.distance_sq(v, id), id))
            })
            .collect(),
    )
}
fn contact(s: &mut StableSim, o: usize, v: usize, extra: Option<bool>) {
    let Some(a) = s.get_entity(o) else { return };
    let Some(e) = s.get_entity(v) else { return };
    let team = a.team();
    if team == e.team() || !e.is_alive() || !e.is_targetable() {
        return;
    }
    let (ch, tower, at, ad) = (e.is_champion(), e.is_tower(), e.pos(), a.stat().attack);
    if extra.is_some() && (!ch || !s.is_visible(team, v)) {
        return;
    }
    let r = extra.unwrap_or_else(|| has(s, o, R));
    let q = !tower && has(s, o, Q);
    let split = ch && extra.is_none() && has(s, o, W);
    let hits = if split {
        split_targets(s, team, v)
    } else {
        Vec::new()
    };
    let raw = packet(ad, q, r, extra.is_some());
    let ty = if extra.is_some() {
        AttackTypeV1::Skill
    } else {
        AttackTypeV1::BaseAttack
    };
    tr!(
        s,
        "hit {o} {v} {raw} {ad} {} {} {} {} {} {} {} {} {} {}",
        extra.is_some() as u8,
        q as u8,
        split as u8,
        r as u8,
        ch as u8,
        tower as u8,
        hits.len(),
        e.hp().0,
        e.stat().defence,
        e.shield()
    );
    if !s.deal_damage_typed(o, v, raw, DamageTypeV1::Ad, ty) {
        return;
    }
    let power = extra.is_none() && q;
    fx(s, o, v, if power { "ac_power" } else { "ac_impact" });
    if extra.is_none() {
        sound(s, o, v, if power { "power" } else { "pop" }, false);
    }
    if !hits.is_empty() {
        sound(s, o, v, "split", false);
    }
    for (_, i) in hits {
        let Some(z) = s.get_entity(i) else { continue };
        if !z.is_targetable() || !z.is_alive() {
            continue;
        }
        let key = if z.pos().1 < at.1 { "ac_up" } else { "ac_down" };
        let ok = shoot(
            s,
            o,
            i,
            at,
            team,
            key,
            if r {
                "original_tfm2_heroes:ac_extra_r"
            } else {
                "original_tfm2_heroes:ac_extra"
            },
            false,
        );
        tr!(s, "branch {o} {v} {i} {ok}");
        if !ok {
            contact(s, o, i, Some(r));
        }
    }
}
fn remaining(s: &StableSim, o: usize, k: &str) -> usize {
    let Some(e) = s.get_entity(o) else { return 0 };
    (0..e.buff_count())
        .filter_map(|i| e.buff_at(i))
        .find(|b| b.name() == k)
        .map_or(0, |b| b.duration_tick)
}
// Keep the +5 on the native expiry clock. Explicit removal of a permanent
// modifier can leave its cached speed until a different buff changes.
fn pace(s: &mut StableSim, o: usize) {
    let ticks = remaining(s, o, Q).min(remaining(s, o, R));
    if ticks > 0 && !has(s, o, "ac_boost") {
        s.add_buff(
            o,
            &BuffV1 {
                move_speed_mult: 5,
                ..BuffV1::timed("ac_boost", ticks)
            },
        );
    } else if ticks == 0 && has(s, o, "ac_boost") {
        // Early cancellation, including effects stripped outside our callback.
        s.entity_remove_buff(o, "ac_boost");
        s.add_buff(o, &BuffV1::timed("ac_refresh", 1));
    }
}
impl StableEffectType for Cast {
    fn expected_damage(&self, st: &StatV1) -> (usize, usize) {
        if *self == Self::Pitch {
            (st.attack, 0)
        } else {
            (0, 0)
        }
    }
    fn expected_heal(&self, _: &StatV1) -> usize {
        if *self == Self::Three {
            150
        } else {
            0
        }
    }
    fn on_caster(&self) -> bool {
        matches!(self, Self::Three | Self::Play | Self::Perfect)
    }
    fn expected_buff(&self, _: &StatV1) -> Option<BuffV1> {
        match self {
            Self::Play => Some(BuffV1 {
                move_speed_mult: 15,
                ..BuffV1::timed(Q, 180)
            }),
            Self::Three => Some(BuffV1::timed(W, 360)),
            Self::Perfect => Some(BuffV1::timed(R, 360)),
            _ => None,
        }
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, aim: InputTargetV1) {
        let v = aim.target_id;
        match self {
            Self::Hit => return contact(s, o, v, None),
            Self::Extra(r) => return contact(s, o, v, Some(*r)),
            _ => {}
        }
        let Some(a) = s.get_entity(o) else { return };
        if !a.is_alive() {
            return;
        }
        let (team, st, pos) = (a.team(), a.stat(), a.pos());
        if *self == Self::Pitch {
            let Some(e) = s.get_entity(v) else { return };
            if aim.kind != InputTargetKindV1::Target.code()
                || e.team() == team
                || !e.is_alive()
                || !e.is_targetable()
            {
                return;
            }
            let dest = e.pos();
            let dx = dest.0 as f64 - pos.0 as f64;
            let dy = dest.1 as f64 - pos.1 as f64;
            let f = 6500.0 / dx.hypot(dy).max(13000.);
            let from = (
                (pos.0 as f64 + dx * f) as u64,
                (pos.1 as f64 + dy * f) as u64,
            );
            let ok = shoot(
                s,
                o,
                v,
                from,
                team,
                "ac_ball",
                "original_tfm2_heroes:ac_contact",
                true,
            );
            tr!(s, "pitch {o} {v} {ok} {} {}", st.attack, team);
            if ok {
                sound(s, o, o, "pitch", true);
            }
            return;
        }
        let r = has(s, o, R);
        tr!(
            s,
            "cast {o} {:?} {} {} {} {} {} {:?}",
            self,
            a.hp().0,
            a.hp().1,
            team,
            a.level(),
            r as u8,
            a.cooldown(match self {
                Self::Play => SkillSlotV1::Skill,
                Self::Three => SkillSlotV1::Skill2,
                _ => SkillSlotV1::Ult,
            })
            .map(|c| (c.remaining, c.cooltime))
        );
        if let Some(b) = self.expected_buff(&st) {
            replace(s, o, b);
        }
        match self {
            Self::Play => {
                pace(s, o);
                fx(s, o, o, "ac_step");
                sound(s, o, o, "play", true);
            }
            Self::Three => {
                s.heal(o, o, if r { 200 } else { 150 });
                fx(s, o, o, "ac_heal");
                sound(s, o, o, "three", true);
            }
            Self::Perfect => {
                pace(s, o);
                fx(s, o, o, "ac_plant");
                fx(s, o, o, "ac_open");
                sound(s, o, o, "perfect", true);
            }
            _ => {}
        }
    }
}
// The engine scoreboard is monotonic per match. It already reconciles delayed assists
// and respawns. Never increment a second time in kill or assist callbacks.
#[derive(Clone, Default)]
struct Windup {
    earned: usize,
    active: usize,
    boosted: bool,
    owner: Option<usize>,
    next: usize,
}
fn bonus(n: usize, r: bool) -> i32 {
    ((n.min(9) * 3 * if r { 133 } else { 100 } + 50) / 100) as i32
}
fn progress(earned: usize, display: usize, score: usize, r: bool) -> (usize, usize) {
    let earned = earned.max(score).min(27);
    (earned, if r { display } else { earned })
}
fn aura(s: &mut StableSim, o: usize) {
    let Some(a) = s.get_entity(o) else { return };
    let team = a.team();
    let ids: Vec<_> = champions(s)
        .filter(|&v| {
            s.get_entity(v).is_some_and(|e| {
                e.team() != team
                    && e.is_alive()
                    && e.is_targetable()
                    && s.is_visible(team, v)
                    && s.distance_sq(o, v) <= 50_000u64.pow(2)
                    && !(0..e.buff_count()).any(|i| e.buff_at(i).is_some_and(|b| b.cc_immune))
            })
        })
        .collect();
    tr!(s, "field {o} {:?}", ids);
    let slow_ticks = remaining(s, o, R).clamp(1, 6);
    for v in ids {
        replace(
            s,
            v,
            BuffV1 {
                move_speed_mult: -18,
                ..BuffV1::timed(SLOW, slow_ticks)
            },
        );
    }
}
impl Windup {
    fn sync(&mut self, s: &mut StableSim, p: usize, o: usize, fresh: bool) {
        let score = s
            .get_player(p)
            .map_or(self.earned, |p| p.kills() + p.assists());
        let r = has(s, o, R);
        let old = self.active;
        (self.earned, self.active) = progress(self.earned, self.active, score, r);
        if fresh || old != self.active || self.boosted != r {
            let n = self.active / 3;
            let stat = bonus(n, r);
            let k = format!("ac_stack_{n}");
            s.entity_remove_buff(o, &format!("ac_stack_{}", old / 3));
            s.entity_remove_buff(o, &format!("ac_part_{}", old % 3));
            replace(
                s,
                o,
                BuffV1 {
                    attack_mult: stat,
                    attack_speed_mult: stat,
                    ..BuffV1::named(&k)
                },
            );
            if n < 9 {
                s.add_buff(o, &BuffV1::named(&format!("ac_part_{}", self.active % 3)));
            }
            if !fresh && n > old / 3 {
                fx(s, o, o, "ac_gain");
                sound(s, o, o, "gain", false);
            }
            tr!(
                s,
                "wind {o} {p} {score} {} {n} {stat} {}",
                self.active,
                r as u8
            );
            if r && !self.boosted {
                self.next = s.tick();
            }
            self.boosted = r;
        }
        pace(s, o);
        if r && s.tick() >= self.next {
            aura(s, o);
            self.next = s.tick() + 6;
        }
    }
}
impl StablePassive for Windup {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, p: usize, o: usize) {
        self.owner = Some(o);
        self.sync(s, p, o, true);
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, p: usize, o: usize) {
        if !s.get_entity(o).is_some_and(|a| a.is_alive()) {
            return;
        }
        self.sync(s, p, o, false);
        #[cfg(feature = "ace-trace")]
        if s.tick() % 15 == 0 {
            let a = s.get_entity(o).unwrap();
            let st = a.stat();
            tr!(
                s,
                "stat {o} {} {} {} {} {} {} {} {} {} {} {} {}",
                a.team(),
                a.level(),
                a.hp().0,
                a.hp().1,
                st.attack,
                a.attack_interval(),
                st.move_speed,
                self.earned,
                self.active,
                has(s, o, Q) as u8,
                has(s, o, W) as u8,
                has(s, o, R) as u8
            );
        }
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(o) = self.owner.take() {
            for k in [Q, W, R, "ac_boost"] {
                s.entity_remove_buff(o, k);
            }
            tr!(s, "dead {o}");
        }
        self.boosted = false;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thresholds() {
        for i in 0usize..=30 {
            let a = progress(i.saturating_sub(1), 0, i, false);
            assert_eq!(a.1, i.min(27));
            assert_eq!(progress(a.0, a.1, i, false), a);
        }
        assert_eq!(progress(2, 2, 4, true), (4, 2));
        assert_eq!(progress(4, 2, 4, false), (4, 4));
        assert_eq!(progress(27, 26, 28, false), (27, 27));
    }
    #[test]
    fn packets() {
        assert_eq!(packet(265, true, false, false), 329);
        assert_eq!(packet(265, true, false, true), 352);
        assert_eq!(packet(360, true, true, false), 475);
        assert_eq!(packet(360, true, true, true), 637);
        assert_eq!(packet(360, false, false, false), 360);
    }
    #[test]
    fn amplification() {
        assert_eq!(bonus(9, false), 27);
        assert_eq!(bonus(9, true), 36);
        assert_eq!(bonus(3, true), 12);
        assert_eq!(bonus(0, true), 0);
    }
    #[test]
    fn geometry() {
        assert_eq!(
            choose(vec![
                (30001u64.pow(2), 1),
                (30000u64.pow(2), 9),
                (29999u64.pow(2), 7),
                (30000u64.pow(2), 6)
            ]),
            vec![(29999u64.pow(2), 7), (30000u64.pow(2), 6)]
        );
        assert!(choose(vec![]).is_empty());
    }
}
