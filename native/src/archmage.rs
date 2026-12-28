//! Archmage. Native orders start the casts. All transient state belongs to
//! this simulation (including focus changes and simultaneous hit receipts).
use super::{champions, has, mangtae::cc_immune, target, MOD};
use mod_api_stable::*;
#[cfg(feature = "archmage-trace")]
use std::sync::Mutex;
const HERO: &str = "original_archmage";
const MR: [&str; 6] = ["am_mr1", "am_mr2", "am_mr3", "am_mr4", "am_mr5", "am_mr6"];
// Minions share the same six resistance states, with a shorter overhead strip.
// Keep both key families under am_mr for death cleanup.
const MR_MINION: [&str; 6] = [
    "am_mr_lane1",
    "am_mr_lane2",
    "am_mr_lane3",
    "am_mr_lane4",
    "am_mr_lane5",
    "am_mr_lane6",
];
fn corrosion_marks(kind: EntityKindV1) -> Option<&'static [&'static str; 6]> {
    match kind {
        EntityKindV1::Minion => Some(&MR_MINION),
        EntityKindV1::Champion | EntityKindV1::Jungle | EntityKindV1::Summon => Some(&MR),
        _ => None,
    }
}
const ROOT: [&str; 3] = ["am_seal", "am_rear", "am_rings"];
#[cfg(feature = "archmage-trace")]
fn trace(s: &StableSim, msg: std::fmt::Arguments) {
    use std::io::Write;
    static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
    let Ok(mut f) = LOG.lock() else { return };
    if f.is_none() {
        *f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("archmage.log")
            .ok();
    }
    if let Some(f) = f.as_mut() {
        let _ = writeln!(
            f,
            "{} {} {} {}",
            s.sim_origin().map_or(0, |v| v.kind),
            s.seed(),
            s.tick(),
            msg
        );
    }
}
macro_rules! tr {($s:expr,$($arg:tt)*)=>{{
 #[cfg(feature="archmage-trace")] trace($s,format_args!($($arg)*));
}}}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cast {
    Basic,
    Q,
    W,
    R,
    Bolt,
    Pearl,
    Star,
}
use Cast::*;
pub fn register(m: &mut StableMod) {
    for (name, k) in [
        ("attack", Basic),
        ("skill", Q),
        ("skill2", W),
        ("ult", R),
        ("bolt", Bolt),
        ("pearl", Pearl),
        ("star", Star),
    ] {
        m.add_native_effect(format!("{MOD}:am_{name}"), k);
    }
    m.add_native_passive(format!("{MOD}:am_arcane"), Arcane::default());
}
fn amount(k: Cast, ad: usize, ap: usize) -> usize {
    match k {
        Basic | Bolt => ad,
        Q | Pearl => 30 + ap / 4,
        W => 70 + ap * 60 / 100,
        R | Star => 50 + ap * 40 / 100,
    }
}
fn live(e: &StableEntity) -> bool {
    e.is_alive() && e.hp().0 > 0
}
fn legal(s: &StableSim, o: usize, v: usize, k: Cast) -> bool {
    let (Some(a), Some(b)) = (s.get_entity(o), s.get_entity(v)) else {
        return false;
    };
    let reach = match k {
        Q => 65000,
        R => 70000,
        W | Basic => 60000,
        _ => 0,
    };
    let kind = match k {
        Basic | Bolt => true,
        Q | Pearl => !matches!(
            b.kind(),
            None | Some(EntityKindV1::Tower | EntityKindV1::Nexus)
        ),
        _ => b.is_champion(),
    };
    kind && a.team() != b.team()
        && live(&b)
        && b.is_targetable()
        && s.is_visible(a.team(), v)
        && (reach == 0 || s.distance_sq(o, v) <= ((reach + a.radius() + b.radius()) as u64).pow(2))
}
fn focus(s: &StableSim, o: usize, v: usize) -> Option<usize> {
    if legal(s, o, v, R) {
        Some(v)
    } else {
        champions(s)
            .filter(|&id| legal(s, o, id, R))
            .min_by_key(|&id| (s.distance_sq(o, id), id))
    }
}
fn replace(s: &mut StableSim, v: usize, b: BuffV1) {
    s.entity_remove_buff(v, b.name());
    s.add_buff(v, &b);
}
fn fx(s: &mut StableSim, o: usize, v: usize, k: &str) {
    if !s.play_view_effect(&format!("am_{k}"), o, &target(v), 0, 0, 0) {
        tr!(s, "fx_failed {k}")
    }
}
fn sound(s: &mut StableSim, o: usize, v: usize, k: &str, voice: bool) {
    let client = matches!(
        s.sim_origin()
            .and_then(|z| SimOriginKindV1::from_code(z.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    );
    let key = format!("am_gate_{k}");
    if has(s, o, &key) {
        return;
    }
    s.add_buff(o, &BuffV1::timed(&key, 12));
    if client && s.play_sfx(&format!("am_{k}"), o, &target(v)) {
        tr!(s, "sfx {o} {k}")
    }
    if !voice
        || has(s, o, "am_actor")
        || champions(s).any(|i| super::librarian::GATES.iter().any(|key| has(s, i, key)))
    {
        return;
    }
    s.add_buff(o, &BuffV1::timed("am_voice_lock", 90));
    s.add_buff(o, &BuffV1::timed("am_actor", 210));
    if client && s.play_sfx(&format!("am_voice_{k}"), o, &target(o)) {
        tr!(s, "voice {o} {k}")
    }
}
fn markers(s: &StableSim, id: usize, prefix: &str) -> Vec<String> {
    let Some(e) = s.get_entity(id) else {
        return vec![];
    };
    (0..e.buff_count())
        .filter_map(|i| e.buff_at(i))
        .filter(|b| b.name().starts_with(prefix))
        .map(|b| b.name().to_string())
        .collect()
}
fn values(key: &str) -> Option<(usize, usize)> {
    let mut a = key.split(':').skip(1);
    Some((a.next()?.parse().ok()?, a.next()?.parse().ok()?))
}
fn roots(e: &StableEntity) -> usize {
    (0..e.cc_count())
        .filter_map(|i| e.cc_at(i))
        .filter(|c| c.kind == CcKindV1::Bind.code())
        .map(|c| c.tick as usize)
        .max()
        .unwrap_or(0)
}
fn interrupted(e: &StableEntity) -> bool {
    (0..e.cc_count()).filter_map(|i| e.cc_at(i)).any(|c| {
        c.tick > 0
            && matches!(
                CcKindV1::from_code(c.kind),
                Some(
                    CcKindV1::Stun
                        | CcKindV1::Airborne
                        | CcKindV1::BlockSkill
                        | CcKindV1::Fear
                        | CcKindV1::Charm
                        | CcKindV1::Taunt
                        | CcKindV1::ForceMove
                )
            )
    })
}
fn bind(s: &mut StableSim, v: usize) {
    if s.get_entity(v).is_none_or(|e| !live(&e) || cc_immune(&e)) {
        tr!(s, "immune {v}");
        return;
    }
    s.apply_cc(v, &CcV1::of_kind(CcKindV1::Bind, 90));
    let n = s.get_entity(v).map_or(0, |e| roots(&e)).min(90);
    tr!(s, "bind {v} {n}");
    if n > 0 {
        for key in ROOT {
            replace(s, v, BuffV1::timed(key, n));
        }
    }
}
fn mark(s: &mut StableSim, v: usize) {
    // Store the count separately until this damage tick has finished. Every
    // simultaneous packet sees the same MR, even in a mirror match.
    let t = s.tick();
    let mut n = 1;
    for old in markers(s, v, "amc:") {
        if let Some((born, units)) = values(&old) {
            if born == t {
                n += units;
                s.entity_remove_buff(v, &old);
            }
        }
    }
    s.add_buff(v, &BuffV1::timed(&format!("amc:{t}:{n}"), 4));
}
fn apply_stacks(s: &mut StableSim, v: usize, count: usize) {
    let Some(e) = s.get_entity(v).filter(live) else {
        return;
    };
    let Some(marks) = e.kind().and_then(corrosion_marks) else {
        return;
    };
    let prev = marks
        .iter()
        .position(|key| has(s, v, key))
        .map_or(0, |i| i + 1);
    let n = (prev + count).min(6);
    if prev != 0 {
        s.entity_remove_buff(v, marks[prev - 1]);
    }
    s.add_buff(
        v,
        &BuffV1 {
            magic_resistance_mult: -5 * n as i32,
            ..BuffV1::timed(marks[n - 1], 360)
        },
    );
    tr!(
        s,
        "mr {v} {prev} {count} {n} {}",
        s.get_entity(v).unwrap().stat().magic_resistance
    );
}
fn contact(s: &mut StableSim, o: usize, v: usize, k: Cast) {
    if !legal(s, o, v, k) {
        tr!(s, "miss {o} {v} {k:?}");
        return;
    }
    let a = s.get_entity(o).unwrap().stat();
    let n = amount(k, a.attack, a.magic_power);
    let victim = s.get_entity(v).unwrap();
    let (_hp, _shield, _mr) = (
        victim.hp().0,
        victim.shield(),
        victim.stat().magic_resistance,
    );
    let basic = k == Bolt;
    let ok = s.deal_damage_typed(
        o,
        v,
        n,
        DamageTypeV1::Ap,
        if basic {
            AttackTypeV1::BaseAttack
        } else {
            AttackTypeV1::Skill
        },
    );
    tr!(
        s,
        "hit {o} {v} {k:?} {n} {ok} {_mr} {_hp} {_shield} {:?} {}",
        s.get_entity(v).map(|e| (e.hp().0, e.shield())),
        a.magic_power
    );
    if !ok || n == 0 {
        return;
    }
    if !basic {
        mark(s, v)
    }
    match k {
        W => bind(s, v),
        Bolt => fx(s, o, v, "spark"),
        Pearl => fx(s, o, v, "burst"),
        Star => fx(s, o, v, "flare"),
        _ => return,
    }
    if k != W {
        sound(
            s,
            o,
            v,
            match k {
                Bolt => "spark",
                Pearl => "burst",
                _ => "flare",
            },
            false,
        )
    }
}
fn fire(s: &mut StableSim, o: usize, v: usize, k: Cast, i: usize) {
    let Some(a) = s.get_entity(o).filter(live) else {
        return;
    };
    if !legal(s, o, v, k) {
        tr!(s, "skip {o} {v} {k:?} {i}");
        return;
    }
    let (p, team) = (a.pos(), a.team());
    let dest = s.get_entity(v).unwrap().pos();
    let left = dest.0 < p.0;
    let key = match k {
        Basic => "bolt",
        Q => "pearl",
        _ => "star",
    };
    let start = match k {
        Basic => 20,
        Q => [13, 19, 18, 14, 13, 18][i],
        _ => 0,
    };
    let dx = (dest.0.abs_diff(p.0) / 2).min(start * 1000);
    let from = if left {
        p.0.saturating_sub(dx)
    } else {
        p.0 + dx
    };
    let name = format!("am_{key}");
    let ok = s.spawn_projectile(
        &name,
        &format!("{MOD}:{name}"),
        &ProjectileSpawnV1 {
            caster_id: o,
            team,
            x: from,
            // At default zoom the native projectile layer starts around
            // torso height. Launch higher so the flight begins at the staff
            // or sphere. Never move the actor or change its reach.
            y: p.1.saturating_sub(if k == R { 45000 } else { 19000 }),
            radius: 3000,
            speed: 6000,
            target_id: v,
            attack_type: if k == Basic {
                AttackTypeV1::BaseAttack
            } else {
                AttackTypeV1::Skill
            }
            .code(),
            ..Default::default()
        },
    );
    tr!(
        s,
        "shot {o} {v} {k:?} {i} {ok} {} {} {} {}",
        p.0,
        p.1,
        dest.0,
        dest.1
    );
    if ok {
        if k == Q {
            fx(
                s,
                o,
                o,
                &format!("flash{}{i}", if left { "l" } else { "r" }),
            );
        }
        sound(s, o, o, key, false);
    }
}
impl StableEffectType for Cast {
    fn expected_damage(&self, st: &StatV1) -> (usize, usize) {
        (
            0,
            amount(*self, st.attack, st.magic_power)
                * match self {
                    Q => 6,
                    R => 10,
                    _ => 1,
                },
        )
    }
    fn expected_cc_time(&self) -> Option<usize> {
        (*self == W).then_some(90)
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, aim: InputTargetV1) {
        if aim.kind != InputTargetKindV1::Target.code() {
            return;
        }
        let v = aim.target_id;
        if matches!(self, Bolt | Pearl | Star) {
            return contact(s, o, v, *self);
        }
        let Some(_a) = s.get_entity(o).filter(live) else {
            return;
        };
        tr!(
            s,
            "cast {o} {v} {self:?} {} {} {} {} {} {}",
            _a.team(),
            _a.level(),
            _a.stat().magic_power,
            _a.pos().0,
            _a.pos().1,
            has(s, o, "am_orb")
        );
        let t = s.tick();
        match *self {
            Basic => fire(s, o, v, Basic, 0),
            Q => {
                if !s.get_entity(v).is_some_and(|e| live(&e)) {
                    return;
                }
                sound(s, o, o, "q", true);
                s.add_buff(o, &BuffV1::timed(&format!("amq:{t}:{v}"), 82));
                fire(s, o, v, Q, 0);
            }
            W => {
                if legal(s, o, v, W) {
                    sound(s, o, v, "w", true);
                    contact(s, o, v, W)
                }
            }
            R => {
                // Host consumed the action at invocation. A target can leave
                // during the wind-up. Spend that slot, not the entire orb.
                let first = focus(s, o, v);
                let v = first.unwrap_or(v);
                sound(s, o, o, "r", true);
                fx(s, o, o, "invoke");
                replace(s, o, BuffV1::timed("am_orb", 180));
                s.add_buff(o, &BuffV1::timed(&format!("amr:{t}:{v}"), 180));
                if first.is_some() {
                    fire(s, o, v, R, 0)
                } else {
                    tr!(s, "empty {o} 0")
                }
            }
            _ => {}
        }
    }
}
fn index(age: usize, q: bool) -> Option<usize> {
    let (step, count) = if q { (15, 6) } else { (18, 10) };
    (age > 0 && age % step == 0 && age / step < count).then_some(age / step)
}
fn advance(s: &mut StableSim, o: usize, key: &str) {
    let Some((born, v)) = values(key) else { return };
    let q = key.starts_with("amq:");
    let Some(e) = s.get_entity(o) else { return };
    let age = s.tick().saturating_sub(born);
    if !live(&e)
        || (q && (interrupted(&e) || s.get_entity(v).is_none_or(|b| !live(&b))))
        || (!q && !has(s, o, "am_orb"))
    {
        tr!(s, "cancel {o} {key} {age}");
        s.entity_remove_buff(o, key);
        return;
    }
    let Some(i) = index(age, q) else { return };
    if q {
        fire(s, o, v, Q, i)
    } else if let Some(id) = focus(s, o, v) {
        if id != v {
            s.entity_remove_buff(o, key);
            s.add_buff(o, &BuffV1::timed(&format!("amr:{born}:{id}"), 180 - age));
            tr!(s, "focus {o} {v} {id}")
        }
        fire(s, o, id, R, i);
    } else {
        tr!(s, "empty {o} {i}")
    }
}
pub(super) fn tick(s: &mut StableSim, ids: &[usize]) {
    #[cfg(feature = "archmage-trial")]
    trial::tick(s);
    if !champions(s).any(|id| s.get_entity(id).and_then(|e| e.name()).as_deref() == Some(HERO)) {
        return;
    }
    for &id in ids {
        let Some(e) = s.get_entity(id) else { continue };
        if e.buff_count() == 0 {
            continue;
        }
        let alive = live(&e);
        for m in markers(s, id, "am") {
            if !alive && (m.starts_with("am_mr") || m.starts_with("amc:") || m == "am_orb") {
                s.entity_remove_buff(id, &m);
            } else if m.starts_with("amc:") {
                if let Some((t, n)) = values(&m) {
                    if s.tick() > t {
                        s.entity_remove_buff(id, &m);
                        apply_stacks(s, id, n)
                    }
                }
            } else if m.starts_with("amq:") || m.starts_with("amr:") {
                advance(s, id, &m)
            } else if m == "am_rings" && (!alive || s.get_entity(id).is_none_or(|x| roots(&x) == 0))
            {
                for k in ROOT {
                    s.entity_remove_buff(id, k);
                }
            }
        }
    }
}
#[derive(Default, Clone)]
struct Arcane(Option<usize>);
impl StablePassive for Arcane {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, _: usize, o: usize) {
        self.0 = Some(o);
        tr!(s, "spawn {o}");
        for k in MR.into_iter().chain(ROOT).chain(["am_orb"]) {
            s.entity_remove_buff(o, k);
        }
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(o) = self.0.take() {
            tr!(s, "death {o}");
            sound(s, o, o, "death", false);
            for m in markers(s, o, "am") {
                if m.starts_with("amq:") || m.starts_with("amr:") || m == "am_orb" {
                    s.entity_remove_buff(o, &m);
                }
            }
        }
    }
    #[cfg(feature = "archmage-trace")]
    fn on_update(&mut self, s: &mut StableSim, _: u64, p: usize, o: usize) {
        if s.tick() % 15 == 0 {
            if let Some(a) = s.get_entity(o) {
                tr!(
                    s,
                    "state {o} {} {} {} {} {} {} {} {:?} {:?}",
                    a.team(),
                    a.level(),
                    a.pos().0,
                    a.pos().1,
                    a.hp().0,
                    a.stat().magic_power,
                    has(s, o, "am_orb"),
                    s.get_player(p).and_then(|z| z.lane()),
                    s.get_player(p).and_then(|z| z.cooldowns())
                )
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corrosion_display_by_target() {
        use EntityKindV1::*;
        for k in [Champion, Jungle, Summon] {
            assert_eq!(corrosion_marks(k), Some(&MR));
        }
        assert_eq!(corrosion_marks(Minion), Some(&MR_MINION));
        for k in [Tower, Nexus, Epic, Serpen] {
            assert!(corrosion_marks(k).is_none());
        }
        let keys: std::collections::BTreeSet<_> = MR.into_iter().chain(MR_MINION).collect();
        assert_eq!(keys.len(), 12);
        assert!(keys.iter().all(|k| k.starts_with("am_mr")));
    }
    #[test]
    fn six_and_ten() {
        for (q, step, count) in [(true, 15, 6), (false, 18, 10)] {
            let shots: Vec<_> = (0..=200)
                .filter_map(|t| index(t, q).map(|i| (t, i)))
                .collect();
            assert_eq!(shots, (1..count).map(|i| (i * step, i)).collect::<Vec<_>>());
        }
    }
    #[test]
    fn scaling() {
        assert_eq!(
            [Bolt, Pearl, W, Star].map(|k| amount(k, 80, 100)),
            [80, 55, 130, 90]
        );
        assert_eq!(amount(Pearl, 0, 70) * 6, 282);
    }
    #[test]
    fn channel_keys() {
        assert_eq!(values("amr:100:39"), Some((100, 39)));
        assert_eq!(values("amq:x"), None);
    }
}

#[cfg(feature = "archmage-trial")]
mod trial;
