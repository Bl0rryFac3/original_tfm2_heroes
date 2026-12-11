use mod_api_stable::*;
use std::cmp::Reverse;
use std::sync::Mutex;
type Point = (u64, u64);
const MOD: &str = "original_tfm2_heroes";
const CONTROL: &str = "mg_possessed";
const ATTACHED: &str = "mg_host_attachment";
const HOST_LINK: &str = "mg_host_link_";
const POSSESSION_TICKS: usize = 600;
const CONTROL_TICKS: usize = 180;
const DRAIN_INTERVAL: usize = 60;
const FEAR_DELAY: usize = 60;
const FEAR_WARNING: usize = 24;
const FEAR_TICKS: u64 = 60;
const FEAR_RANGE: u64 = 38_000;
const STRIKE_WINDUP: usize = 30;
const STRIKE_RANGE: u64 = 28_000;
const TOUCH_PENDING: &str = "mg_touch_pending:";
const TOUCH_RESOLVED: &str = "mg_touch_resolved:";
const BASIC_RANGE: u64 = 22_000;
const TOUCH_RANGE: u64 = 24_000;
const BLINK_RANGE: u64 = 95_000;
const POSSESSION_RANGE: u64 = 65_000;

/// The buff travels with the caster inside each simulation, including the
/// independent server pre-simulation and match viewer copies.
fn touch_receipt(
    s: &StableSim,
    owner: usize,
    prefix: &str,
) -> Option<(String, usize, usize, usize)> {
    let entity = s.get_entity(owner)?;
    (0..entity.buff_count())
        .filter_map(|i| entity.buff_at(i))
        .find_map(|buff| {
            let name = buff.name();
            let mut fields = name.strip_prefix(prefix)?.split(':');
            let target = fields.next()?.parse().ok()?;
            let initial_hp = fields.next()?.parse().ok()?;
            let ceiling = fields.next()?.parse().ok()?;
            Some((name.to_owned(), target, initial_hp, ceiling))
        })
}

fn target(id: usize) -> InputTargetV1 {
    InputTargetV1 {
        kind: InputTargetKindV1::Target.code(),
        target_id: id,
        ..Default::default()
    }
}
fn point(p: Point) -> InputTargetV1 {
    InputTargetV1 {
        kind: InputTargetKindV1::Pos.code(),
        x: p.0,
        y: p.1,
        ..Default::default()
    }
}
fn effect(s: &mut StableSim, owner: usize, key: &str, input: &InputTargetV1) {
    s.play_view_effect(&format!("mg_{key}"), owner, input, 0, 0, 0);
}
fn has(s: &StableSim, id: usize, name: &str) -> bool {
    s.get_entity(id).is_some_and(|e| {
        (0..e.buff_count())
            .filter_map(|i| e.buff_at(i))
            .any(|b| b.name() == name)
    })
}
fn host_link(s: &StableSim, host: usize) -> Option<usize> {
    let entity = s.get_entity(host)?;
    (0..entity.buff_count())
        .filter_map(|i| entity.buff_at(i))
        .find_map(|buff| buff.name().strip_prefix(HOST_LINK)?.parse().ok())
}

fn clear_host(s: &mut StableSim, owner: usize, host: usize) {
    // A fresh Possession may start on this host on the expiry tick.
    if host_link(s, host).is_none_or(|current| current == owner) {
        s.entity_remove_buff(host, ATTACHED);
        s.entity_remove_buff(host, CONTROL);
        s.entity_remove_buff(host, &format!("{HOST_LINK}{owner}"));
    }
}

