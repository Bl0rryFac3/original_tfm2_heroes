//! Offline verification only. This feature deliberately stages a lane.
use super::*;
fn pose(s: &mut StableSim, o: usize, name: &str, len: u64) {
    let mut cc = CcV1::of_kind(CcKindV1::Animation, len);
    cc.set_name(name);
    s.apply_cc(o, &cc);
}
pub(super) fn tick(s: &mut StableSim) {
    let t = s.tick();
    if !(120..=1980).contains(&t)
        || s.player_count() != 10
        || s.sim_origin().is_none_or(|x| x.kind == 0)
    {
        return;
    }
    let Some(o) =
        champions(s).find(|&id| s.get_entity(id).and_then(|a| a.name()).as_deref() == Some(HERO))
    else {
        return;
    };
    let team = s.get_entity(o).unwrap().team();
    let foes: Vec<_> = champions(s)
        .filter(|&id| s.get_entity(id).is_some_and(|e| e.team() != team))
        .collect();
    if foes.len() < 3 {
        return;
    }
    let (a, b, c) = (foes[0], foes[1], foes[2]);
    if t == 120 {
        for (i, id) in champions(s).collect::<Vec<_>>().into_iter().enumerate() {
            s.entity_set_base_stat(
                id,
                &StatV1 {
                    hp: 20000,
                    attack: 80,
                    magic_power: 100,
                    magic_resistance: if id == b { 43 } else { 60 },
                    move_speed: 1,
                    ..Default::default()
                },
            );
            s.add_buff(id, &BuffV1::timed("am_fixture", 2));
            s.entity_set_hp(id, 18000);
            s.entity_clear_shield(id);
            s.apply_cc(id, &CcV1::of_kind(CcKindV1::BlockAttack, 1840));
            if id != o {
                s.apply_cc(id, &CcV1::of_kind(CcKindV1::BlockSkill, 1840))
            }
            s.entity_set_pos(id, 220000 + i as u64 * 22000, 720000);
        }
        tr!(s, "trial {o} {a} {b} {c}");
    }
    if t < 1930 {
        if t < 930 || t > 1110 {
            s.entity_set_pos(o, 414000, 464000);
        } else {
            s.entity_set_pos(o, 414000 + (t - 930).min(90) as u64 * 280, 464000);
        }
        s.entity_set_pos(
            a,
            if (1460..=1530).contains(&t) {
                710000
            } else {
                478000
            },
            464000,
        );
    }
    if matches!(
        t,
        180 | 320 | 920 | 944 | 1036 | 1170 | 1380 | 1590 | 1730 | 1850
    ) {
        let k = match t {
            180 => Basic,
            320 | 944 | 1170 => Q,
            920 | 1380 | 1730 => R,
            _ => W,
        };
        let (name, len) = match k {
            Basic => ("attack", 14),
            Q => ("skill", 82),
            W => ("skill2", 12),
            _ => ("ult", 12),
        };
        if t == 1590 {
            s.add_buff(
                a,
                &BuffV1 {
                    cc_immune: true,
                    ..BuffV1::timed("am_fixture_guard", 30)
                },
            );
        }
        if t == 320 {
            s.entity_add_shield(a, 200, 42);
        }
        pose(s, o, name, len);
        k.apply(s, 0, o, target(a));
    }
    if t == 1200 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 45));
    }
    if t == 1260 {
        contact(s, o, a, Pearl);
        contact(s, o, a, Star);
    }
    if t == 1430 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 80));
    }
    if t == 1610 {
        for k in MR {
            s.entity_remove_buff(a, k);
        }
    }
    if t == 1862 {
        s.entity_clear_cc(a);
    }
    if t == 1770 {
        s.entity_set_pos(b, 458000, 482000);
        s.entity_set_pos(a, 710000, 464000);
    }
    if (1771..=1830).contains(&t) {
        s.entity_set_pos(a, 710000, 464000);
    }
    if let Some(e) = s.get_entity(a) {
        tr!(
            s,
            "watch {a} {} {} {} {} {} {} {}",
            e.hp().0,
            e.shield(),
            e.stat().magic_resistance,
            roots(&e),
            has(s, a, "am_rings"),
            has(s, o, "am_orb"),
            s.get_entity(o).unwrap().stat().magic_power
        )
    }
}
