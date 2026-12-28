//! Disposable offline lab. Disable AI actions, stage bodies, issue the same
//! orders as the real game and trace native HP, control and movement.
use super::*;
pub fn tick(s: &mut StableSim) {
    let t = s.tick();
    if !(120..=2230).contains(&t) || s.player_count() != 10 {
        return;
    }
    let Some(o) =
        champions(s).find(|&i| s.get_entity(i).and_then(|e| e.name()).as_deref() == Some(HERO))
    else {
        return;
    };
    let team = s.get_entity(o).unwrap().team();
    let foes: Vec<_> = champions(s)
        .filter(|&i| s.get_entity(i).is_some_and(|e| e.team() != team))
        .collect();
    if foes.len() < 4 {
        return;
    }
    let (a, b, c, d) = (foes[0], foes[1], foes[2], foes[3]);
    if t == 120 {
        for (i, v) in champions(s).collect::<Vec<_>>().into_iter().enumerate() {
            s.entity_set_base_stat(
                v,
                &StatV1 {
                    hp: 30000,
                    attack: 104,
                    magic_power: 90,
                    move_speed: 700,
                    ..Default::default()
                },
            );
            s.add_buff(v, &BuffV1::timed("gm_fixture", 2));
            s.entity_set_hp(v, 28000);
            s.entity_clear_shield(v);
            s.apply_cc(v, &CcV1::of_kind(CcKindV1::Bind, 2110));
            s.apply_cc(v, &CcV1::of_kind(CcKindV1::BlockAttack, 2110));
            s.apply_cc(v, &CcV1::of_kind(CcKindV1::BlockSkill, 2110));
            s.entity_set_pos(v, 220000 + i as u64 * 25000, 760000);
        }
        tr!(s, "fixture {o} {a} {b} {c} {d}");
    }
    if t < 1960 {
        s.entity_set_pos(
            o,
            if (785..990).contains(&t) {
                414000 - ((t - 785) as u64).min(50) * 630
            } else {
                414000
            },
            464000,
        );
    }
    if t < 670 || matches!(t, 670 | 1030 | 1410 | 1500 | 1630 | 1820 | 1910) {
        s.entity_set_pos(
            a,
            if (562..630).contains(&t) {
                542000
            } else {
                476000
            },
            464000,
        );
    }
    if t == 310 {
        s.entity_set_pos(b, 474000, 470000);
        s.entity_add_shield(a, 200, 55);
    }
    if t == 400 {
        s.entity_set_pos(b, 750000, 650000);
    }
    if t == 670 || t == 1030 || t == 1500 || t == 1910 {
        s.entity_set_pos(b, 476000, 505000);
        s.entity_set_pos(c, 507000, 462000);
        s.entity_set_pos(d, 520500, 464000);
    }
    if t == 700 {
        s.add_buff(
            c,
            &BuffV1 {
                cc_immune: true,
                ..BuffV1::timed("gm_fixture_guard", 360)
            },
        );
    }
    if t == 858 {
        s.entity_remove_buff(b, MARK);
    }
    if (1125..1290).contains(&t) {
        s.entity_set_pos(a, 540000, 464000);
    }
    if t == 1298 {
        s.entity_set_pos(a, 476000, 464000);
        s.entity_set_pos(b, 540000, 464000);
        s.entity_set_pos(d, 479000, 462000);
    }
    if t == 1400 {
        s.entity_clear_cc(o);
    }
    if t == 1418 || t == 1510 || t == 1640 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 40));
    }
    if t == 1710 {
        s.entity_set_pos(a, 354000, 464000);
    }
    let k = match t {
        180 | 260 => 0,
        320 | 1631 | 1740 => 1,
        444 | 548 | 1411 | 1850 => 2,
        730 | 1100 | 1501 | 1920 => 3,
        _ => 9,
    };
    if k != 9 {
        let mut cc = CcV1::of_kind(CcKindV1::Animation, [23, 25, 33, 22][k]);
        cc.set_name(["attack", "skill", "skill2", "ult"][k]);
        s.apply_cc(o, &cc);
        Spell(k).apply(s, 0, o, target(a));
    }
    if t == 1970 {
        s.deal_damage_typed(a, o, 999999, DamageTypeV1::Ad, AttackTypeV1::Skill);
    }
    if t % 5 == 0 || matches!(t, 808 | 868 | 928 | 1178 | 1238 | 1298 | 1998 | 2058 | 2118) {
        for v in [a, b, c, d] {
            if let Some(e) = s.get_entity(v) {
                tr!(
                    s,
                    "watch {v} {} {} {} {} {} {} {} {} {}",
                    e.pos().0,
                    e.pos().1,
                    e.hp().0,
                    e.shield(),
                    has(s, v, MARK),
                    cc(&e, CcKindV1::Stun),
                    cc_immune(&e),
                    e.stat().move_speed,
                    markers(s, v, MARK).len()
                )
            }
        }
    }
}
