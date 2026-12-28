//! Offline 5v5 scenario, opt-in test build only. Native cast resolver and passive are unchanged.
use super::*;
const CENTER: Point = (420000, 464000);
fn place(s: &mut StableSim, id: usize, p: Point) {
    s.entity_set_pos(id, p.0, p.1);
}
fn calibrate(s: &mut StableSim, id: usize, goal: usize) {
    s.entity_remove_buff(id, "go_cal");
    s.add_buff(id, &BuffV1::timed("go_resample", 1));
    let delta = goal as i32 - s.get_entity(id).unwrap().stat().defence as i32;
    s.add_buff(
        id,
        &BuffV1 {
            defence: delta,
            ..BuffV1::timed("go_cal", 500)
        },
    );
    tr!(
        s,
        "calibration {goal} {}",
        s.get_entity(id).unwrap().stat().defence
    )
}
fn action(s: &mut StableSim, o: usize, v: usize, k: Cast) {
    let mut pose = CcV1::of_kind(CcKindV1::Animation, k.len() as u64);
    pose.set_name(k.name());
    s.apply_cc(o, &pose);
    k.apply(s, 0, o, target(v));
}
pub(crate) fn tick(s: &mut StableSim) {
    let t = s.tick();
    if !(120..=3600).contains(&t)
        || s.player_count() != 10
        || s.sim_origin().is_none_or(|x| x.kind == 0)
    {
        return;
    }
    let Some(o) = champions(s)
        .find(|&id| s.get_entity(id).and_then(|a| a.name()).as_deref() == Some("original_golem"))
    else {
        return;
    };
    let team = s.get_entity(o).unwrap().team();
    let foes: Vec<_> = champions(s)
        .filter(|&i| s.get_entity(i).is_some_and(|a| a.team() != team))
        .collect();
    if foes.len() < 4 {
        return;
    }
    let (a, b, c, d) = (foes[0], foes[1], foes[2], foes[3]);
    fn bind(s: &mut StableSim, id: usize) {
        s.entity_clear_cc(id);
        for k in [CcKindV1::BlockAttack, CcKindV1::BlockSkill] {
            s.apply_cc(id, &CcV1::of_kind(k, 3700));
        }
    }
    if t == 120 {
        for (i, id) in champions(s).collect::<Vec<_>>().into_iter().enumerate() {
            s.entity_set_base_stat(
                id,
                &StatV1 {
                    hp: 20000,
                    attack: 75,
                    defence: 40,
                    magic_resistance: 30,
                    move_speed: 1,
                    ..Default::default()
                },
            );
            s.add_buff(id, &BuffV1::timed("go_fixture", 3500));
            s.entity_set_hp(id, 18000);
            s.entity_clear_shield(id);
            bind(s, id);
            place(s, id, (232000 + i as u64 * 24000, 720000));
        }
        tr!(s, "trial {o} {a} {b} {c} {d}");
    }
    let boundary = [0, 40, 150, 199, 200, 201, 499, 500, 501, 700];
    let (start, k, armor, offset, dy) = if t < 2150 {
        *[
            (120, Punch, 40, 32500, 0),
            (235, Quake, 150, 30000, 0),
            (345, Grab, 150, 58500, 0),
            (480, Leap, 150, 52000, 0),
            (590, Grab, 150, -55000, 0),
            (710, Quake, 200, 31000, 0),
            (810, Leap, 200, -52600, 0),
            (980, Grab, 200, 48000, 0),
            (1080, Grab, 200, 57000, 0),
            (1170, Leap, 200, 12000, 0),
            (1305, Grab, 500, 62000, 0),
            (1440, Leap, 500, 57000, 0),
            (1710, Grab, 40, 55500, 0),
            (1820, Grab, 40, 12000, 0),
            (1940, Grab, 40, 51000, 29000),
            (2040, Leap, 40, 51000, 0),
        ]
        .iter()
        .rev()
        .find(|x| x.0 <= t)
        .unwrap()
    } else {
        let i = ((t - 2150) / 140).min(9);
        let m = 2150 + i * 140;
        let r = t >= m + 62;
        (
            if r { m + 62 } else { m },
            if r { Leap } else { Quake },
            boundary[i],
            if r { 48000 } else { 28000 },
            0,
        )
    };
    let age = t - start;
    if age == 0 {
        for id in [o, a, b, c, d] {
            bind(s, id)
        }
        calibrate(s, o, armor);
        place(s, o, CENTER);
        for (i, id) in [b, c, d].iter().enumerate() {
            place(s, *id, (430000 + i as u64 * 34000, 692000))
        }
        if matches!(start, 235 | 710 | 1440) {
            let x = if k == Leap { 457000 } else { 446000 };
            place(s, b, (x, 440000));
            place(s, c, (x, 490000));
            place(s, d, (396000, 464000))
        }
        if start == 1940 {
            place(s, b, (454000, 482000))
        }
    }
    let aim = ((420000i64 + offset) as u64, 464000 + dy);
    if age < 24 {
        place(s, o, CENTER);
        place(s, a, aim);
    }
    if age == 11 {
        let eff = s.get_entity(o).unwrap().stat().defence;
        tr!(s, "tierCheck {armor} {eff}");
    }
    if start == 980 && age == 14 {
        s.add_buff(
            a,
            &BuffV1 {
                cc_immune: true,
                ..BuffV1::timed("go_immune", 52)
            },
        );
    }
    if age == 15 {
        action(s, o, a, k)
    }
    if start == 1710 && age == 24 {
        place(s, a, (451000, 409000));
    }
    if start == 1080 && age == 39 {
        bind(s, a)
    }
    if start == 2040 && age == 30 {
        s.apply_cc(o, &CcV1::of_kind(CcKindV1::Stun, 40))
    }
    let actor = s.get_entity(o).unwrap();
    let dummy = s.get_entity(a).unwrap();
    let duration = |kind: CcKindV1| {
        (0..dummy.cc_count())
            .filter_map(|i| dummy.cc_at(i))
            .filter(|c| c.kind == kind.code())
            .map(|v| v.tick)
            .max()
            .unwrap_or(0)
    };
    tr!(
        s,
        "fixture {start} {age} {} {} {} {} {} {} {} {} {} {} {}",
        actor.stat().defence,
        actor.pos().0,
        actor.pos().1,
        actor.shield(),
        dummy.pos().0,
        dummy.pos().1,
        dummy.hp().0,
        dummy.stat().defence,
        duration(CcKindV1::Airborne),
        duration(CcKindV1::Stun),
        duration(CcKindV1::ForceMove)
    );
}
