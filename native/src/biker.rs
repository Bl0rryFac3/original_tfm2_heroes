//! One native actor per player. Pose, ability timers and receipts are per instance.
use super::mangtae::{cc_immune, distance, toward};
use super::{champions, has, point, target, Point, MAPS, MOD};
use mod_api_stable::*;
#[cfg(feature = "biker-trace")]
fn trace(s: &StableSim, msg: std::fmt::Arguments) {
    use std::io::Write;
    static LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
    if let Ok(mut guard) = LOG.lock() {
        if guard.is_none() {
            *guard = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open("biker.log")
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
macro_rules! tr {($s:expr,$($arg:tt)*)=>{{#[cfg(feature="biker-trace")]trace($s,format_args!($($arg)*));}}}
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
    if !s.play_view_effect(&format!("bi_{k}"), o, &p, 0, 0, 0) {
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
        let _ok = s.play_sfx(&format!("bi_{k}"), o, &target(o));
        tr!(s, "audio {o} {k} {_ok}");
    }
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
use EntityKindV1::{Champion, Epic, Jungle, Minion, Serpen};
const SLOTS: [&str; 4] = ["attack", "skill", "skill2", "ult"];
pub fn register(m: &mut StableMod) {
    for (i, k) in SLOTS.iter().enumerate() {
        m.add_native_effect(format!("{MOD}:bi_{k}"), Order(i));
    }
    m.add_native_passive(format!("{MOD}:bi_host"), Biker::default());
}
fn eligible(e: &StableEntity) -> bool {
    matches!(e.kind(), Some(Champion | Minion | Jungle | Epic | Serpen))
}
fn interrupted(e: &StableEntity, k: usize) -> bool {
    [
        CcKindV1::Stun,
        CcKindV1::Airborne,
        CcKindV1::Taunt,
        CcKindV1::Fear,
        CcKindV1::Charm,
        CcKindV1::ForceMove,
    ]
    .into_iter()
    .any(|c| cc(e, c))
        || (k > 0 && cc(e, CcKindV1::BlockSkill) && !cfg!(feature = "biker-trial"))
}
fn planted(a: &StableEntity) -> bool {
    cc(a, CcKindV1::Bind) || cc(a, CcKindV1::BlockMoveSkill)
}
fn in_disk(p: Point, e: &StableEntity, r: usize) -> bool {
    distance(p, e.pos()) <= (r + e.radius()) as f64
}
fn voice(s: &mut StableSim, o: usize, k: &str) {
    // Reuse the existing broadcast lock so all ten legacy heroes remain byte-for-byte unchanged.
    // Reserve the highest-priority calls for the formation.
    if (!matches!(k, "r" | "gang" | "dead") && has(s, o, "bi_actor"))
        || (matches!(k, "w" | "q" | "hot" | "basic") && has(s, o, "bi_chatter"))
        || k == "basic" && has(s, o, "bi_basic_lock")
        || champions(s).any(|id| super::librarian::GATES.iter().any(|g| has(s, id, g)))
    {
        return;
    }
    for (gate, n) in [("xe_voice_lock", 90), ("bi_actor", 210)] {
        s.add_buff(o, &BuffV1::timed(gate, n));
    }
    if matches!(k, "w" | "q" | "hot" | "basic") {
        s.add_buff(o, &BuffV1::timed("bi_chatter", 720));
    }
    if k == "basic" {
        s.add_buff(o, &BuffV1::timed("bi_basic_lock", 600));
    }
    audio(s, o, &format!("voice_{k}"))
}
fn cue(s: &mut StableSim, o: usize, k: &str) {
    let gate = format!("bi_s_{k}");
    if !has(s, o, &gate) {
        s.add_buff(o, &BuffV1::timed(&gate, 12));
        audio(s, o, k)
    }
}
fn set_pose(s: &mut StableSim, o: usize, prev: &mut String, key: String) {
    if *prev == key && (key.is_empty() || has(s, o, &key)) {
        return;
    }
    if !prev.is_empty() {
        s.entity_remove_buff(o, prev);
    }
    if !key.is_empty() {
        s.add_buff(o, &BuffV1::named(&key));
    }
    *prev = key;
}
#[derive(Clone, Copy)]
struct Order(usize);
fn side(left: bool) -> char {
    if left {
        'l'
    } else {
        'r'
    }
}
fn dmg(s: &mut StableSim, o: usize, v: usize, n: usize) -> bool {
    s.deal_damage_typed(o, v, n, DamageTypeV1::Ad, AttackTypeV1::Skill)
}
use std::collections::BTreeMap;
const LEN: [usize; 4] = [21, 36, 32, 69];
fn amount(k: usize, ad: usize, hot: bool) -> usize {
    match k {
        0 => ad * if hot { 120 } else { 80 } / 100,
        1 => 90 + ad * 60 / 100,
        2 => 100 + ad * 70 / 100,
        3 => 150 + ad * 80 / 100,
        _ => 12 + ad * 5 / 100,
    }
}
impl StableEffectType for Order {
    fn expected_damage(&self, a: &StatV1) -> (usize, usize) {
        (amount(self.0, a.attack, false), 0)
    }
    fn expected_move_distance(&self) -> Option<(usize, u64)> {
        match self.0 {
            1 => Some((9, 54000)),
            2 => Some((8, 32000)),
            _ => None,
        }
    }
    fn expected_rush_effect(&self) -> bool {
        self.0 > 0
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, i: InputTargetV1) {
        let v = i.target_id;
        let key = format!("bic:{}:{}:{v}", self.0, s.tick());
        s.add_buff(o, &BuffV1::timed(&key, 4));
        tr!(s, "order {o} {} {v}", self.0)
    }
}
fn lerp(a: Point, b: Point, i: usize, n: usize) -> Point {
    let f = |x: u64, y: u64| (x * (n - i) as u64 + y * i as u64 + n as u64 / 2) / n as u64;
    (f(a.0, b.0), f(a.1, b.1))
}
fn ray(a: Point, b: Point, d: f64, left: bool) -> Point {
    let n = distance(a, b);
    if n == 0. {
        return ((a.0 as f64 + if left { -d } else { d }) as u64, a.1);
    }
    let f = |x: u64, y: u64| (x as f64 + (y as f64 - x as f64) * d / n).round() as u64;
    (f(a.0, b.0), f(a.1, b.1))
}
fn focus(p: Point, q: Point, left: bool) -> Point {
    let gap = distance(p, q);
    if gap < 20000. {
        ray(p, q, 20000., left)
    } else if gap > 46000. {
        toward(p, q, 45999.)
    } else {
        q
    }
}
fn star(p: Point, c: Point) -> [Point; 5] {
    // Fixed-point table. Clockwise in screen coordinates. No runtime trig.
    let x = p.0 as i64 - c.0 as i64;
    let y = p.1 as i64 - c.1 as i64;
    [
        (1000000, 0),
        (309017, 951057),
        (-809017, 587785),
        (-809017, -587785),
        (309017, -951057),
    ]
    .map(|(u, v)| {
        (
            (c.0 as i64 + (x * u - y * v) / 1000000).max(0) as u64,
            (c.1 as i64 + (x * v + y * u) / 1000000).max(0) as u64,
        )
    })
}
// First point of intersection along a swept segment (0..1). Include the target body.
fn touch(a: Point, b: Point, q: Point, r: usize) -> Option<f64> {
    let (x, y) = (a.0 as f64 - q.0 as f64, a.1 as f64 - q.1 as f64);
    let (u, v) = (b.0 as f64 - a.0 as f64, b.1 as f64 - a.1 as f64);
    let h = x * x + y * y - (r * r) as f64;
    if h <= 0. {
        return Some(0.);
    }
    let l = u * u + v * v;
    let z = x * u + y * v;
    let d = z * z - l * h;
    if d < 0. || l == 0. || z >= 0. {
        return None;
    }
    let t = (-z - d.sqrt()) / l;
    (t <= 1.).then_some(t.max(0.))
}
fn stun(s: &mut StableSim, v: usize, n: usize) {
    if s.get_entity(v).is_some_and(|e| live(&e) && !cc_immune(&e)) {
        s.apply_cc(v, &CcV1::of_kind(CcKindV1::Stun, n as u64));
        tr!(s, "stun {v} {n}");
    }
}
fn roster(s: &StableSim, team: usize, champs: bool) -> Vec<(usize, Point, usize, bool)> {
    (0..s.entity_count())
        .filter_map(|i| s.entity_at(i))
        .filter(|b| if champs { b.is_champion() } else { eligible(b) })
        .filter(|b| enemy(s, team, b))
        .map(|b| (b.id(), b.pos(), b.radius(), b.is_champion()))
        .collect()
}
#[derive(Clone, Default)]
struct Ride {
    k: usize,
    v: usize,
    t: usize,
    hot: bool,
    done: bool,
    p: Point,
    to: Point,
    pts: [Point; 5],
    blocked: [bool; 5],
    hit: BTreeMap<usize, u8>,
    foes: BTreeMap<usize, Point>,
}
fn accept(mask: &mut u8, i: usize) -> bool {
    if mask.count_ones() >= 2 || *mask & (1 << i) != 0 {
        return false;
    }
    *mask |= 1 << i;
    true
}
#[derive(Clone, Default)]
struct Biker {
    owner: Option<usize>,
    last: Option<Point>,
    left: bool,
    hurt: usize,
    pose: String,
    hud: String,
    guard: String,
    plate: usize,
    heat: usize,
    clock: usize,
    cast: Option<Ride>,
    pending: Option<(usize, usize, bool)>,
    trail: Vec<(Point, Point, usize)>,
    marks: Vec<(Point, usize)>,
    rails: Vec<(Point, usize, usize)>,
    burn: BTreeMap<usize, usize>,
    slows: BTreeMap<usize, [usize; 2]>,
    rev: usize,
    roll: usize,
    turn: usize,
}
impl Biker {
    fn add(&mut self, s: &mut StableSim, o: usize, n: usize) {
        let before = self.heat;
        self.heat = (self.heat + n).min(100);
        if before < 100 && self.heat == 100 {
            cue(s, o, "heat");
            fx(s, o, &format!("pop{}", side(self.left)), target(o));
            tr!(s, "ready {o}")
        }
    }
    fn command(&mut self, s: &mut StableSim, o: usize, k: usize, mut v: usize) {
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        if k >= 4 || interrupted(&a, k) || k > 0 && planted(&a) {
            tr!(s, "blocked {o} {k}");
            return;
        }
        let p = a.pos();
        let team = a.team();
        let t = s.tick();
        if k == 1 {
            let Some((_, _, best)) = champions(s)
                .filter_map(|i| s.get_entity(i))
                .filter(|b| enemy(s, team, b) && in_disk(p, b, a.radius() + 54000))
                .map(|b| (b.hp().1, distance(p, b.pos()).round() as u64, b.id()))
                .min()
            else {
                return;
            };
            v = best;
        }
        let Some(b) = s.get_entity(v).filter(|b| enemy(s, team, b)) else {
            return;
        };
        if (k == 1 || k == 3) && !b.is_champion() || k == 2 && !eligible(&b) {
            return;
        }
        let q = b.pos();
        let _gap = distance(p, q);
        let mut r = Ride {
            k,
            v,
            t,
            p,
            to: q,
            hot: k == 0 && self.heat == 100 && b.is_champion(),
            ..Default::default()
        };
        let _kind = b.kind();
        let _hp = b.hp();
        let shield = a.shield();
        let cap = a.hp().1 / 10;
        match k {
            0 => {
                if r.hot {
                    cue(s, o, "throttle");
                    voice(s, o, "hot")
                }
            }
            1 => {
                let gain = cap.saturating_sub(shield);
                if gain > 0 && s.entity_add_shield(o, gain, 600000) {
                    self.plate = t + 9;
                    let d = side(q.0 < p.0);
                    fx(s, o, &format!("plate{d}"), target(o));
                    fx(s, o, &format!("flash{d}"), target(o));
                    cue(s, o, "guard")
                }
                tr!(s, "shield {o} {cap} {shield} {gain}");
                r.to = ray(p, q, 54000., self.left);
                self.add(s, o, 20);
                cue(s, o, "charge");
                voice(s, o, "q");
            }
            2 => {
                r.to = ray(p, q, 32000., self.left);
                self.add(s, o, 30);
                cue(s, o, "gear");
                if t / 60 % 3 != 0 {
                    voice(s, o, "w")
                }
            }
            _ => {
                // Actors can move between the native order and this callback.
                // Project onto the same bearing so the star always resolves.
                if _gap > 46000. {
                    tr!(s, "clamp {o} {_gap}");
                }
                let center = focus(p, q, self.left);
                r.pts = star(p, center);
                r.to = r.pts[2];
                for j in 1..5 {
                    if !clear(s, r.pts[j], r.pts[j], 3200) {
                        r.blocked[j] = true;
                    }
                }
                self.burn.clear();
                self.marks.clear();
                self.rails.clear();
                self.trail.clear();
                cue(s, o, "arrive");
                voice(s, o, if t / 60 % 2 == 0 { "r" } else { "gang" });
                tr!(s, "star {o} {:?} {:?} {:?}", center, r.pts, r.blocked);
            }
        }
        if r.to.0.abs_diff(p.0) > 120 {
            self.left = r.to.0 < p.0
        }
        tr!(
            s,
            "cast {o} {k} {v} {} {} {} {} {} {} {} {} {:?} {}",
            self.heat,
            r.hot,
            p.0,
            p.1,
            q.0,
            q.1,
            _hp.0,
            _hp.1,
            _kind,
            _gap.round()
        );
        self.cast = Some(r);
    }
    fn sweep(
        &mut self,
        s: &mut StableSim,
        o: usize,
        r: &mut Ride,
        dt: usize,
        team: usize,
        ad: usize,
    ) {
        let t = s.tick();
        let mut paths = vec![];
        if dt == 27 {
            cue(s, o, "pass")
        }
        for i in 0..5 {
            if r.blocked[i] && dt >= 27 {
                continue;
            }
            let a = r.pts[i];
            let b = r.pts[(i + 2) % 5];
            let dir = side(b.0 < a.0);
            if dt < 27 {
                if dt == 0 {
                    fx(s, o, if i == 0 { "signal" } else { "lamp" }, point(a))
                }
                if dt == 14 {
                    fx(s, o, "ping", point(a))
                }
                if !r.blocked[i] && dt % 6 == 0 && dt < 24 {
                    let steps = (distance(a, b) / 10000.).ceil() as usize;
                    for j in 1..steps {
                        let p = lerp(a, b, j, steps);
                        if !clear(s, lerp(a, b, j - 1, steps), p, 1800) {
                            break;
                        }
                        fx(s, o, "guide", point(p))
                    }
                }
            }
            let j = dt.saturating_sub(26);
            let mut at = lerp(a, b, j, 30);
            if j > 0 {
                let prev = lerp(a, b, j - 1, 30);
                if !clear(s, prev, at, if i == 0 { 6000 } else { 3200 })
                    || i == 0 && !s.entity_set_pos(o, at.0, at.1)
                {
                    r.blocked[i] = true;
                    tr!(s, "wall R {i} {j}");
                    continue;
                }
                paths.push((i, prev, at));
                self.trail.push((prev, at, t + 180));
                let angle = ((b.1 as f64 - a.1 as f64).atan2(b.0 as f64 - a.0 as f64) * 10.
                    / std::f64::consts::PI)
                    .round() as i32;
                self.rails
                    .push((lerp(prev, at, 1, 2), t + 180, angle.rem_euclid(10) as usize));
                if (j - 1) % 3 == 0 || j == 30 {
                    at = lerp(prev, at, 1, 2);
                    if self.marks.iter().all(|(m, _)| distance(*m, at) > 4700.) {
                        self.marks.push((at, t + 180))
                    }
                }
                if j == 30 && i > 0 {
                    fx(s, o, "leave", point(b))
                }
            }
            if i > 0 {
                fx(
                    s,
                    o,
                    &format!("crew{dir}{}", (dt / 4) % 9),
                    point(lerp(a, b, j, 30)),
                )
            }
        }
        if dt == 26 {
            for (v, q, _, _) in roster(s, team, true) {
                r.foes.insert(v, q);
            }
        }
        if paths.is_empty() {
            return;
        }
        let mut hits = vec![];
        for (v, q, rad, _) in roster(s, team, true) {
            let prev = r.foes.insert(v, q).unwrap_or(q);
            for &(i, a, b) in &paths {
                // In the moving target frame a linear enemy step is a reverse rider step.
                // Ignore discontinuous jumps, including a respawn.
                let old = if distance(q, prev) < 12000. {
                    (
                        (a.0 + q.0).saturating_sub(prev.0),
                        (a.1 + q.1).saturating_sub(prev.1),
                    )
                } else {
                    a
                };
                if let Some(f) = touch(old, b, q, rad + 5000) {
                    hits.push(((f * 1000000.) as u64, i, v, q))
                }
            }
        }
        hits.sort_unstable();
        for (_, i, v, q) in hits {
            let mask = r.hit.entry(v).or_default();
            if !accept(mask, i) {
                continue;
            }
            let n = amount(3, ad, false);
            if !dmg(s, o, v, n) {
                continue;
            }
            tr!(
                s,
                "cross {o} {v} {i} {} {n} {} {}",
                mask.count_ones(),
                q.0,
                q.1
            );
            fx(s, o, "cross", target(v));
            cue(s, o, "cross");
            if mask.count_ones() == 1 && s.get_entity(v).is_some_and(|e| live(&e) && !cc_immune(&e))
            {
                let source = champions(s)
                    .filter(|&x| x != o)
                    .filter_map(|x| s.get_entity(x))
                    .filter(|x| live(x) && x.team() == team)
                    .map(|x| (distance(x.pos(), q).round() as u64, x.id()))
                    .min()
                    .map_or(o, |z| z.1);
                let _ok = s.entity_knockback(source, v, 1500, 8);
                tr!(s, "push {o} {source} {v} {_ok}");
                self.slows.entry(v).or_default()[1] = t + 90;
            }
        }
    }
    fn ground(&mut self, s: &mut StableSim, o: usize, team: usize, ad: usize) {
        let t = s.tick();
        self.rails.retain(|x| x.1 > t);
        for &(p, end, i) in &self.rails {
            if (end - t) % 6 == 0 {
                fx(s, o, &format!("rail{i}"), point(p))
            }
        }
        self.trail.retain(|x| x.2 > t);
        self.marks.retain(|x| x.1 > t);
        for (i, &(p, end)) in self.marks.iter().enumerate() {
            if (end - t) % 5 == 0 {
                fx(s, o, &format!("fire{}", ((end - t) / 5 + i) % 9), point(p))
            }
        }
        let mut inside = vec![];
        if !self.trail.is_empty() {
            for (v, q, rad, champ) in roster(s, team, false) {
                if !self
                    .trail
                    .iter()
                    .any(|&(a, b, _)| touch(a, b, q, rad + 4000).is_some())
                {
                    continue;
                }
                if champ {
                    inside.push(v);
                    self.slows.entry(v).or_default();
                }
                let ticks = self.burn.entry(v).or_default();
                if *ticks < 180 {
                    *ticks += 1;
                    if *ticks % 30 == 0 {
                        let n = amount(4, ad, false);
                        s.deal_damage_typed(o, v, n, DamageTypeV1::Ap, AttackTypeV1::Skill);
                        tr!(s, "burn {o} {v} {} {n}", *ticks / 30);
                    }
                }
            }
        }
        self.slows.retain(|&v, h| {
            let slow = if h[1] > t {
                30
            } else if h[0] > t {
                20
            } else if inside.contains(&v) {
                15
            } else {
                0
            };
            let name = format!("bi_slow{o}");
            if has(s, v, &name) {
                s.entity_remove_buff(v, &name);
            }
            if slow != 0 && s.get_entity(v).is_some_and(|b| live(&b) && !cc_immune(&b)) {
                s.add_buff(
                    v,
                    &BuffV1 {
                        move_speed_mult: -slow,
                        ..BuffV1::timed(&name, 2)
                    },
                );
                true
            } else {
                false
            }
        });
    }
    fn step(&mut self, s: &mut StableSim, o: usize) -> Option<&'static str> {
        let mut r = self.cast.take()?;
        let a = s.get_entity(o).filter(live)?;
        let t = s.tick();
        let dt = t - r.t;
        let k = r.k;
        let v = r.v;
        if dt >= LEN[k] {
            return None;
        }
        if interrupted(&a, k) || k > 0 && planted(&a) {
            tr!(s, "interrupt {o} {k} {dt}");
            return None;
        }
        let (p, team, rad, ad) = (a.pos(), a.team(), a.radius(), a.stat().attack);
        let dir = side(self.left);
        match k {
            0 => {
                if dt == 6 && r.hot {
                    fx(s, o, &format!("pop{dir}"), target(o));
                    cue(s, o, "pop")
                }
                if dt == 9 {
                    if let Some(b) = s
                        .get_entity(v)
                        .filter(|b| enemy(s, team, b) && in_disk(p, b, rad + 26000))
                    {
                        let n = amount(0, ad, r.hot);
                        let _kind = b.kind();
                        if r.hot {
                            self.pending = Some((v, t, false))
                        }
                        let ok = s.deal_damage_typed(
                            o,
                            v,
                            n,
                            DamageTypeV1::Ad,
                            AttackTypeV1::BaseAttack,
                        );
                        tr!(
                            s,
                            "ram {o} {v} {n} {} {ok} {:?} {}",
                            r.hot,
                            _kind,
                            self.heat
                        );
                        if ok && !r.hot {
                            fx(s, o, &format!("tap{dir}"), target(o));
                            if _kind == Some(Champion) || !has(s, o, "bi_farm") {
                                cue(s, o, "tap");
                                s.add_buff(o, &BuffV1::timed("bi_farm", 105));
                            }
                            if t > 180 && _kind == Some(Champion) {
                                voice(s, o, "basic")
                            }
                        }
                    } else {
                        tr!(s, "miss {o} 0 {v} {}", self.heat)
                    }
                }
            }
            1 if (9..27).contains(&dt) && !r.done => {
                let to = lerp(r.p, r.to, dt - 8, 18);
                if let Some(b) = s.get_entity(v).filter(|b| enemy(s, team, b)) {
                    let f = touch(p, to, b.pos(), rad + b.radius() + 2);
                    let end = if let Some(x) = f {
                        toward(p, to, distance(p, to) * x)
                    } else {
                        to
                    };
                    if !clear(s, p, end, 6000) || !s.entity_set_pos(o, end.0, end.1) {
                        tr!(s, "wall Q {o} {dt}");
                        r.done = true
                    } else if f.is_some() {
                        let n = amount(k, ad, false);
                        if dmg(s, o, v, n) {
                            stun(s, v, 90);
                            fx(s, o, "strike", target(v));
                            cue(s, o, "slam");
                            tr!(s, "charge {o} {v} {n} {dt} {:?}", end)
                        }
                        r.done = true;
                    } else if dt % 4 == 1 {
                        fx(s, o, &format!("wake{dir}"), target(o))
                    }
                } else {
                    r.done = true
                }
                if dt == 26 && !r.done {
                    tr!(s, "miss {o} 1 {v}")
                }
            }
            2 if (8..24).contains(&dt) && !r.done => {
                let end = lerp(r.p, r.to, dt - 7, 16);
                if !clear(s, p, end, 6000) || !s.entity_set_pos(o, end.0, end.1) {
                    tr!(s, "wall W {o} {dt}");
                    r.done = true
                } else {
                    if dt == 8 {
                        cue(s, o, "skid");
                        fx(s, o, &format!("grind{dir}"), target(o))
                    }
                    if dt == 12 {
                        fx(s, o, &format!("dust{dir}"), target(o))
                    }
                    if dt % 4 == 0 {
                        fx(s, o, &format!("tread{dir}"), point(p))
                    }
                    for (id, q, br, champ) in roster(s, team, false) {
                        if r.hit.contains_key(&id) || touch(p, end, q, br + 8000).is_none() {
                            continue;
                        }
                        r.hit.insert(id, 1);
                        let n = amount(k, ad, false);
                        if dmg(s, o, id, n) {
                            if champ {
                                self.slows.entry(id).or_default()[0] = t + 120;
                            }
                            fx(s, o, "graze", target(id));
                            cue(s, o, "spark");
                            tr!(
                                s,
                                "drift {o} {id} {n} {dt} {:?}",
                                s.get_entity(id).and_then(|e| e.kind())
                            );
                        }
                    }
                    if dt == 23 {
                        tr!(s, "slide {o} {:?} {:?} {}", r.p, end, r.hit.len())
                    }
                }
            }
            3 if dt < 57 => {
                self.sweep(s, o, &mut r, dt, team, ad);
                if dt == 48 {
                    cue(s, o, "fire")
                }
            }
            _ => {}
        }
        let tag = if r.hot { "hot" } else { SLOTS[k] };
        self.cast = Some(r);
        Some(tag)
    }
}
impl StablePassive for Biker {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, _id: usize, o: usize) {
        *self = Self::default();
        self.owner = Some(o);
        if let Some(a) = s.get_entity(o) {
            self.left = a.team() == 1;
            self.last = Some(a.pos());
        }
        set_pose(
            s,
            o,
            &mut self.pose,
            format!("bi_b{}_idle", side(self.left)),
        );
        tr!(s, "spawn {o} {_id}");
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(o) = self.owner {
            if let Some(p) = self.last {
                fx(s, o, &format!("dead{}", side(self.left)), point(p))
            }
            for tag in [&self.hud, &self.pose, &self.guard] {
                if !tag.is_empty() {
                    s.entity_remove_buff(o, tag);
                }
            }
            audio(s, o, "crash");
            voice(s, o, "dead");
            tr!(
                s,
                "death {o} {} {} {}",
                self.heat,
                self.trail.len(),
                self.cast.is_some()
            )
        }
        *self = Self::default();
    }
    fn on_attack(&mut self, s: &mut StableSim, _: usize, _: usize, v: usize, d: &mut usize) {
        if let Some((id, t, confirmed)) = self.pending.as_mut() {
            if v == *id && s.tick() <= *t + 1 && *d > 0 {
                *confirmed = true;
                tr!(
                    s,
                    "confirm {v} {d} {}",
                    s.get_entity(v).map_or(0, |e| e.shield())
                )
            }
        }
    }
    fn on_damaged(&mut self, s: &mut StableSim, _: usize, _: usize, _: usize, d: usize) {
        if d > 0 && s.tick() > self.hurt + 30 {
            self.hurt = s.tick() + 10
        }
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, _id: usize, o: usize) {
        let t = s.tick();
        #[cfg(feature = "biker-trial")]
        trial::tick(self, s, o);
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        self.owner = Some(o);
        let p = a.pos();
        let old = self.last.replace(p).unwrap_or(p);
        let (team, ad) = (a.team(), a.stat().attack);
        let stopped = cc(&a, CcKindV1::Stun) || cc(&a, CcKindV1::Airborne);
        let events: Vec<_> = (0..a.buff_count())
            .filter_map(|i| a.buff_at(i))
            .filter(|b| b.name().starts_with("bic:"))
            .collect();
        if let Some((v, at, confirmed)) = self.pending {
            if confirmed {
                self.heat = 0;
                self.pending = None;
                stun(s, v, 60);
                fx(s, o, "hot", target(v));
                cue(s, o, "heavy");
                tr!(s, "spend {o} {v}")
            } else if t > at + 1 {
                self.pending = None;
                tr!(s, "retain {o} {v}")
            }
        }
        self.clock += 1;
        if self.clock == 30 {
            self.clock = 0;
            self.add(s, o, 1)
        }
        for e in events {
            let args: Vec<usize> = e
                .name()
                .split(':')
                .skip(1)
                .filter_map(|q| q.parse().ok())
                .collect();
            s.entity_remove_buff(o, e.name());
            if let [k, _, v] = args[..] {
                self.command(s, o, k, v)
            }
        }
        if t == 75 {
            voice(s, o, "intro");
            cue(s, o, "start")
        }
        let act = self.step(s, o);
        self.ground(s, o, team, ad);
        let moving = distance(p, old) > 110.;
        if act.is_none()
            && moving
            && p.0.abs_diff(old.0) > 110
            && t >= self.turn
            && self.left != (p.0 < old.0)
        {
            self.left = p.0 < old.0;
            self.turn = t + 5
        }
        let tag = act.unwrap_or(if stopped {
            "stun"
        } else if moving {
            "run"
        } else if self.hurt > t {
            "hit"
        } else {
            "idle"
        });
        if tag == "run" {
            self.roll += 1;
            if self.roll == 12 && t >= self.rev && t > 165 {
                cue(s, o, "roll");
                self.rev = t + 900
            }
        } else {
            self.roll = 0
        }
        let dir = side(self.left);
        let pose = format!("bi_b{dir}_{tag}");
        if pose != self.pose {
            tr!(s, "pose {o} {pose} {} {}", p.0, p.1)
        }
        set_pose(s, o, &mut self.pose, pose);
        set_pose(s, o, &mut self.hud, format!("bi_heat{}", self.heat / 20));
        let guard = if self.plate != 0 && s.get_entity(o).unwrap().shield() > 0 && t >= self.plate {
            format!("bi_fork{dir}")
        } else {
            String::new()
        };
        if s.get_entity(o).unwrap().shield() == 0 && self.plate < t {
            self.plate = 0
        }
        set_pose(s, o, &mut self.guard, guard);
        #[cfg(feature = "biker-trace")]
        if t % 60 == 0 {
            if let (Some(pl), Some(a)) = (s.get_player(_id), s.get_entity(o)) {
                tr!(
                    s,
                    "state {o} {} {} {} {} {} {} {} {} {} {} {} {} {:?} {:?} {} {}",
                    a.level(),
                    pl.cs(),
                    pl.kills(),
                    pl.assists(),
                    self.heat,
                    ad,
                    a.hp().0,
                    a.hp().1,
                    a.attack_interval(),
                    p.0,
                    p.1,
                    a.team(),
                    pl.lane(),
                    pl.item_keys(),
                    a.shield(),
                    self.trail.len()
                )
            }
        }
    }
}
#[cfg(feature = "biker-trial")]
mod trial;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curve() {
        for (ad, a, h, q, w, r, f) in [
            (95, 76, 114, 147, 166, 226, 16),
            (167, 133, 200, 190, 216, 283, 20),
            (293, 234, 351, 265, 305, 384, 26),
        ] {
            assert_eq!(
                [
                    amount(0, ad, false),
                    amount(0, ad, true),
                    amount(1, ad, false),
                    amount(2, ad, false),
                    amount(3, ad, false),
                    amount(4, ad, false)
                ],
                [a, h, q, w, r, f]
            );
        }
    }
    #[test]
    fn empty_center() {
        let c = (450000, 460000);
        for (radius, want) in [(20000, 5), (46000, 5), (50000, 0)] {
            let pt = star((c.0, c.1 - radius), c);
            assert!(pt[1].0 > c.0);
            assert_eq!(
                (0..5)
                    .filter(|i| touch(pt[*i], pt[(*i + 2) % 5], c, 15000).is_some())
                    .count(),
                want
            );
            for i in 0..5 {
                assert_eq!(lerp(pt[i], pt[(i + 2) % 5], 30, 30), pt[(i + 2) % 5]);
            }
        }
    }
    #[test]
    fn range_between_order_and_commit() {
        let a = (200000, 200000);
        for b in [a, (217000, 204000), (247821, 200000), (260000, 270000)] {
            let d = distance(a, focus(a, b, false));
            assert!((19999.0..=46000.).contains(&d));
        }
        assert_eq!(focus(a, (232000, 200000), true), (232000, 200000));
    }
    #[test]
    fn caps_and_sweep() {
        let mut h = 0;
        assert!(accept(&mut h, 4));
        assert!(!accept(&mut h, 4));
        assert!(accept(&mut h, 1));
        assert!(!accept(&mut h, 2));
        assert_eq!(touch((0, 0), (10000, 0), (8000, 0), 2000), Some(0.6));
        assert_eq!(touch((0, 0), (10000, 0), (12001, 0), 2000), None);
        assert_eq!(touch((0, 0), (0, 0), (0, 0), 2000), Some(0.));
    }
}
