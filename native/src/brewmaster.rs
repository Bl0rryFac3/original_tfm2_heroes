//! Brewmaster uses stock TFM2 orders. The simulation owns every timer.
use super::{champions, has, point, target, MOD};
use mod_api_stable::*;

pub(super) const GUARD: &str = "bm_guard";
const BEER: &str = "bm_beer";
const TOAST: &str = "bm_toast";
const EXPOSED: &str = "bm_exposed";
const RADIUS: u64 = 60_000;

#[cfg(feature = "brew-trace")]
static LOG_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());
macro_rules! audit {
 ($s:expr,$($arg:tt)*) => {
 #[cfg(feature="brew-trace")]
 {
 use std::io::Write;

 let _lock=LOG_MUTEX.lock();
 if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open("brew.log"){
 let _=writeln!(f,"{} {} {} {} {}",$s.sim_origin().map_or(0,|o|o.kind),$s.seed(),$s.tick(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis(),format_args!($($arg)*));}
 }
 };
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cast {
    Swing,
    Beer,
    Meal,
    Cheers,
}

pub fn register(m: &mut StableMod) {
    for (name, cast) in [
        ("bm_swing", Cast::Swing),
        ("bm_serve", Cast::Beer),
        ("bm_bbq", Cast::Meal),
        ("bm_cheers", Cast::Cheers),
    ] {
        m.add_native_effect(format!("{MOD}:{name}"), cast);
    }
}
fn refresh(s: &mut StableSim, id: usize, b: BuffV1) {
    s.entity_remove_buff(id, b.name());
    s.add_buff(id, &b);
}
fn sound_enabled(kind: Option<SimOriginKindV1>) -> bool {
    matches!(
        kind,
        Some(
            SimOriginKindV1::ClientMatchView
                | SimOriginKindV1::ClientSpectate
                | SimOriginKindV1::ClientReplay
        )
    )
}
fn fx(s: &mut StableSim, owner: usize, key: &str, at: InputTargetV1) {
    s.play_view_effect(key, owner, &at, 0, 0, 0);
}
impl Cast {
    fn heal(self, ap: usize) -> usize {
        match self {
            Self::Beer => 90 + ap * 55 / 100,
            Self::Meal => 110 + ap * 65 / 100,
            _ => 0,
        }
    }
    fn common(self) -> Option<BuffV1> {
        match self {
            Self::Beer => Some(BuffV1 {
                attack_speed_mult: 25,
                ..BuffV1::timed(BEER, 180)
            }),
            Self::Meal => Some(BuffV1 {
                cc_immune: true,
                ..BuffV1::timed(GUARD, 75)
            }),
            Self::Cheers => Some(BuffV1 {
                attack_speed_mult: 15,
                ..BuffV1::timed(TOAST, 240)
            }),
            Self::Swing => None,
        }
    }
    fn sound(self, s: &mut StableSim, owner: usize, v: usize) {
        if !sound_enabled(
            s.sim_origin()
                .and_then(|o| SimOriginKindV1::from_code(o.kind)),
        ) {
            return;
        }
        let (key, line) = match self {
            Self::Swing => ("bm_mug", "bm_voice_swing"),
            Self::Beer => ("bm_pour", "bm_voice_beer"),
            Self::Meal => ("bm_grill", "bm_voice_meal"),
            Self::Cheers => ("bm_clink", "bm_voice_cheers"),
        };
        let lock = format!("{key}_lock");
        if has(s, owner, &lock) {
            return;
        }
        if s.play_sfx(key, owner, &target(v)) {
            s.add_buff(owner, &BuffV1::timed(&lock, 15));
            audit!(s, "sound {owner} {key}");
        }
        if has(s, owner, "bm_actor")
            || (self == Self::Swing && has(s, owner, "bm_basic"))
            || champions(s).any(|i| {
                has(s, i, "mg_voice_lock")
                    || has(s, i, "mt_voice_lock")
                    || has(s, i, "bm_voice_lock") || has(s, i, "ac_voice_lock") || has(s, i, "se_voice_lock") || has(s, i, "bk_voice_lock") || has(s, i, "lb_voice_lock") || has(s, i, "am_voice_lock") || has(s, i, "xe_voice_lock")
            })
        {
            return;
        }
        if s.play_sfx(line, owner, &target(owner)) {
            s.add_buff(owner, &BuffV1::timed("bm_voice_lock", 90));
            s.add_buff(owner, &BuffV1::timed("bm_actor", 300));
            if self == Self::Swing {
                s.add_buff(owner, &BuffV1::timed("bm_basic", 600));
            }
            audit!(s, "voice {owner} {line}");
        }
    }
}
fn eligible(
    is_champ: bool,
    live: bool,
    targetable: bool,
    same_team: bool,
    is_self: bool,
    distance: (u64, u64),
    cast: Cast,
) -> bool {
    let (d2, radii) = distance;
    if !is_champ || !live || !targetable {
        return false;
    }
    match cast {
        Cast::Cheers => d2 <= RADIUS * RADIUS,
        Cast::Beer | Cast::Meal => {
            same_team
                && !is_self
                && d2 <= (radii + if cast == Cast::Beer { 65_000 } else { RADIUS }).pow(2)
        }
        _ => false,
    }
}
impl StableEffectType for Cast {
    fn expected_damage(&self, a: &StatV1) -> (usize, usize) {
        if *self == Self::Swing {
            (a.attack, 0)
        } else {
            (0, 0)
        }
    }
    fn expected_heal(&self, a: &StatV1) -> usize {
        self.heal(a.magic_power)
    }
    fn expected_buff(&self, _: &StatV1) -> Option<BuffV1> {
        self.common()
    }
    fn apply(&self, s: &mut StableSim, _: u64, owner: usize, aim: InputTargetV1) {
        let Some(a) = s.get_entity(owner) else { return };
        if !a.is_alive() {
            return;
        }
        let team = a.team();
        let origin = a.pos();
        let st = a.stat();
        audit!(
            s,
            "cast {:?} {owner} {} team={team} lv={} ap={} cd={:?} pos={origin:?}",
            self,
            aim.target_id,
            a.level(),
            st.magic_power,
            a.cooldown(match self {
                Self::Swing => SkillSlotV1::Attack,
                Self::Beer => SkillSlotV1::Skill,
                Self::Meal => SkillSlotV1::Skill2,
                Self::Cheers => SkillSlotV1::Ult,
            })
            .map(|c| (c.remaining, c.cooltime))
        );
        if *self == Self::Cheers {
            let mut ids: Vec<_> = champions(s)
                .chain(std::iter::once(owner))
                .filter_map(|i| {
                    let e = s.get_entity(i)?;
                    let same = e.team() == team;
                    eligible(
                        e.is_champion(),
                        e.is_alive(),
                        e.is_targetable(),
                        same,
                        i == owner,
                        (s.distance_sq(owner, i), 0),
                        *self,
                    )
                    .then_some((i, !same))
                })
                .collect();
            ids.sort_unstable();
            ids.dedup();
            fx(s, owner, "bm_flash", target(owner));
            fx(s, owner, "bm_foam", point(origin));
            self.sound(s, owner, owner);
            for (id, enemy) in ids {
                refresh(s, id, self.common().unwrap());
                if enemy {
                    refresh(
                        s,
                        id,
                        BuffV1 {
                            defence: -12,
                            magic_resistance: -12,
                            ..BuffV1::timed(EXPOSED, 240)
                        },
                    );
                }
                audit!(
                    s,
                    "toast {owner} {id} enemy={enemy} d2={} stats={:?}",
                    s.distance_sq(owner, id),
                    sample(s, id)
                );
            }
            return;
        }
        if aim.kind != InputTargetKindV1::Target.code() {
            return;
        }
        let id = aim.target_id;
        let Some(v) = s.get_entity(id) else { return };
        if *self == Self::Swing {
            if v.team() == team || !v.is_alive() || !v.is_targetable() {
                return;
            }
            if s.deal_damage_typed(
                owner,
                id,
                st.attack,
                DamageTypeV1::Ad,
                AttackTypeV1::BaseAttack,
            ) {
                fx(s, owner, "bm_hit", aim);
                self.sound(s, owner, id);
                audit!(s, "hit {owner} {id} raw={}", st.attack);
            }
            return;
        }
        // TFM2 checks targeted cast range between the edges of the two
        // hitboxes. Keep the same target and recheck reach at handoff.
        let d = s.distance_sq(owner, id);
        if !eligible(
            v.is_champion(),
            v.is_alive(),
            v.is_targetable(),
            v.team() == team,
            id == owner,
            (d, a.radius() as u64 + v.radius() as u64),
            *self,
        ) {
            audit!(s, "skip {:?} {owner} {id} d2={d}", self);
            return;
        }
        let left = v.pos().0 < origin.0;
        let hp = self.heal(st.magic_power);
        audit!(
            s,
            "before {:?} {owner} {id} heal={hp} d2={d} left={left} stats={:?}",
            self,
            sample(s, id)
        );
        s.heal(owner, id, hp);
        refresh(s, id, self.common().unwrap());
        match self {
            Self::Beer => fx(
                s,
                owner,
                if left { "bm_arc_left" } else { "bm_arc" },
                target(owner),
            ),
            Self::Meal => fx(
                s,
                owner,
                if left { "bm_plate_left" } else { "bm_plate" },
                aim,
            ),
            _ => {}
        }
        fx(s, owner, "bm_heal", aim);
        self.sound(s, owner, id);
        audit!(s, "after {:?} {owner} {id} stats={:?}", self, sample(s, id));
    }
}
#[cfg(feature = "brew-trace")]
fn sample(
    s: &StableSim,
    id: usize,
) -> Option<(usize, usize, usize, usize, usize, usize, Vec<String>)> {
    let e = s.get_entity(id)?;
    Some((
        e.hp().0,
        e.hp().1,
        e.attack_speed_mult(),
        e.attack_interval(),
        e.stat().defence,
        e.stat().magic_resistance,
        (0..e.buff_count())
            .filter_map(|i| e.buff_at(i))
            .filter(|b| [BEER, TOAST, GUARD, EXPOSED].contains(&b.name()))
            .map(|b| format!("{}:{}:{}", b.name(), b.duration_tick, b.attack_speed_mult))
            .collect(),
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratios() {
        for (ap, beer, meal) in [
            (30, 106, 129),
            (60, 123, 149),
            (90, 139, 168),
            (195, 197, 236),
        ] {
            assert_eq!(Cast::Beer.heal(ap), beer);
            assert_eq!(Cast::Meal.heal(ap), meal);
        }
    }
    #[test]
    fn eligibility() {
        for (k, r) in [
            (Cast::Meal, 60000u64),
            (Cast::Beer, 65000),
            (Cast::Cheers, 60000),
        ] {
            let ok = |ally, me, range| eligible(true, true, true, ally, me, (range, 0), k);
            assert!(ok(true, false, r * r));
            assert_eq!(
                eligible(
                    true,
                    true,
                    true,
                    true,
                    false,
                    ((r + 16000).pow(2), 16000),
                    k
                ),
                k != Cast::Cheers
            );
            assert!(!ok(true, false, r * r + 1));
            assert_eq!(ok(false, false, 1), k == Cast::Cheers);
            assert_eq!(ok(true, true, 0), k == Cast::Cheers);
            for (champ, live, targetable) in [
                (false, true, true),
                (true, false, true),
                (true, true, false),
            ] {
                assert!(!eligible(champ, live, targetable, true, false, (1, 0), k));
            }
        }
    }
    #[test]
    fn speed() {
        let a = Cast::Beer.common().unwrap();
        let b = Cast::Cheers.common().unwrap();
        assert_ne!(a.name(), b.name());
        assert_eq!(a.attack_speed_mult + b.attack_speed_mult, 40);
        assert_eq!((a.duration_tick, b.duration_tick), (180, 240));
        let bbq = Cast::Meal.common().unwrap();
        assert!(bbq.cc_immune);
        assert_eq!(bbq.duration_tick, 75);
    }
    #[test]
    fn origins() {
        assert!(!sound_enabled(None));
        for i in 0..7 {
            assert_eq!(
                sound_enabled(SimOriginKindV1::from_code(i)),
                matches!(i, 2..=4)
            );
        }
    }
}
