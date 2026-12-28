//! All orders come from the game. Only successful action contacts can start
//! world effects. Their timers and snapshots are carried by the simulation.
use super::{champions, has, mangtae::cc_immune, point, target, Point, Walls, MAPS, MOD};
use mod_api_stable::*;
use std::sync::Mutex;
pub(super) mod geometry;
use geometry::{along, near, sweep, wall, Hit};
const HERO: &str = "original_librarian";
const SHELF: &str = "original_librarian_shelf";
const LIFE: usize = 240;
const ZONE: usize = 180;
const SLOW: &str = "lb_slow";
const ROOT: &str = "lb_bind";
const DAZE: &str = "lb_stun";
pub(super) const GATES: [&str; 9] = [
    "mg_voice_lock",
    "mt_voice_lock",
    "bm_voice_lock",
    "ac_voice_lock",
    "se_voice_lock",
    "bk_voice_lock",
    "lb_voice_lock",
    "am_voice_lock",
    "xe_voice_lock",
];
#[cfg(feature = "librarian-trace")]
fn trace(s: &StableSim, msg: std::fmt::Arguments) {
    use std::io::Write;
    static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
    let Ok(mut f) = LOG.lock() else { return };
    if f.is_none() {
        *f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("librarian.log")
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
 #[cfg(feature="librarian-trace")] trace($s,format_args!($($arg)*));
}}}
#[cfg(feature = "librarian-trace")]
mod observe;
#[cfg(feature = "librarian-trial")]
mod trial;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cast {
    Swipe,
    Slam,
    Shelf,
    Cart,
}
pub fn register(m: &mut StableMod) {
    for (slot, cast) in [
        ("attack", Cast::Swipe),
        ("skill", Cast::Slam),
        ("skill2", Cast::Shelf),
        ("ult", Cast::Cart),
    ] {
        m.add_native_effect(format!("{MOD}:lb_{slot}"), cast);
    }
    m.set_match_hook(World);
}
fn raw(c: Cast, ad: usize, ap: usize) -> usize {
    match c {
        Cast::Swipe => ad * 85 / 100 + ap / 2,
        Cast::Slam => 90 + ap * 80 / 100,
        Cast::Shelf => 70 + ap * 60 / 100,
        Cast::Cart => 125 + ap * 75 / 100,
    }
}
fn hp(ap: usize) -> usize {
    260 + ap * 60 / 100
}
fn bonus(ap: usize) -> usize {
    75 + ap * 45 / 100
}
fn live(e: &StableEntity) -> bool {
    e.is_alive() && e.hp().0 > 0
}
fn enemy(e: &StableEntity, team: usize) -> bool {
    e.team() != team && live(e) && e.is_targetable()
}
fn eligible(kind: Option<EntityKindV1>, c: Cast) -> bool {
    match kind {
        Some(EntityKindV1::Champion) => true,
        Some(EntityKindV1::Tower | EntityKindV1::Nexus) => c == Cast::Swipe,
        Some(_) => matches!(c, Cast::Slam | Cast::Swipe),
        None => false,
    }
}
fn fx(s: &mut StableSim, o: usize, k: &str, a: InputTargetV1) {
    if !s.play_view_effect(&format!("lb_{k}"), o, &a, 0, 0, 0) {
        tr!(s, "fx_failed {k}")
    }
}
fn client(origin: Option<SimOriginKindV1>) -> bool {
    matches!(
        origin,
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    )
}
fn audio(s: &mut StableSim, o: usize, k: &str, a: InputTargetV1, voice: bool) {
    let audible = client(
        s.sim_origin()
            .and_then(|x| SimOriginKindV1::from_code(x.kind)),
    );
    let key = format!("lb_gate_{k}");
    if has(s, o, &key) {
        return;
    }
    // Keep timer-induced stat recalculation identical across origins.
    if s.get_entity(o).is_some() {
        s.add_buff(o, &BuffV1::timed(&key, 12));
    }
    if audible && s.play_sfx(&format!("lb_{k}"), o, &a) {
        tr!(s, "sound {k}")
    }
    if !voice
        || has(s, o, "lb_actor")
        || k == "swipe" && has(s, o, "lb_basic_lock")
        || champions(s).any(|i| GATES.iter().any(|key| has(s, i, key)))
    {
        return;
    }
    s.add_buff(o, &BuffV1::timed("lb_voice_lock", 90));
    s.add_buff(o, &BuffV1::timed("lb_actor", 210));
    if k == "swipe" {
        s.add_buff(o, &BuffV1::timed("lb_basic_lock", 600));
    }
    if audible && s.play_sfx(&format!("lb_voice_{k}"), o, &target(o)) {
        tr!(s, "voice {o} {k}")
    }
}
fn packet(s: &mut StableSim, o: usize, v: usize, n: usize, c: Cast) -> bool {
    let kind = if c == Cast::Swipe {
        AttackTypeV1::BaseAttack
    } else {
        AttackTypeV1::Skill
    };
    let ok = s.deal_damage_typed(o, v, n, DamageTypeV1::Ap, kind);
    tr!(
        s,
        "packet {c:?} {o} {v} {n} {ok} {:?}",
        s.get_entity(v).map(|e| (e.hp(), e.shield(), e.kind()))
    );
    ok
}
fn remaining(e: &StableEntity, k: CcKindV1) -> usize {
    (0..e.cc_count())
        .filter_map(|i| e.cc_at(i))
        .filter(|c| c.kind == k.code())
        .map(|c| c.tick as usize)
        .max()
        .unwrap_or(0)
}
fn control(s: &mut StableSim, v: usize, k: CcKindV1, n: usize, mark: &str) -> bool {
    if s.get_entity(v).is_none_or(|e| !live(&e) || cc_immune(&e)) {
        tr!(s, "immune {v} {mark}");
        return false;
    }
    s.apply_cc(v, &CcV1::of_kind(k, n as u64));
    let left = s.get_entity(v).map_or(0, |e| remaining(&e, k)).min(n);
    tr!(s, "cc {v} {mark} {left}");
    if left == 0 {
        return false;
    }
    s.entity_remove_buff(v, mark);
    s.add_buff(v, &BuffV1::timed(mark, left));
    true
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
type Fountains = Vec<[u64; 4]>;
static SPAWNS: Mutex<Vec<(Vec<Point>, Fountains)>> = Mutex::new(Vec::new());
pub(super) fn capture(towers: &[Point], doc: &StableJsonDoc) {
    let data = doc
        .get_json("fountains")
        .and_then(|j| serde_json::from_str::<Fountains>(&j).ok())
        .unwrap_or_default();
    if let Ok(mut m) = SPAWNS.lock() {
        m.retain(|(t, _)| t != towers);
        m.push((towers.to_vec(), data));
    }
}
pub(super) fn layout<T>(s: &StableSim, inspect: impl FnOnce(&Walls, &[[u64; 4]]) -> T) -> Option<T> {
    let mut towers: Vec<_> = (0..s.tower_count())
        .filter_map(|i| s.get_entity(s.tower_id_at(i)).map(|e| e.pos()))
        .collect();
    towers.sort_unstable();
    let maps = MAPS.lock().ok()?;
    let grid = super::soul::resolve_layout(s, &maps, &towers)?;
    let (key, _) = maps.iter().find(|(_, g)| std::ptr::eq(g, grid))?;
    let sp = SPAWNS.lock().ok()?;
    let areas = sp
        .iter()
        .find(|(k, _)| k == key)
        .map_or(&[][..], |(_, a)| a.as_slice());
    Some(inspect(grid, areas))
}
fn placement(
    grid: &Walls,
    areas: &[[u64; 4]],
    a: Point,
    b: Point,
    occupied: &[(Point, u64)],
) -> Option<Point> {
    if a == b {
        return None;
    }
    for step in (1..=140).rev() {
        let p = along(b, a, -(step as f64) * 100.)?;
        if wall(grid, b, p, 3000.).is_some() {
            continue;
        }
        if areas.iter().any(|&[x, y, u, v]| {
            p.0 + 3000 >= x && p.0 <= u + 3000 && p.1 + 3000 >= y && p.1 <= v + 3000
        }) {
            continue;
        }
        if occupied.iter().all(|&(q, r)| !near(p, q, 2999 + r)) {
            return Some(p);
        }
    }
    None
}
fn ids(s: &StableSim) -> Vec<usize> {
    (0..s.entity_count())
        .filter_map(|i| s.entity_at(i))
        .map(|e| e.id())
        .collect()
}
fn make_shelf(s: &mut StableSim, o: usize, team: usize, p: Point, q: Point, ap: usize) {
    let mut taken = Vec::new();
    let mut replace = Vec::new();
    for i in ids(s) {
        let Some(e) = s.get_entity(i).filter(live) else {
            continue;
        };
        if e.kind() == Some(EntityKindV1::Summon) && !markers(s, i, &format!("lbs:{o}:")).is_empty()
        {
            replace.push(i);
            continue;
        }
        let r = match e.kind() {
            Some(EntityKindV1::Nexus) => e.radius().max(46000),
            Some(EntityKindV1::Epic | EntityKindV1::Serpen | EntityKindV1::Tower) => {
                e.radius().max(18000)
            }
            _ => e.radius(),
        };
        taken.push((e.pos(), r as u64));
    }
    let Some(at) = layout(s, |g, f| placement(g, f, p, q, &taken)).flatten() else {
        tr!(s, "no_placement {o}");
        return;
    };
    let stat = StatV1 {
        hp: hp(ap),
        ..Default::default()
    };
    let attack = UnitAttackV1 {
        range: 0,
        attack: 0,
        attack_ratio: 0,
        cooltime: 600,
        ..Default::default()
    };
    // The host purges killed summons between callbacks. Retain the last point
    // for a single observation and put exactly one point in front of it.
    // Net damage to break = 1 shield + (HP - 1), including an exact lethal.
    let Some(id) = s.spawn_unit(
        SHELF,
        o,
        team,
        at.0,
        at.1,
        (LIFE + 1) as u64,
        &stat,
        &attack,
    ) else {
        return;
    };
    let t = s.tick();
    s.add_buff(
        id,
        &BuffV1 {
            cc_immune: true,
            undying: true,
            ..BuffV1::timed(&format!("lbs:{o}:{t}:{ap}"), LIFE + 2)
        },
    );
    if !s.entity_add_shield(id, 1, LIFE + 1) {
        s.entity_set_hp(id, 0);
        tr!(s, "guard_failed");
        return;
    }
    s.apply_cc(id, &CcV1::of_kind(CcKindV1::BlockAttack, 242));
    for old in replace {
        for key in markers(s, old, &format!("lbs:{o}:")) {
            s.entity_remove_buff(old, &key);
        }
        s.entity_set_hp(old, 0);
        tr!(s, "replace {old}")
    }
    fx(s, o, "seam", point(at));
    audio(s, o, "shelf", point(at), true);
    tr!(
        s,
        "spawn {o} {id} {} {} {ap} {} {:?}",
        at.0,
        at.1,
        stat.hp,
        s.get_entity(id).map(|e| (e.hp(), e.shield(), e.radius()))
    );
}
impl StableEffectType for Cast {
    fn expected_damage(&self, st: &StatV1) -> (usize, usize) {
        (
            0,
            match self {
                Self::Shelf => 0,
                Self::Cart => raw(*self, st.attack, st.magic_power) + bonus(st.magic_power),
                _ => raw(*self, st.attack, st.magic_power),
            },
        )
    }
    fn expected_cc_time(&self) -> Option<usize> {
        match self {
            Self::Swipe => None,
            Self::Slam => Some(45),
            Self::Shelf => Some(36),
            Self::Cart => Some(75),
        }
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, aim: InputTargetV1) {
        if aim.kind != InputTargetKindV1::Target.code() {
            return;
        }
        let v = aim.target_id;
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        let (stat, p, team) = (a.stat(), a.pos(), a.team());
        let Some(b) = s
            .get_entity(v)
            .filter(|b| enemy(b, team) && eligible(b.kind(), *self))
        else {
            tr!(s, "invalid {self:?} {v}");
            return;
        };
        let (q, ch) = (b.pos(), b.is_champion());
        let r = match self {
            Self::Swipe => 25000,
            Self::Slam => 28000,
            Self::Shelf => 46000,
            Self::Cart => 96000,
        };
        tr!(
            s,
            "cast {self:?} {o} {v} {:?} {} {} {} {} {}",
            b.kind(),
            a.level(),
            stat.attack,
            stat.magic_power,
            a.hp().0,
            a.attack_interval()
        );
        if !s.is_visible(team, v) || !near(p, q, r + (a.radius() + b.radius()) as u64) {
            tr!(s, "lost {self:?}");
            return;
        }
        let n = raw(*self, stat.attack, stat.magic_power);
        // Isolated A/B test only. This feature requires tracing and is rejected by the packager.
        #[cfg(feature = "librarian-clear")]
        let n = if *self == Cast::Slam && b.kind() == Some(EntityKindV1::Jungle) {
            tr!(s, "farm_trial {o} {v} {n}");
            n + 25
        } else {
            n
        };
        match self {
            Self::Swipe => {
                if packet(s, o, v, n, *self) {
                    fx(s, o, if q.0 < p.0 { "swipe_l" } else { "swipe" }, target(o));
                    fx(s, o, "paper", target(v));
                    audio(s, o, "swipe", target(o), ch);
                    audio(s, o, "paper", target(v), false);
                }
            }
            Self::Slam => {
                if packet(s, o, v, n, *self) {
                    control(s, v, CcKindV1::Stun, 45, DAZE);
                    fx(s, o, "slam", point(q));
                    audio(s, o, "slam", point(q), true);
                }
            }
            Self::Shelf => make_shelf(s, o, team, p, q, stat.magic_power),
            Self::Cart => launch(s, o, team, p, q, stat.magic_power),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum End {
    Keep,
    Break,
    Cleanup,
}
fn outcome(owner: bool, age: usize, h: usize, shield: usize) -> End {
    if !owner || age > LIFE || h == 0 {
        End::Cleanup
    } else if h == 1 && shield == 0 {
        End::Break
    } else if age == LIFE {
        End::Cleanup
    } else {
        End::Keep
    }
}
fn shelf_tick(s: &mut StableSim, id: usize, stamp: &str) {
    let Some([o, t, ap]) = fields(stamp) else {
        return;
    };
    let Some(e) = s
        .get_entity(id)
        .filter(|e| e.name().as_deref() == Some(SHELF))
    else {
        return;
    };
    let (at, team, h, shield) = (e.pos(), e.team(), e.hp().0, e.shield());
    let owned = s
        .get_entity(o)
        .is_some_and(|a| live(&a) && a.team() == team && a.name().as_deref() == Some(HERO));
    let age = s.tick().saturating_sub(t);
    let end = outcome(owned, age, h, shield);
    tr!(s, "shelf {id} {age} {h} {shield} {} {} {end:?}", at.0, at.1);
    if end != End::Keep {
        s.entity_remove_buff(id, stamp);
        s.entity_set_hp(id, 0);
        if end == End::Break {
            fx(s, o, "break", point(at));
            audio(s, o, "break", point(at), false);
            for v in ids(s) {
                if s.get_entity(v).is_some_and(|b| {
                    enemy(&b, team) && eligible(b.kind(), Cast::Slam) && near(at, b.pos(), 28000)
                }) {
                    packet(s, o, v, raw(Cast::Shelf, 0, ap), Cast::Shelf);
                }
            }
        }
        return;
    }
    for v in champions(s).collect::<Vec<_>>() {
        let Some(b) = s
            .get_entity(v)
            .filter(|b| enemy(b, team) && b.is_champion())
        else {
            continue;
        };
        let key = format!("lbt:{v}");
        if !near(at, b.pos(), 3000 + b.radius() as u64) || has(s, id, &key) {
            continue;
        }
        s.add_buff(id, &BuffV1::timed(&key, LIFE - age + 1));
        tr!(s, "touch {id} {v}");
        if control(s, v, CcKindV1::Bind, 36, ROOT) {
            audio(s, o, "bind", target(v), false)
        }
    }
}
// A statless timer on a persistent team object keeps a released shot in
// the same sim even if its caster despawns. No static combat state, input
// overrides, homing projectile or parallel native hit callback.
fn launch(s: &mut StableSim, o: usize, team: usize, p: Point, q: Point, ap: usize) {
    if p == q || layout(s, |_, _| ()).is_none() {
        return;
    }
    let anchor = ids(s)
        .into_iter()
        .find(|&i| {
            s.get_entity(i)
                .is_some_and(|e| e.kind() == Some(EntityKindV1::Nexus) && e.team() == team)
        })
        .unwrap_or(o);
    let name = format!("lbc:{o}:{}:{ap}:{}:{}:{}:{}", s.tick(), p.0, p.1, q.0, q.1);
    if name.len() > 64 {
        return;
    }
    s.add_buff(anchor, &BuffV1::timed(&name, 26));
    remember(s, anchor, o, team);
    fx(s, o, if p.0 > q.0 { "cart_l0" } else { "cart0" }, point(p));
    audio(s, o, "cart", point(p), true);
    tr!(
        s,
        "launch {o} {anchor} {ap} {} {} {} {}",
        p.0,
        p.1,
        q.0,
        q.1
    );
}
fn remember(s: &mut StableSim, anchor: usize, o: usize, team: usize) {
    let key = format!("lbp:{o}:");
    for name in markers(s, anchor, &key) {
        s.entity_remove_buff(anchor, &name);
    }
    for i in champions(s).collect::<Vec<_>>() {
        if let Some(e) = s.get_entity(i).filter(|e| enemy(e, team)) {
            let p = e.pos();
            s.add_buff(
                anchor,
                &BuffV1::timed(&format!("{key}{i}:{}:{}", p.0, p.1), 3),
            );
        }
    }
}
fn flight(s: &mut StableSim, a: usize, team: usize, name: &str) {
    let Some([o, t, ap, x, y, u, v]) = fields(name) else {
        return;
    };
    let age = s.tick().saturating_sub(t);
    if !(1..=24).contains(&age) {
        return;
    }
    let (p, q) = ((x as u64, y as u64), (u as u64, v as u64));
    let Some(from) = along(p, q, ((age - 1) * 4000) as f64) else {
        return;
    };
    let Some(to) = along(p, q, (age * 4000) as f64) else {
        return;
    };
    let history: Vec<[usize; 4]> = markers(s, a, &format!("lbp:{o}:"))
        .iter()
        .filter_map(|m| fields(m))
        .collect();
    let targets = champions(s).filter_map(|i| {
        let e = s
            .get_entity(i)
            .filter(|e| enemy(e, team) && e.is_champion())?;
        let now = e.pos();
        let old = history
            .iter()
            .find(|h| h[1] == i)
            .map(|h| (h[2] as u64, h[3] as u64))
            .filter(|&z| near(z, now, 20000))
            .unwrap_or(now);
        Some((i, old, now, e.radius()))
    });
    let impact = layout(s, |g, _| sweep(g, from, to, targets));
    tr!(s, "travel {o} {age} {} {} {:?}", to.0, to.1, impact);
    match impact {
        Some(Some((pos, hit))) => {
            s.entity_remove_buff(a, name);
            let direct = match hit {
                Hit::Unit(i) => Some(i),
                Hit::Wall => None,
            };
            tr!(s, "crash {o} {hit:?} {} {}", pos.0, pos.1);
            fx(s, o, "crash", point(pos));
            audio(s, o, "crash", point(pos), false);
            let spill = format!("lbz:{o}:{}:{}:{}", s.tick(), pos.0, pos.1);
            s.add_buff(a, &BuffV1::timed(&spill, ZONE + 1));
            fx(s, o, "spill", point(pos));
            zone(s, a, team, &spill, Some((ap, direct)));
        }
        Some(None) if age < 24 => {
            remember(s, a, o, team);
            let dir = if p.0 > q.0 { "cart_l" } else { "cart" };
            fx(s, o, &format!("{dir}{}", age % 9), point(to));
        }
        _ => {
            s.entity_remove_buff(a, name);
            tr!(s, "miss {o} {age}")
        }
    }
}
fn zone(
    s: &mut StableSim,
    a: usize,
    team: usize,
    name: &str,
    crash: Option<(usize, Option<usize>)>,
) {
    let Some([o, t, x, y]) = fields(name) else {
        return;
    };
    let pos = (x as u64, y as u64);
    let age = s.tick().saturating_sub(t);
    if age >= ZONE {
        s.entity_remove_buff(a, name);
        tr!(s, "zone_end {o}");
        return;
    }
    let Some(list) = layout(s, |g, _| {
        ids(s)
            .into_iter()
            .filter(|&i| {
                let Some(b) = s
                    .get_entity(i)
                    .filter(|e| enemy(e, team) && eligible(e.kind(), Cast::Slam))
                else {
                    return false;
                };
                let direct = crash.is_some_and(|(_, v)| v == Some(i));
                (direct || near(pos, b.pos(), 30000)) && wall(g, pos, b.pos(), 0.).is_none()
            })
            .collect::<Vec<_>>()
    }) else {
        return;
    };
    for v in list {
        if let Some((ap, direct)) = crash {
            let primary = direct == Some(v);
            let n = raw(Cast::Cart, 0, ap) + if primary { bonus(ap) } else { 0 };
            let accepted = packet(s, o, v, n, Cast::Cart);
            // The host can discard a dead entity id. A released cart can still
            // stun. Never give damage or kill credit to the core or an ally.
            if primary && (accepted || s.get_entity(o).is_none_or(|e| !live(&e))) {
                control(s, v, CcKindV1::Stun, 75, DAZE);
            }
        }
        if !has(s, v, SLOW) && s.get_entity(v).is_some_and(|e| live(&e) && !cc_immune(&e)) {
            s.add_buff(
                v,
                &BuffV1 {
                    move_speed_mult: -30,
                    ..BuffV1::timed(SLOW, 1)
                },
            );
            tr!(
                s,
                "slow {o} {v} {age} {}",
                s.get_entity(v).map_or(0, |e| e.stat().move_speed)
            );
        }
    }
}
// The player persists across champion respawns. Remember the last observed
// death counter on the team's core, so a silent despawn is not a death cue.
fn reactions(s: &mut StableSim, core: usize, team: usize) {
    for j in 0..s.player_count() {
        let Some(p) = s.player_at(j).filter(|p| p.team() == team) else {
            continue;
        };
        let deaths = p.deaths();
        let prefix = format!("lbd:{j}:");
        let previous = markers(s, core, &prefix).into_iter().next();
        let current = p
            .champion()
            .filter(|e| e.name().as_deref() == Some(HERO))
            .map(|e| e.id());
        let last = previous.as_deref().and_then(fields::<3>);
        if let Some([_, n, o]) = last {
            if n == deaths && current.is_none_or(|id| id == o) {
                continue;
            }
            if deaths > n {
                tr!(s, "death {o} {deaths}");
                audio(s, core, "death", target(o), false);
            }
            if let Some(key) = previous {
                s.entity_remove_buff(core, &key);
            }
        }
        if let Some(id) = current {
            s.add_buff(core, &BuffV1::named(&format!("{prefix}{deaths}:{id}")));
        }
    }
}

struct World;
impl StableMatchHook for World {
    fn on_match_tick(&self, s: &mut StableSim, _: u64) {
        if s.is_end() {
            return;
        }
        #[cfg(feature = "librarian-trial")]
        trial::tick(s);
        #[cfg(feature = "librarian-trace")]
        observe::sample(s);
        let roster = ids(s);
        #[cfg(feature = "golem-trial")]
        super::golem::trial::tick(s);
        super::archmage::tick(s, &roster);
        super::gravity::tick(s, &roster);
        for id in roster {
            let Some(e) = s.get_entity(id) else { continue };
            let team = e.team();
            match e.kind() {
                Some(EntityKindV1::Summon) if e.buff_count() > 0 => {
                    for m in markers(s, id, "lbs:") {
                        shelf_tick(s, id, &m)
                    }
                    continue;
                }
                Some(EntityKindV1::Champion) => {
                    for (key, k) in [(DAZE, CcKindV1::Stun), (ROOT, CcKindV1::Bind)] {
                        if has(s, id, key)
                            && s.get_entity(id)
                                .is_none_or(|b| !live(&b) || remaining(&b, k) == 0)
                        {
                            s.entity_remove_buff(id, key);
                        }
                    }
                    if s.get_entity(id).and_then(|b| b.name()).as_deref() != Some(HERO) {
                        continue;
                    }
                }
                Some(EntityKindV1::Nexus) => {
                    if s.tick() % 6 == 0 {
                        reactions(s, id, team);
                    }
                }
                _ => continue,
            }
            for m in markers(s, id, "lb") {
                if m.starts_with("lbc:") {
                    flight(s, id, team, &m)
                }
                if m.starts_with("lbz:") {
                    zone(s, id, team, &m, None)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference_levels() {
        for (l, expected) in [
            (1, [100, 114, 278, 88, 147, 235]),
            (3, [139, 133, 292, 102, 165, 264]),
            (5, [178, 152, 306, 116, 183, 293]),
            (8, [237, 181, 328, 138, 210, 336]),
            (12, [315, 219, 357, 167, 246, 393]),
        ] {
            let ad = 100 + (l - 1) * 16;
            let ap = 30 + (l - 1) * 12;
            let hit = |x| raw(x, ad, ap);
            assert_eq!(
                [
                    hit(Cast::Swipe),
                    hit(Cast::Slam),
                    hp(ap),
                    hit(Cast::Shelf),
                    hit(Cast::Cart),
                    hit(Cast::Cart) + bonus(ap)
                ],
                expected
            );
        }
        let splash = raw(Cast::Cart, 0, 78);
        assert_eq!(
            (
                3 * splash,
                3 * splash + bonus(78),
                3 * raw(Cast::Shelf, 0, 78)
            ),
            (549, 659, 348)
        );
        let ap = 412;
        assert_eq!(
            5 * (raw(Cast::Shelf, 0, ap) + raw(Cast::Cart, 0, ap)) + bonus(ap),
            4015
        );
    }
    #[test]
    fn shelf_lifetime() {
        assert_eq!(outcome(true, 1, 1, 1), End::Keep);
        assert_eq!(outcome(true, 239, 1, 0), End::Break);
        assert_eq!(outcome(true, 240, 1, 0), End::Break);
        assert_eq!(outcome(true, 240, 2, 0), End::Cleanup);
        assert_eq!(outcome(false, 30, 1, 0), End::Cleanup);
        assert_eq!(outcome(true, 241, 1, 0), End::Cleanup);
        assert_eq!(outcome(true, 10, 0, 0), End::Cleanup);
    }
    #[test]
    fn spawns_and_placement() {
        let mut g = vec![vec![0; 30]; 30];
        let a = (400000, 464000);
        let b = (430000, 464000);
        let taken = [(b, 10000)];
        assert_eq!(placement(&g, &[], a, b, &taken), Some((444000, 464000)));
        assert_eq!(placement(&g, &[], a, a, &[]), None);
        assert_eq!(
            placement(&g, &[[440000, 450000, 490000, 480000]], a, b, &taken),
            None
        );
        g[14][13] = 1;
        assert_eq!(placement(&g, &[], a, b, &taken), None);
    }
    #[test]
    fn filters() {
        for k in [
            EntityKindV1::Jungle,
            EntityKindV1::Epic,
            EntityKindV1::Minion,
            EntityKindV1::Summon,
        ] {
            assert!(eligible(Some(k), Cast::Slam));
            assert!(!eligible(Some(k), Cast::Cart));
            assert!(!eligible(Some(k), Cast::Shelf));
        }
        assert!(!eligible(Some(EntityKindV1::Nexus), Cast::Slam));
        assert!(eligible(Some(EntityKindV1::Tower), Cast::Swipe));
    }
    #[test]
    fn presentation() {
        assert!(!client(None));
        assert!(!client(Some(SimOriginKindV1::ServerPresim)));
        for k in [
            SimOriginKindV1::ClientMatchView,
            SimOriginKindV1::ClientSpectate,
            SimOriginKindV1::ClientReplay,
        ] {
            assert!(client(Some(k)))
        }
        assert_eq!(GATES.len(), 9);
        assert!(GATES.contains(&"xe_voice_lock"));
    }
}
