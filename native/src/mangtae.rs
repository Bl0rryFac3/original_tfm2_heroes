use super::{champions, has, point, target, Point, MAPS, MOD};
use mod_api_stable::*;
use std::collections::BTreeMap;

const BURDEN_RADIUS: u64 = 50_000;
const BURDEN_DURATION: usize = 300;
const BURDEN_GAIN_INTERVAL: usize = 90;
const HOLD_TICKS: usize = 300;
const CARRY_DISTANCE: u64 = 24_000;
const CARRYING: &str = "mt_carrying";
const CAPTIVE: &str = "mt_captive";
const CAPTURE_START: &str = "mt_start:";
const BURDENS: [&str; 3] = ["mt_burden_1", "mt_burden_2", "mt_burden_3"];

macro_rules! trace {
    ($sim:expr, $($args:tt)*) => {
        #[cfg(feature = "mangtae-trace")]
        trace_event($sim, format_args!($($args)*));
    };
}

#[cfg(feature = "mangtae-trace")]
fn trace_event(s: &StableSim, event: std::fmt::Arguments) {
    use std::io::Write;
    // Build this instrumentation separately from the installable DLL.
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("mangtae-combat.log")
    {
        let origin = s.sim_origin().map_or(255, |o| o.kind);
        let line = format!(
            "origin={origin} seed={} tick={} {event}\n",
            s.seed(),
            s.tick()
        );
        let _ = file.write_all(line.as_bytes());
    }
}

pub fn register(m: &mut StableMod) {
    for (name, cast) in [
        ("mt_swing", Cast::Swing),
        ("mt_snatch", Cast::Snatch),
        ("mt_rattle", Cast::Rattle),
        ("mt_capture", Cast::Capture),
    ] {
        m.add_native_effect(format!("{MOD}:{name}"), cast);
    }
    m.add_native_passive(format!("{MOD}:mt_burden"), Burden::default());
}

fn fx(s: &mut StableSim, owner: usize, name: &str, aim: InputTargetV1) {
    s.play_view_effect(name, owner, &aim, 0, 0, 0);
}

