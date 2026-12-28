//! Gravity Mage. The simulation owns every pending cast, shot and field.
use super::mangtae::{cc_immune, distance};
use super::{champions, has, point, target, Point, MAPS, MOD};
use mod_api_stable::*;
#[cfg(feature = "gravity-trace")]
fn trace(s: &StableSim, msg: std::fmt::Arguments) {
    use std::io::Write;
    static LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
    if let Ok(mut guard) = LOG.lock() {
        if guard.is_none() {
            *guard = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open("gravity.log")
                .ok();
        }
        if let Some(f) = guard.as_mut() {
            let _ = writeln!(
                f,
                "{} {} {} {} {}",
                s.sim_origin().map_or(0, |v| v.kind),
                s.seed(),
                s.tick(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis(),
                msg
            );
        }
    }
}
macro_rules! tr {($s:expr,$($arg:tt)*)=>{{#[cfg(feature="gravity-trace")]trace($s,format_args!($($arg)*));}}}
mod pull;
fn live(e: &StableEntity) -> bool {
    e.is_alive() && e.hp().0 > 0
}
fn enemy(s: &StableSim, t: usize, e: &StableEntity) -> bool {
    live(e) && e.team() != t && e.is_targetable() && s.is_visible(t, e.id())
}
fn cc(e: &StableEntity, kind: CcKindV1) -> bool {
    (0..e.cc_count())
        .filter_map(|i| e.cc_at(i))
        .any(|v| v.kind == kind.code() && v.tick > 0)
}
fn fx(s: &mut StableSim, o: usize, k: &str, p: InputTargetV1) {
    if !s.play_view_effect(&format!("gm_{k}"), o, &p, 0, 0, 0) {
        tr!(s, "fx_failed {k}")
    }
}
fn audio(s: &mut StableSim, o: usize, k: &str) {
    // Deathmatch in 0.8.0 has no towers and reports an unknown origin.
    // Enqueue through the game's own simulation-local event stream only.
    let origin = s
        .sim_origin()
        .and_then(|v| SimOriginKindV1::from_code(v.kind));
    if matches!(
        origin,
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    ) || (matches!(origin, None | Some(SimOriginKindV1::Unknown)) && s.tower_count() == 0)
    {
        let _ok = s.play_sfx(&format!("gm_{k}"), o, &target(o));
        tr!(s, "audio {o} {k} {_ok}");
    }
}
fn interrupted(e: &StableEntity) -> bool {
    if !cfg!(feature = "gravity-trial") && cc(e, CcKindV1::BlockSkill) {
        return true;
    }
    (0..e.cc_count()).filter_map(|i| e.cc_at(i)).any(|c| {
        c.tick > 0
            && matches!(
                CcKindV1::from_code(c.kind),
                Some(
                    CcKindV1::Stun
                        | CcKindV1::Airborne
                        | CcKindV1::Fear
                        | CcKindV1::Charm
                        | CcKindV1::Taunt
                        | CcKindV1::ForceMove
                )
            )
    })
}
fn markers(s: &StableSim, id: usize, prefix: &str) -> Vec<String> {
    let Some(e) = s.get_entity(id) else {
        return vec![];
    };
    (0..e.buff_count())
        .filter_map(|i| e.buff_at(i))
        .filter(|b| b.name().starts_with(prefix))
        .map(|b| b.name().to_owned())
        .collect()
}
fn fields<const N: usize>(m: &str) -> Option<[usize; N]> {
    let mut parts = m.split(':').skip(1);
    let mut out = [0; N];
    for a in &mut out {
        *a = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}
use super::librarian::geometry::{along, near, sweep, Hit};
use EntityKindV1::{Champion, Epic, Jungle, Minion, Nexus, Serpen, Summon};
const HERO: &str = "original_gravity_mage";
const MARK: &str = "gm_weight";
const RADIUS: u64 = 44_000;
const SPEED: usize = 3000;
const WIND: [usize; 4] = [9, 12, 24, 18];
const REACH: [usize; 4] = [60000, 65000, 60000, 70000];
#[derive(Clone, Copy)]
struct Spell(usize);
pub fn register(m: &mut StableMod) {
    for (k, key) in ["attack", "skill", "skill2", "ult", "shard"]
        .iter()
        .enumerate()
    {
        m.add_native_effect(format!("{MOD}:gm_{key}"), Spell(k));
    }
    m.add_native_passive(format!("{MOD}:gm_gravity"), Mage::default());
}
fn raw(k: usize, ad: usize, ap: usize) -> usize {
    match k {
        1 => 120 + ap,
        2 => 80 + ap * 70 / 100,
        3 => 80 + ap * 45 / 100,
        5 => 200 + ap,
        _ => ad,
    }
}
fn voice(s: &mut StableSim, o: usize, k: &str) {
    let major = matches!(k, "fall" | "sink" | "death" | "intro");
    if !major && has(s, o, "gm_talk")
        || champions(s).any(|v| super::librarian::GATES.iter().any(|g| has(s, v, g)))
    {
        return;
    }
    s.add_buff(o, &BuffV1::timed("xe_voice_lock", 90));
    s.add_buff(o, &BuffV1::timed("gm_talk", if major { 360 } else { 780 }));
    audio(s, o, &format!("voice_{k}"))
}
fn eligible(e: &StableEntity) -> bool {
    matches!(
        e.kind(),
        Some(Champion | Minion | Jungle | Epic | Serpen | Summon)
    )
}
fn valid(e: &StableEntity, t: usize) -> bool {
    eligible(e) && live(e) && e.team() != t && e.is_targetable()
}
fn candidates(s: &StableSim, t: usize) -> Vec<(usize, Point, usize)> {
    (0..s.entity_count())
        .filter_map(|i| s.entity_at(i))
        .filter(|e| valid(e, t))
        .map(|e| (e.id(), e.pos(), e.radius()))
        .collect()
}
fn rank(
    v: usize,
    origin: Point,
    limit: usize,
    list: &[(usize, Point, usize)],
) -> Option<(usize, Point)> {
    list.iter()
        .filter(|(_, q, r)| near(origin, *q, (limit + r) as u64))
        .min_by_key(|(id, q, _)| {
            (
                std::cmp::Reverse(list.iter().filter(|(_, u, _)| near(*u, *q, RADIUS)).count()),
                *id != v,
                origin.0.abs_diff(q.0).pow(2) + origin.1.abs_diff(q.1).pow(2),
                *id,
            )
        })
        .map(|&(id, q, _)| (id, q))
}
fn hit(s: &mut StableSim, o: usize, v: usize, k: usize, n: usize) -> bool {
    let Some(b) = s.get_entity(v).filter(live) else {
        return false;
    };
    let (_hp, _shield) = (b.hp().0, b.shield());
    let ok = s.deal_damage_typed(
        o,
        v,
        n,
        DamageTypeV1::Ap,
        if k == 0 {
            AttackTypeV1::BaseAttack
        } else {
            AttackTypeV1::Skill
        },
    );
    tr!(
        s,
        "hit {o} {v} {k} {n} {ok} {_hp} {_shield} {:?}",
        s.get_entity(v)
            .map(|e| (e.hp().0, e.shield(), e.is_champion()))
    );
    if !ok || n == 0 {
        return false;
    }
    if k == 0 {
        fx(s, o, "splinter", target(v));
        audio(s, o, "chip");
        return false;
    }
    if s.get_entity(v).is_none_or(|e| !live(&e) || cc_immune(&e)) {
        return false;
    }
    s.entity_remove_buff(v, MARK);
    s.add_buff(
        v,
        &BuffV1 {
            move_speed_mult: -20,
            ..BuffV1::timed(MARK, 120)
        },
    );
    if k == 2 {
        s.apply_cc(v, &CcV1::of_kind(CcKindV1::Stun, 60));
        tr!(s, "stun {o} {v}")
    }
    true
}
fn zone(
    s: &mut StableSim,
    o: usize,
    c: Point,
    k: usize,
    ap: usize,
    direct: Option<usize>,
    finale: bool,
) {
    let Some(t) = s.get_entity(o).map(|e| e.team()) else {
        return;
    };
    let r = match k {
        1 => 18000,
        2 => 24000,
        _ => RADIUS,
    };
    // Freeze membership before any on-damage callbacks. Never look up a second set for the blast.
    let mut ids: Vec<_> = candidates(s, t)
        .into_iter()
        .filter(|(v, p, _)| Some(*v) == direct || near(c, *p, r))
        .map(|x| x.0)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    tr!(
        s,
        "area {o} {k} {ap} {} {} {finale} {direct:?} {ids:?}",
        c.0,
        c.1
    );
    for &v in &ids {
        if hit(s, o, v, k, raw(k, 0, ap)) && k == 3 && !finale {
            pull::begin(s, o, v, c)
        }
    }
    if finale {
        for v in ids {
            hit(s, o, v, 5, raw(5, 0, ap));
        }
    }
}
fn anchor(s: &StableSim, o: usize) -> usize {
    let team = s.get_entity(o).map(|e| e.team());
    (0..s.entity_count())
        .filter_map(|i| s.entity_at(i))
        .find(|e| e.kind() == Some(Nexus) && Some(e.team()) == team)
        .map(|e| e.id())
        .unwrap_or(o)
}
fn save(s: &mut StableSim, id: usize, m: &str, n: usize) {
    debug_assert!(m.len() <= 64);
    if m.len() <= 64 {
        s.add_buff(id, &BuffV1::timed(m, n));
    }
}
impl StableEffectType for Spell {
    fn expected_damage(&self, a: &StatV1) -> (usize, usize) {
        let ap = a.magic_power;
        (
            0,
            if self.0 == 3 {
                3 * raw(3, 0, ap) + raw(5, 0, ap)
            } else {
                raw(self.0, a.attack, ap)
            },
        )
    }
    fn expected_cc_time(&self) -> Option<usize> {
        (self.0 == 2).then_some(60)
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, input: InputTargetV1) {
        if input.kind != InputTargetKindV1::Target.code() {
            return;
        }
        let k = self.0;
        let v = input.target_id;
        let Some(a) = s.get_entity(o) else { return };
        let (p, team, t) = (a.pos(), a.team(), s.tick());
        if k == 4 {
            if s.get_entity(v)
                .is_some_and(|e| live(&e) && e.is_targetable() && e.team() != team)
            {
                hit(s, o, v, 0, a.stat().attack);
            }
            return;
        }
        if !live(&a) {
            return;
        }
        let (v, q) = if k == 3 {
            let list: Vec<_> = champions(s)
                .filter_map(|id| s.get_entity(id))
                .filter(|e| enemy(s, team, e))
                .map(|e| (e.id(), e.pos(), e.radius()))
                .collect();
            let Some(best) = rank(v, p, REACH[3] + a.radius(), &list) else {
                return;
            };
            best
        } else {
            let Some(b) = s.get_entity(v).filter(|e| enemy(s, team, e)) else {
                return;
            };
            if (k == 1 && !eligible(&b))
                || (k == 2 && !b.is_champion())
                || !near(p, b.pos(), (REACH[k] + a.radius() + b.radius()) as u64)
            {
                return;
            }
            (v, b.pos())
        };
        tr!(
            s,
            "cast {o} {k} {v} {} {} {} {} {} {}",
            p.0,
            p.1,
            q.0,
            q.1,
            a.level(),
            a.stat().magic_power
        );
        if k == 0 {
            let dx = p.0.abs_diff(q.0).min(30000) / 2;
            let x = if q.0 < p.0 {
                p.0.saturating_sub(dx)
            } else {
                p.0 + dx
            };
            if s.spawn_projectile(
                "gm_shard",
                &format!("{MOD}:gm_shard"),
                &ProjectileSpawnV1 {
                    caster_id: o,
                    team,
                    x,
                    y: p.1.saturating_sub(17000),
                    radius: 2200,
                    speed: 6000,
                    target_id: v,
                    attack_type: AttackTypeV1::BaseAttack.code(),
                    ..Default::default()
                },
            ) {
                audio(s, o, "flick");
                if s.get_entity(v).is_some_and(|e| e.is_champion()) && t % 5 == 0 {
                    voice(s, o, "basic")
                }
            }
            return;
        }
        let m = format!("gm:c:{o}:{t}:{k}:{}:{}", q.0, q.1);
        save(s, o, &m, WIND[k] + 4);
        match k {
            1 => audio(s, o, "pinch"),
            2 => {
                audio(s, o, "lift");
                voice(s, o, if t % 2 == 0 { "hold" } else { "kneel" })
            }
            _ => audio(s, o, "seed"),
        }
        warning(s, o, k, q, 0)
    }
}
fn warning(s: &mut StableSim, o: usize, k: usize, q: Point, dt: usize) {
    match k {
        2 if dt % 2 == 0 => fx(s, o, &format!("w{}", dt / 2), point(q)),
        3 if dt % 2 == 0 => fx(s, o, &format!("seed{}", dt / 2), point(q)),
        _ => {}
    }
}
fn advance(s: &mut StableSim, host: usize, key: &str) {
    let Some([o, born, k, x, y]) = fields::<5>(&key[3..]) else {
        return;
    };
    let dt = s.tick().saturating_sub(born);
    if dt == 0 {
        return;
    }
    let q = (x as u64, y as u64);
    if s.get_entity(o).is_none_or(|e| !live(&e) || interrupted(&e)) {
        tr!(s, "cancel {o} {k} {dt}");
        s.entity_remove_buff(host, key);
        return;
    }
    if dt < WIND[k] {
        warning(s, o, k, q, dt);
        return;
    }
    s.entity_remove_buff(host, key);
    let a = s.get_entity(o).unwrap();
    let (p, ap, t) = (a.pos(), a.stat().magic_power, s.tick());
    tr!(s, "release {o} {k} {dt} {ap} {} {}", q.0, q.1);
    match k {
        1 => {
            let end = along(p, q, (REACH[1] + a.radius()) as f64).unwrap_or(p);
            let m = format!("gm:q:{o}:{t}:{ap}:{}:{}:{}:{}", p.0, p.1, end.0, end.1);
            let h = anchor(s, o);
            save(s, h, &m, 48);
            audio(s, o, "launch");
            if t % 3 == 0 {
                voice(s, o, "scatter")
            }
            shot(s, h, &m)
        }
        2 => {
            fx(s, o, "slam", point(q));
            audio(s, o, "slam");
            zone(s, o, q, k, ap, None, false)
        }
        _ => {
            let m = format!("gm:r:{o}:{t}:{ap}:{x}:{y}");
            save(s, anchor(s, o), &m, 185);
            fx(s, o, "field0", point(q));
            audio(s, o, "open");
            voice(s, o, if t % 2 == 0 { "fall" } else { "sink" });
        }
    }
}
fn shot(s: &mut StableSim, host: usize, key: &str) {
    let Some([o, born, ap, x, y, ex, ey]) = fields::<7>(&key[3..]) else {
        return;
    };
    let age = s.tick().saturating_sub(born);
    let p = (x as u64, y as u64);
    let q = (ex as u64, ey as u64);
    let Some(a) = s.get_entity(o) else {
        s.entity_remove_buff(host, key);
        return;
    };
    let team = a.team();
    let step = |i: usize| super::mangtae::toward(p, q, (i * SPEED) as f64);
    let (u, v) = (step(age), step(age + 1));
    let roster = candidates(s, team);
    let mut towers: Vec<_> = (0..s.tower_count())
        .filter_map(|i| s.get_entity(s.tower_id_at(i)).map(|e| e.pos()))
        .collect();
    towers.sort_unstable();
    let result = {
        let maps = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        let grid = super::soul::resolve_layout(s, &maps, &towers);
        let empty;
        let g = if let Some(grid) = grid {
            grid
        } else {
            empty = vec![vec![0; 64]; 64];
            &empty
        };
        sweep(
            g,
            u,
            v,
            roster.into_iter().map(|(id, pos, r)| (id, pos, pos, r)),
        )
    };
    if let Some((at, kind)) = result {
        s.entity_remove_buff(host, key);
        if let Hit::Unit(v) = kind {
            fx(s, o, "splash", point(at));
            audio(s, o, "burst");
            tr!(
                s,
                "contact {o} {v} {age} {:?}",
                s.get_entity(v).and_then(|e| e.kind())
            );
            zone(s, o, at, 1, ap, Some(v), false)
        } else {
            tr!(s, "wall {o} {age}")
        }
        return;
    }
    if v == q {
        s.entity_remove_buff(host, key);
        tr!(s, "expire {o} {age}");
        return;
    }
    // Core follows the swept segment. Ease the visual hand offset out over the first few ticks.
    let dx = if q.0 < p.0 { -1i64 } else { 1 };
    let excess = 14_000i64.saturating_sub((age as i64 + 1) * 3000).max(0);
    let pos = (
        (v.0 as i64 + dx * excess).max(0) as u64,
        v.1.saturating_sub(12000 + excess as u64),
    );
    fx(
        s,
        o,
        &format!("q{}{}", if dx < 0 { "l" } else { "r" }, age % 8),
        point(pos),
    )
}
fn pulses(age: usize) -> usize {
    match age {
        60 | 120 => 1,
        180 => 2,
        _ => 0,
    }
}
fn field(s: &mut StableSim, h: usize, key: &str) {
    let Some([o, born, ap, x, y]) = fields::<5>(&key[3..]) else {
        return;
    };
    let dt = s.tick().saturating_sub(born);
    let c = (x as u64, y as u64);
    // No proxy damage. The host deletes the combat handle on death,
    // so never reassign a released spell to the Nexus or a future spawn.
    if s.get_entity(o)
        .is_none_or(|e| !live(&e) || e.name().as_deref() != Some(HERO))
    {
        s.entity_remove_buff(h, key);
        tr!(s, "retire {o} {dt}");
        return;
    }
    if dt > 0 && dt < 180 && dt % 12 == 0 {
        fx(s, o, &format!("field{}", dt / 12), point(c));
    }
    if dt == 150 {
        audio(s, o, "tight")
    }
    if dt == 30 || dt == 90 {
        audio(s, o, "hum")
    }
    if pulses(dt) > 0 {
        let end = dt == 180;
        fx(s, o, "pulse", point(c));
        if end {
            fx(s, o, "blast", point(c));
            audio(s, o, "blast")
        } else {
            audio(s, o, "pulse")
        }
        zone(s, o, c, 3, ap, None, end)
    }
    if dt >= 180 {
        s.entity_remove_buff(h, key);
    }
}
pub(super) fn tick(s: &mut StableSim, ids: &[usize]) {
    // The champion list drops a dead caster before her pending events expire.
    // Visit an outstanding core timer once more to retire the stale handle.
    if !champions(s).any(|v| s.get_entity(v).and_then(|e| e.name()).as_deref() == Some(HERO))
        && !ids.iter().any(|&v| {
            s.get_entity(v).is_some_and(|e| {
                e.kind() == Some(Nexus) && e.buff_count() != 0 && !markers(s, v, "gm:").is_empty()
            })
        })
    {
        return;
    }
    #[cfg(feature = "gravity-trial")]
    trial::tick(s);
    let mut jobs = vec![];
    for &id in ids {
        let Some(e) = s.get_entity(id) else { continue };
        if e.buff_count() == 0 {
            continue;
        }
        if has(s, id, MARK) && (!live(&e) || cc_immune(&e)) {
            s.entity_remove_buff(id, MARK);
        }
        for key in markers(s, id, "gm:") {
            jobs.push((id, key))
        }
    }
    for (h, key) in jobs {
        match key.as_bytes().get(3) {
            Some(b'p') => pull::tug(s, h, &key),
            Some(b'c') => advance(s, h, &key),
            Some(b'q') => shot(s, h, &key),
            Some(b'r') => field(s, h, &key),
            _ => {}
        }
    }
}
#[derive(Default, Clone)]
struct Mage {
    owner: Option<usize>,
    last: Option<Point>,
    travel: usize,
}
impl StablePassive for Mage {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, _s: &mut StableSim, _: usize, o: usize) {
        *self = Self {
            owner: Some(o),
            ..Default::default()
        };
        tr!(_s, "spawn {o}");
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(o) = self.owner.take() {
            for m in markers(s, o, "gm:c:") {
                s.entity_remove_buff(o, &m);
            }
            let h = anchor(s, o);
            for key in markers(s, h, &format!("gm:r:{o}:")) {
                if let Some([_, _born, _, x, y]) = fields::<5>(&key[3..]) {
                    fx(s, o, "dissolve", point((x as u64, y as u64)));
                    s.entity_remove_buff(h, &key);
                    tr!(s, "retire {o} {}", s.tick().saturating_sub(_born));
                }
            }
            audio(s, o, "fade");
            voice(s, o, "death");
            tr!(s, "death {o}")
        }
    }
    fn on_damaged(&mut self, s: &mut StableSim, _: usize, _: usize, _: usize, d: usize) {
        if let Some(o) = self.owner.filter(|&o| d > 0 && !has(s, o, "gm_pain")) {
            s.add_buff(o, &BuffV1::timed("gm_pain", 150));
            audio(s, o, "hurt");
            if d > 160 {
                voice(s, o, "pain")
            }
        }
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, _player: usize, o: usize) {
        if s.tick() == 75 {
            voice(s, o, "intro")
        }
        if let Some(a) = s.get_entity(o).filter(live) {
            let p = a.pos();
            tr_state(s, &a, _player);
            if self.last.replace(p).is_some_and(|q| q != p) {
                self.travel += 1;
                if self.travel == 390 {
                    voice(s, o, "move")
                }
            }
        }
    }
}
fn tr_state(_s: &StableSim, _a: &StableEntity, _p: usize) {
    #[cfg(feature = "gravity-trace")]
    if _s.tick() % 15 == 0 {
        tr!(
            _s,
            "state {} {} {} {} {} {} {} {:?}",
            _a.id(),
            _a.team(),
            _a.level(),
            _a.pos().0,
            _a.pos().1,
            _a.hp().0,
            _a.stat().magic_power,
            _s.get_player(_p).and_then(|p| p.lane())
        )
    }
}
#[cfg(feature = "gravity-trial")]
mod trial;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breakpoints() {
        let (ad, ap) = (104, 120);
        let v: Vec<_> = (0..6).map(|k| raw(k, ad, ap)).collect();
        assert_eq!(v, [104, 240, 164, 134, 104, 320]);
        assert_eq!(v[1] + v[2] + v[3] * 3 + v[5], 1126);
        assert_eq!(raw(3, 146, 260) * 3 + raw(5, 146, 260), 1051);
    }
    #[test]
    fn priority() {
        let p = (20000, 20000);
        let mut list = [
            (10, (76000, 20000), 5000),
            (14, (77000, 21000), 5000),
            (1, (10000, 20000), 5000),
        ];
        assert_eq!(rank(1, p, 70000, &list).unwrap().0, 10);
        assert_eq!(rank(14, p, 70000, &list).unwrap().0, 14);
        list[1].1 = list[0].1;
        list.reverse();
        assert_eq!(rank(1, p, 70000, &list).unwrap().0, 10);
        assert_eq!(rank(10, p, 70000, &list[0..1]).unwrap().0, 1);
    }
    #[test]
    fn entry_exit() {
        let calc = |visits: [bool; 3]| {
            (0..=208)
                .map(|i| {
                    if pulses(i) == 0 || !visits[i / 60 - 1] {
                        0
                    } else {
                        134 + 320 * (pulses(i) - 1)
                    }
                })
                .sum::<usize>()
        };
        assert_eq!(calc([true, true, true]), 722);
        assert_eq!(calc([true, true, false]), 268);
        assert_eq!(calc([false, false, true]), 454);
        assert_eq!(calc([true, false, true]), 588);
        assert_eq!(calc([false, false, false]), 0);
        assert!(near((0, 0), (44000, 0), RADIUS));
        assert!(!near((0, 0), (44000, 1), RADIUS))
    }
    #[test]
    fn keys() {
        for k in [
            "gm:c:10:12345:1:456000:765000",
            "gm:r:12:12345:198:700100:120000",
        ] {
            assert_eq!(fields::<5>(&k[3..]).unwrap()[1], 12345);
        }
        assert!(fields::<7>("q:1:2:3:4:5:6:7").is_some());
        assert!(fields::<7>("q:1:2:3:4:5:6").is_none());
    }
    #[test]
    fn intercept() {
        let mut grid = vec![vec![0; 10]; 10];
        let a = (40000, 45000);
        let b = (100000, 45000);
        let unit = |id, x| (id, (x, 45000), (x, 45000), 4500);
        let items = [unit(2, 95000), unit(7, 79000), unit(3, 79000)];
        assert_eq!(
            sweep(&grid, a, b, items),
            Some(((67500, 45000), Hit::Unit(3)))
        );
        grid[1][2] = 1;
        assert_eq!(sweep(&grid, a, b, items), Some(((57000, 45000), Hit::Wall)));
    }
}
