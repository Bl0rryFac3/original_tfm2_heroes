//! Soul Escort. The stock AI owns every order. All long-lived state is per simulation.
use super::mangtae::{cc_immune, distance, safe_path, toward};
use super::{champions, has, point, target, Layout, Point, Walls, MOD};
use mod_api_stable::*;
use std::collections::BTreeMap;
const MARK: &str = "se_mark";
const RING: &str = "se_ring";
const CLASP: &str = "se_clasp";
const HOLD: usize = 120;
const RATIO: usize = 35;
const LOCKS: [CcKindV1; 3] = [CcKindV1::Bind, CcKindV1::BlockAttack, CcKindV1::BlockSkill];
#[cfg(feature = "soul-trace")]
static LOG: std::sync::Mutex<()> = std::sync::Mutex::new(());
macro_rules! tr {($s:expr,$($arg:tt)*)=>{#[cfg(feature="soul-trace")]{
 use std::io::Write;
 let _lock=LOG.lock();
 if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open("soul.log"){
 let _=writeln!(f,"{} {} {} {} {}",$s.sim_origin().map_or(0,|x|x.kind),$s.seed(),$s.tick(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),format_args!($($arg)*));}
}}}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cast {
    Brush,
    Writ,
    Step,
    Escort,
}
pub fn register(m: &mut StableMod) {
    for (k, c) in [
        ("attack", Cast::Brush),
        ("skill", Cast::Writ),
        ("skill2", Cast::Step),
        ("ult", Cast::Escort),
    ] {
        m.add_native_effect(format!("{MOD}:se_{k}"), c);
    }
    m.add_native_passive(format!("{MOD}:se_ledger"), Ledger::default());
}
fn fx(s: &mut StableSim, o: usize, k: &str, a: InputTargetV1) {
    let _ok = s.play_view_effect(&format!("se_{k}"), o, &a, 0, 0, 0);
    if !_ok {
        tr!(s, "fx_fail {k}");
    }
}
fn audio(s: &mut StableSim, o: usize, k: &str, aim: InputTargetV1, voice: bool) {
    if !matches!(
        s.sim_origin()
            .and_then(|a| SimOriginKindV1::from_code(a.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientReplay
                | SimOriginKindV1::ClientSpectate
        )
    ) {
        return;
    }
    let gate = format!("se_sound_{k}");
    if has(s, o, &gate) {
        return;
    }
    if s.play_sfx(&format!("se_{k}"), o, &aim) {
        s.add_buff(o, &BuffV1::timed(&gate, 12));
        tr!(s, "sound {k}");
    }
    if !voice
        || has(s, o, "se_actor")
        || (k == "brush" && has(s, o, "se_basic_lock"))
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
    if s.play_sfx(&format!("se_voice_{k}"), o, &target(o)) {
        s.add_buff(o, &BuffV1::timed("se_actor", 210));
        s.add_buff(o, &BuffV1::timed("se_voice_lock", 90));
        if k == "brush" {
            s.add_buff(o, &BuffV1::timed("se_basic_lock", 600));
        }
        tr!(s, "voice {k}");
    }
}
// TFM2 drops destroyed towers from its live index. A partial signature
// may only select one known layout. Keep exact matches for towerless modes.
fn unique_partial<'a>(maps: &'a [Layout], live: &[Point]) -> Option<&'a Walls> {
    if live.is_empty() {
        return None;
    }
    let mut found = maps
        .iter()
        .filter(|(all, _)| live.iter().all(|xy| all.contains(xy)));
    let (_, walls) = found.next()?;
    found.next().is_none().then_some(walls)
}
pub(super) fn resolve_layout<'a>(
    _s: &StableSim,
    maps: &'a [Layout],
    live: &[Point],
) -> Option<&'a Walls> {
    if let Some((_, walls)) = maps.iter().find(|(k, _)| k.as_slice() == live) {
        return Some(walls);
    }
    let walls = unique_partial(maps, live);
    tr!(_s, "layout {} {}", live.len(), walls.is_some());
    walls
}
fn landing(s: &StableSim, o: usize, v: usize) -> Option<Point> {
    super::checked_landing(s, o, s.get_entity(o)?.pos(), s.get_entity(v)?.pos(), true)
}
fn low(h: usize, m: usize) -> bool {
    h > 0 && h as u128 * 100 < m as u128 * RATIO as u128
}
fn marked(e: &StableEntity) -> bool {
    let (h, m) = e.hp();
    e.is_champion() && low(h, m)
}
fn valid(s: &StableSim, team: usize, v: usize) -> bool {
    s.get_entity(v).is_some_and(|e| {
        e.team() != team
            && e.is_alive()
            && e.hp().0 > 0
            && e.is_targetable()
            && s.is_visible(team, v)
    })
}
fn free(s: &StableSim, v: usize) -> bool {
    s.get_entity(v).is_some_and(|e| !cc_immune(&e))
}
fn reach(s: &StableSim, o: usize, v: usize, r: usize) -> bool {
    s.get_entity(o)
        .zip(s.get_entity(v))
        .is_some_and(|(a, b)| s.distance_sq(o, v) <= ((r + a.radius() + b.radius()) as u64).pow(2))
}
fn aoe(s: &StableSim, team: usize, p: Point, range: u64, skip: usize) -> Vec<usize> {
    let mut a: Vec<_> = champions(s)
        .filter(|&i| i != skip && valid(s, team, i))
        .filter_map(|i| {
            let q = s.get_entity(i)?.pos();
            let d = q.0.abs_diff(p.0).pow(2) + q.1.abs_diff(p.1).pow(2);
            (d <= range.pow(2)).then_some((d, i))
        })
        .collect();
    a.sort_unstable();
    a.into_iter().map(|(_, i)| i).collect()
}
fn replace(s: &mut StableSim, i: usize, b: BuffV1) {
    s.entity_remove_buff(i, b.name());
    s.add_buff(i, &b);
}
fn signal(s: &mut StableSim, o: usize, k: &str, v: usize) {
    s.add_buff(o, &BuffV1::timed(&format!("js:{k}:{v}:{}", s.tick()), 4));
}
fn damage(s: &mut StableSim, o: usize, v: usize, n: usize, basic: bool) {
    let _ok = s.deal_damage_typed(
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
    if !_ok {
        tr!(s, "damage_fail {v} {n}");
    }
}
fn add(ap: usize, mark: bool) -> usize {
    if mark {
        12 + 12 * ap / 100
    } else {
        0
    }
}
fn restrain(s: &mut StableSim, v: usize) {
    for k in LOCKS {
        s.apply_cc(v, &CcV1::of_kind(k, 2));
    }
}
fn locked(e: &StableEntity) -> bool {
    LOCKS.iter().all(|k| {
        (0..e.cc_count())
            .filter_map(|i| e.cc_at(i))
            .any(|c| c.kind == k.code())
    })
}
fn writ_splash(s: &mut StableSim, o: usize, team: usize, v: usize, n: usize) {
    let mut nearby: Vec<_> = (0..s.entity_count())
        .filter_map(|i| {
            let e = s.entity_at(i)?;
            let id = e.id();
            if id == v
                || !matches!(e.kind(), Some(EntityKindV1::Jungle | EntityKindV1::Minion))
                || !valid(s, team, id)
            {
                return None;
            }
            let d = s.distance_sq(v, id);
            (d <= 18000u64.pow(2)).then_some((d, id))
        })
        .collect();
    nearby.sort_unstable();
    for (_, i) in nearby.into_iter().take(2) {
        damage(s, o, i, n, false);
        fx(s, o, "ink", target(i));
        tr!(s, "splash {i} {n}");
    }
}
impl Cast {
    fn raw(self, p: usize) -> usize {
        match self {
            Self::Brush => 32 + 70 * p / 100,
            Self::Writ => 65 + 65 * p / 100,
            Self::Step => 70 + 60 * p / 100,
            Self::Escort => 100 + p / 2,
        }
    }
}
impl StableEffectType for Cast {
    fn expected_damage(&self, stat: &StatV1) -> (usize, usize) {
        (0, self.raw(stat.magic_power))
    }
    fn expected_cc_time(&self) -> Option<usize> {
        match self {
            Self::Escort => Some(HOLD),
            Self::Step => Some(60),
            _ => None,
        }
    }
    fn apply(&self, s: &mut StableSim, _: u64, o: usize, input: InputTargetV1) {
        let Some(a) = s.get_entity(o) else { return };
        if !a.is_alive() {
            return;
        }
        let (team, p, ap) = (a.team(), a.pos(), a.stat().magic_power);
        let mut v = input.target_id;
        let base = self.raw(ap);
        let mut dest = None;
        tr!(
            s,
            "cast {:?} {o} {v} {team} {} {ap} {} {} {}",
            self,
            a.level(),
            p.0,
            p.1,
            a.hp().0
        );
        if matches!(self, Self::Step | Self::Escort) {
            let step = *self == Self::Step;
            let r = if step { 60000 } else { 24000 };
            let eligible = |id| {
                valid(s, team, id)
                    && s.get_entity(id).is_some_and(|e| e.is_champion())
                    && reach(s, o, id, r)
                    && (step || (free(s, id) && !has(s, id, CLASP)))
            };
            let mut choices: Vec<_> = champions(s)
                .filter(|&i| eligible(i) && s.get_entity(i).is_some_and(|e| marked(&e)))
                .map(|i| (s.distance_sq(o, i), i))
                .collect();
            choices.sort_unstable();
            let mut picked = None;
            for (_, i) in choices {
                if step {
                    let Some(pos) = landing(s, o, i) else {
                        continue;
                    };
                    if has(s, o, RING)
                        && champions(s).any(|id| {
                            has(s, id, CLASP)
                                && s.get_entity(id).is_some_and(|b| {
                                    distance(pos, b.pos())
                                        > (36000 + a.radius() + b.radius()) as f64
                                })
                        })
                    {
                        continue;
                    }
                    dest = Some(pos);
                }
                picked = Some(i);
                break;
            }
            if let Some(id) = picked {
                v = id
            } else if !eligible(v) {
                tr!(s, "lost {:?}", self);
                return;
            }
        } else if !s
            .get_entity(v)
            .is_some_and(|e| e.is_alive() && e.is_targetable() && e.team() != team)
        {
            tr!(s, "lost {:?}", self);
            return;
        }
        let Some(b) = s.get_entity(v) else { return };
        let pos = b.pos();
        let bonus = add(ap, marked(&b));
        let hit = base + bonus;
        let aim = target(v);
        tr!(
            s,
            "target {:?} {v} {:?} {} {} {base} {bonus}",
            self,
            b.kind(),
            b.hp().0,
            b.hp().1
        );
        match self {
            Self::Brush => {
                damage(s, o, v, hit, true);
                fx(s, o, if pos.0 < p.0 { "ink_l" } else { "ink" }, aim);
                audio(s, o, "brush", aim, true);
            }
            Self::Writ => {
                let champ = b.is_champion();
                damage(s, o, v, hit, false);
                if champ {
                    signal(s, o, "w", v)
                }
                writ_splash(s, o, team, v, base / 2);
                fx(s, o, "writ", aim);
                audio(s, o, "writ", aim, true);
            }
            Self::Step => {
                let feared = (0..b.cc_count())
                    .filter_map(|j| b.cc_at(j))
                    .any(|c| c.kind == CcKindV1::Fear.code());
                let alone = aoe(s, team, pos, 25000, v).is_empty();
                let blink = dest.is_some_and(|q| s.entity_set_pos(o, q.0, q.1));
                if blink {
                    let q = dest.unwrap();
                    let mut anim = CcV1::of_kind(CcKindV1::Animation, 16);
                    anim.set_name("step");
                    s.apply_cc(o, &anim);
                    fx(s, o, "depart", point(p));
                    fx(s, o, "arrive", point(q));
                    if feared || alone {
                        s.add_buff(
                            o,
                            &BuffV1::timed(&format!("js:f:{}:{}:{}", pos.0, pos.1, s.tick()), 4),
                        );
                        fx(s, o, "fire", point(pos));
                    }
                    tr!(
                        s,
                        "blink {v} {} {} {} {} {alone} {feared} {hit}",
                        pos.0,
                        pos.1,
                        q.0,
                        q.1
                    );
                } else {
                    signal(s, o, "cd", v);
                    fx(s, o, if pos.0 < p.0 { "arc_l" } else { "arc" }, target(o));
                    fx(s, o, "arrive", point(pos));
                    tr!(s, "flash {v} {}", base / 2 + bonus);
                }
                damage(s, o, v, if blink { hit } else { base / 2 + bonus }, false);
                if free(s, v) {
                    replace(
                        s,
                        v,
                        BuffV1 {
                            move_speed_mult: -25,
                            ..BuffV1::timed("se_slow", 60)
                        },
                    );
                }
                audio(s, o, "step", aim, true);
            }
            Self::Escort => {
                if has(s, o, RING) || !free(s, v) {
                    return;
                }
                restrain(s, v);
                signal(s, o, "r", v);
                s.add_buff(o, &BuffV1::timed(RING, HOLD + 14));
                s.add_buff(v, &BuffV1::timed(CLASP, HOLD + 14));
                audio(s, o, "chain", aim, true);
                tr!(s, "enter {o} {v} {} {}", pos.0, pos.1);
            }
        }
    }
}
#[derive(Clone)]
struct Chain {
    v: usize,
    start: usize,
    from: Option<Point>,
    last: Point,
}
impl Chain {
    fn clear(&self, s: &mut StableSim, o: usize) {
        s.entity_remove_buff(o, RING);
        s.entity_remove_buff(self.v, CLASP);
    }
    fn advance(&mut self, s: &mut StableSim, o: usize) -> bool {
        let age = s.tick().saturating_sub(self.start);
        let v = self.v;
        let Some(a) = s.get_entity(o) else {
            return false;
        };
        let team = a.team();
        if !valid(s, team, v)
            || !free(s, v)
            || !has(s, v, CLASP)
            || !has(s, o, RING)
            || !reach(s, o, v, 36000)
        {
            tr!(s, "interrupt {v} {age} validity");
            return false;
        }
        let Some(b) = s.get_entity(v) else {
            return false;
        };
        let p = a.pos();
        let q = b.pos();
        self.last = q;
        let gap = (distance(p, q) - (a.radius() + b.radius()) as f64).max(0.);
        if age < HOLD {
            if age > 0 && !locked(&b) {
                tr!(s, "interrupt {v} {age} cleanse");
                return false;
            }
            if age > 0 && age + 1 < HOLD {
                restrain(s, v);
            }
            if age == 96 {
                audio(s, o, "tighten", target(v), false);
                fx(s, o, "page", target(o));
            }
        }
        if age % 5 == 0 {
            let n = (distance(p, q) / 9000.).ceil().clamp(2., 9.) as usize;
            for i in 1..n {
                let pos = toward(p, q, distance(p, q) * i as f64 / n as f64);
                fx(s, o, "link", point(pos));
            }
        }
        if age < HOLD {
            return true;
        }
        if self.from.is_none() && gap >= 12. {
            let len = gap.min(24000.);
            let end = toward(q, p, len);
            if !safe_path(s, v, q, end) {
                tr!(s, "interrupt {v} {age} path");
                return false;
            }
            let ok = s.entity_pull(o, v, len as usize / 12, 12);
            tr!(s, "pull {v} {age} {len} {ok}");
            if !ok {
                return false;
            }
            self.from = Some(q);
            return true;
        }
        if let Some(initial) = self.from {
            if age < HOLD + 12 {
                return true;
            }
            if distance(initial, q) < 1. && gap > 1500. {
                tr!(s, "interrupt {v} {age} stalled");
                return false;
            }
        }
        let (Some(a), Some(b)) = (s.get_entity(o), s.get_entity(v)) else {
            return false;
        };
        let ap = a.stat().magic_power;
        let raw = Cast::Escort.raw(ap) + add(ap, marked(&b));
        let victims: Vec<_> = aoe(s, team, q, 25000, v)
            .into_iter()
            .filter(|&id| free(s, id))
            .take(2)
            .collect();
        tr!(
            s,
            "release {v} {age} {raw} {} {} {} {} {}",
            q.0,
            q.1,
            self.from.map_or(0., |x| distance(x, q)),
            victims.len(),
            b.hp().0
        );
        damage(s, o, v, raw, false);
        fx(s, o, "gate", point(q));
        fx(s, o, "snap", point(q));
        audio(s, o, "release", point(q), false);
        for id in victims {
            let Some(pos) = s.get_entity(id).map(|e| e.pos()) else {
                continue;
            };
            let dx = pos.0 as i64 - q.0 as i64;
            let dy = pos.1 as i64 - q.1 as i64;
            s.apply_cc(
                id,
                &CcV1 {
                    kind: CcKindV1::Fear.code(),
                    tick: 36,
                    dx: if dx == 0 && dy == 0 { 1 } else { dx },
                    dy,
                    ..Default::default()
                },
            );
            fx(s, o, "fear", target(id));
            tr!(s, "fear {id} {dx} {dy}");
        }
        self.clear(s, o);
        false
    }
}
#[derive(Clone, Default)]
struct Ledger {
    owner: usize,
    chain: Option<Chain>,
    fires: Vec<(Point, usize)>,
    marks: BTreeMap<usize, Option<u32>>,
    fallen: Vec<(u32, usize)>,
    cursor: usize,
    unlock: usize,
}
fn credit(k: &KillLogV1, team: usize, lane: u32, victim: u32, tick: usize) -> bool {
    k.killer_team == team
        && k.killed_position == victim
        && k.tick.abs_diff(tick) <= 1
        && (k.killer_position == lane
            || k.assist_positions[..(k.assist_count as usize).min(k.assist_positions.len())]
                .contains(&lane))
}
impl Ledger {
    fn watch(&mut self, s: &mut StableSim, o: usize, player: usize, team: usize) {
        let now = s.tick();
        let lost: Vec<_> = self
            .marks
            .keys()
            .copied()
            .filter(|&v| !valid(s, team, v) || !s.get_entity(v).is_some_and(|e| marked(&e)))
            .collect();
        for v in lost {
            let dead = !s
                .get_entity(v)
                .is_some_and(|e| e.is_alive() && e.hp().0 > 0);
            let lane = self.marks.remove(&v).flatten();
            if dead {
                if let Some(l) = lane {
                    self.fallen.push((l, now));
                }
            }
            s.entity_remove_buff(v, MARK);
            tr!(s, "off {v} {dead} {lane:?}");
        }
        let eligible: Vec<_> = champions(s)
            .filter(|&v| valid(s, team, v) && s.get_entity(v).is_some_and(|e| marked(&e)))
            .collect();
        for v in eligible {
            self.marks.entry(v).or_insert_with(|| {
                let pos = (0..s.player_count())
                    .filter_map(|j| s.player_at(j))
                    .find(|p| p.champion().is_some_and(|e| e.id() == v))
                    .and_then(|p| p.lane())
                    .map(|l| l.code());
                tr!(s, "mark {v} {pos:?} {:?}", s.get_entity(v).unwrap().hp());
                pos
            });
            if !has(s, v, MARK) {
                s.add_buff(v, &BuffV1::named(MARK));
            }
        }
        let n = s.kill_log_count();
        let lane = s
            .get_player(player)
            .and_then(|p| p.lane())
            .map(|l| l.code());
        if let Some(l) = lane {
            for i in self.cursor..n {
                let Some(k) = s.kill_log_at(i) else { continue };
                if let Some(j) = self
                    .fallen
                    .iter()
                    .position(|&(v, t)| credit(&k, team, l, v, t))
                {
                    self.fallen.remove(j);
                    if now < self.unlock {
                        continue;
                    }
                    self.unlock = now + 60;
                    for slot in [SkillSlotV1::Skill, SkillSlotV1::Skill2] {
                        let before = s
                            .get_entity(o)
                            .and_then(|e| e.cooldown(slot))
                            .map_or(0, |c| c.remaining);
                        if before > 0 {
                            s.entity_reduce_cooldown(o, slot, 90.min(before));
                        }
                        tr!(
                            s,
                            "refund {} {before} {} {} {}",
                            slot.code(),
                            s.get_entity(o)
                                .and_then(|e| e.cooldown(slot))
                                .map_or(0, |c| c.remaining),
                            k.killer_position == l,
                            k.killed_position
                        );
                    }
                    fx(s, o, "page", target(o));
                    audio(s, o, "page", target(o), false);
                }
            }
        }
        self.cursor = n;
        self.fallen.retain(|&(_, t)| now.saturating_sub(t) <= 2);
    }
    fn dispatch(&mut self, s: &mut StableSim, o: usize, team: usize) {
        let Some(a) = s.get_entity(o) else { return };
        let now = s.tick();
        let events: Vec<_> = (0..a.buff_count())
            .filter_map(|i| a.buff_at(i))
            .map(|b| b.name().to_owned())
            .filter(|k| k.starts_with("js:"))
            .collect();
        for k in events {
            let parts: Vec<_> = k.split(':').collect();
            let Some(t) = parts.last().and_then(|n| n.parse::<usize>().ok()) else {
                continue;
            };
            if parts.len() < 4 || ((parts[1] == "cd" || parts[1] == "w") && now == t) {
                continue;
            }
            s.entity_remove_buff(o, &k);
            let Ok(v) = parts[2].parse::<usize>() else {
                continue;
            };
            match parts[1] {
                "w" if s.get_entity(v).is_some_and(|e| e.is_alive()) => {
                    replace(
                        s,
                        v,
                        BuffV1 {
                            magic_resistance: -8,
                            ..BuffV1::timed("se_broken", 180)
                        },
                    );
                    tr!(
                        s,
                        "mr {v} {}",
                        s.get_entity(v).unwrap().stat().magic_resistance
                    );
                }
                "cd" => {
                    let slot = SkillSlotV1::Skill2;
                    if let Some(c) = s.get_entity(o).and_then(|e| e.cooldown(slot)) {
                        let cut = (c.cooltime / 2).min(c.remaining);
                        if cut > 0 {
                            s.entity_reduce_cooldown(o, slot, cut);
                        }
                        tr!(
                            s,
                            "half {} {} {}",
                            c.cooltime,
                            c.remaining,
                            s.get_entity(o).unwrap().cooldown(slot).unwrap().remaining
                        );
                    }
                }
                "r" => {
                    self.chain = Some(Chain {
                        v,
                        start: t,
                        from: None,
                        last: s.get_entity(v).map_or((0, 0), |e| e.pos()),
                    });
                }
                "f" if parts.len() == 5 => {
                    if let Ok(y) = parts[3].parse() {
                        self.fires.push(((v as u64, y), t));
                    }
                }
                _ => {}
            }
        }
        if let Some(mut c) = self.chain.take() {
            if c.advance(s, o) {
                self.chain = Some(c)
            } else if has(s, o, RING) || has(s, c.v, CLASP) {
                c.clear(s, o);
                fx(s, o, "snap", point(c.last));
                audio(s, o, "break", point(c.last), false);
            }
        }
        self.fires.retain(|&(p, start)| {
            let age = now.saturating_sub(start);
            if age == 30 || age == 60 {
                if age == 30 {
                    fx(s, o, "fire", point(p));
                }
                let raw = 20 + s.get_entity(o).map_or(0, |e| e.stat().magic_power / 10);
                let ids = aoe(s, team, p, 16000, usize::MAX);
                tr!(s, "fire {age} {raw} {p:?} {ids:?}");
                for v in ids.into_iter().take(3) {
                    damage(s, o, v, raw, false);
                }
            }
            age < 60
        });
    }
}
impl StablePassive for Ledger {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, _: usize, id: usize) {
        *self = Self {
            owner: id,
            cursor: s.kill_log_count(),
            ..Default::default()
        };
        tr!(s, "spawn {id}");
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(c) = self.chain.take() {
            c.clear(s, self.owner);
            fx(s, self.owner, "snap", point(c.last));
            tr!(s, "caster_dead {}", c.v);
        }
        for &v in self.marks.keys() {
            s.entity_remove_buff(v, MARK);
        }
        *self = Self::default();
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, player: usize, o: usize) {
        let Some(a) = s.get_entity(o) else { return };
        if !a.is_alive() {
            return;
        }
        let team = a.team();
        #[cfg(feature = "soul-trace")]
        if s.tick() % 300 == 0 {
            if let Some(p) = s.get_player(player) {
                tr!(
                    s,
                    "live {team} {:?} {} {} {} {} {} {} {} {} {:?} {} {}",
                    p.lane(),
                    p.level(),
                    p.kills(),
                    p.deaths(),
                    p.assists(),
                    p.cs(),
                    a.pos().0,
                    a.pos().1,
                    a.stat().magic_power,
                    p.item_keys(),
                    a.hp().0,
                    a.hp().1
                );
            }
        }
        self.watch(s, o, player, team);
        self.dispatch(s, o, team);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_tower_layout() {
        let one = vec![vec![1]];
        let two = vec![vec![2]];
        let maps = vec![
            (vec![(5, 2), (6, 2), (8, 9)], one.clone()),
            (vec![(5, 2), (7, 2)], two.clone()),
        ];
        assert_eq!(unique_partial(&maps, &[(5, 2), (6, 2)]), Some(&one));
        assert_eq!(unique_partial(&maps, &[(7, 2)]), Some(&two));
        assert!(unique_partial(&maps, &[]).is_none());
        assert!(unique_partial(&maps, &[(5, 2)]).is_none());
        assert!(unique_partial(&maps, &[(4, 8)]).is_none());
    }
    #[test]
    fn boundary() {
        for (h, v) in [
            (0, false),
            (340, true),
            (349, true),
            (350, false),
            (360, false),
        ] {
            assert_eq!(low(h, 1000), v)
        }
        assert!(low(350, 1001));
    }
    #[test]
    fn amounts() {
        assert_eq!(
            [Cast::Brush, Cast::Writ, Cast::Step, Cast::Escort].map(|c| c.raw(116)),
            [113, 140, 139, 158]
        );
        assert_eq!(add(116, true), 25);
        assert_eq!(add(116, false), 0);
    }
    #[test]
    fn attribution() {
        let mut k = KillLogV1 {
            tick: 13,
            killer_team: 0,
            killer_position: 3,
            killed_position: 2,
            assist_count: 1,
            ..Default::default()
        };
        k.assist_positions[0] = 1;
        assert!(credit(&k, 0, 1, 2, 12));
        assert!(credit(&k, 0, 3, 2, 13));
        assert!(!credit(&k, 0, 0, 2, 13));
        assert!(!credit(&k, 0, 1, 3, 13));
        assert!(!credit(&k, 1, 3, 2, 13));
        assert!(!credit(&k, 0, 1, 2, 10));
    }
}
