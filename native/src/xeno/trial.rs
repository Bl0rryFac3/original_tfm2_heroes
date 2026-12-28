//! Disposable control scene. Never enable this feature in a distribution.
use super::*;
pub(super) fn tick(h: &mut Host, s: &mut StableSim, o: usize) {
    let t = s.tick();
    if !(120..=3400).contains(&t) {
        return;
    }
    let team = s.get_entity(o).unwrap().team();
    let foes: Vec<_> = champions(s)
        .filter(|&v| s.get_entity(v).is_some_and(|a| a.team() != team))
        .collect();
    if foes.len() < 4 {
        return;
    }
    let (a, b, c, d) = (foes[0], foes[1], foes[2], foes[3]);
    if t == 120 {
        for (i, id) in champions(s).collect::<Vec<_>>().into_iter().enumerate() {
            s.entity_clear_cc(id);
            for k in [CcKindV1::BlockAttack, CcKindV1::BlockSkill] {
                s.apply_cc(id, &CcV1::of_kind(k, 3500));
            }
            s.entity_set_base_stat(
                id,
                &StatV1 {
                    hp: 60000,
                    attack: 180,
                    defence: 20,
                    magic_resistance: 30,
                    move_speed: 140,
                    ..Default::default()
                },
            );
            s.add_buff(id, &BuffV1::timed("xe_fixture", 3500));
            s.entity_set_hp(id, 50000);
            s.entity_clear_shield(id);
            s.entity_set_pos(id, 232000 + i as u64 * 24000, 720000);
        }
    }
    let v = match t {
        0..=640 => 0,
        641..=1000 => 3,
        1001..=1170 => bio(5, 15, 0),
        1171..=1999 => bio(5, 15, 1),
        _ => 9,
    };
    if h.progress != v {
        tr!(s, "control {t} {v}");
        h.progress = v;
        fx(s, o, "seal", target(o));
    }
    let left = (641..=1550).contains(&t) || t > 2400;
    let dir = if left { -1i64 } else { 1 };
    let x = 420000;
    let y = 464000;
    let gap = if (755..=880).contains(&t) || (1670..=1745).contains(&t) {
        54000
    } else {
        20500
    };
    let mark = if (2130..=2330).contains(&t) {
        69000
    } else {
        gap
    };
    if !(756..=791).contains(&t) && !(1671..=1708).contains(&t) {
        // Controlled facing and stop checks, leaving targets in place.
        let mut offset = 0;
        for start in [146, 525, 950, 1047, 1711, 2010, 2710] {
            let dt = t.saturating_sub(start);
            if (1..=88).contains(&dt) {
                offset = dir * 900 * (44i64 - (dt as i64 - 44).abs());
            }
        }
        s.entity_set_pos(o, (x as i64 - offset) as u64, y);
    }
    for (id, dx, dy) in [
        (a, mark, 0),
        (b, gap + 8000, 18000),
        (c, mark + 10000, -17500),
        (d, mark + 21500, 7000),
    ] {
        s.entity_set_pos(id, (x as i64 + dir * dx) as u64, (y as i64 + dy) as u64);
    }
    if t == 137 {
        s.entity_add_shield(a, 50, 90);
    }
    if t == 643 {
        s.entity_add_shield(a, 1000, 48);
    }
    if t == 1670 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Bind, 50));
    }
    for (k, list) in [
        (
            0,
            &[
                261, 320, 387, 471, 650, 685, 724, 1140, 1210, 1300, 1580, 1620, 1860, 2300, 2340,
                2390, 2630, 2680,
            ][..],
        ),
        (1, &[140, 495, 816, 1248, 1778, 2100, 2500]),
        (2, &[240, 755, 921, 1350, 1670, 1940, 2180, 2545]),
        (3, &[357, 1020, 1460, 2420, 2980]),
    ] {
        if list.contains(&t) {
            Order(k).apply(s, 0, o, target(if t == 2180 { b } else { a }));
        }
    }
    if t % 15 == 0 {
        let b = s.get_entity(a).unwrap();
        tr!(
            s,
            "lab {o} {} {} {} {} {} {} {}",
            h.progress,
            h.tier(),
            b.hp().0,
            b.shield(),
            has(s, a, "xe_slow30"),
            has(s, a, "xe_slow40"),
            s.get_entity(o).unwrap().attack_interval()
        )
    }
    if t == 3130 {
        s.deal_damage_typed(a, o, 999999, DamageTypeV1::Ad, AttackTypeV1::Skill);
    }
}
