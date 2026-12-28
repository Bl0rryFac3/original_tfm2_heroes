//! The SDK's pull aims at a living actor. For a stationary field take small
//! map-checked steps instead. Never tether the target to the caster.
use super::super::librarian::{geometry::wall, layout};
use super::*;
const STEP: f64 = 1250.;
const COUNT: usize = 8;
fn step(p: Point, c: Point) -> Option<Point> {
    if !near(p, c, RADIUS) || near(p, c, 2500) {
        return None;
    }
    let d = STEP.min(distance(p, c) - 2500.);
    Some(super::super::mangtae::toward(p, c, d))
}
pub(super) fn begin(s: &mut StableSim, o: usize, v: usize, c: Point) {
    if !markers(s, v, "gm:p:").is_empty() {
        return;
    }
    let m = format!("gm:p:{o}:{}:{}:{}", s.tick(), c.0, c.1);
    save(s, v, &m, COUNT + 2);
}
pub(super) fn tug(s: &mut StableSim, v: usize, key: &str) {
    let Some([_o, born, x, y]) = fields::<4>(&key[3..]) else {
        return;
    };
    let age = s.tick().saturating_sub(born);
    let c = (x as u64, y as u64);
    let dest = s
        .get_entity(v)
        .filter(|e| {
            live(e)
                && e.is_targetable()
                && !cc_immune(e)
                && matches!(e.kind(), Some(Champion | Minion | Summon | Jungle))
                && !cc(e, CcKindV1::ForceMove)
                && !cc(e, CcKindV1::Airborne)
                && has(s, v, MARK)
                && age <= COUNT
        })
        .and_then(|e| {
            let p = e.pos();
            let q = step(p, c)?;
            layout(s, |g, _| wall(g, p, q, e.radius() as f64).is_none())
                .unwrap_or(false)
                .then_some((p, q))
        });
    if let Some((_p, q)) = dest {
        if s.entity_set_pos(v, q.0, q.1) {
            tr!(
                s,
                "pull {_o} {v} {age} {} {} {} {} {x} {y}",
                _p.0,
                _p.1,
                q.0,
                q.1
            );
            if age < COUNT {
                return;
            }
        }
    }
    s.entity_remove_buff(v, key);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pull_cap_and_stop() {
        let c = (100000, 100000);
        let mut p = (144000, 100000);
        for _ in 0..8 {
            p = step(p, c).unwrap()
        }
        assert_eq!(p, (134000, 100000));
        assert_eq!(step((144001, 100000), c), None);
        assert_eq!(step(c, c), None);
        assert_eq!(step((102700, 100000), c), Some((102500, 100000)));
    }
    #[test]
    fn walk_out() {
        let c = (0, 0);
        let mut p = (42000, 0);
        for _ in 0..8 {
            p.0 += 720;
            p = step(p, c).unwrap_or(p)
        }
        assert!(p.0 + 52 * 720 > RADIUS)
    }
}