fn audio(s: &mut StableSim, owner: usize, key: &str, input: &InputTargetV1) {
    if !matches!(
        s.sim_origin()
            .and_then(|o| SimOriginKindV1::from_code(o.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    ) {
        return;
    }
    s.play_sfx(&format!("mg_{key}"), owner, input);
}
fn voice(s: &mut StableSim, owner: usize, key: &str) {
    if !matches!(
        s.sim_origin()
            .and_then(|o| SimOriginKindV1::from_code(o.kind)),
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    ) {
        return;
    }
    if key == "basic" && has(s, owner, "mg_breath_lock") {
        return;
    }
    if (0..s.champion_count()).any(|i| has(s, s.champion_id_at(i), "mg_voice_lock")) {
        return;
    }
    if s.play_sfx(&format!("mg_voice_{key}"), owner, &target(owner)) {
        s.add_buff(owner, &BuffV1::timed("mg_voice_lock", 65));
        if key == "basic" {
            s.add_buff(owner, &BuffV1::timed("mg_breath_lock", 240));
        }
    }
}
fn champions<'a>(s: &'a StableSim<'_>) -> impl Iterator<Item = usize> + 'a {
    (0..s.champion_count()).map(|i| s.champion_id_at(i))
}
fn nearest_host_ally(s: &StableSim, host: usize) -> Option<(usize, u64)> {
    let team = s.get_entity(host)?.team();
    champions(s)
        .filter(|&id| {
            id != host
                && s.get_entity(id).is_some_and(|entity| {
                    entity.team() == team && entity.is_alive() && entity.is_targetable()
                })
        })
        .map(|id| (id, s.distance_sq(host, id)))
        .min_by_key(|&(id, distance)| (distance, id))
}

fn cast_reach(range: u64, owner_radius: usize, target_radius: usize) -> u64 {
    // TFM2's action ranges measure the gap between hitboxes.
    range + owner_radius as u64 + target_radius as u64
}

fn special_target_is_eligible(
    s: &StableSim,
    owner: usize,
    team: usize,
    target: usize,
    ult: bool,
) -> bool {
    s.get_entity(target).is_some_and(|e| {
        e.is_champion()
            && e.team() != team
            && e.is_alive()
            && e.is_targetable()
            && s.is_visible(team, target)
            && if ult {
                !has(s, target, ATTACHED)
            } else {
                landing(s, owner, target).is_some()
            }
    })
}

fn choose(s: &StableSim, owner: usize, ult: bool) -> Option<usize> {
    let caster = s.get_entity(owner)?;
    let range = if ult { POSSESSION_RANGE } else { BLINK_RANGE };
    champions(s)
        .filter_map(|id| {
            let e = s.get_entity(id)?;
            let d = s.distance_sq(owner, id);
            let reach = cast_reach(range, caster.radius(), e.radius());
            (d <= reach * reach && special_target_is_eligible(s, owner, caster.team(), id, ult))
                .then_some((id, d, e.stat().attack))
        })
        .max_by_key(|(id, d, ad)| {
            if ult {
                (*ad, u64::MAX - *d, Reverse(*id))
            } else {
                (0, *d, Reverse(*id))
            }
        })
        .map(|v| v.0)
}
type Walls = Vec<Vec<i32>>;
type Layout = (Vec<Point>, Walls);
static MAPS: Mutex<Vec<Layout>> = Mutex::new(Vec::new());
struct Terrain;
impl StableMapCustomizer for Terrain {
    fn customize(&self, _: Option<GameModeKindV1>, doc: &mut StableJsonDoc) {
        let Some(walls) = doc
            .get_json("walls")
            .and_then(|x| serde_json::from_str::<Walls>(&x).ok())
        else {
            return;
        };
        let Some(towers) = doc
            .get_json("towers")
            .and_then(|x| serde_json::from_str::<Vec<serde_json::Value>>(&x).ok())
        else {
            return;
        };
        let mut positions = Vec::new();
        for t in towers {
            if let Some(p) = t["pos"].as_array() {
                for xy in p {
                    if let (Some(x), Some(y)) = (xy[0].as_u64(), xy[1].as_u64()) {
                        positions.push((x, y))
                    }
                }
            }
        }
        positions.sort();
        let mut maps = MAPS.lock().unwrap();
        maps.retain(|(k, _)| k != &positions);
        maps.push((positions, walls));
    }
}
fn landing(s: &StableSim, owner: usize, id: usize) -> Option<Point> {
    landing_from(
        s,
        owner,
        s.get_entity(owner)?.pos(),
        s.get_entity(id)?.pos(),
    )
}
fn landing_from(s: &StableSim, owner: usize, p: Point, t: Point) -> Option<Point> {
    let (dx, dy) = (t.0 as f64 - p.0 as f64, t.1 as f64 - p.1 as f64);
    let len = dx.hypot(dy);
    if len < 1. {
        return None;
    }
    let destinations = [(1., 0.), (0.707, 0.707), (0.707, -0.707)].map(|(cos, sin)| {
        (
            t.0 as f64 + 12000. * (dx * cos - dy * sin) / len,
            t.1 as f64 + 12000. * (dy * cos + dx * sin) / len,
        )
    });
    safe_ground(s, owner, destinations)
}

fn safe_ground(
    s: &StableSim,
    owner: usize,
    destinations: impl IntoIterator<Item = (f64, f64)>,
) -> Option<Point> {
    let caster = s.get_entity(owner)?;
    let team = caster.team();
    let mut towers: Vec<_> = (0..s.tower_count())
        .filter_map(|i| s.get_entity(s.tower_id_at(i)))
        .collect();
    towers.sort_by_key(|e| e.pos());
    let layout: Vec<_> = towers.iter().map(|e| e.pos()).collect();
    let maps = MAPS.lock().unwrap();
    let (_, walls) = maps.iter().find(|(k, _)| k == &layout)?;
    for (x, y) in destinations {
        let rad = caster.radius() as f64;
        let valid = [(0., 0.), (rad, rad), (rad, -rad), (-rad, rad), (-rad, -rad)]
            .iter()
            .all(|(ox, oy)| {
                let xx = x + ox;
                let yy = y + oy;
                xx >= 0.
                    && yy >= 0.
                    && walls
                        .get(yy as usize / 32000)
                        .and_then(|r| r.get(xx as usize / 32000))
                        == Some(&0)
            });
        if valid
            && !towers.iter().any(|e| {
                e.team() != team
                    && e.is_alive()
                    && (x - e.pos().0 as f64).hypot(y - e.pos().1 as f64) < 105000.
            })
        {
            return Some((x as u64, y as u64));
        }
    }
    None
}

fn approach_combat_target(s: &StableSim, owner: usize, input: InputTargetV1) -> Option<Point> {
    if input.kind != InputTargetKindV1::Target.code() {
        return None;
    }
    let caster = s.get_entity(owner)?;
    let enemy = s.get_entity(input.target_id)?;
    let (hp, max_hp) = caster.hp();
    if hp * 5 < max_hp * 2
        || enemy.team() == caster.team()
        || !enemy.is_alive()
        || !enemy.is_targetable()
        || !s.is_visible(caster.team(), enemy.id())
    {
        return None;
    }
    let reach = cast_reach(BASIC_RANGE, caster.radius(), enemy.radius()) as f64;
    let (x, y) = caster.pos();
    let (tx, ty) = enemy.pos();
    let (dx, dy) = (tx as f64 - x as f64, ty as f64 - y as f64);
    let gap = dx.hypot(dy);
    if gap > cast_reach(BLINK_RANGE, caster.radius(), enemy.radius()) as f64 + 12_000. {
        return None;
    }
    let step = (gap - reach + 3_000.).clamp(0., 14_000.);
    // This short fallback uses the same terrain and tower clearance as the blink.
    let distance = step / gap.max(1.);
    let steps = [(1., 0.), (0.707, 0.707), (0.707, -0.707), (0.5, 0.)];
    let destinations = steps.map(|(cos, sin)| {
        (
            x as f64 + distance * (dx * cos - dy * sin),
            y as f64 + distance * (dy * cos + dx * sin),
        )
    });
    safe_ground(s, owner, destinations)
}

fn melee_target_on_approach(s: &StableSim, owner: usize, goal: Point) -> Option<usize> {
    let caster = s.get_entity(owner)?;
    let (hp, max_hp) = caster.hp();
    if !caster.is_targetable() || hp * 5 < max_hp * 2 {
        return None;
    }
    champions(s)
        .filter_map(|id| {
            let enemy = s.get_entity(id)?;
            let distance = s.distance_sq(owner, id);
            let reach = cast_reach(TOUCH_RANGE, caster.radius(), enemy.radius());
            let (x, y) = enemy.pos();
            let goal_gap = (goal.0 as f64 - x as f64).hypot(goal.1 as f64 - y as f64);
            (distance <= reach * reach
                && goal_gap < (distance as f64).sqrt()
                && enemy.team() != caster.team()
                && enemy.is_alive()
                && enemy.is_targetable()
                && s.is_visible(caster.team(), id))
            .then_some((distance, id))
        })
        .min()
        .map(|(_, id)| id)
}

fn melee_input(ctx: &StableAiContext, aim: InputTargetV1) -> Option<InputV1> {
    [InputKindV1::Skill2, InputKindV1::Attack]
        .into_iter()
        .map(|kind| InputV1::action(kind, aim))
        .find(|action| ctx.is_valid_input(action))
}
#[derive(Clone, Copy)]
enum Cast {
    Basic,
    Blink,
    Touch,
    Possess,
}
impl StableEffectType for Cast {
    fn apply(&self, s: &mut StableSim, _: u64, owner: usize, input: InputTargetV1) {
        let Some(a) = s.get_entity(owner) else { return };
        let ap = a.stat().magic_power;
        let from = a.pos();
        let team = a.team();
        let id = match self {
            Self::Blink | Self::Possess => {
                let ult = matches!(self, Self::Possess);
                // Range was checked when the host started the cast. Recheck the
                // committed target's eligibility and safety after windup.
                let committed = (input.kind == InputTargetKindV1::Target.code())
                    .then_some(input.target_id)
                    .filter(|&id| special_target_is_eligible(s, owner, team, id, ult));
                committed.or_else(|| choose(s, owner, ult))
            }
            _ => Some(input.target_id),
        };
        let Some(id) = id else { return };
        let Some(e) = s.get_entity(id) else { return };
        if e.team() == team || !e.is_alive() || !e.is_targetable() {
            return;
        }
        let at = e.pos();
        let (hp, max) = e.hp();
        let champ = e.is_champion();
        let aim = target(id);
        match self {
            Self::Basic => {
                s.deal_damage(owner, id, 0, 24 + ap * 70 / 100, AttackTypeV1::BaseAttack);
                effect(s, owner, "swipe", &aim);
                audio(s, owner, "swipe", &aim);
                voice(s, owner, "basic");
            }
            Self::Blink => {
                let Some(dest) = landing(s, owner, id) else {
                    return;
                };
                if !s.entity_set_pos(owner, dest.0, dest.1) {
                    return;
                }
                effect(s, owner, "depart", &point(from));
                effect(s, owner, "arrive", &point(dest));
                audio(s, owner, "depart", &point(from));
                audio(s, owner, "arrive", &point(dest));
                voice(s, owner, "blink");
                s.deal_damage(owner, id, 0, 60 + ap * 55 / 100, AttackTypeV1::Skill);
                s.apply_cc(
                    id,
                    &CcV1 {
                        kind: CcKindV1::Fear.code(),
                        tick: 60,
                        dx: at.0 as i64 - dest.0 as i64,
                        dy: at.1 as i64 - dest.1 as i64,
                        ..Default::default()
                    },
                );
                if s.get_entity(id).is_some_and(|v| {
                    (0..v.cc_count())
                        .filter_map(|i| v.cc_at(i))
                        .any(|c| c.kind == CcKindV1::Fear.code())
                }) {
                    effect(s, owner, "fear", &aim)
                }
            }
            Self::Touch => {
                let bonus = if champ {
                    max * 3 / 100
                } else {
                    (max * 3 / 100).min(30)
                };
                let raw = 20 + ap * 30 / 100 + bonus;
                let receipt = format!("{TOUCH_PENDING}{id}:{hp}:{raw}");
                if champ {
                    s.add_buff(owner, &BuffV1::timed(&receipt, 4));
                }
                if !s.deal_damage_typed(owner, id, raw, DamageTypeV1::Ap, AttackTypeV1::Skill) {
                    s.entity_remove_buff(owner, &receipt);
                    return;
                }
                effect(s, owner, "touch", &aim);
                audio(s, owner, "touch", &aim);
                voice(s, owner, "touch");
            }
            Self::Possess => {
                if has(s, id, ATTACHED) || !s.entity_banish(owner, owner, 2, "", "") {
                    return;
                }
                s.add_buff(
                    owner,
                    &BuffV1::timed(&format!("mg_r_{id}"), POSSESSION_TICKS),
                );
                s.add_buff(id, &BuffV1::timed(ATTACHED, POSSESSION_TICKS));
                s.add_buff(
                    id,
                    &BuffV1::timed(&format!("{HOST_LINK}{owner}"), POSSESSION_TICKS),
                );
                s.add_buff(id, &BuffV1::timed(CONTROL, CONTROL_TICKS));
                effect(s, owner, "entry", &aim);
                audio(s, owner, "entry", &aim);
                voice(s, owner, "possess");
            }
        }
    }
    fn expected_damage(&self, st: &StatV1) -> (usize, usize) {
        (
            0,
            match self {
                Self::Basic => 24 + st.magic_power * 70 / 100,
                Self::Blink => 60 + st.magic_power * 55 / 100,
                Self::Touch => 50 + st.magic_power * 30 / 100,
                Self::Possess => 0,
            },
        )
    }
    fn expected_cc_time(&self) -> Option<usize> {
        match self {
            Self::Blink => Some(60),
            Self::Possess => Some(CONTROL_TICKS),
            _ => None,
        }
    }
}
#[derive(Clone, Copy)]
enum RideFear {
    Waiting,
    Warning(usize),
    Spent,
}

#[derive(Clone)]
struct Ride {
    owner: usize,
    host: usize,
    start: usize,
    host_lane: Option<u32>,
    next_drain: usize,
    next_pulse: usize,
    strike_spent: bool,
    fear: RideFear,
    departure: Point,
    last_pos: Point,
}

impl Ride {
    fn update(&mut self, s: &mut StableSim, host_pos: Point, now: usize) {
        let owner = self.owner;
        let age = now.saturating_sub(self.start);
        self.last_pos = host_pos;
        let attached = s.entity_set_pos(owner, host_pos.0, host_pos.1);
        s.entity_banish(owner, owner, 2, "", "");

        if now >= self.next_pulse {
            audio(s, owner, "hold", &target(self.host));
            self.next_pulse = now + 30;
        }
        if !attached {
            return;
        }
        if now >= self.next_drain {
            self.next_drain = now + DRAIN_INTERVAL;
            if let Some(host) = s.get_entity(self.host).filter(|host| host.is_targetable()) {
                let damage = (host.hp().1 / 100).max(1);
                s.deal_damage_typed(
                    owner,
                    self.host,
                    damage,
                    DamageTypeV1::Ap,
                    AttackTypeV1::Skill,
                );
            }
        }

        let nearby = nearest_host_ally(s, self.host);
        if !self.strike_spent && age >= STRIKE_WINDUP {
            if let Some((victim, _)) =
                nearby.filter(|(_, distance)| *distance <= STRIKE_RANGE * STRIKE_RANGE)
            {
                let raw = s
                    .get_entity(self.host)
                    .map_or(0, |host| host.stat().attack / 2);
                if raw > 0
                    && s.deal_damage_typed(
                        owner,
                        victim,
                        raw,
                        DamageTypeV1::Ad,
                        AttackTypeV1::Skill,
                    )
                {
                    self.strike_spent = true;
                    effect(s, owner, "spectral_strike", &target(victim));
                    audio(s, owner, "swipe", &target(victim));
                }
            }
        }

        let threatened = nearby.filter(|(_, distance)| *distance <= FEAR_RANGE * FEAR_RANGE);
        match self.fear {
            RideFear::Waiting
                if age >= FEAR_DELAY
                    && age + FEAR_WARNING + 1 < POSSESSION_TICKS
                    && threatened.is_some() =>
            {
                self.fear = RideFear::Warning(now + FEAR_WARNING);
                effect(s, owner, "possession_fear_warning", &target(self.host));
                audio(s, owner, "depart", &target(self.host));
            }
            RideFear::Warning(at) if now >= at => {
                self.fear = RideFear::Spent;
                if let Some((victim, _)) = threatened {
                    let Some(enemy) = s.get_entity(victim) else {
                        return;
                    };
                    let (x, y) = enemy.pos();
                    let dx = x as i64 - host_pos.0 as i64;
                    let dy = y as i64 - host_pos.1 as i64;
                    s.apply_cc(
                        victim,
                        &CcV1 {
                            kind: CcKindV1::Fear.code(),
                            tick: FEAR_TICKS,
                            dx: if dx == 0 && dy == 0 { 1 } else { dx },
                            dy,
                            ..Default::default()
                        },
                    );
                    effect(s, owner, "fear", &target(victim));
                    audio(s, owner, "arrive", &target(victim));
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct HostDeath {
    lane: u32,
    observed: usize,
}

#[derive(Clone, Default)]
struct Passive {
    count: usize,
    cursor: usize,
    ride: Option<Ride>,
    host_death: Option<HostDeath>,
}
impl Passive {
    fn refund_on_host_takedown(
        &mut self,
        s: &mut StableSim,
        player: usize,
        owner: usize,
        team: usize,
        kills: std::ops::Range<usize>,
    ) {
        let Some(death) = self.host_death else { return };
        let now = s.tick();
        if now.saturating_sub(death.observed) > 2 {
            self.host_death = None;
            return;
        }
        let Some(lane) = s
            .get_player(player)
            .and_then(|p| p.lane())
            .map(|lane| lane.code())
        else {
            return;
        };
        let credited = kills.filter_map(|i| s.kill_log_at(i)).any(|entry| {
            let assistants = &entry.assist_positions
                [..(entry.assist_count as usize).min(entry.assist_positions.len())];
            entry.tick.abs_diff(death.observed) <= 1
                && entry.killer_team == team
                && entry.killed_position == death.lane
                && (entry.killer_position == lane || assistants.contains(&lane))
        });
        if !credited {
            return;
        }
        self.host_death = None;
        if let Some(clock) = s
            .get_entity(owner)
            .and_then(|entity| entity.cooldown(SkillSlotV1::Ult))
        {
            let reduction = clock.remaining - clock.remaining.div_ceil(10);
            if reduction > 0 {
                s.entity_reduce_cooldown(owner, SkillSlotV1::Ult, reduction);
            }
        }
    }

    fn stacks(&self, s: &mut StableSim, id: usize) {
        for n in 1..=6 {
            s.entity_remove_buff(id, &format!("mg_stacks_{n}"));
        }
        if self.count > 0 {
            let mut b = BuffV1::named(&format!("mg_stacks_{}", self.count));
            b.magic_power_mult = self.count as i32 * 8;
            b.attack_speed_mult = b.magic_power_mult;
            s.add_buff(id, &b);
        }
    }
}
impl StablePassive for Passive {
    fn clone_box(&self) -> Box<dyn StablePassive> {
        Box::new(self.clone())
    }
    fn on_spawn(&mut self, s: &mut StableSim, _: usize, id: usize) {
        self.cursor = s.kill_log_count();
        self.ride = None;
        self.host_death = None;
        self.stacks(s, id);
    }
    fn on_dead(&mut self, s: &mut StableSim, _: usize) {
        if let Some(ride) = self.ride.take() {
            clear_host(s, ride.owner, ride.host);
            effect(s, ride.owner, "release", &point(ride.last_pos));
        }
        self.cursor = s.kill_log_count();
    }
    fn on_attack(
        &mut self,
        s: &mut StableSim,
        _: usize,
        owner: usize,
        target: usize,
        damage: &mut usize,
    ) {
        let Some((name, victim, hp, raw)) = touch_receipt(s, owner, TOUCH_PENDING) else {
            return;
        };
        if victim != target {
            return;
        }
        let shield = s.get_entity(target).map_or(0, |entity| entity.shield());
        let ceiling = damage.saturating_sub(shield).min(raw);
        s.entity_remove_buff(owner, &name);
        s.add_buff(
            owner,
            &BuffV1::timed(&format!("{TOUCH_RESOLVED}{target}:{hp}:{ceiling}"), 4),
        );
    }
    fn on_update(&mut self, s: &mut StableSim, _: u64, player: usize, id: usize) {
        if let Some((name, target, initial_hp, ceiling)) = touch_receipt(s, id, TOUCH_RESOLVED) {
            let target_hp = s.get_entity(target).map_or(0, |entity| entity.hp().0);
            let loss = initial_hp.saturating_sub(target_hp).min(ceiling);
            let cap = s
                .get_entity(id)
                .filter(|entity| entity.is_alive())
                .map_or(0, |entity| entity.hp().1 * 3 / 100);
            let heal = (loss * 15 / 100).min(cap);
            if heal > 0 {
                s.entity_remove_buff(id, &name);
                s.heal(id, id, heal);
            }
        }

        let Some(a) = s.get_entity(id) else { return };
        if !a.is_alive() {
            return;
        }
        let live = (0..a.buff_count())
            .filter_map(|i| a.buff_at(i))
            .find_map(|b| b.name().strip_prefix("mg_r_")?.parse::<usize>().ok());
        let p = a.pos();
        let now = s.tick();
        let team = a.team();
        let previous = self.cursor;
        let n = s.kill_log_count();
        let old = self.count;
        self.count = (self.count + n.saturating_sub(self.cursor)).min(6);
        self.cursor = n;
        if old != self.count {
            self.stacks(s, id);
            effect(s, id, "gain", &target(id));
            audio(s, id, "gain", &target(id));
        }
        let attachment = live.and_then(|host| {
            let entity = s.get_entity(host)?;
            (entity.is_alive() && has(s, host, ATTACHED) && host_link(s, host) == Some(id))
                .then(|| (host, entity.pos()))
        });
        if let Some((host, host_pos)) = attachment {
            let ride = self.ride.get_or_insert_with(|| Ride {
                owner: id,
                host,
                start: now,
                host_lane: (0..s.player_count())
                    .filter_map(|index| s.player_at(index))
                    .find(|p| p.champion().is_some_and(|champion| champion.id() == host))
                    .and_then(|p| p.lane())
                    .map(|lane| lane.code()),
                next_drain: now,
                next_pulse: now,
                strike_spent: false,
                fear: RideFear::Waiting,
                departure: p,
                last_pos: host_pos,
            });
            ride.update(s, host_pos, now);
        } else if let Some(ride) = self.ride.take() {
            if !s.get_entity(ride.host).is_some_and(|host| host.is_alive()) {
                // Death can become visible a tick before the kill log is updated.
                self.host_death = ride.host_lane.map(|lane| HostDeath {
                    lane,
                    observed: now,
                });
            }
            clear_host(s, id, ride.host);
            s.entity_remove_buff(id, &format!("mg_r_{}", ride.host));
            let host_pos = s
                .get_entity(ride.host)
                .map_or(ride.last_pos, |host| host.pos());
            let dest = landing_from(s, id, ride.departure, host_pos).unwrap_or(ride.departure);
            s.entity_set_pos(id, dest.0, dest.1);
            let peel = if dest.0 < host_pos.0 {
                "peel_left"
            } else {
                "peel_right"
            };
            effect(s, id, "release", &point(host_pos));
            effect(s, id, peel, &point(host_pos));
            audio(s, id, "release", &point(host_pos));
        }
        self.refund_on_host_takedown(s, player, id, team, previous..n);
    }
}
struct Inputs;
impl StablePlayerAi for Inputs {
    fn clone_box(&self) -> Box<dyn StablePlayerAi> {
        Box::new(Self)
    }
    fn id(&self) -> String {
        "original_maiden_inputs".into()
    }
    fn priority(&self) -> i32 {
        20
    }
    fn matches(&self, _: &StableAiInit) -> bool {
        true
    }
    fn think(&mut self, ctx: &mut StableAiContext, base: Option<InputV1>) -> Option<InputV1> {
        let player = ctx.player_id();
        let is_maiden = ctx.champion_name().as_deref() == Some("original_maiden_ghost");
        let s = ctx.sim()?;
        let a = s.get_player(player)?.champion()?;
        let id = a.id();
        let position = a.pos();
        if has(&s, id, CONTROL) {
            let destination = nearest_host_ally(&s, id)
                .and_then(|(ally, _)| s.get_entity(ally).map(|entity| entity.pos()))
                .unwrap_or(position);
            return Some(InputV1::move_to(destination.0, destination.1));
        }

        let input = base?;
        if !is_maiden {
            return Some(input);
        }
        let kind = InputKindV1::from_code(input.kind);
        if kind == Some(InputKindV1::Move) {
            let target_id = melee_target_on_approach(&s, id, (input.x, input.y));
            if let Some(target_id) = target_id {
                // Keep a genuine retreat even if its route passes another opponent.
                if ctx.run_away_without_skill_input() != Some(input) {
                    if let Some(action) = melee_input(ctx, target(target_id)) {
                        return Some(action);
                    }
                }
            }
            return Some(input);
        }
        let Some(kind @ (InputKindV1::Skill | InputKindV1::Ult)) = kind else {
            return Some(input);
        };
        let candidate = choose(&s, id, kind == InputKindV1::Ult)
            .map(|victim| InputV1::action(kind, target(victim)));
        if let Some(cast) = candidate.filter(|action| ctx.is_valid_input(action)) {
            return Some(cast);
        }

        // The host keeps the original input when this hook returns None.
        // Explicitly replace an unsafe cast with a legal action.
        if let Some(action) = melee_input(ctx, input.target) {
            return Some(action);
        }
        let step = ctx
            .sim()
            .and_then(|sim| approach_combat_target(&sim, id, input.target));
        if let Some(step) = step
            .map(|(x, y)| InputV1::move_to(x, y))
            .filter(|step| ctx.is_valid_input(step))
        {
            return Some(step);
        }
        ctx.run_away_without_skill_input()
            .or_else(|| Some(InputV1::move_to(position.0, position.1)))
    }
}
fn init(host: &StableHost) -> StableMod {
    let mut m = StableMod::new(MOD);
    host.log(
        LogLevel::Info,
        concat!("Original TFM2 Heroes ", env!("CARGO_PKG_VERSION")),
    );
    m.set_map_customizer(Terrain);
    m.add_player_input_ai(Inputs);
    for (name, cast) in [
        ("attack", Cast::Basic),
        ("skill", Cast::Blink),
        ("skill2", Cast::Touch),
        ("ult", Cast::Possess),
    ] {
        m.add_native_effect(format!("{MOD}:{name}"), cast);
    }
    m.add_native_passive(format!("{MOD}:resentment"), Passive::default());
    m
}
declare_stable_mod!(init, requires = 13);
