//! The host owns all orders. Each committed cast snapshots aim, not Armor.
//! All gameplay state is per passive instance. The clock below exists only in QA.
use super::mangtae::{cc_immune, distance, toward};
use super::{champions, has, point, target, Point, MAPS, MOD};
use mod_api_stable::*;
#[cfg(feature = "golem-trace")]
fn trace(s: &StableSim, msg: std::fmt::Arguments) {
    use std::io::Write;
    static LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
    if let Ok(mut guard) = LOG.lock() {
        if guard.is_none() {
            *guard = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open("go.log")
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
macro_rules! tr {($s:expr,$($arg:tt)*)=>{{#[cfg(feature="golem-trace")]trace($s,format_args!($($arg)*));}}}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cast {
    Punch,
    Quake,
    Grab,
    Leap,
}
use Cast::*;
const ACTIONS: [Cast; 4] = [Punch, Quake, Grab, Leap];
impl Cast {
    fn name(self) -> &'static str {
        ["attack", "skill", "skill2", "ult"][self as usize]
    }
    fn len(self) -> usize {
        [30, 36, 48, 48][self as usize]
    }
    fn raw(self, ad: usize, armor: usize) -> usize {
        match self {
            Punch => ad,
            Quake => 60 + armor * 70 / 100,
            Grab => 0,
            Leap => 120 + armor * 80 / 100,
        }
    }
}
pub fn register(m: &mut StableMod) {
    for k in ACTIONS {
        m.add_native_effect(format!("{MOD}:go_{}", k.name()), k);
    }
    m.add_native_passive(format!("{MOD}:go_stone"), Stone::default());
}
fn tier(armor: usize) -> usize {
    usize::from(armor >= 200) + usize::from(armor >= 500)
}
fn control(k: Cast, a: usize) -> (CcKindV1, u64) {
    if k == Leap {
        (CcKindV1::Airborne, 60 + 60 * tier(a) as u64)
    } else if a >= 200 {
        (CcKindV1::Airborne, 60)
    } else {
        (CcKindV1::Stun, 60)
    }
}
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
fn interrupted(e: &StableEntity, k: Cast) -> bool {
    (0..e.cc_count()).filter_map(|i| e.cc_at(i)).any(|v| {
        v.tick > 0
            && match CcKindV1::from_code(v.kind) {
                Some(CcKindV1::ForceMove) => true,
                Some(CcKindV1::Bind | CcKindV1::BlockMoveSkill) => k == Leap,
                Some(CcKindV1::BlockSkill) => {
                    k != Punch
                        && !(cfg!(feature = "golem-trial")
                            && (0..e.buff_count())
                                .filter_map(|i| e.buff_at(i))
                                .any(|b| b.name() == "go_fixture"))
                }
                Some(
                    CcKindV1::Stun
                    | CcKindV1::Airborne
                    | CcKindV1::Taunt
                    | CcKindV1::Fear
                    | CcKindV1::Charm,
                ) => true,
                _ => false,
            }
    })
}
fn fx(s: &mut StableSim, o: usize, k: &str, p: InputTargetV1) {
    if !s.play_view_effect(&format!("go_{k}"), o, &p, 0, 0, 0) {
        tr!(s, "fx_failed {k}")
    }
}
fn audio(s: &mut StableSim, o: usize, k: &str) {
    if matches!(
        s.sim_origin()
            .and_then(|v| SimOriginKindV1::from_code(v.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    ) {
        let _ok = s.play_sfx(&format!("go_{k}"), o, &target(o));
        tr!(s, "audio {o} {k} {_ok}");
    }
}
fn direction(p: Point, q: Point) -> (f64, f64) {
    let l = distance(p, q);
    if l < 1. {
        (1., 0.)
    } else {
        ((q.0 as f64 - p.0 as f64) / l, (q.1 as f64 - p.1 as f64) / l)
    }
}
fn along(p: Point, (dx, dy): (f64, f64), len: f64) -> Point {
    (
        (p.0 as f64 + len * dx).round() as u64,
        (p.1 as f64 + len * dy).round() as u64,
    )
}
fn bearing(p: Point, q: Point) -> i32 {
    (((q.1 as f64 - p.1 as f64).atan2(q.0 as f64 - p.0 as f64) * 8. / std::f64::consts::PI).round()
        as i32)
        .rem_euclid(16)
}
fn cone(p: Point, q: Point, v: Point, r: usize) -> bool {
    let x = v.0 as i128 - p.0 as i128;
    let y = v.1 as i128 - p.1 as i128;
    let mut u = q.0 as i128 - p.0 as i128;
    let w = q.1 as i128 - p.1 as i128;
    if u == 0 && w == 0 {
        u = 1
    }
    let dot = u * x + w * y;
    x * x + y * y <= (r as i128).pow(2) && dot >= 0 && dot >= (x * w - y * u).abs()
}
fn clear(s: &StableSim, from: Point, to: Point, r: i64) -> bool {
    let mut towers: Vec<_> = (0..s.tower_count())
        .filter_map(|j| s.get_entity(s.tower_id_at(j)).map(|e| e.pos()))
        .collect();
    towers.sort_unstable();
    let Ok(maps) = MAPS.lock() else { return false };
    let Some(walls) = super::soul::resolve_layout(s, &maps, &towers) else {
        return false;
    };
    let len = distance(from, to);
    let n = (len / 1500.).ceil().max(1.) as u64;
    (0..=n).all(|j| {
        let p = toward(from, to, len * j as f64 / n as f64);
        [(0, 0), (r, r), (r, -r), (-r, r), (-r, -r)]
            .iter()
            .all(|(dx, dy)| {
                let (x, y) = (p.0 as i64 + dx, p.1 as i64 + dy);
                x >= 0
                    && y >= 0
                    && walls
                        .get(y as usize / 32000)
                        .and_then(|row| row.get(x as usize / 32000))
                        == Some(&0)
            })
    })
}
fn landing(s: &StableSim, p: Point, aim: Point, rad: usize, other: usize) -> Point {
    let len = (distance(p, aim) as usize)
        .saturating_sub(rad + other + 2000)
        .min(42000);
    for i in (1..=14).rev() {
        let dest = toward(p, aim, (len * i / 14) as f64);
        if clear(s, p, dest, rad as i64) {
            return dest;
        }
    }
    p
}
impl StableEffectType for Cast {
    fn expected_damage(&self, a: &StatV1) -> (usize, usize) {
        (self.raw(a.attack, a.defence), 0)
    }
    fn expected_cc_time(&self) -> Option<usize> {
        match self {
            Punch => None,
            Grab => Some(12),
            _ => Some(60),
        }
    }
    fn expected_move_distance(&self) -> Option<(usize, u64)> {
        (*self == Leap).then_some((14, 42000))
    }
    fn expected_rush_effect(&self) -> bool {
        *self == Leap
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, input: InputTargetV1) {
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        let v = input.target_id;
        let Some(b) = s.get_entity(v).filter(|b| enemy(s, a.team(), b)) else {
            return;
        };
        if matches!(self, Grab | Leap) && !b.is_champion() {
            return;
        }
        let (x, y) = b.pos();
        #[cfg(feature = "golem-trace")]
        let gap = (distance(a.pos(), b.pos()) as usize).saturating_sub(a.radius() + b.radius());
        tr!(
            s,
            "order {self:?} {o} {v} {gap} {} {} {x} {y} {}",
            a.pos().0,
            a.pos().1,
            a.stat().defence
        );
        // A very close attempted catch can only retract. It never fabricates a pull.
        let key = format!(
            "goc:{}:{}:{v}:{x}:{y}:{}",
            *self as usize,
            s.tick(),
            b.radius()
        );
        s.add_buff(o, &BuffV1::timed(&key, 4));
    }
}
fn slam(s: &mut StableSim, o: usize, k: Cast, q: Point, left: bool) {
    let Some(a) = s.get_entity(o).filter(live) else {
        return;
    };
    let (p, t, armor) = (a.pos(), a.team(), a.stat().defence);
    let amount = k.raw(a.stat().attack, armor);
    let (kind, ticks) = control(k, armor);
    let mut victims = vec![];
    for j in 0..s.entity_count() {
        let Some(e) = s.entity_at(j) else { continue };
        if matches!(
            e.kind(),
            None | Some(EntityKindV1::Tower | EntityKindV1::Nexus)
        ) || !enemy(s, t, &e)
        {
            continue;
        }
        if if k == Quake {
            cone(p, q, e.pos(), 34000 + a.radius() + e.radius())
        } else {
            distance(p, e.pos()) <= 40000.
        } {
            victims.push((
                e.id(),
                e.pos(),
                !cc_immune(&e)
                    && !matches!(e.kind(), Some(EntityKindV1::Epic | EntityKindV1::Serpen)),
                e.is_champion(),
            ));
        }
    }
    victims.sort_unstable();
    victims.dedup_by_key(|r| r.0);
    tr!(
        s,
        "slam {k:?} {o} {armor} {amount} {kind:?} {ticks} {} {} {} {}",
        victims.len(),
        victims.iter().filter(|r| r.3).count(),
        p.0,
        p.1
    );
    if k == Quake {
        fx(s, o, &format!("crack{}", bearing(p, q)), point(p));
        audio(s, o, "quake")
    } else {
        fx(s, o, "wave", point(p));
        fx(s, o, if left { "fistl" } else { "fistr" }, point(p));
        if armor >= 500 {
            fx(s, o, "facet", point(p))
        }
        audio(s, o, "rumble");
    }
    for (v, at, allowed, _champ) in victims {
        if s.deal_damage_typed(o, v, amount, DamageTypeV1::Ad, AttackTypeV1::Skill) {
            if allowed {
                s.apply_cc(v, &CcV1::of_kind(kind, ticks));
                if k == Quake {
                    fx(s, o, if armor < 200 { "chips" } else { "lift" }, point(at));
                }
            }
            tr!(
                s,
                "hit {k:?} {v} {_champ} {amount} {allowed} {} {}",
                at.0,
                at.1
            );
        }
    }
}
#[derive(Clone, Copy)]
enum Hand {
    Ready,
    Out(f64),
    Pull {
        v: usize,
        start: usize,
        duration: usize,
        from: Point,
        to: Point,
    },
    Back(usize, Point),
    Done,
}
#[derive(Clone)]
struct Pending {
    k: Cast,
    v: usize,
    born: usize,
    aim: Point,
    start: Point,
    dest: Point,
    hand: Hand,
    left: bool,
}
fn draw_hand(
    s: &mut StableSim,
    o: usize,
    p: Point,
    q: Point,
    left: bool,
    f: usize,
    rush: bool,
    back: bool,
) {
    let wrist = along(p, (if left { -1. } else { 1. }, 0.), 18000.);
    let side = if left { "l" } else { "r" };
    let idx = bearing(wrist, q);
    let len = distance(wrist, q);
    let pitch = if idx % 8 == 0 { 10000. } else { 8800. };
    let count = (len / pitch).ceil().clamp(1., 14.) as usize;
    if rush {
        fx(
            s,
            o,
            &format!("rush{}", if back { (idx + 8) % 16 } else { idx }),
            point(toward(q, wrist, 6000.)),
        )
    }
    for i in 0..count {
        let u = toward(wrist, q, (i as f64 + 0.45) * len / count as f64);
        fx(s, o, &format!("link{idx}"), point(u));
    }
    fx(s, o, &format!("hand{side}{f}"), point(q));
}
fn in_line(p: Point, dir: (f64, f64), v: Point, r: usize) -> Option<f64> {
    let x = v.0 as f64 - p.0 as f64;
    let y = v.1 as f64 - p.1 as f64;
    let forward = x * dir.0 + y * dir.1;
    let cross = (x * dir.1 - y * dir.0).abs();
    (forward > 0. && cross <= (4000 + r) as f64).then_some(forward)
}
fn arrived(from: Point, to: Point, q: Point) -> bool {
    distance(from, q) >= 500. && distance(q, to) <= 2000. && distance(q, to) < distance(from, to)
}
impl Pending {
    fn hand(&mut self, s: &mut StableSim, o: usize, p: Point, age: usize) {
        let Some(a) = s.get_entity(o) else { return };
        let (team, rad) = (a.team(), a.radius());
        if age < 12 {
            return;
        }
        let dir = direction(self.start, self.aim);
        if matches!(self.hand, Hand::Ready) {
            audio(s, o, "extend");
            self.hand = Hand::Out(0.);
        }
        match self.hand {
            Hand::Out(last) => {
                let tip = (rad + 54000) as f64 * ((age - 11) as f64 / 9.).min(1.);
                let mut next = along(p, dir, tip);
                let mut pick = None;
                // Include the radius of the victim at maximum edge reach. Order by front surface and ID.
                for id in champions(s) {
                    let Some(e) = s.get_entity(id).filter(|e| enemy(s, team, e)) else {
                        continue;
                    };
                    let Some(along) = in_line(p, dir, e.pos(), e.radius()) else {
                        continue;
                    };
                    let lead = (along - e.radius() as f64).max(0.);
                    if lead <= tip + 1.
                        && lead + 2. * e.radius() as f64 >= last
                        && distance(p, e.pos()) <= (rad + e.radius() + 54000) as f64
                    {
                        let key = (lead.round() as u64, id);
                        if pick.is_none_or(|x| key < x) {
                            pick = Some(key)
                        }
                    }
                }
                if let Some((_, id)) = pick {
                    let e = s.get_entity(id).unwrap();
                    let q = e.pos();
                    let br = e.radius();
                    let guard = cc_immune(&e) || cc(&e, CcKindV1::ForceMove);
                    let len = (distance(p, q) as usize)
                        .saturating_sub(rad + br + 2000)
                        .min(52000);
                    let to = toward(q, p, len as f64);
                    let n = len.div_ceil(3000).clamp(2, 18);
                    let valid =
                        !guard && len >= 1000 && clear(s, p, q, 0) && clear(s, q, to, br as i64);
                    if valid && s.entity_pull(o, id, len / n, n) {
                        self.hand = Hand::Pull {
                            v: id,
                            start: age,
                            duration: n,
                            from: q,
                            to,
                        };
                        tr!(
                            s,
                            "catch {o} {id} {age} {len} {n} {} {} {} {}",
                            q.0,
                            q.1,
                            to.0,
                            to.1
                        );
                        audio(s, o, "latch");
                        draw_hand(
                            s,
                            o,
                            p,
                            q,
                            self.left,
                            if n < 4 { 3 } else { 1 },
                            false,
                            false,
                        );
                        return;
                    }
                    tr!(s, "miss blocked {id} {guard} {len}");
                    next = along(p, dir, last);
                    self.hand = Hand::Back(age, next);
                } else if !clear(s, p, next, 0) {
                    next = along(p, dir, last);
                    self.hand = Hand::Back(age, next);
                    tr!(s, "miss terrain")
                } else if age >= 20 {
                    self.hand = Hand::Back(age, next);
                    tr!(s, "miss empty");
                } else {
                    self.hand = Hand::Out(tip);
                }
                let wrist = along(p, (if self.left { -1. } else { 1. }, 0.), 18000.);
                draw_hand(
                    s,
                    o,
                    p,
                    toward(
                        wrist,
                        next,
                        distance(wrist, next) * ((age - 11) as f64 / 3.).min(1.),
                    ),
                    self.left,
                    0,
                    age % 4 == 0,
                    false,
                );
            }
            Hand::Back(start, from) => {
                let wrist = along(p, (if self.left { -1. } else { 1. }, 0.), 18000.);
                let step = (age - start) as f64 * 8500.;
                if distance(from, wrist) <= step {
                    self.hand = Hand::Done
                } else {
                    draw_hand(
                        s,
                        o,
                        p,
                        toward(from, wrist, step),
                        self.left,
                        0,
                        age % 4 == 0,
                        true,
                    )
                }
            }
            Hand::Pull {
                v,
                start,
                duration,
                from,
                to,
            } => {
                let Some(e) = s.get_entity(v).filter(|b| enemy(s, team, b)) else {
                    self.hand = Hand::Done;
                    tr!(s, "break lost");
                    return;
                };
                let elapsed = age - start;
                let q = e.pos();
                let moved = cc(&e, CcKindV1::ForceMove);
                if cc_immune(&e) || (elapsed < duration && !moved) || !clear(s, p, q, 0) {
                    tr!(s, "break control {elapsed}");
                    self.hand = Hand::Back(age, q);
                    return;
                }
                tr!(
                    s,
                    "reel {o} {v} {elapsed} {duration} {} {} {moved}",
                    q.0,
                    q.1
                );
                if elapsed <= duration {
                    draw_hand(
                        s,
                        o,
                        p,
                        q,
                        self.left,
                        if elapsed == 1 && duration >= 4 { 2 } else { 3 },
                        elapsed % 4 == 1,
                        true,
                    );
                    return;
                }
                let max = e.stat().hp;
                let gap = (distance(p, q) as usize).saturating_sub(rad + e.radius());
                let ok = !moved && arrived(from, to, q) && gap <= 4000;
                self.hand = Hand::Done;
                tr!(s, "arrival {o} {v} {age} {ok} {gap} {} {} {max}", q.0, q.1);
                if ok {
                    let grant = max * 12 / 100;
                    let _prior = s.get_entity(o).unwrap().shield();
                    if grant > 0 && !has(s, o, "go_guard") && s.entity_add_shield(o, grant, 300) {
                        s.entity_remove_buff(o, "go_guard");
                        s.add_buff(o, &BuffV1::timed("go_guard", 300));
                        audio(s, o, "guard");
                        tr!(
                            s,
                            "shield {o} {v} {max} {grant} {_prior} {}",
                            s.get_entity(o).unwrap().shield()
                        );
                    }
                }
            }
            _ => {}
        }
    }
    fn step(&mut self, s: &mut StableSim, o: usize) -> Option<&'static str> {
        let age = s.tick().saturating_sub(self.born);
        let k = self.k;
        if age >= k.len() {
            return None;
        }
        let a = s.get_entity(o).filter(live)?;
        let p = a.pos();
        if interrupted(&a, k) {
            tr!(s, "interrupt {k:?} {age}");
            return None;
        }
        match k {
            Punch => {
                if age == 11 {
                    fx(s, o, if self.left { "sweepl" } else { "sweepr" }, target(o));
                    audio(s, o, "swing");
                } else if age == 14 {
                    let team = a.team();
                    let raw = a.stat().attack;
                    if let Some(b) = s.get_entity(self.v).filter(|b| {
                        enemy(s, team, b)
                            && distance(p, b.pos()) <= (a.radius() + b.radius() + 34000) as f64
                    }) {
                        let at = b.pos();
                        if s.deal_damage_typed(
                            o,
                            self.v,
                            raw,
                            DamageTypeV1::Ad,
                            AttackTypeV1::BaseAttack,
                        ) {
                            fx(s, o, "spark", point(at));
                            audio(s, o, "punch");
                            tr!(s, "punch {o} {} {raw}", self.v);
                        }
                    }
                }
            }
            Quake => {
                if age == 20 {
                    slam(s, o, k, self.aim, self.left)
                }
            }
            Grab => {
                self.hand(s, o, p, age);
                if let Hand::Done = self.hand {
                    if age < 39 {
                        let wrist = along(p, (if self.left { -1. } else { 1. }, 0.), 23800.);
                        fx(
                            s,
                            o,
                            if self.left { "handl3" } else { "handr3" },
                            point(wrist),
                        );
                    }
                }
            }
            Leap => {
                // The host substitutes the walk pose during ForceMove. Advance the
                // existing actor on the committed line, with normal CC and collisions.
                // Never snap to the destination. Abort the cast on a forced move.
                if (18..32).contains(&age) {
                    let _step = age - 17;
                    let left = 32 - age;
                    let limit = (distance(p, self.dest) / left as f64).min(2999.);
                    let next = toward(p, self.dest, limit);
                    let radius = a.radius();
                    if next != p
                        && clear(s, p, next, radius as i64)
                        && distance(self.start, next) <= 42001.
                    {
                        if !s.entity_set_pos(o, next.0, next.1) {
                            return None;
                        }
                        tr!(s, "flight {_step} {} {} {} {}", p.0, p.1, next.0, next.1);
                    }
                }
                if age < 32 {
                    fx(
                        s,
                        o,
                        &format!("warn{}", (age * 9 / 32).min(8)),
                        point(self.dest),
                    )
                }
                if age == 18 {
                    fx(s, o, "takeoff", point(p));
                    fx(s, o, if self.left { "arcl" } else { "arcr" }, target(o));
                    audio(s, o, "takeoff");
                    tr!(
                        s,
                        "leap {o} {} {} {} {}",
                        p.0,
                        p.1,
                        self.dest.0,
                        self.dest.1
                    );
                }
                if age == 32 {
                    slam(s, o, k, self.aim, self.left)
                }
            }
        }
        Some(k.name())
    }
}
#[derive(Clone, Default)]
struct Stone {
    owner: Option<usize>,
    last: Option<Point>,
    left: bool,
    hurt: usize,
    foot: usize,
    body: String,
    pending: Option<Pending>,
    guard: bool,
}
impl Stone {
    fn show(&mut self, s: &mut StableSim, o: usize, tag: &str, armor: usize) {
        if tier(armor) == 0 {
            if !self.body.is_empty() {
                s.entity_remove_buff(o, &self.body);
                self.body.clear()
            }
            return;
        }
        let name = format!(
            "go_b{}{}_{}",
            tier(armor),
            if self.left { 'l' } else { 'r' },
            tag
        );
        if self.body == name && has(s, o, &name) {
            return;
        }
        if !self.body.is_empty() {
            s.entity_remove_buff(o, &self.body);
        }
        s.add_buff(o, &BuffV1::named(&name));
        self.body = name;
        tr!(s, "pose {o} {}", self.body)
    }
    fn activate(&mut self, s: &mut StableSim, o: usize, e: BuffV1) {
        let parts: Vec<_> = e
            .name()
            .split(':')
            .skip(1)
            .filter_map(|v| v.parse::<usize>().ok())
            .collect();
        let &[i, at, v, x, y, r] = parts.as_slice() else {
            return;
        };
        let Some(&k) = ACTIONS.get(i) else { return };
        let Some(a) = s.get_entity(o) else { return };
        let p = a.pos();
        let aim = (x as u64, y as u64);
        self.left = aim.0 < p.0;
        let dest = if k == Leap {
            landing(s, p, aim, a.radius(), r)
        } else {
            aim
        };
        self.pending = Some(Pending {
            k,
            v,
            aim,
            start: p,
            dest,
            born: at,
            hand: Hand::Ready,
            left: self.left,
        });
        s.entity_remove_buff(o, e.name());
        if k == Leap {
            audio(s, o, "crouch")
        }
    }
}
impl StablePassive for Stone {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, _: usize, o: usize) {
        *self = Self::default();
        self.owner = Some(o);
        if let Some(a) = s.get_entity(o) {
            let ar = a.stat().defence;
            self.left = a.pos().0 > 480000;
            let names: Vec<_> = (0..a.buff_count())
                .filter_map(|i| a.buff_at(i))
                .filter(|b| {
                    b.name().starts_with("go_b")
                        || b.name().starts_with("goc:")
                        || b.name() == "go_guard"
                })
                .collect();
            for b in names {
                s.entity_remove_buff(o, b.name());
            }
            self.show(s, o, "idle", ar);
            tr!(s, "spawn {o} {ar}")
        }
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(o) = self.owner.take() {
            if !self.body.is_empty() {
                s.entity_remove_buff(o, &self.body);
            }
            s.entity_remove_buff(o, "go_guard");
            audio(s, o, "death");
            tr!(s, "death {o}");
        }
        *self = Self::default()
    }
    fn on_damaged(&mut self, s: &mut StableSim, _: usize, _: usize, _: usize, d: usize) {
        if d > 0 && s.tick() > self.hurt + 19 {
            self.hurt = s.tick() + 14
        }
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, _player: usize, o: usize) {
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        let t = s.tick();
        let p = a.pos();
        let old = self.last.replace(p).unwrap_or(p);
        let ar = a.stat().defence;
        self.owner = Some(o);
        let stun = cc(&a, CcKindV1::Stun) || cc(&a, CcKindV1::Airborne);
        let guard = has(s, o, "go_guard");
        let events: Vec<_> = (0..a.buff_count())
            .filter_map(|i| a.buff_at(i))
            .filter(|b| b.name().starts_with("goc:"))
            .collect();
        #[cfg(feature = "golem-trace")]
        if t % 30 == 0 || self.pending.is_some() {
            let pl = s.get_player(_player);
            tr!(
                s,
                "state {o} {} {} {} {ar} {} {} {} {} {} {:?} {:?} {:?}",
                a.level(),
                p.0,
                p.1,
                a.stat().hp,
                a.shield(),
                a.attack_interval(),
                a.hp().0,
                a.radius(),
                pl.as_ref().and_then(|p| p.lane()),
                pl.as_ref().map(|p| p.item_keys()),
                pl.and_then(|p| p.cooldowns())
            );
        }
        if guard && a.shield() == 0 {
            s.entity_remove_buff(o, "go_guard");
        }
        if self.guard != has(s, o, "go_guard") {
            self.guard = !self.guard;
            tr!(s, "guard {o} {}", self.guard)
        }
        for e in events {
            self.activate(s, o, e)
        }
        let mut tag = None;
        if let Some(mut cast) = self.pending.take() {
            tag = cast.step(s, o);
            if tag.is_some() {
                self.pending = Some(cast)
            }
        }
        let moving = distance(p, old) > 110.;
        let base = if stun {
            "stun"
        } else if self.hurt > t {
            "hit"
        } else if moving {
            "run"
        } else {
            "idle"
        };
        if tag.is_none() && moving && p.0.abs_diff(old.0) > 100 {
            self.left = p.0 < old.0
        }
        if tag.is_none() && base == "run" && t >= self.foot + 48 {
            self.foot = t;
            audio(s, o, "step");
        }
        self.show(s, o, tag.unwrap_or(base), ar);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        for (a, t) in [
            (0, 0),
            (40, 0),
            (150, 0),
            (199, 0),
            (200, 1),
            (201, 1),
            (499, 1),
            (500, 2),
            (501, 2),
            (700, 2),
        ] {
            assert_eq!(tier(a), t);
            assert_eq!(control(Leap, a).1, 60 * (1 + t) as u64);
            assert_eq!(control(Quake, a).1, 60);
            assert_eq!(control(Quake, a).0 == CcKindV1::Stun, a < 200);
            assert_eq!(Grab.raw(555, a), 0);
        }
        assert_eq!(Quake.raw(0, 200), 200);
        assert_eq!(Leap.raw(0, 500), 520);
    }
    #[test]
    fn mirrored_aim_and_sweep() {
        let center = (90000, 90000);
        for i in 0..16 {
            let a = i as f64 * std::f64::consts::PI / 8.;
            let p = along(center, (a.cos(), a.sin()), 45000.);
            assert_eq!(bearing(center, p), i);
            assert!(cone(center, p, p, 45002));
            assert!(in_line(center, direction(center, p), p, 7000).is_some());
            assert!(in_line(center, direction(p, center), p, 7000).is_none());
        }
    }
    #[test]
    fn incomplete_pull_and_no_op() {
        let a = (48000, 50000);
        let b = (15000, 50000);
        assert!(!arrived(a, b, a));
        assert!(!arrived(a, a, a));
        assert!(arrived(a, b, (17000, 50000)));
        assert!(!arrived(a, b, (17001, 50000)));
        assert!(!arrived(a, b, (10000, 50000)));
    }
    #[test]
    fn armor_does_not_scale_attack_or_grab() {
        for armor in 0..=700 {
            assert_eq!(Punch.raw(135, armor), 135);
            assert_eq!(Grab.raw(135, armor), 0);
            assert_eq!(Quake.raw(135, armor), 60 + 7 * armor / 10);
            assert_eq!(Leap.raw(135, armor), 120 + 4 * armor / 5);
        }
    }
    #[test]
    fn hitboxes() {
        assert!(cone((10, 10), (20, 10), (15, 15), 9));
        assert!(!cone((10, 10), (20, 10), (15, 16), 9));
        assert!(!cone((10, 10), (20, 10), (20, 10), 9));
        assert!(in_line((0, 0), (1., 0.), (42000, 9900), 6000).is_some());
        assert!(in_line((0, 0), (1., 0.), (42000, 10001), 6000).is_none());
        assert!(arrived((48000, 30000), (12000, 30000), (13200, 30000)));
        assert!(!arrived((48000, 30000), (12000, 30000), (36000, 30000)));
    }
}

#[cfg(feature = "golem-trial")]
pub(super) mod trial;
