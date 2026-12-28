//! One native actor per player. Pose, ability timers and receipts are per instance.
use super::mangtae::{cc_immune, distance, toward};
use super::{champions, has, point, target, Point, MAPS, MOD};
use mod_api_stable::*;
#[cfg(feature = "xeno-trace")]
fn trace(s: &StableSim, msg: std::fmt::Arguments) {
    use std::io::Write;
    static LOG: std::sync::Mutex<Option<std::fs::File>> = std::sync::Mutex::new(None);
    if let Ok(mut guard) = LOG.lock() {
        if guard.is_none() {
            *guard = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open("xeno.log")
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
macro_rules! tr {($s:expr,$($arg:tt)*)=>{{#[cfg(feature="xeno-trace")]trace($s,format_args!($($arg)*));}}}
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
    if !s.play_view_effect(&format!("xe_{k}"), o, &p, 0, 0, 0) {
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
        let _ok = s.play_sfx(&format!("xe_{k}"), o, &target(o));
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
        m.add_native_effect(format!("{MOD}:xe_{k}"), Order(i));
    }
    m.add_native_passive(format!("{MOD}:xe_host"), Host::default());
}
fn bio(l: usize, c: usize, k: usize) -> usize {
    (l.saturating_sub(1) + usize::from(c >= 15) + usize::from(k > 0)).min(9)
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
        || (k > 0 && cc(e, CcKindV1::BlockSkill) && !cfg!(feature = "xeno-trial"))
}
fn planted(a: &StableEntity) -> bool {
    cc(a, CcKindV1::Bind) || cc(a, CcKindV1::BlockMoveSkill)
}
fn in_disk(p: Point, e: &StableEntity, r: usize) -> bool {
    distance(p, e.pos()) <= (r + e.radius()) as f64
}
fn neighbors(s: &StableSim, team: usize, primary: usize, p: Point) -> Vec<usize> {
    let mut v: Vec<_> = (0..s.entity_count())
        .filter_map(|i| s.entity_at(i))
        .filter(|b| b.id() != primary && eligible(b) && enemy(s, team, b) && in_disk(p, b, 25000))
        .map(|b| (distance(p, b.pos()) as usize, b.id()))
        .collect();
    v.sort_unstable();
    v.into_iter().take(2).map(|v| v.1).collect()
}
fn voice(s: &mut StableSim, o: usize, k: &str) {
    if has(s, o, "xe_actor")
        || k == "basic" && has(s, o, "xe_basic_lock")
        || champions(s).any(|id| super::librarian::GATES.iter().any(|g| has(s, id, g)))
    {
        return;
    }
    for (gate, n) in [("xe_voice_lock", 90), ("xe_actor", 210)] {
        s.add_buff(o, &BuffV1::timed(gate, n));
    }
    if k == "basic" {
        s.add_buff(o, &BuffV1::timed("xe_basic_lock", 600));
    }
    audio(s, o, &format!("voice_{k}"))
}
fn cue(s: &mut StableSim, o: usize, k: &str) {
    let gate = format!("xe_s_{k}");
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
impl StableEffectType for Order {
    fn expected_damage(&self, a: &StatV1) -> (usize, usize) {
        let ad = a.attack;
        (
            [ad, 70 + ad, 70 + ad * 75 / 100, 80 + ad * 60 / 100][self.0],
            0,
        )
    }
    fn expected_move_distance(&self) -> Option<(usize, u64)> {
        (self.0 == 2).then_some((11, 22000))
    }
    fn expected_rush_effect(&self) -> bool {
        self.0 == 2
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, i: InputTargetV1) {
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        let v = i.target_id;
        let Some(b) = s.get_entity(v).filter(|b| enemy(s, a.team(), b)) else {
            return;
        };
        if self.0 == 3 && !b.is_champion() || self.0 > 0 && !eligible(&b) {
            return;
        }
        let key = format!("xec:{}:{}:{v}", self.0, s.tick());
        s.add_buff(o, &BuffV1::timed(&key, 4));
        tr!(s, "order {o} {} {v}", self.0)
    }
}
#[derive(Default, Clone)]
struct Cast {
    k: usize,
    v: usize,
    t: usize,
    tag: String,
    dir: (f64, f64),
    len: usize,
    steps: usize,
    last: Option<Point>,
    out: usize,
}
#[derive(Clone, Default)]
struct Mark {
    v: usize,
    born: usize,
    paid: usize,
    div: usize,
    pos: Point,
    done: bool,
    dead: bool,
    finish: usize,
}
#[derive(Clone, Default)]
struct Proof {
    v: usize,
    issued: usize,
    packet: usize,
    pre: usize,
    limit: usize,
    seen: usize,
    count: usize,
    dead: bool,
    near: Vec<usize>,
    tier: usize,
}
#[derive(Default, Clone)]
struct Host {
    owner: Option<usize>,
    progress: usize,
    until: usize,
    duration: usize,
    credit: usize,
    pose: String,
    strip: String,
    arc: String,
    left: bool,
    last: Option<Point>,
    hurt: usize,
    cast: Option<Cast>,
    mark: Option<Mark>,
    proofs: Vec<Proof>,
    hits: usize,
}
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
fn q_loss(pre: usize, limit: usize, now: usize) -> usize {
    limit.min(pre.saturating_sub(now))
}
fn w_damage(local: bool, raw: usize) -> usize {
    if local {
        raw
    } else {
        raw / 2
    }
}
fn lifetime(b: usize) -> usize {
    360 + 30 * (b / 3)
}
fn claw(credit: &mut usize, tier: usize) -> bool {
    if tier == 0 {
        return false;
    }
    *credit += 1;
    if *credit >= if tier == 4 { 2 } else { 3 } {
        *credit = 0;
        true
    } else {
        false
    }
}
impl Host {
    fn reset_entity(&mut self) {
        *self = Self {
            progress: self.progress,
            ..Self::default()
        }
    }
    fn activate(&mut self, t: usize) {
        self.duration = lifetime(self.progress);
        self.until = t + self.duration;
        self.credit = self.credit.min(1);
    }
    fn expire(&mut self, t: usize) -> bool {
        if self.until > 0 && t >= self.until {
            self.until = 0;
            true
        } else {
            false
        }
    }
    fn tier(&self) -> usize {
        if self.until > 0 {
            4
        } else {
            self.progress / 3
        }
    }
    fn refresh(&mut self, s: &mut StableSim, id: usize) {
        if let Some(p) = s.get_player(id) {
            let old = self.progress;
            let val = bio(p.level(), p.cs(), p.kills() + p.assists());
            self.progress = old.max(val);
            if old / 3 < self.progress / 3 {
                tr!(
                    s,
                    "tier {} {} {} {}",
                    self.progress,
                    p.level(),
                    p.cs(),
                    p.kills() + p.assists()
                );
                if let Some(o) = self
                    .owner
                    .filter(|&o| s.get_entity(o).is_some_and(|a| live(&a)))
                {
                    fx(s, o, "seal", target(o));
                    cue(s, o, "seal");
                    voice(s, o, ["human", "look", "grip", "grip"][self.progress / 3]);
                }
            }
        }
    }
    fn issue(
        &mut self,
        s: &mut StableSim,
        o: usize,
        v: usize,
        packet: usize,
        amount: usize,
    ) -> bool {
        let Some(a) = s.get_entity(o) else {
            return false;
        };
        let Some(b) = s.get_entity(v) else {
            return false;
        };
        let near = if packet == 0 && self.tier() > 0 {
            neighbors(s, a.team(), v, b.pos())
        } else {
            vec![]
        };
        let receipt = Proof {
            v,
            issued: s.tick(),
            packet,
            near,
            tier: self.tier(),
            ..Proof::default()
        };
        let ok = if packet == 0 {
            s.deal_damage_typed(o, v, amount, DamageTypeV1::Ad, AttackTypeV1::BaseAttack)
        } else {
            dmg(s, o, v, amount)
        };
        if ok {
            self.proofs.push(receipt)
        }
        ok
    }
    fn receipts(&mut self, s: &mut StableSim, o: usize) {
        let t = s.tick();
        for h in std::mem::take(&mut self.proofs) {
            if h.count == 0 && t <= h.issued + 1 || h.count > 0 && h.packet != 0 && h.seen == t {
                self.proofs.push(h);
                continue;
            }
            let v = h.v;
            let valid = h.count == 1;
            if h.packet == 0 {
                if !valid {
                    continue;
                }
                let Some(a) = s.get_entity(o) else { continue };
                let (team, ad) = (a.team(), a.stat().attack);
                let proc = claw(&mut self.credit, h.tier);
                self.hits += 1;
                let snd = if proc {
                    "claw"
                } else {
                    ["hit", "cut", "rend", "heavy", "feral"][h.tier]
                };
                cue(s, o, snd);
                if self.hits % 20 == 4 && h.tier < 3 {
                    voice(s, o, "basic")
                }
                tr!(s, "contact {o} {v} {} {} {proc} {ad}", h.tier, self.credit);
                if !proc {
                    continue;
                }
                if s.get_entity(v).is_some_and(|b| enemy(s, team, &b)) {
                    dmg(s, o, v, ad * 45 / 100);
                }
                let mut n = 0;
                for u in h.near {
                    if s.get_entity(u).is_some_and(|b| enemy(s, team, &b))
                        && dmg(s, o, u, ad * 40 / 100)
                    {
                        fx(s, o, "fang", target(u));
                        n += 1
                    }
                }
                if n > 0 {
                    cue(s, o, "fang")
                }
            } else if let Some(m) = self.mark.as_mut().filter(|m| m.v == v) {
                let now =
                    s.get_entity(v)
                        .map(|b| b.hp().0)
                        .unwrap_or(if h.dead { 0 } else { h.pre });
                let loss = if valid {
                    q_loss(h.pre, h.limit, now)
                } else {
                    0
                };
                tr!(
                    s,
                    "receipt {o} {v} {} {} {} {} {now} {loss}",
                    h.packet,
                    h.count,
                    h.pre,
                    h.limit
                );
                m.paid += loss;
                if h.packet == 1 && !valid {
                    m.done = true;
                    m.finish = t;
                }
            }
        }
    }
    fn parasite(&mut self, s: &mut StableSim, o: usize) {
        let Some(mut m) = self.mark.take() else {
            return;
        };
        let t = s.tick();
        let v = m.v;
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        let (p, team, ad, missing) = (
            a.pos(),
            a.team(),
            a.stat().attack,
            a.hp().1.saturating_sub(a.hp().0),
        );
        let b = s.get_entity(v);
        let gone = m.dead || b.as_ref().is_none_or(|e| !live(e));
        let visible = b.as_ref().is_some_and(|e| enemy(s, team, e));
        if visible && !gone {
            m.pos = b.as_ref().unwrap().pos()
        }
        let dt = t - m.born;
        if !m.done && (gone || dt >= 180) {
            m.done = true;
            m.finish = t;
            if visible && !gone {
                let spread = if self.tier() >= 2 {
                    neighbors(s, team, v, m.pos)
                } else {
                    vec![]
                };
                self.mark = Some(m);
                if self.issue(s, o, v, 2, 25 + ad * 40 / 100) {
                    fx(s, o, "bite", target(v));
                    cue(s, o, "bite");
                    let mut count = 0;
                    for u in spread {
                        if let Some(q) = s.get_entity(u).map(|b| b.pos()) {
                            if dmg(s, o, u, 35 + ad * 45 / 100) {
                                trail(s, o, "spread", self.mark.as_ref().unwrap().pos, q);
                                count += 1
                            }
                        }
                    }
                    if count > 0 {
                        cue(s, o, "spread")
                    }
                    tr!(s, "bite {o} {v} {dt} {count}");
                }
                return;
            }
        }
        if m.done && t >= m.finish && self.proofs.iter().all(|h| h.v != v || h.packet == 0) {
            let amt = m.paid.checked_div(m.div).unwrap_or(0);
            if amt > 0 {
                s.heal(o, o, amt);
                if missing > 0 {
                    if visible {
                        trail(s, o, "return", m.pos, p)
                    } else {
                        fx(s, o, "return0", target(o))
                    }
                    cue(s, o, "inhale")
                }
            }
            tr!(s, "return {o} {v} {} {} {amt} {missing}", m.paid, m.div);
            return;
        }
        if !m.done && visible && dt % 2 == 0 {
            fx(s, o, &format!("mark{}", 3 - dt / 60), target(v))
        }
        self.mark = Some(m);
    }
    fn burst(&self, s: &mut StableSim, o: usize, ult: bool) {
        let Some(a) = s.get_entity(o) else { return };
        let (p, team, ad) = (a.pos(), a.team(), a.stat().attack);
        let wide = !ult && self.tier() >= 3;
        let radius = if ult {
            30000
        } else if wide {
            35000
        } else {
            28000
        };
        let remote = self
            .mark
            .as_ref()
            .filter(|m| wide && !m.done && !m.dead && s.tick() < m.born + 180)
            .and_then(|m| s.get_entity(m.v))
            .filter(|e| enemy(s, team, e))
            .map(|e| e.pos());
        let mut hits = vec![];
        for i in 0..s.entity_count() {
            let Some(b) = s.entity_at(i).filter(|b| eligible(b) && enemy(s, team, b)) else {
                continue;
            };
            let local = in_disk(p, &b, radius);
            if local || remote.is_some_and(|q| in_disk(q, &b, radius)) {
                hits.push((
                    b.id(),
                    local,
                    !ult && !cc_immune(&b) && !matches!(b.kind(), Some(Epic | Serpen)),
                ));
            }
        }
        hits.sort_unstable();
        hits.dedup_by_key(|h| h.0);
        let raw = if ult {
            80 + ad * 60 / 100
        } else {
            70 + ad * 75 / 100
        };
        fx(
            s,
            o,
            if ult {
                "core"
            } else if wide {
                "wide"
            } else {
                "ribs"
            },
            point(p),
        );
        if let Some(q) = remote {
            fx(s, o, "echo", point(q))
        }
        if !ult {
            cue(s, o, if remote.is_some() { "double" } else { "ribs" });
            voice(s, o, if wide { "w2" } else { "w" })
        }
        tr!(
            s,
            "burst {o} {ult} {wide} {} {raw} {} {}",
            remote.is_some(),
            hits.len(),
            hits.iter().filter(|v| !v.1).count()
        );
        for (v, local, allow) in hits {
            if dmg(s, o, v, w_damage(local, raw)) && allow {
                let slow = if wide || has(s, v, "xe_slow40") {
                    40
                } else {
                    30
                };
                for k in ["xe_slow30", "xe_slow40"] {
                    s.entity_remove_buff(v, k);
                }
                s.add_buff(
                    v,
                    &BuffV1 {
                        move_speed_mult: -slow,
                        ..BuffV1::timed(&format!("xe_slow{slow}"), 90)
                    },
                );
            }
        }
    }
    fn order(&mut self, s: &mut StableSim, o: usize, k: usize, v: usize, t: usize) {
        if k >= 4 || k == 1 && self.mark.is_some() || k == 3 && self.until > 0 {
            return;
        }
        let Some(a) = s.get_entity(o) else { return };
        let Some(b) = s.get_entity(v) else { return };
        self.left = b.pos().0 < a.pos().0;
        let feed = k == 0
            && eligible(&b)
            && self.tier() > 0
            && self.credit + 1 >= if self.until > 0 { 2 } else { 3 };
        let mut c = Cast {
            k,
            v,
            t,
            out: self.tier(),
            tag: if feed { "feed" } else { SLOTS[k] }.into(),
            ..Cast::default()
        };
        if k == 2 && !planted(&a) && !in_disk(a.pos(), &b, 25000 + a.radius()) {
            c.tag = "dash".into()
        }
        if k == 1 {
            cue(s, o, "throw");
            voice(s, o, if self.tier() >= 2 { "q2" } else { "q" })
        }
        self.cast = Some(c)
    }
    fn step(&mut self, s: &mut StableSim, o: usize) -> Option<(usize, String)> {
        let mut c = self.cast.take()?;
        let t = s.tick();
        let dt = t.saturating_sub(c.t);
        let k = c.k;
        let v = c.v;
        let a = s.get_entity(o).filter(live)?;
        if dt >= [20, 22, 28, 26][k] || interrupted(&a, k) {
            return None;
        }
        let (team, p, ad, rad) = (a.team(), a.pos(), a.stat().attack, a.radius());
        let dir = side(self.left);
        match k {
            0 if dt == 8 => {
                if let Some(b) = s
                    .get_entity(v)
                    .filter(|b| enemy(s, team, b) && in_disk(p, b, rad + 25000))
                {
                    let ok = if eligible(&b) {
                        self.issue(s, o, v, 0, ad)
                    } else {
                        s.deal_damage_typed(o, v, ad, DamageTypeV1::Ad, AttackTypeV1::BaseAttack)
                    };
                    if ok {
                        fx(
                            s,
                            o,
                            &format!("{}{dir}", if c.tag == "feed" { "feed" } else { "rake" }),
                            target(o),
                        )
                    }
                }
            }
            1 if dt == 10 && self.mark.is_none() => {
                if let Some(b) = s
                    .get_entity(v)
                    .filter(|b| enemy(s, team, b) && eligible(b) && in_disk(p, b, rad + 45000))
                {
                    let pos = b.pos();
                    let div = match b.kind() {
                        Some(Champion) => 4,
                        Some(Minion | Jungle) => 8,
                        _ => 0,
                    };
                    if self.issue(s, o, v, 1, 45 + ad * 60 / 100) {
                        self.mark = Some(Mark {
                            v,
                            born: t,
                            pos,
                            div,
                            ..Mark::default()
                        });
                        trail(s, o, "strand", p, pos);
                        fx(s, o, "mark3", target(v));
                        cue(s, o, "latch");
                        tr!(s, "latch {o} {v} {div} {ad}")
                    }
                }
            }
            2 => {
                if dt == 6 {
                    let b = s.get_entity(v).filter(|b| {
                        enemy(s, team, b) && eligible(b) && in_disk(p, b, rad + 45000)
                    })?;
                    let q = b.pos();
                    let l = distance(p, q);
                    let gap = (l as usize).saturating_sub(rad + b.radius());
                    if gap > 25000 && !planted(&a) && clear(s, p, p, rad as i64) {
                        c.tag = "dash".into();
                        c.dir = ((q.0 as f64 - p.0 as f64) / l, (q.1 as f64 - p.1 as f64) / l);
                        c.len = 22000.min(gap.saturating_sub(500));
                        c.last = Some(p);
                    }
                }
                if (7..=17).contains(&dt) && c.len > 0 {
                    if planted(&a) || c.last.is_some_and(|u| distance(p, u) > 2400.) {
                        c.len = 0
                    } else {
                        let n = c.len.min(2000);
                        let end = (
                            (p.0 as f64 + c.dir.0 * n as f64).round() as u64,
                            (p.1 as f64 + c.dir.1 * n as f64).round() as u64,
                        );
                        let safe = clear(s, p, end, rad as i64)
                            && !(0..s.entity_count())
                                .filter_map(|i| s.entity_at(i))
                                .any(|e| {
                                    e.id() != o
                                        && live(&e)
                                        && distance(end, e.pos())
                                            < ((rad + e.radius()) as f64).min(distance(p, e.pos()))
                                });
                        if safe && s.entity_set_pos(o, end.0, end.1) {
                            if c.steps == 0 {
                                cue(s, o, "skid")
                            }
                            if c.steps % 4 == 0 {
                                fx(s, o, &format!("skid{dir}"), point(p))
                            }
                            c.steps += 1;
                            c.len -= n;
                            c.last = Some(end);
                        } else {
                            c.len = 0
                        }
                    }
                }
                if (7..18).contains(&dt) && c.steps == 0 && c.len == 0 && c.tag == "dash" {
                    c.tag = "skill2".into()
                }
                if (6..18).contains(&dt) && dt % 2 == 0 {
                    fx(
                        s,
                        o,
                        if self.tier() >= 3 { "warn35" } else { "warn28" },
                        target(o),
                    )
                }
                if dt == 18 {
                    tr!(s, "w {o} {} {}", c.tag, c.steps);
                    self.burst(s, o, false)
                }
            }
            3 if dt == 12 => {
                if !champions(s).any(|id| {
                    s.get_entity(id)
                        .is_some_and(|b| enemy(s, team, &b) && in_disk(p, &b, 30000))
                }) {
                    tr!(s, "missR {o}");
                    return None;
                }
                self.activate(t);
                s.add_buff(
                    o,
                    &BuffV1 {
                        attack_speed_mult: 25,
                        move_speed_mult: 15,
                        ..BuffV1::timed("xe_fury", self.duration)
                    },
                );
                fx(s, o, &format!("lens{}{dir}", c.out), target(o));
                self.burst(s, o, true);
                cue(s, o, "break");
                voice(s, o, "r");
                tr!(
                    s,
                    "R {o} {} {} {}",
                    self.progress,
                    self.duration,
                    s.get_entity(o).unwrap().attack_interval()
                )
            }
            _ => {}
        }
        let pose = (if k == 3 { c.out } else { self.tier() }, c.tag.clone());
        self.cast = Some(c);
        Some(pose)
    }
}
fn trail(s: &mut StableSim, o: usize, k: &str, p: Point, q: Point) {
    let angle = ((q.1 as f64 - p.1 as f64) * 0.65).atan2(q.0 as f64 - p.0 as f64);
    let dir = ((angle * 4. / std::f64::consts::PI).round() as i32).rem_euclid(8);
    fx(
        s,
        o,
        &format!("{k}{dir}"),
        point(toward(p, q, distance(p, q) * 0.5)),
    )
}
impl StablePassive for Host {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, id: usize, o: usize) {
        self.reset_entity();
        self.refresh(s, id);
        self.owner = Some(o);
        if let Some(a) = s.get_entity(o) {
            self.left = a.team() == 1;
            self.last = Some(a.pos());
            let tags: Vec<_> = (0..a.buff_count())
                .filter_map(|j| a.buff_at(j))
                .filter(|b| b.name().starts_with("xe_") || b.name().starts_with("xec:"))
                .collect();
            for tag in tags {
                s.entity_remove_buff(o, tag.name());
            }
        }
        let pose = format!("xe_b{}{}_idle", self.tier(), side(self.left));
        set_pose(s, o, &mut self.pose, pose);
        tr!(s, "spawn {o} {id} {}", self.progress)
    }
    fn on_dead(&mut self, s: &mut StableSim, id: usize) {
        if let Some(o) = self.owner.take() {
            let form = self.tier();
            if let Some(p) = self.last {
                fx(s, o, &format!("dead{}{}", form, side(self.left)), point(p))
            }
            for key in [&self.pose, &self.arc, &self.strip, "xe_fury"] {
                if !key.is_empty() {
                    s.entity_remove_buff(o, key);
                }
            }
            audio(s, o, if form == 4 { "collapse" } else { "death" });
            tr!(s, "death {o} {form} {}", self.progress)
        }
        self.refresh(s, id);
        self.reset_entity()
    }
    fn on_attack(&mut self, s: &mut StableSim, _: usize, _: usize, v: usize, d: &mut usize) {
        let t = s.tick();
        for h in self
            .proofs
            .iter_mut()
            .filter(|h| h.v == v && t <= h.issued + 1)
        {
            if let Some(b) = s.get_entity(v) {
                h.count += 1;
                h.seen = t;
                h.pre = b.hp().0;
                h.limit = d.saturating_sub(b.shield()).min(h.pre);
                tr!(s, "confirm {v} {} {d} {} {}", h.packet, h.pre, b.shield());
            }
        }
    }
    fn on_kill(&mut self, s: &mut StableSim, id: usize, o: usize, v: usize) {
        self.on_unit_kill(s, id, o, v)
    }
    fn on_unit_kill(&mut self, _: &mut StableSim, _: usize, _: usize, v: usize) {
        for h in &mut self.proofs {
            if h.v == v {
                h.dead = true
            }
        }
        if let Some(m) = self.mark.as_mut().filter(|m| m.v == v) {
            m.dead = true
        }
    }
    fn on_damaged(&mut self, s: &mut StableSim, _: usize, _: usize, _: usize, d: usize) {
        if d > 0 && s.tick() > self.hurt + 30 {
            self.hurt = s.tick() + 10
        }
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, id: usize, o: usize) {
        let t = s.tick();
        self.refresh(s, id);
        #[cfg(feature = "xeno-trial")]
        trial::tick(self, s, o);
        let Some(a) = s.get_entity(o).filter(live) else {
            return;
        };
        self.owner = Some(o);
        let p = a.pos();
        let old = self.last.replace(p).unwrap_or(p);
        let stunned = cc(&a, CcKindV1::Stun) || cc(&a, CcKindV1::Airborne);
        let events: Vec<_> = (0..a.buff_count())
            .filter_map(|i| a.buff_at(i))
            .filter(|b| b.name().starts_with("xec:"))
            .collect();
        #[cfg(feature = "xeno-trace")]
        if t % 60 == 0 {
            if let Some(pl) = s.get_player(id) {
                tr!(
                    s,
                    "state {o} {} {} {} {} {} {} {} {} {} {} {} {} {:?} {:?}",
                    a.level(),
                    pl.cs(),
                    pl.kills(),
                    pl.assists(),
                    self.progress,
                    self.tier(),
                    a.hp().0,
                    a.hp().1,
                    a.attack_interval(),
                    p.0,
                    p.1,
                    a.team(),
                    pl.lane(),
                    pl.item_keys()
                )
            }
        }
        if self.expire(t) {
            s.entity_remove_buff(o, "xe_fury");
            fx(s, o, "revert", target(o));
            cue(s, o, "shed");
            voice(s, o, "back");
            tr!(s, "exit {o} {}", self.progress)
        }
        self.receipts(s, o);
        self.parasite(s, o);
        for e in events {
            let ar: Vec<_> = e
                .name()
                .split(':')
                .skip(1)
                .filter_map(|i| i.parse().ok())
                .collect();
            s.entity_remove_buff(o, e.name());
            if let [k, at, v] = ar[..] {
                self.order(s, o, k, v, at)
            }
        }
        if t == 75 {
            voice(s, o, "human")
        }
        let motion = self.step(s, o);
        let moving = distance(p, old) > 110.;
        if motion.is_none() && moving && p.0.abs_diff(old.0) > 100 {
            self.left = p.0 < old.0
        }
        let (form, act) = motion.unwrap_or_else(|| {
            (
                self.tier(),
                if stunned {
                    "stun"
                } else if self.hurt > t && !moving {
                    "hit"
                } else if moving {
                    "run"
                } else {
                    "idle"
                }
                .into(),
            )
        });
        let pose = format!("xe_b{form}{}_{act}", side(self.left));
        if self.pose != pose {
            tr!(s, "pose {o} {pose} {} {}", p.0, p.1)
        }
        set_pose(s, o, &mut self.pose, pose);
        set_pose(s, o, &mut self.strip, format!("xe_bio{}", self.progress));
        let arc = if self.until > t {
            format!("xe_arc{}", ((self.until - t) * 12).div_ceil(self.duration))
        } else {
            String::new()
        };
        set_pose(s, o, &mut self.arc, arc);
    }
}

#[cfg(feature = "xeno-trial")]
mod trial;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progression_and_cs() {
        assert_eq!(bio(1, 0, 0), 0);
        assert_eq!(bio(3, 14, 0), 2);
        assert_eq!(bio(3, 15, 0), 3);
        assert_eq!(bio(3, 500, 50), 4);
        assert_eq!(bio(7, 0, 0), 6);
        assert_eq!(bio(8, 15, 1), 9);
        assert_eq!(bio(12, 125, 16), 9);
        for n in 0..=9 {
            assert_eq!(lifetime(n), [360, 390, 420, 450][n / 3]);
        }
    }
    #[test]
    fn assist_during_override_then_death() {
        let mut a = Host {
            progress: bio(5, 15, 0),
            credit: 2,
            ..Host::default()
        };
        let b = Host::default();
        assert_eq!((a.progress, a.tier()), (5, 1));
        a.activate(1032);
        assert_eq!(a.tier(), 4);
        assert_eq!(a.credit, 1);
        a.progress = bio(5, 15, 1);
        assert_eq!(a.progress, 6);
        assert_eq!(a.duration, 390);
        assert!(!a.expire(1421));
        assert_eq!(a.tier(), 4);
        assert!(a.expire(1422));
        assert_eq!(a.tier(), 2);
        a.reset_entity();
        a.reset_entity();
        assert_eq!((a.progress, a.tier(), a.credit), (6, 2, 0));
        assert_eq!((b.progress, b.until, b.credit), (0, 0, 0));
    }
    #[test]
    fn transformed_death() {
        let mut h = Host {
            progress: 9,
            credit: 1,
            mark: Some(Mark::default()),
            cast: Some(Cast::default()),
            ..Host::default()
        };
        h.activate(39);
        h.reset_entity();
        assert_eq!(
            (h.progress, h.tier(), h.until, h.duration, h.credit),
            (9, 3, 0, 0, 0)
        );
        assert!(h.mark.is_none() && h.cast.is_none());
        assert_eq!(Host::default().tier(), 0);
    }
    #[test]
    fn claw_carry() {
        let mut n = 0;
        assert!(!claw(&mut n, 0));
        assert_eq!(n, 0);
        assert!(!claw(&mut n, 1));
        assert!(!claw(&mut n, 2));
        assert!(claw(&mut n, 3));
        assert!(!claw(&mut n, 4));
        assert!(claw(&mut n, 4));
        assert!(!claw(&mut n, 4));
        assert!(!claw(&mut n, 1));
        assert!(claw(&mut n, 1));
    }
    #[test]
    fn hp_receipt_bounds() {
        assert_eq!(q_loss(550, 0, 390), 0);
        assert_eq!(q_loss(550, 50, 390), 50);
        assert_eq!(q_loss(550, 50, 519), 31);
        assert_eq!(q_loss(13, 130, 0), 13);
        assert_eq!(q_loss(50, 30, 55), 0);
    }
    #[test]
    fn remote_only_halved() {
        assert_eq!(w_damage(false, 145), 72);
        assert_eq!(w_damage(true, 145), 145);
    }
}
