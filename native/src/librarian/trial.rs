//! Offline staged test, mutually excluded from the player DLL by package.py.
use super::*;
fn show(s: &mut StableSim, o: usize, name: &str, d: u64) {
    let mut k = CcV1::of_kind(CcKindV1::Animation, d);
    k.set_name(name);
    s.apply_cc(o, &k);
}
pub(super) fn tick(s: &mut StableSim) {
    let t = s.tick();
    if s.sim_origin().is_none_or(|z| z.kind == 0)
        || !(100..=3100).contains(&t)
        || s.player_count() != 10
    {
        return;
    }
    let Some(o) =
        champions(s).find(|&i| s.get_entity(i).and_then(|e| e.name()).as_deref() == Some(HERO))
    else {
        return;
    };
    let team = s.get_entity(o).unwrap().team();
    let f: Vec<_> = champions(s)
        .filter(|&i| s.get_entity(i).is_some_and(|e| e.team() != team))
        .collect();
    if f.len() < 3 {
        return;
    }
    let (a, b, c) = (f[0], f[1], f[2]);
    if matches!(t, 100 | 180) {
        for (j, i) in champions(s).collect::<Vec<_>>().into_iter().enumerate() {
            let (x, y) = if i == o {
                (430000, 464000)
            } else if i == a {
                (464000, 464000)
            } else {
                (260000 + 27000 * j as u64, 710000)
            };
            s.entity_set_pos(i, x, y);
            s.entity_set_base_stat(
                i,
                &StatV1 {
                    attack: 164,
                    magic_power: 78,
                    hp: 8000,
                    move_speed: 1,
                    ..Default::default()
                },
            );
            s.add_buff(i, &BuffV1::timed("lb_fixture", 2));
            s.entity_set_hp(i, 8000);
            if t == 100 {
                for k in [CcKindV1::BlockAttack, CcKindV1::BlockSkill] {
                    s.apply_cc(i, &CcV1::of_kind(k, 2990));
                }
            }
        }
        tr!(
            s,
            "setup {o} {a} {b} {c} {:?}",
            SPAWNS.lock().ok().as_deref()
        );
    }
    if t == 682 || t == 912 {
        s.add_buff(
            o,
            &BuffV1 {
                magic_power: 50,
                ..BuffV1::timed("lb_trial_ap", 25)
            },
        );
        s.entity_set_base_stat(
            o,
            &StatV1 {
                attack: 149,
                magic_power: 28,
                hp: 8000,
                move_speed: 1,
                ..Default::default()
            },
        );
        s.add_buff(o, &BuffV1::timed("lb_fixture", 2));
    }
    if t == 709 || t == 939 {
        tr!(
            s,
            "snapshot_check {}",
            s.get_entity(o).unwrap().stat().magic_power
        );
    }
    if t == 1260 {
        s.entity_set_base_stat(
            o,
            &StatV1 {
                attack: 149,
                magic_power: 78,
                hp: 8000,
                move_speed: 1,
                ..Default::default()
            },
        );
        s.add_buff(o, &BuffV1::timed("lb_fixture", 2));
    }
    if t == 192 {
        show(s, o, "shush", 54);
    }
    if t == 266 {
        show(s, o, "attack", 20);
    }
    if t == 274 {
        Cast::Swipe.apply(s, 0, o, target(a));
    }
    if t == 488 {
        show(s, o, "skill", 24);
    }
    if t == 500 {
        Cast::Slam.apply(s, 0, o, target(a));
    }
    if matches!(t, 687 | 1546 | 2110 | 2220 | 2520) {
        s.entity_set_pos(o, 430000, 336000);
        s.entity_set_pos(a, 472000, 336000);
        s.entity_set_pos(b, 522000, 367000);
        s.entity_set_pos(c, 542000, 297000);
        show(s, o, "skill2", 30);
    }
    if matches!(t, 703 | 1562 | 2126 | 2236 | 2536) {
        Cast::Shelf.apply(s, 0, o, target(a));
    }
    if t == 727 {
        s.entity_set_pos(a, 480000, 336000);
    }
    if t == 754 {
        s.entity_set_pos(b, 494000, 344000);
    }
    if t == 770 {
        s.entity_set_pos(c, 524000, 305000);
        s.add_buff(
            c,
            &BuffV1 {
                cc_immune: true,
                ..BuffV1::timed("lb_fixture_guard", 25)
            },
        );
    }
    if t == 786 {
        s.entity_set_pos(b, 503000, 355000);
    }
    if t == 790 {
        s.entity_set_pos(a, 460000, 336000);
    }
    if t == 807 {
        s.entity_set_pos(a, 464000, 336000);
    }
    if matches!(t, 769 | 816 | 2475 | 2570 | 2576 | 2581) {
        let sh = ids(s)
            .into_iter()
            .find(|&i| s.get_entity(i).and_then(|e| e.name()).as_deref() == Some(SHELF));
        if let Some(id) = sh {
            let e = s.get_entity(id).unwrap();
            let n = match t {
                769 => 80,
                2570 => e.hp().0 - 1,
                2576 | 2581 => 1,
                2475 => e.hp().0,
                _ => 900,
            };
            let ok = s.deal_damage_typed(a, id, n, DamageTypeV1::Fixed, AttackTypeV1::BaseAttack);
            tr!(s, "incoming {id} {n} {ok}");
        }
    }
    if t == 750 {
        if let Some(id) = ids(s)
            .into_iter()
            .find(|&i| s.get_entity(i).and_then(|e| e.name()).as_deref() == Some(SHELF))
        {
            s.entity_knockback(a, id, 1500, 30);
        }
    }
    if matches!(t, 916 | 1280 | 1830 | 2630 | 2800) {
        let y = if t == 1280 {
            368000
        } else if t == 916 || t == 1830 {
            336000
        } else {
            464000
        };
        let (x, u) = if t == 2630 {
            (530000, 446000)
        } else {
            (384000, 468000)
        };
        s.entity_set_pos(o, x, y);
        s.entity_set_pos(a, u, y);
        s.entity_set_pos(b, 444000, 313000);
        s.entity_set_pos(c, 443000, 485000);
        if t == 916 || t == 1830 {
            s.entity_set_pos(b, 444000, 313000);
            s.entity_set_pos(c, 443000, 357000);
        }
        if t == 1280 {
            s.entity_set_pos(b, 398000, 390000);
            s.entity_set_pos(c, 400000, 345000);
        }
        show(s, o, "ult", 36);
    }
    if matches!(t, 934 | 1298 | 1848 | 2648 | 2818) {
        Cast::Cart.apply(s, 0, o, target(a));
    }
    if t == 1299 {
        s.entity_set_pos(a, 390000, 348000);
    }
    if t == 1850 {
        s.entity_set_pos(a, 490000, 600000);
    }
    if t == 915 {
        s.entity_set_base_stat(
            b,
            &StatV1 {
                attack: 164,
                magic_power: 78,
                hp: 8000,
                move_speed: 1000,
                ..Default::default()
            },
        );
        s.add_buff(b, &BuffV1::timed("lb_fixture", 2));
    }
    if t == 1160 {
        s.entity_set_base_stat(
            b,
            &StatV1 {
                attack: 164,
                magic_power: 78,
                hp: 8000,
                move_speed: 1,
                ..Default::default()
            },
        );
        s.add_buff(b, &BuffV1::timed("lb_fixture", 2));
    }
    if (918..=1140).contains(&t) {
        let q = s.get_entity(b).unwrap().pos();
        tr!(s, "stride {b} {} {}", q.0, q.1);
        let pt = if (980..1030).contains(&t) {
            (545000, 313000)
        } else {
            (444000, 313000)
        };
        s.entity_set_pos(b, pt.0, pt.1);
    }
    if t == 980 {
        s.entity_set_pos(b, 545000, 313000);
    }
    if t == 1030 {
        s.entity_set_pos(b, 444000, 313000);
    }
    if t == 2010 {
        s.add_buff(
            a,
            &BuffV1 {
                cc_immune: true,
                ..BuffV1::timed("lb_fixture_guard", 60)
            },
        );
        s.entity_set_pos(a, 416000, 464000);
        s.entity_add_shield(a, 40, 50);
        Cast::Slam.apply(s, 0, o, target(a));
    }
    if t == 2075 {
        s.entity_set_pos(a, 590000, 464000);
        Cast::Swipe.apply(s, 0, o, target(a));
    }
    if t == 2700 {
        s.entity_set_pos(o, 430000, 336000);
        s.entity_set_pos(a, 472000, 336000);
        Cast::Shelf.apply(s, 0, o, target(a));
    }
    if t == 2821 {
        s.deal_damage_typed(a, o, 99999, DamageTypeV1::Fixed, AttackTypeV1::Skill);
    }
    if t == 2850 {
        tr!(
            s,
            "after_death {:?} {}",
            s.get_entity(o).map(|e| e.hp()),
            s.get_entity(a).unwrap().hp().0
        );
        s.deal_damage(o, a, 0, 123, AttackTypeV1::Skill);
    }
    if t == 1890 {
        s.entity_set_pos(o, 384000, 464000);
    }
    if t == 1920 {
        s.add_buff(
            o,
            &BuffV1 {
                attack_speed_mult: 50,
                skill_cooldown_mult: 20,
                crit_chance: 100,
                base_attack_enemy_max_hp_damage: 1,
                ..BuffV1::timed("lb_trial_haste", 130)
            },
        );
        s.entity_set_pos(a, 416000, 464000);
        Cast::Swipe.apply(s, 0, o, target(a));
    }
    if t == 1930 {
        s.entity_set_pos(a, 550000, 464000);
    }
    if t == 700 || t == 835 || t == 2600 {
        for j in 0..s.player_count() {
            if let Some(p) = s.player_at(j) {
                tr!(
                    s,
                    "reward {j} {} {} {} {:?}",
                    p.kills(),
                    p.cs(),
                    p.gold(),
                    p.statistics_json("exp")
                );
            }
        }
    }
    if t <= 1250 || t % 5 == 0 {
        for v in [a, b, c] {
            if let Some(e) = s.get_entity(v) {
                tr!(
                    s,
                    "check {v} {} {} {} {} {} {} {} {} {}",
                    e.pos().0,
                    e.pos().1,
                    e.hp().0,
                    e.shield(),
                    remaining(&e, CcKindV1::Bind),
                    remaining(&e, CcKindV1::Stun),
                    e.stat().move_speed,
                    e.stat().magic_power,
                    has(s, v, SLOW)
                );
            }
        }
    }
}
