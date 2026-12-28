//! Blood Knight. The host issues all orders. Only a cast may create a flight or receipt.
use super::mangtae::{cc_immune, distance, toward};
use super::{champions, has, point, target, Point, MAPS, MOD};
use mod_api_stable::*;
const LOW: &str = "bk_low";
const PASS: &str = "bk_thirst";
const R: &str = "bk_aura";
const STUN: &str = "bk_dazed";
#[cfg(feature = "blood-trace")]
static LOG: std::sync::Mutex<()> = std::sync::Mutex::new(());
macro_rules! tr {($s:expr,$($arg:tt)*)=>{#[cfg(feature="blood-trace")]{
 use std::io::Write;
 let _lock=LOG.lock();
 if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open("blood.log"){
 let _=writeln!(f,"{} {} {} {} {}",$s.sim_origin().map_or(0,|x|x.kind),$s.seed(),$s.tick(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),format_args!($($arg)*));}
}}}
fn fx(s: &mut StableSim, o: usize, k: &str, a: InputTargetV1) {
    let _ok = s.play_view_effect(&format!("bk_{k}"), o, &a, 0, 0, 0);
    if !_ok {
        tr!(s, "fx_fail {k}");
    }
}
fn audio(s: &mut StableSim, o: usize, k: &str, aim: InputTargetV1, voice: bool) {
    let audible = matches!(
        s.sim_origin()
            .and_then(|a| SimOriginKindV1::from_code(a.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientReplay
                | SimOriginKindV1::ClientSpectate
        )
    );
    let gate = format!("bk_sound_{k}");
    if has(s, o, &gate) {
        return;
    }
    // A timer insertion also refreshes derived stats (including queued XP).
    // Keep the timer deterministic. Only client presentation can play its sound.
    s.add_buff(o, &BuffV1::timed(&gate, 12));
    if audible && s.play_sfx(&format!("bk_{k}"), o, &aim) {
        tr!(s, "sound {k}");
    }
    if !voice
        || has(s, o, "bk_actor")
        || (k == "edge" && has(s, o, "bk_basic_lock"))
        || champions(s).any(|i| {
            [
                "se_voice_lock",
                "bk_voice_lock",
                "lb_voice_lock",
                "am_voice_lock",
                "xe_voice_lock",
                "ac_voice_lock",
                "bm_voice_lock",
                "mt_voice_lock",
                "mg_voice_lock",
            ]
            .iter()
            .any(|v| has(s, i, v))
        })
    {
        return;
    }
    {
        s.add_buff(o, &BuffV1::timed("bk_actor", 210));
        s.add_buff(o, &BuffV1::timed("bk_voice_lock", 90));
        if k == "edge" {
            s.add_buff(o, &BuffV1::timed("bk_basic_lock", 600));
        }
        if audible && s.play_sfx(&format!("bk_voice_{k}"), o, &target(o)) {
            tr!(s, "voice {k}");
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cast {
    Basic,
    Sword,
    Chain,
    Frenzy,
}
pub fn register(m: &mut StableMod) {
    for (k, c) in [
        ("attack", Cast::Basic),
        ("skill", Cast::Sword),
        ("skill2", Cast::Chain),
        ("ult", Cast::Frenzy),
    ] {
        m.add_native_effect(format!("{MOD}:bk_{k}"), c);
    }
    m.add_native_passive(format!("{MOD}:bk_thirst"), Knight::default());
}
fn bonus(h: usize, m: usize) -> (i32, i32) {
    if m == 0 || h == 0 {
        return (0, 0);
    }
    let lost = m.saturating_sub(h) as u128;
    (
        (50 * lost / m as u128) as i32,
        (25 * lost / m as u128) as i32,
    )
}
fn receipt_tick(issued: usize, tick: usize) -> bool {
    tick >= issued && tick - issued <= 1
}
fn glows(h: usize, m: usize, was: bool) -> bool {
    h > 0 && (h as u128) * 100 <= (m as u128) * if was { 40 } else { 35 }
}
fn frenzy() -> BuffV1 {
    BuffV1 {
        attack_mult: 25,
        attack_speed_mult: 30,
        vamp: 15,
        ..BuffV1::timed(R, 480)
    }
}
fn living(e: &StableEntity) -> bool {
    e.is_alive() && e.hp().0 > 0
}
fn eligible(s: &StableSim, team: usize, v: usize) -> bool {
    s.get_entity(v).is_some_and(|b| {
        living(&b) && b.team() != team && b.is_targetable() && s.is_visible(team, v)
    })
}
fn cc(e: &StableEntity, k: CcKindV1) -> bool {
    (0..e.cc_count())
        .filter_map(|j| e.cc_at(j))
        .any(|c| c.kind == k.code())
}
fn cone(p: Point, dir: Point, q: Point, r: usize) -> bool {
    let (x, y) = (dir.0 as i128 - p.0 as i128, dir.1 as i128 - p.1 as i128);
    let (u, v) = (q.0 as i128 - p.0 as i128, q.1 as i128 - p.1 as i128);
    let d = u * u + v * v;
    let dot = x * u + y * v;
    d <= (r as i128).pow(2) && (d == 0 || (dot > 0 && 4 * dot * dot >= d * (x * x + y * y)))
}
fn mark(s: &mut StableSim, o: usize, key: &str) {
    s.add_buff(o, &BuffV1::timed(key, 3));
}
fn packet(s: &mut StableSim, o: usize, v: usize, raw: usize, basic: bool) -> bool {
    s.deal_damage_typed(
        o,
        v,
        raw,
        DamageTypeV1::Ad,
        if basic {
            AttackTypeV1::BaseAttack
        } else {
            AttackTypeV1::Skill
        },
    )
}
fn sweep(s: &mut StableSim, o: usize, v: usize, raw: usize) {
    let (Some(a), Some(t)) = (s.get_entity(o), s.get_entity(v)) else {
        return;
    };
    let (p, dir, team) = (a.pos(), t.pos(), a.team());
    if !eligible(s, team, v) || t.is_tower() {
        return;
    }
    let mut targets = vec![];
    for i in 0..s.entity_count() {
        let Some(e) = s.entity_at(i) else { continue };
        let rate = match e.kind() {
            Some(EntityKindV1::Champion) => 20,
            Some(EntityKindV1::Jungle | EntityKindV1::Minion) => 10,
            Some(EntityKindV1::Epic | EntityKindV1::Serpen) => 0,
            _ => continue,
        };
        if cone(p, dir, e.pos(), 35000 + a.radius() + e.radius()) && eligible(s, team, e.id()) {
            targets.push((e.id(), rate));
        }
    }
    targets.sort_unstable();
    targets.dedup();
    tr!(s, "cone {} {raw}", targets.len());
    fx(
        s,
        o,
        if dir.0 < p.0 { "sword_l" } else { "sword" },
        target(o),
    );
    audio(s, o, "sword", target(o), true);
    let tick = s.tick();
    for (id, rate) in targets {
        // The owner's next packet to this recipient in this dispatch is the sweep.
        let key = format!("bq:{id}:{tick}:{rate}");
        if rate > 0 {
            mark(s, o, &key)
        }
        if packet(s, o, id, raw, false) {
            fx(s, o, "hit", target(id));
        } else {
            s.entity_remove_buff(o, &key);
        }
    }
}
impl Cast {
    fn raw(self, ad: usize) -> usize {
        match self {
            Self::Basic => ad,
            Self::Sword => 60 + 110 * ad / 100,
            Self::Chain => 40 + ad / 2,
            Self::Frenzy => 0,
        }
    }
}
impl StableEffectType for Cast {
    fn expected_damage(&self, st: &StatV1) -> (usize, usize) {
        (self.raw(st.attack), 0)
    }
    fn expected_buff(&self, _: &StatV1) -> Option<BuffV1> {
        (*self == Self::Frenzy).then(frenzy)
    }
    fn on_caster(&self) -> bool {
        *self == Self::Frenzy
    }
    fn expected_cc_time(&self) -> Option<usize> {
        (*self == Self::Chain).then_some(60)
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, input: InputTargetV1) {
        let Some(a) = s.get_entity(o).filter(living) else {
            return;
        };
        let v = input.target_id;
        let (p, team, ad) = (a.pos(), a.team(), a.stat().attack);
        let raw = self.raw(ad);
        tr!(
            s,
            "cast {self:?} {o} {v} {} {ad} {} {} {} {} {} {:?}",
            a.level(),
            a.hp().0,
            a.hp().1,
            p.0,
            p.1,
            has(s, o, R),
            s.get_entity(v).and_then(|e| e.kind())
        );
        match self {
            Self::Basic => {
                let Some(b) = s
                    .get_entity(v)
                    .filter(|b| living(b) && b.is_targetable() && b.team() != team)
                else {
                    return;
                };
                let left = b.pos().0 < p.0;
                if packet(s, o, v, raw, true) {
                    fx(s, o, if left { "edge_l" } else { "edge" }, target(o));
                    fx(s, o, "hit", target(v));
                    audio(s, o, "edge", target(o), true);
                    audio(s, o, "hit", target(v), false);
                }
            }
            Self::Sword => sweep(s, o, v, raw),
            Self::Chain => {
                let Some(b) = s.get_entity(v) else { return };
                if !eligible(s, team, v)
                    || !b.is_champion()
                    || distance(p, b.pos()) > (40000 + a.radius() + b.radius()) as f64
                {
                    tr!(s, "miss range");
                    return;
                }
                mark(s, o, &format!("bw:{v}:{}:{}:{}:{raw}", s.tick(), p.0, p.1));
                audio(s, o, "chain", target(o), true);
            }
            Self::Frenzy => {
                s.entity_remove_buff(o, R);
                s.add_buff(o, &frenzy());
                fx(s, o, "ring", target(o));
                fx(s, o, "ignite", target(o));
                audio(s, o, "frenzy", target(o), true);
            }
        }
    }
}
// ABI 13 projectiles have no cancellation handle. Keep one local moving point so a
// wall, loss of vision, respawn or the 24-tick deadline can cancel before contact.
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
fn links(s: &mut StableSim, o: usize, p: Point, q: Point, head: bool) {
    let angle = ((q.1 as f64 - p.1 as f64).atan2(q.0 as f64 - p.0 as f64) * 8.
        / std::f64::consts::PI)
        .round() as i32;
    let idx = angle.rem_euclid(8);
    let len = distance(p, q);
    let n = (len / 11200.).round().clamp(1., 10.) as usize;
    for j in 1..n {
        fx(
            s,
            o,
            &format!("link{idx}"),
            point(toward(p, q, len * j as f64 / n as f64)),
        )
    }
    if head {
        fx(s, o, &format!("head{idx}"), point(q))
    }
}
#[derive(Clone, Copy)]
enum Phase {
    Out(Point),
    Hit(usize, bool),
    Drag(usize, Point, Point, usize),
}
#[derive(Clone, Copy)]
struct Hook {
    v: usize,
    launch: usize,
    raw: usize,
    phase: Phase,
}
fn progress(from: Point, dest: Point, q: Point) -> bool {
    let budget = distance(from, dest);
    let delta = distance(from, q);
    delta >= 250. && delta <= budget + 15000. && distance(dest, q) < budget
}
impl Hook {
    fn step(&mut self, s: &mut StableSim, o: usize) -> bool {
        let v = self.v;
        let t = s.tick();
        let (Some(a), Some(b)) = (s.get_entity(o), s.get_entity(v)) else {
            return false;
        };
        if !living(&a) || !eligible(s, a.team(), v) || !b.is_champion() {
            tr!(s, "stop invalid {v}");
            return false;
        }
        let (p, q, r, br) = (a.pos(), b.pos(), a.radius() + b.radius(), b.radius());
        let guard = cc_immune(&b);
        match self.phase {
            Phase::Out(tip) => {
                let age = t - self.launch;
                if age == 0 {
                    return true;
                }
                if age > 24 {
                    tr!(s, "miss timeout");
                    return false;
                }
                let next = toward(tip, q, 4000.);
                if !clear(s, tip, next, 0) {
                    tr!(s, "miss wall");
                    return false;
                }
                if distance(next, q) > br as f64 + 1500. {
                    if age % 2 == 1 {
                        links(s, o, p, next, true)
                    }
                    if age == 4 {
                        audio(s, o, "extend", point(next), false)
                    }
                    self.phase = Phase::Out(next);
                    return true;
                }
                if !clear(s, next, q, 0) || !packet(s, o, v, self.raw, false) {
                    return false;
                }
                tr!(s, "impact {v} {age} {} {guard}", self.raw);
                fx(s, o, "latch", target(v));
                audio(s, o, "latch", target(v), false);
                links(s, o, p, q, false);
                self.phase = Phase::Hit(t, guard);
                return true;
            }
            Phase::Hit(at, blocked) => {
                if t == at {
                    return true;
                }
                if blocked || guard || cc(&b, CcKindV1::ForceMove) {
                    tr!(s, "stop protected {v}");
                    return false;
                }
                let len = (distance(p, q) as usize)
                    .saturating_sub(r + 2000)
                    .min(36000);
                if len >= 500 {
                    let dest = toward(q, p, len as f64);
                    if !clear(s, q, dest, br as i64) {
                        tr!(s, "stop terrain {v}");
                        return false;
                    }
                    let ticks = len.div_ceil(3000).clamp(2, 12);
                    if !s.entity_pull(o, v, len / ticks, ticks) {
                        return false;
                    }
                    self.phase = Phase::Drag(t, q, dest, ticks);
                    tr!(s, "pull {v} {len} {ticks}");
                    audio(s, o, "reel", target(v), false);
                    return true;
                }
                tr!(s, "near {v}");
            }
            Phase::Drag(at, from, dest, duration) => {
                let age = t - at;
                if guard || (age < duration && !cc(&b, CcKindV1::ForceMove)) {
                    tr!(s, "stop interrupted {v} {age}");
                    return false;
                }
                if age < duration || (age == duration && cc(&b, CcKindV1::ForceMove)) {
                    if age % 2 == 1 {
                        links(s, o, p, q, false)
                    }
                    return true;
                }
                let _traveled = distance(from, q);
                tr!(s, "arrival {v} {_traveled:.0} {:.0}", distance(q, dest));
                // The caster and target can move during a pull. Native collisions can
                // shorten the travel. Require progress toward the latch and an
                // uninterrupted native control, not an exact landing coordinate.
                if !progress(from, dest, q) || cc(&b, CcKindV1::ForceMove) {
                    return false;
                }
            }
        }
        s.apply_cc(v, &CcV1::of_kind(CcKindV1::Stun, 60));
        s.entity_remove_buff(v, STUN);
        s.add_buff(v, &BuffV1::timed(STUN, 60));
        audio(s, o, "stun", target(v), false);
        tr!(s, "stun {v}");
        false
    }
}
#[derive(Clone)]
struct Hit {
    victim: usize,
    pre: usize,
    ceiling: usize,
    rate: usize,
    dead: bool,
    tick: usize,
}
impl Hit {
    fn payment(&self, hp: Option<usize>) -> usize {
        let now = hp.unwrap_or(if self.dead { 0 } else { self.pre });
        self.pre.saturating_sub(now).min(self.ceiling) * self.rate / 100
    }
}
#[derive(Clone, Default)]
struct Knight {
    owner: usize,
    hits: Vec<Hit>,
    chain: Option<Hook>,
    watch: Option<usize>,
    stats: (i32, i32),
    active: bool,
    #[cfg(feature = "blood-trace")]
    before_basic: Option<(usize, usize, usize)>,
}
impl Knight {
    fn flag_death(&mut self, v: usize) {
        for h in &mut self.hits {
            if h.victim == v {
                h.dead = true
            }
        }
    }
    fn check_hits(&mut self, s: &mut StableSim, o: usize) {
        let t = s.tick();
        let mut heal = 0;
        self.hits.retain(|h| {
            if t == h.tick {
                return true;
            }
            let hp = s.get_entity(h.victim).map(|e| e.hp().0);
            let n = h.payment(hp);
            heal += n;
            tr!(
                s,
                "pay {} {} {} {:?} {} {n}",
                h.victim,
                h.rate,
                h.pre,
                hp,
                h.ceiling
            );
            false
        });
        if heal > 0 {
            let Some(a) = s.get_entity(o) else { return };
            let (before, max) = a.hp();
            s.heal(o, o, heal);
            let after = s.get_entity(o).map_or(before, |e| e.hp().0);
            tr!(s, "heal {heal} {before} {after} {max}");
            if after > before && max > before {
                fx(s, o, "recover", target(o));
                audio(s, o, "recover", target(o), false);
            }
        }
    }
    fn update_stats(&mut self, s: &mut StableSim, o: usize) {
        let Some(a) = s.get_entity(o) else { return };
        let (h, m) = a.hp();
        let state = bonus(h, m);
        let glowing = has(s, o, LOW);
        if self.stats != state || !has(s, o, PASS) {
            s.entity_remove_buff(o, PASS);
            // Removing the only stat buff can leave a cached interval until the
            // next stat rebuild. Always insert the newly computed pair, even 0/0.
            {
                s.add_buff(
                    o,
                    &BuffV1 {
                        attack_speed_mult: state.0,
                        vamp: state.1,
                        ..BuffV1::named(PASS)
                    },
                );
            }
            self.stats = state;
            tr!(s, "stats {h} {m} {} {}", state.0, state.1);
        }
        if glows(h, m, glowing) != glowing {
            if !glowing {
                s.add_buff(o, &BuffV1::named(LOW));
                audio(s, o, "thirst", target(o), false);
                // Visual only. Never submit a cast or apply CC for this pose.
                fx(s, o, "awaken", target(o));
            } else {
                s.entity_remove_buff(o, LOW);
            }
            tr!(s, "low {}", !glowing);
        }
        let now = has(s, o, R);
        if self.active != now {
            if !now {
                audio(s, o, "expire", target(o), false)
            }
            self.active = now;
            tr!(s, "rage {now}");
        }
    }
}
impl StablePassive for Knight {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, _: usize, o: usize) {
        *self = Self {
            owner: o,
            ..Default::default()
        };
        tr!(s, "spawn {o}");
        self.update_stats(s, o);
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        let o = self.owner;
        tr!(s, "death {o} {}", self.active);
        for name in [R, PASS, LOW] {
            s.entity_remove_buff(o, name);
        }
        *self = Self::default();
    }
    fn on_unit_kill(&mut self, _: &mut StableSim, _: usize, _: usize, v: usize) {
        self.flag_death(v)
    }
    fn on_kill(&mut self, _: &mut StableSim, _: usize, _: usize, v: usize) {
        self.flag_death(v)
    }
    fn on_attack(&mut self, s: &mut StableSim, _: usize, o: usize, v: usize, d: &mut usize) {
        let Some(a) = s.get_entity(o) else { return };
        let t = s.tick();
        // The damage queue advances the host tick before on_attack in ordinary games.
        // A hook or an inline dispatch may report the original tick.
        let key = format!("bq:{v}:");
        let row = (0..a.buff_count())
            .filter_map(|j| a.buff_at(j))
            .find_map(|b| {
                let (issued, rate) = b.name().strip_prefix(&key)?.split_once(':')?;
                let issued = issued.parse::<usize>().ok()?;
                if !receipt_tick(issued, t) {
                    return None;
                }
                Some((issued, rate.parse::<usize>().ok()?))
            });
        let Some(b) = s.get_entity(v) else { return };
        let (pre, shield) = (b.hp().0, b.shield());
        tr!(s, "packet {v} {d} {pre} {shield} {row:?} {:?}", b.kind());
        #[cfg(feature = "blood-trace")]
        if row.is_none() {
            let points = (0..a.buff_count())
                .filter_map(|j| a.buff_at(j))
                .map(|b| b.vamp)
                .sum::<i32>()
                .max(0) as usize;
            self.before_basic = Some((t, a.hp().0, points * *d / 100));
        }
        if let Some((issued, rate)) = row {
            s.entity_remove_buff(o, &format!("{key}{issued}:{rate}"));
            self.hits.push(Hit {
                victim: v,
                pre,
                ceiling: d.saturating_sub(shield).min(pre),
                rate,
                dead: false,
                tick: t,
            });
        }
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, _player: usize, o: usize) {
        let Some(a) = s.get_entity(o).filter(living) else {
            return;
        };
        #[cfg(feature = "blood-trace")]
        let t = s.tick();
        #[cfg(feature = "blood-trace")]
        if let Some((at, hp, gross)) = self.before_basic.take() {
            tr!(s, "after {at} {hp} {} {gross}", a.hp().0);
        }
        #[cfg(feature = "blood-trace")]
        if t % 30 == 0 {
            let pos = a.pos();
            let player = s.get_player(_player);
            tr!(
                s,
                "sample {o} {} {} {} {} {} {} {} {} {} {} {:?} {:?} {:?}",
                a.level(),
                a.hp().0,
                a.hp().1,
                a.stat().attack,
                a.attack_speed_mult(),
                a.attack_interval(),
                pos.0,
                pos.1,
                has(s, o, R),
                has(s, o, LOW),
                player.as_ref().and_then(|p| p.cooldowns()),
                player.as_ref().and_then(|p| p.lane()),
                player.map(|p| p.item_keys())
            );
        }
        if let Some(event) = (0..a.buff_count())
            .filter_map(|i| a.buff_at(i))
            .find(|b| b.name().starts_with("bw:"))
        {
            let values = event.name()[3..]
                .split(':')
                .filter_map(|s| s.parse::<usize>().ok())
                .collect::<Vec<_>>();
            s.entity_remove_buff(o, event.name());
            if let &[v, t, x, y, raw] = values.as_slice() {
                self.chain = Some(Hook {
                    v,
                    launch: t,
                    raw,
                    phase: Phase::Out((x as u64, y as u64)),
                });
            }
        }
        if let Some(v) = self.watch {
            if !s
                .get_entity(v)
                .is_some_and(|b| living(&b) && cc(&b, CcKindV1::Stun) && has(s, v, STUN))
            {
                s.entity_remove_buff(v, STUN);
                self.watch = None;
                tr!(s, "endstun {v}");
            }
        }
        if let Some(mut hook) = self.chain.take() {
            if hook.step(s, o) {
                self.chain = Some(hook)
            } else if has(s, hook.v, STUN) {
                self.watch = Some(hook.v)
            }
        }
        self.check_hits(s, o);
        self.update_stats(s, o);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipt_window_and_arrival() {
        assert!(receipt_tick(1121, 1122) && receipt_tick(1121, 1121));
        assert!(!receipt_tick(1121, 1123) && !receipt_tick(1121, 1120));
        assert!(progress((45000, 40000), (9000, 40000), (24000, 40500)));
        assert!(!progress((45000, 40000), (9000, 40000), (45000, 40000)));
        assert!(!progress((45000, 40000), (9000, 40000), (47000, 40000)));
    }
    #[test]
    fn progression() {
        for (l, h, ad, q, w, qr, wr) in [
            (1, 975, 100, 170, 90, 197, 102),
            (3, 1165, 144, 218, 112, 258, 130),
            (5, 1355, 188, 266, 134, 318, 157),
            (8, 1640, 254, 339, 167, 408, 198),
            (12, 2020, 342, 436, 211, 529, 253),
        ] {
            assert_eq!((975 + 95 * (l - 1), 100 + 22 * (l - 1)), (h, ad));
            let r = ad * 125 / 100;
            assert_eq!(
                (
                    Cast::Sword.raw(ad),
                    Cast::Chain.raw(ad),
                    Cast::Sword.raw(r),
                    Cast::Chain.raw(r)
                ),
                (q, w, qr, wr)
            );
            for pct in [100, 80, 60, 40, 20, 10] {
                let b = bonus(h * pct / 100, h);
                assert_eq!(b, (((100 - pct) / 2) as i32, ((100 - pct) / 4) as i32));
            }
            assert_eq!(bonus(1, h), (49, 24));
            assert_eq!(
                bonus(h, h + 100),
                ((5000 / (h + 100)) as i32, (2500 / (h + 100)) as i32)
            );
        }
    }
    #[test]
    fn glow() {
        assert_eq!(bonus(0, 0), (0, 0));
        assert_eq!(bonus(110, 100), (0, 0));
        assert_eq!(bonus(0, 100), (0, 0));
        assert_eq!(bonus(50, 100), (25, 12));
        assert!(!glows(36, 100, false));
        assert!(glows(35, 100, false));
        assert!(glows(40, 100, true));
        assert!(!glows(41, 100, true));
        assert!(!glows(0, 100, true))
    }
    #[test]
    fn angle() {
        let p = (100, 100);
        let v = (110, 100);
        for (q, ok) in [
            ((135, 100), true),
            ((136, 100), false),
            ((110, 117), true),
            ((110, 118), false),
            ((96, 100), false),
            ((130, 80), false),
            ((100, 100), true),
        ] {
            assert_eq!(cone(p, v, q, 35), ok)
        }
    }
    #[test]
    fn attributable() {
        let mut a = Hit {
            victim: 1,
            pre: 800,
            ceiling: 250,
            rate: 20,
            dead: false,
            tick: 0,
        };
        assert_eq!(a.payment(Some(450)), 50);
        assert_eq!(a.payment(Some(600)), 40);
        assert_eq!(a.payment(None), 0);
        assert_eq!(a.payment(Some(800)), 0);
        a.pre = 40;
        a.dead = true;
        assert_eq!(a.payment(None), 8);
        a.rate = 10;
        assert_eq!(a.payment(Some(0)), 4);
    }
    #[test]
    fn group() {
        let mut sum = 0;
        for (n, r) in [(191, 20), (191, 20), (255, 10), (255, 10)] {
            sum += Hit {
                victim: 0,
                pre: 1000,
                ceiling: n,
                rate: r,
                dead: false,
                tick: 1,
            }
            .payment(Some(1000 - n))
        }
        assert_eq!(sum, 126);
        assert_eq!(bonus(271, 1355), (40, 20));
        assert_eq!(bonus(397, 1355), (35, 17));
        assert_eq!(frenzy().duration_tick, 480)
    }
}
