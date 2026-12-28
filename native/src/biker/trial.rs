//! Disposable, isolated match fixture. Never compiled in a player DLL.
use super::*;
pub(super) fn tick(h: &mut Biker, s: &mut StableSim, o: usize) {
    let t = s.tick();
    if !(120..=1960).contains(&t) {
        return;
    }
    let team = s.get_entity(o).unwrap().team();
    let foes: Vec<_> = champions(s)
        .filter(|&v| s.get_entity(v).is_some_and(|a| a.team() != team))
        .collect();
    if foes.len() < 2 {
        return;
    }
    let a = foes[0];
    let b = foes[1];
    if t == 120 {
        s.add_buff(
            o,
            &BuffV1 {
                attack_speed_mult: 25,
                skill_cooldown_mult: -20,
                crit_chance: 100,
                vamp: 30,
                ..BuffV1::timed("bi_fixture_items", 70)
            },
        );
    }
    if t == 195 {
        s.add_buff(
            o,
            &BuffV1 {
                attack_speed_mult: -25,
                ..BuffV1::timed("bi_fixture_as", 70)
            },
        );
    }
    if (120..275).contains(&t) && t % 5 == 0 {
        let e = s.get_entity(o).unwrap();
        tr!(
            s,
            "modifier {} {} {} {} {}",
            e.attack_interval(),
            e.attack_speed_mult(),
            e.stat().crit_chance,
            e.hp().0,
            e.stat().attack
        );
    }
    if t == 120 {
        for (i, id) in champions(s).collect::<Vec<_>>().into_iter().enumerate() {
            s.entity_clear_cc(id);
            for k in [CcKindV1::BlockAttack, CcKindV1::BlockSkill] {
                s.apply_cc(id, &CcV1::of_kind(k, 2100));
            }
            s.entity_set_base_stat(
                id,
                &StatV1 {
                    hp: if id == a { 26000 } else { 60000 },
                    attack: 180,
                    defence: 20,
                    magic_resistance: 30,
                    move_speed: 100,
                    ..Default::default()
                },
            );
            s.add_buff(id, &BuffV1::timed("bi_fixture", 2100));
            s.entity_set_hp(
                id,
                if id == a {
                    24000
                } else if id == b {
                    8500
                } else {
                    49000
                },
            );
            s.entity_clear_shield(id);
            s.entity_set_pos(id, 232000 + i as u64 * 24000, 720000);
        }
    }
    let (k, dt, dx, dy) = match t {
        120..=209 => (0, t - 120, 33000, 0),
        210..=279 => (0, t - 210, 33000, 0),
        280..=369 => (1, t - 280, 72000, 0),
        370..=459 => (2, t - 370, -28000, 13000),
        460..=745 => (3, t - 460, 0, 46000),
        746..=830 => (2, t - 746, 35000, -12000),
        831..=1110 => (3, t - 831, 38000, -22000),
        1111..=1190 => (0, t - 1111, -30000, 0),
        1191..=1250 => (1, t - 1191, -65000, 0),
        1251..=1320 => (1, t - 1251, 60000, 0),
        1321..=1410 => (1, t - 1321, 68000, 0),
        1411..=1650 => (3, t - 1411, 15000, 0),
        1651..=1740 => (3, t - 1651, -47821, 0),
        _ => (3, t - 1741, 36000, 0),
    };
    let (x, y) = (450000i64, 461000i64);
    if dt <= 20 {
        h.heat = match t {
            120..=209 => 0,
            210..=279 | 1111..=1190 => 100,
            280..=369 => 39,
            370..=459 => 60,
            _ => 95,
        };
        h.clock = 0;
        s.entity_set_pos(o, (x - dx) as u64, (y - dy) as u64);
        for (j, &v) in foes.iter().enumerate().skip(1) {
            s.entity_set_pos(v, 250000 + j as u64 * 25000, 720000);
        }
    }
    if dt < 21 || dt < 70 && k != 3 || t >= 460 && t < 520 {
        s.entity_set_pos(a, x as u64, y as u64);
    }
    if dt <= 20 && ((280..=369).contains(&t) || (746..=1110).contains(&t)) {
        s.entity_set_pos(b, (x - 25000) as u64, (y - 14000) as u64);
        if t == 766 {
            s.entity_set_pos(b, 439000, 465000);
        }
        if t >= 831 {
            for (j, v) in foes.iter().enumerate().skip(2) {
                s.entity_set_pos(
                    *v,
                    (x + if j == 2 { 29000 } else { 0 }) as u64,
                    (y + if j == 2 {
                        -4000
                    } else if j == 3 {
                        -28000
                    } else {
                        29000
                    }) as u64,
                );
            }
        }
    }
    if matches!(t, 228 | 1129) {
        s.entity_add_shield(a, 1000, 32);
    }
    if (1111..=1126).contains(&t) {
        h.heat = 99;
    }
    if t == 1160 {
        Order(0).apply(s, 0, o, target(a));
    }
    if t == 1165 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 10));
    }
    if t == 1140 {
        s.entity_set_pos(a, 590000, 460000);
    }
    if t == 1198 {
        s.entity_clear_shield(o);
    }
    if t == 1200 {
        s.entity_add_shield(o, 1300, 40);
    }
    if t == 1340 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Bind, 42));
    }
    if (605..=649).contains(&t) {
        s.entity_set_pos(a, 515000, 461000);
    }
    if (650..=713).contains(&t) {
        s.entity_set_pos(a, 450000, 447000);
    }
    if t == 1430 {
        s.add_buff(
            a,
            &BuffV1 {
                cc_immune: true,
                ..BuffV1::timed("bi_fixture_immune", 80)
            },
        );
    }
    if t == 1707 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 21));
    }
    if t == 1800 {
        s.deal_damage_typed(a, o, 300000, DamageTypeV1::Ad, AttackTypeV1::Skill);
    }
    if t == 1369 {
        Order(1).apply(s, 0, o, target(a));
    }
    if t == 1258 {
        s.entity_clear_shield(o);
    }
    if t == 1283 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 18));
    }
    if t == 1499 {
        s.entity_set_pos(o, 427000, 441000);
        s.entity_set_pos(a, 451000, 441000);
        Order(1).apply(s, 0, o, target(a));
    }
    if (1500..=1530).contains(&t) {
        s.entity_set_pos(a, 453000, 441000 + (t as u64 - 1499) * 2800);
    }
    if t == 1555 {
        s.entity_set_pos(o, 403000, 449000);
        s.entity_set_pos(a, 368000, 449000);
        Order(2).apply(s, 0, o, target(a));
    }
    if t == 1599 {
        s.entity_set_pos(o, 403000, 449000);
        s.entity_set_pos(a, 368000, 449000);
        Order(1).apply(s, 0, o, target(a));
    }
    if dt == 20 {
        Order(k).apply(s, 0, o, target(if t == 300 { b } else { a }));
    }
    if dt % 10 == 0 || dt == 29 || dt == 31 {
        let f = s.get_entity(o).unwrap();
        let e = s.get_entity(a).unwrap();
        tr!(
            s,
            "probe {k} {dt} {} {:?} {} {:?} {:?} {} {} {}",
            h.heat,
            f.pos(),
            f.shield(),
            e.pos(),
            e.hp(),
            e.shield(),
            h.trail.len(),
            e.cc_count()
        );
    }
}