fn audio_context(s: &StableSim) -> bool {
    matches!(
        s.sim_origin()
            .and_then(|o| SimOriginKindV1::from_code(o.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    )
}

fn sound(s: &mut StableSim, owner: usize, name: &str, aim: InputTargetV1) {
    if audio_context(s) {
        let _played = s.play_sfx(name, owner, &aim);
        trace!(s, "sfx owner={owner} key={name} played={_played}");
    }
}

fn voice(s: &mut StableSim, owner: usize, name: &str, basic: bool) {
    if !audio_context(s)
        || (basic && has(s, owner, "mt_basic_voice_lock"))
        || champions(s).any(|id| {
            has(s, id, "mt_voice_lock")
                || has(s, id, "mg_voice_lock")
                || has(s, id, "bm_voice_lock") || has(s, id, "ac_voice_lock") || has(s, id, "se_voice_lock") || has(s, id, "bk_voice_lock") || has(s, id, "lb_voice_lock") || has(s, id, "am_voice_lock") || has(s, id, "xe_voice_lock")
        })
    {
        return;
    }
    if s.play_sfx(name, owner, &target(owner)) {
        s.add_buff(owner, &BuffV1::timed("mt_voice_lock", 90));
        if basic {
            s.add_buff(owner, &BuffV1::timed("mt_basic_voice_lock", 240));
        }
        trace!(s, "voice owner={owner} key={name}");
    }
}

pub(super) fn cc_immune(entity: &StableEntity) -> bool {
    (0..entity.buff_count())
        .filter_map(|index| entity.buff_at(index))
        .any(|buff| buff.cc_immune)
}

fn slowed_or_feared(entity: &StableEntity) -> bool {
    (0..entity.buff_count())
        .filter_map(|index| entity.buff_at(index))
        .any(|buff| buff.move_speed_mult < 0)
        || (0..entity.cc_count())
            .filter_map(|index| entity.cc_at(index))
            .any(|cc| cc.kind == CcKindV1::Fear.code())
}

fn slow(s: &mut StableSim, victim: usize, name: &str, ticks: usize, ratio: i32) {
    if !s
        .get_entity(victim)
        .is_some_and(|e| e.is_alive() && !cc_immune(&e))
    {
        return;
    }
    s.entity_remove_buff(victim, name);
    let mut buff = BuffV1::timed(name, ticks);
    buff.move_speed_mult = -ratio;
    s.add_buff(victim, &buff);
    trace!(
        s,
        "slow target={victim} name={name} ticks={ticks} ratio={ratio}"
    );
}

pub(super) fn distance(from: Point, to: Point) -> f64 {
    (to.0 as f64 - from.0 as f64).hypot(to.1 as f64 - from.1 as f64)
}

pub(super) fn toward(from: Point, to: Point, limit: f64) -> Point {
    let len = distance(from, to);
    if len <= limit {
        return to;
    }
    let ratio = limit / len;
    (
        (from.0 as f64 + (to.0 as f64 - from.0 as f64) * ratio).round() as u64,
        (from.1 as f64 + (to.1 as f64 - from.1 as f64) * ratio).round() as u64,
    )
}

fn safe_travel(s: &StableSim, subject: usize, from: Point, to: Point) -> f64 {
    if from == to {
        return 0.;
    }
    let Some(unit) = s.get_entity(subject) else {
        return 0.;
    };
    let radius = unit.radius() as i64;
    let mut towers: Vec<_> = (0..s.tower_count())
        .filter_map(|i| s.get_entity(s.tower_id_at(i)))
        .collect();
    towers.sort_by_key(|e| e.pos());
    let layout: Vec<_> = towers.iter().map(|e| e.pos()).collect();
    let Ok(maps) = MAPS.lock() else { return 0. };
    let exact = maps.iter().find(|(positions, _)| *positions == layout);
    // The live list can lose destroyed towers. Infer the layout only when
    // the remaining coordinates identify a single map.
    let chosen = exact.or_else(|| {
        if layout.is_empty() {
            return None;
        }
        let mut possible = maps
            .iter()
            .filter(|(positions, _)| layout.iter().all(|p| positions.contains(p)));
        let one = possible.next()?;
        possible.next().is_none().then_some(one)
    });
    let Some((_, walls)) = chosen else { return 0. };
    let len = distance(from, to);
    let samples = (len / 2_000.).ceil() as u64;
    for step in 1..=samples {
        let p = toward(from, to, len * step as f64 / samples as f64);
        let x = p.0 as i64;
        let y = p.1 as i64;
        let walkable = [
            (0, 0),
            (radius, radius),
            (-radius, radius),
            (radius, -radius),
            (-radius, -radius),
        ]
        .iter()
        .all(|&(dx, dy)| {
            (x + dx) >= 0
                && (y + dy) >= 0
                && walls
                    .get((y + dy) as usize / 32_000)
                    .and_then(|row| row.get((x + dx) as usize / 32_000))
                    == Some(&0)
        });
        let tower_safe = towers.iter().all(|tower| {
            !tower.is_alive()
                || tower.team() == unit.team()
                || distance(p, tower.pos()) + 1. >= 105_000.0_f64.min(distance(from, tower.pos()))
        });
        if !walkable || !tower_safe {
            return len * (step - 1) as f64 / samples as f64;
        }
    }
    len
}

pub(super) fn safe_path(s: &StableSim, subject: usize, from: Point, to: Point) -> bool {
    safe_travel(s, subject, from, to) >= distance(from, to)
}

fn cone(origin: Point, direction: Point, test: Point, radius: u64) -> bool {
    let (dx, dy) = (
        direction.0 as f64 - origin.0 as f64,
        direction.1 as f64 - origin.1 as f64,
    );
    let (x, y) = (
        test.0 as f64 - origin.0 as f64,
        test.1 as f64 - origin.1 as f64,
    );
    let len = x.hypot(y);
    len <= radius as f64 && (dx * x + dy * y) >= 0.64278761 * dx.hypot(dy) * len
}

#[derive(Clone, Copy)]
enum Cast {
    Swing,
    Snatch,
    Rattle,
    Capture,
}

impl Cast {
    fn raw(self, attack: usize) -> usize {
        match self {
            Self::Swing => attack,
            Self::Snatch => 45 + attack * 70 / 100,
            Self::Rattle => 55 + attack * 80 / 100,
            Self::Capture => 80 + attack * 80 / 100,
        }
    }
}

impl StableEffectType for Cast {
    fn apply(&self, s: &mut StableSim, _: u64, owner: usize, input: InputTargetV1) {
        let victim = input.target_id;
        let Some(caster) = s.get_entity(owner) else {
            return;
        };
        let Some(enemy) = s.get_entity(victim) else {
            return;
        };
        let team = caster.team();
        if !caster.is_alive()
            || enemy.team() == team
            || !enemy.is_alive()
            || !enemy.is_targetable()
            || input.kind != InputTargetKindV1::Target.code()
        {
            return;
        }
        let origin = caster.pos();
        let caster_radius = caster.radius() as u64;
        let location = enemy.pos();
        let enemy_champion = enemy.is_champion();
        let immune = cc_immune(&enemy);
        let raw = self.raw(caster.stat().attack);
        match self {
            Self::Swing => {
                let has_burden = BURDENS.iter().any(|name| has(s, owner, name));
                let hit = s.deal_damage_typed(
                    owner,
                    victim,
                    raw,
                    DamageTypeV1::Ad,
                    AttackTypeV1::BaseAttack,
                );
                trace!(s, "swing owner={owner} target={victim} champion={enemy_champion} raw={raw} hit={hit} burden={has_burden}");
                if hit {
                    if enemy_champion && has_burden && !immune {
                        slow(s, victim, "mt_swing_slow", 36, 20);
                    }
                    fx(s, owner, "mt_swing_hit", target(victim));
                    sound(s, owner, "mt_wicker_hit", target(victim));
                    if enemy_champion {
                        voice(s, owner, "mt_voice_basic", true);
                    }
                }
            }
            Self::Snatch => {
                if !enemy_champion || !s.is_visible(team, victim) {
                    return;
                }
                let strong = slowed_or_feared(&enemy);
                let lunge = toward(
                    origin,
                    location,
                    (distance(origin, location) - 23_000.).clamp(0., 6_000.),
                );
                let mut pull_from = origin;
                if lunge != origin
                    && !has(s, owner, CARRYING)
                    && safe_path(s, owner, origin, lunge)
                    && s.entity_set_pos(owner, lunge.0, lunge.1)
                {
                    pull_from = lunge;
                }
                let hit =
                    s.deal_damage_typed(owner, victim, raw, DamageTypeV1::Ad, AttackTypeV1::Skill);
                let strength = if strong { 20_000 } else { 12_000 };
                let travel = strength.min((distance(location, pull_from) - 15_000.).max(0.) as u64);
                let dest = toward(location, pull_from, travel as f64);
                let travel = travel.min(safe_travel(s, victim, location, dest) as u64);
                let _pulled = hit
                    && !immune
                    && travel >= 12
                    && s.get_entity(victim).is_some_and(|e| e.is_alive())
                    && s.entity_pull(owner, victim, (travel / 12) as usize, 12);
                trace!(s, "snatch owner={owner} target={victim} strong={strong} immune={immune} budget={strength} travel={travel} pulled={_pulled} hit={hit} raw={raw}");
                fx(
                    s,
                    owner,
                    if location.0 < origin.0 {
                        "mt_snatch_hit_left"
                    } else {
                        "mt_snatch_hit"
                    },
                    target(owner),
                );
                if hit {
                    fx(s, owner, "mt_swing_hit", target(victim));
                }
                sound(s, owner, "mt_rope", target(victim));
                if hit {
                    voice(s, owner, "mt_voice_q", false);
                }
            }
            Self::Rattle => {
                let victims: Vec<_> = (0..s.entity_count())
                    .filter_map(|index| s.entity_at(index))
                    .filter(|e| {
                        e.team() != team
                            && e.is_alive()
                            && e.is_targetable()
                            && !matches!(e.kind(), Some(EntityKindV1::Tower | EntityKindV1::Nexus))
                            && s.is_visible(team, e.id())
                            && cone(
                                origin,
                                location,
                                e.pos(),
                                38_000 + caster_radius + e.radius() as u64,
                            )
                    })
                    .map(|e| (e.id(), e.is_champion()))
                    .collect();
                fx(
                    s,
                    owner,
                    if location.0 < origin.0 {
                        "mt_rattle_hit_left"
                    } else {
                        "mt_rattle_hit"
                    },
                    target(owner),
                );
                sound(s, owner, "mt_rattle_sfx", target(owner));
                let mut hit_champion = false;
                for (id, champion) in victims {
                    let hit =
                        s.deal_damage_typed(owner, id, raw, DamageTypeV1::Ad, AttackTypeV1::Skill);
                    trace!(
                        s,
                        "rattle owner={owner} target={id} champion={champion} raw={raw} hit={hit}"
                    );
                    if hit {
                        slow(s, id, "mt_rattle_slow", 75, 30);
                        hit_champion |= champion;
                    }
                }
                if hit_champion {
                    voice(s, owner, "mt_voice_w", false);
                }
            }
            Self::Capture => {
                if !enemy_champion
                    || !s.is_visible(team, victim)
                    || immune
                    || has(s, victim, CAPTIVE)
                    || has(s, victim, super::ATTACHED)
                    || has(s, owner, CARRYING)
                    || has(s, owner, "mt_capture_lock")
                {
                    return;
                }
                let now = s.tick();
                if s.entity_banish(owner, victim, 2, "", "") {
                    s.add_buff(victim, &BuffV1::timed(CAPTIVE, HOLD_TICKS + 5));
                    s.add_buff(
                        owner,
                        &BuffV1::timed(&format!("{CAPTURE_START}{victim}:{now}"), 4),
                    );
                    s.add_buff(owner, &BuffV1::timed("mt_capture_lock", HOLD_TICKS + 5));
                    trace!(
                        s,
                        "capture_requested owner={owner} target={victim} cd={:?}",
                        s.get_entity(owner)
                            .and_then(|e| e.cooldown(SkillSlotV1::Ult))
                    );
                }
            }
        }
    }

    fn expected_damage(&self, stat: &StatV1) -> (usize, usize) {
        (self.raw(stat.attack), 0)
    }
}

#[derive(Clone)]
struct Capture {
    victim: usize,
    start: usize,
    position: Point,
    carrier: Point,
    travelled: u64,
    confirmed: bool,
    moving: bool,
}

impl Capture {
    fn start(s: &StableSim, owner: usize, victim: usize, start: usize) -> Option<Self> {
        Some(Self {
            victim,
            start,
            position: s.get_entity(victim)?.pos(),
            carrier: s.get_entity(owner)?.pos(),
            travelled: 0,
            confirmed: false,
            moving: false,
        })
    }

    fn update(&mut self, s: &mut StableSim, owner: usize, now: usize) -> bool {
        let age = now.saturating_sub(self.start);
        let Some(victim) = s.get_entity(self.victim) else {
            self.finish(s, owner, false);
            return false;
        };
        let Some(caster) = s.get_entity(owner) else {
            return false;
        };
        let carrier = caster.pos();
        if !victim.is_alive() || victim.team() == caster.team() || cc_immune(&victim) {
            self.finish(s, owner, false);
            return false;
        }
        let targetable = victim.is_targetable();
        if age >= HOLD_TICKS {
            if !targetable && age < HOLD_TICKS + 3 {
                return true;
            }
            trace!(s, "released owner={owner} target={} age={age} travelled={} moving={} targetable={targetable}", self.victim, self.travelled, self.moving);
            self.finish(s, owner, targetable && self.confirmed);
            return false;
        }
        if !self.confirmed {
            if targetable {
                if age < 2 {
                    return true;
                }
                self.finish(s, owner, false);
                return false;
            }
            self.confirmed = true;
            let beside = toward(
                self.position,
                carrier,
                (distance(self.position, carrier) - 12_000.).max(0.),
            );
            let reachable = toward(
                self.position,
                beside,
                safe_travel(s, self.victim, self.position, beside),
            );
            self.moving = distance(reachable, carrier) <= 24_000.
                && s.entity_set_pos(self.victim, reachable.0, reachable.1);
            self.carrier = carrier;
            if self.moving {
                self.position = reachable;
                let mut weight = BuffV1::timed(CARRYING, HOLD_TICKS - age);
                // A heavy shuffle gives the stock AI room to move within the carry budget.
                weight.move_speed_mult = -94;
                s.add_buff(owner, &weight);
                let mut animation = CcV1::of_kind(CcKindV1::Animation, 12);
                animation.set_name("carry");
                s.apply_cc(owner, &animation);
            }
            trace!(
                s,
                "captured owner={owner} target={} age={age} moving={}",
                self.victim,
                self.moving
            );
            fx(s, owner, "mt_capture_hit", point(self.position));
            sound(s, owner, "mt_capture_sfx", target(owner));
            voice(s, owner, "mt_voice_r", false);
        }
        if !s.entity_banish(owner, self.victim, (HOLD_TICKS - age).min(2), "", "") {
            self.finish(s, owner, false);
            return false;
        }
        if self.moving && carrier != self.carrier {
            let step = distance(carrier, self.carrier);
            let remaining = CARRY_DISTANCE - self.travelled;
            // Leave room for coordinate rounding at the last substep.
            let next_carrier = toward(self.carrier, carrier, remaining.saturating_sub(1) as f64);
            let next = (
                self.position
                    .0
                    .saturating_add_signed(next_carrier.0 as i64 - self.carrier.0 as i64),
                self.position
                    .1
                    .saturating_add_signed(next_carrier.1 as i64 - self.carrier.1 as i64),
            );
            let moved = safe_path(s, self.victim, self.position, next)
                && s.entity_set_pos(self.victim, next.0, next.1);
            if moved {
                self.travelled += (distance(self.position, next).ceil() as u64).min(remaining);
                self.position = next;
            }
            self.carrier = carrier;
            if !moved
                || step >= remaining.saturating_sub(1) as f64
                || self.travelled >= CARRY_DISTANCE
            {
                self.moving = false;
                s.entity_remove_buff(owner, CARRYING);
                trace!(
                    s,
                    "parked owner={owner} target={} age={age} travelled={} legal={moved}",
                    self.victim,
                    self.travelled
                );
                fx(s, owner, "mt_parked", point(self.position));
            }
        }
        if !self.moving && age % 18 == 1 {
            fx(s, owner, "mt_parked", point(self.position));
        }
        if age % 60 == 0 {
            trace!(
                s,
                "hold owner={owner} target={} age={age} targetable={targetable} travelled={}",
                self.victim,
                self.travelled
            );
        }
        true
    }

    fn finish(&self, s: &mut StableSim, owner: usize, clean: bool) {
        s.entity_remove_buff(owner, CARRYING);
        s.entity_remove_buff(owner, "mt_capture_lock");
        s.entity_remove_buff(self.victim, CAPTIVE);
        if !self.confirmed {
            return;
        }
        fx(s, owner, "mt_release_hit", point(self.position));
        sound(s, owner, "mt_release_sfx", point(self.position));
        if !clean {
            trace!(
                s,
                "capture_aborted owner={owner} target={} age={}",
                self.victim,
                s.tick().saturating_sub(self.start)
            );
            return;
        }
        let Some(caster) = s.get_entity(owner) else {
            return;
        };
        let team = caster.team();
        let raw = Cast::Capture.raw(caster.stat().attack);
        let body_animation = distance(caster.pos(), self.position) <= 33_000.;
        let mut fear: Vec<_> = champions(s)
            .filter_map(|id| {
                let e = s.get_entity(id)?;
                let p = e.pos();
                let len = distance(self.position, p);
                (id != self.victim
                    && e.team() != team
                    && e.is_alive()
                    && e.is_targetable()
                    && !cc_immune(&e)
                    && len <= 30_000.
                    && s.is_visible(team, id))
                .then_some((len as u64, id, p))
            })
            .collect();
        fear.sort_unstable();
        if body_animation {
            let mut cc = CcV1::of_kind(CcKindV1::Animation, 24);
            cc.set_name("release");
            s.apply_cc(owner, &cc);
        }
        let _hit = s.deal_damage_typed(
            owner,
            self.victim,
            raw,
            DamageTypeV1::Ad,
            AttackTypeV1::Skill,
        );
        trace!(
            s,
            "release_damage owner={owner} target={} hit={_hit} raw={raw}",
            self.victim
        );
        for &(_, id, p) in fear.iter().take(2) {
            let dx = p.0 as i64 - self.position.0 as i64;
            let dy = p.1 as i64 - self.position.1 as i64;
            s.apply_cc(
                id,
                &CcV1 {
                    kind: CcKindV1::Fear.code(),
                    tick: 45,
                    dx: if dx == 0 && dy == 0 { 1 } else { dx },
                    dy,
                    ..Default::default()
                },
            );
            fx(s, owner, "mt_fear_hit", target(id));
            trace!(s, "release_fear owner={owner} target={id} ticks=45");
        }
    }
}

#[derive(Clone, Default)]
struct Burden {
    previous: BTreeMap<usize, u16>,
    stacks: usize,
    expires: usize,
    next_gain: usize,
    carry: Option<Capture>,
}

impl StablePassive for Burden {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }

    fn on_spawn(&mut self, _: &mut StableSim, _: usize, _: usize) {
        *self = Self::default();
    }

    fn on_dead(&mut self, s: &mut StableSim, player: usize) {
        if let Some(carry) = self.carry.take() {
            if let Some(owner) = s
                .get_player(player)
                .and_then(|p| p.champion())
                .map(|e| e.id())
            {
                carry.finish(s, owner, false);
            } else {
                s.entity_remove_buff(carry.victim, CAPTIVE);
            }
        }
        *self = Self::default();
    }

    fn on_update(&mut self, s: &mut StableSim, _: u64, _: usize, owner: usize) {
        let Some(caster) = s.get_entity(owner) else {
            return;
        };
        if !caster.is_alive() {
            return;
        }
        let team = caster.team();
        let now = s.tick();
        let mut next = BTreeMap::new();
        let mut new_cc = false;
        for id in champions(s) {
            let Some(e) = s
                .get_entity(id)
                .filter(|e| e.team() != team && e.is_alive())
            else {
                continue;
            };
            let bits = (0..e.cc_count())
                .filter_map(|i| e.cc_at(i))
                .fold(0, |mask, cc| match CcKindV1::from_code(cc.kind) {
                    Some(
                        CcKindV1::Stun
                        | CcKindV1::Airborne
                        | CcKindV1::Bind
                        | CcKindV1::Fear
                        | CcKindV1::Charm
                        | CcKindV1::Taunt,
                    ) => mask | (1 << cc.kind),
                    _ => mask,
                });
            if bits != 0 {
                next.insert(id, bits);
                new_cc |= (bits & !self.previous.get(&id).copied().unwrap_or(0)) != 0
                    && s.distance_sq(owner, id) <= BURDEN_RADIUS * BURDEN_RADIUS
                    && s.is_visible(team, id);
            }
        }
        self.previous = next;

        if self.carry.is_none() {
            let pending = (0..caster.buff_count())
                .filter_map(|i| caster.buff_at(i))
                .find_map(|b| {
                    let (id, tick) = b.name().strip_prefix(CAPTURE_START)?.split_once(':')?;
                    Some((
                        b.name().to_owned(),
                        id.parse::<usize>().ok()?,
                        tick.parse::<usize>().ok()?,
                    ))
                });
            if let Some((name, victim, start)) = pending {
                self.carry = Capture::start(s, owner, victim, start);
                s.entity_remove_buff(owner, &name);
            }
        }
        if let Some(capture) = self.carry.as_mut() {
            let locked = capture.confirmed;
            if capture.update(s, owner, now) {
                new_cc |= !locked && capture.confirmed;
            } else {
                self.carry = None;
            }
        }

        if now >= self.expires {
            self.stacks = 0;
        }
        if new_cc && now >= self.next_gain {
            for name in BURDENS {
                s.entity_remove_buff(owner, name);
            }
            self.stacks = (self.stacks + 1).min(BURDENS.len());
            self.expires = now + BURDEN_DURATION;
            self.next_gain = now + BURDEN_GAIN_INTERVAL;
            let mut buff = BuffV1::timed(BURDENS[self.stacks - 1], BURDEN_DURATION);
            buff.defence = self.stacks as i32 * 5;
            s.add_buff(owner, &buff);
            trace!(
                s,
                "burden owner={owner} count={} armor={} expires={}",
                self.stacks,
                buff.defence,
                self.expires
            );
            fx(s, owner, "mt_burden_gain", target(owner));
            sound(s, owner, "mt_burden_sfx", target(owner));
        }
    }
}
