//! World coordinates are thousandths of a unit. A wall cell is a rectangle
//! with rounded, not square, expansion at its four corners.
use super::{Point, Walls};
type V = (f64, f64);
const CELL: f64 = 32000.;
pub const R: f64 = 7000.;
fn vec(p: Point) -> V {
    (p.0 as f64, p.1 as f64)
}
fn sub(a: V, b: V) -> V {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: V, b: V) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
pub fn along(a: Point, b: Point, d: f64) -> Option<Point> {
    let p = vec(a);
    let v = sub(vec(b), p);
    let len = dot(v, v).sqrt();
    if len == 0. {
        return None;
    }
    Some((
        (p.0 + v.0 * d / len).round() as u64,
        (p.1 + v.1 * d / len).round() as u64,
    ))
}
pub fn at(a: Point, b: Point, t: f64) -> Point {
    let p = vec(a);
    let v = sub(vec(b), p);
    (
        (p.0 + v.0 * t).round() as u64,
        (p.1 + v.1 * t).round() as u64,
    )
}
pub fn near(a: Point, b: Point, r: u64) -> bool {
    a.0.abs_diff(b.0).pow(2) + a.1.abs_diff(b.1).pow(2) <= r * r
}
fn circle(p: V, v: V, c: V, r: f64) -> Option<f64> {
    let u = sub(p, c);
    let k = dot(u, u) - r * r;
    if k <= 0. {
        return Some(0.);
    }
    let d = dot(u, v);
    let q = dot(v, v);
    let disc = d * d - q * k;
    if d >= 0. || disc < 0. {
        return None;
    }
    let t = k / (-d + disc.sqrt());
    (t <= 1.).then_some(t)
}
fn rect(p: V, v: V, lo: V, hi: V) -> Option<f64> {
    let (mut enter, mut exit) = (0f64, 1f64);
    for (x, dx, l, h) in [(p.0, v.0, lo.0, hi.0), (p.1, v.1, lo.1, hi.1)] {
        if dx == 0. {
            if x < l || x > h {
                return None;
            }
            continue;
        }
        let (a, b) = ((l - x) / dx, (h - x) / dx);
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    (enter <= exit).then_some(enter)
}
pub fn wall(grid: &Walls, a: Point, b: Point, r: f64) -> Option<f64> {
    let p = vec(a);
    let q = vec(b);
    let v = sub(q, p);
    let mut first: Option<f64> = None;
    let mut check = |hit: Option<f64>| {
        if let Some(t) = hit {
            first = Some(first.map_or(t, |f| f.min(t)))
        }
    };
    let cell = |v: f64| (v / CELL).floor() as isize;
    for j in cell(p.1.min(q.1) - r - 0.001)..=cell(p.1.max(q.1) + r) {
        for i in cell(p.0.min(q.0) - r - 0.001)..=cell(p.0.max(q.0) + r) {
            if grid.get(j as usize).and_then(|row| row.get(i as usize)) == Some(&0) {
                continue;
            }
            let (x, y) = (i as f64 * CELL, j as f64 * CELL);
            check(rect(p, v, (x - r, y), (x + CELL + r, y + CELL)));
            if r > 0. {
                check(rect(p, v, (x, y - r), (x + CELL, y + CELL + r)));
                for u in [x, x + CELL] {
                    for w in [y, y + CELL] {
                        check(circle(p, v, (u, w), r));
                    }
                }
            }
        }
    }
    first
}
#[derive(Debug, PartialEq, Eq)]
pub enum Hit {
    Wall,
    Unit(usize),
}
pub fn sweep(
    grid: &Walls,
    a: Point,
    b: Point,
    targets: impl IntoIterator<Item = (usize, Point, Point, usize)>,
) -> Option<(Point, Hit)> {
    let mut best = wall(grid, a, b, R).map(|t| (t, Hit::Wall));
    for (id, old, new, r) in targets {
        let p = sub(vec(a), vec(old));
        let v = sub(sub(vec(b), vec(new)), p);
        let Some(t) = circle(p, v, (0., 0.), R + r as f64) else {
            continue;
        };
        if let Some((prior, ref hit)) = best {
            if t > prior || (t == prior && !matches!(hit,Hit::Unit(k) if id<*k)) {
                continue;
            }
        }
        let pos = at(a, b, t);
        if wall(grid, pos, at(old, new, t), 0.).is_none() {
            best = Some((t, Hit::Unit(id)))
        }
    }
    best.map(|(t, h)| (at(a, b, t), h))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Walls {
        let mut g = vec![vec![0; 30]; 30];
        g[11][13] = 1;
        g
    }
    #[test]
    fn phase_zero() {
        let m = grid();
        assert_eq!(
            sweep(&m, (384000, 368000), (480000, 368000), []),
            Some(((409000, 368000), Hit::Wall))
        );
        assert_eq!(
            sweep(
                &m,
                (384000, 464000),
                (480000, 464000),
                [(7, (468000, 464000), (468000, 464000), 10000)]
            ),
            Some(((451000, 464000), Hit::Unit(7)))
        );
        assert_eq!(sweep(&m, (384000, 464000), (480000, 464000), []), None);
    }
    #[test]
    fn border_vertical_and_corner() {
        let m = grid();
        assert_eq!(
            sweep(&m, (434000, 330000), (434000, 350000), []),
            Some(((434000, 345000), Hit::Wall))
        );
        assert_eq!(
            sweep(&m, (930000, 400000), (955000, 400000), []),
            Some(((953000, 400000), Hit::Wall))
        );
        assert!(wall(&m, (409001, 345001), (410000, 346000), R).is_none());
        assert_eq!(
            sweep(&m, (400000, 336000), (420000, 356000), []),
            Some(((411050, 347050), Hit::Wall))
        );
        assert!(wall(&m, (409000, 366000), (460000, 366000), 0.).is_some());
        assert!(wall(&m, (409000, 366000), (405000, 366000), 0.).is_none());
    }
    #[test]
    fn ties_and_endpoint() {
        let m = grid();
        let p = (380000, 368000);
        let q = (409000, 368000);
        let unit = |id, x| (id, (x, p.1), (x, p.1), 10000);
        assert_eq!(sweep(&m, p, q, [unit(4, 426000)]), Some((q, Hit::Wall)));
        assert_eq!(
            sweep(
                &m,
                p,
                q,
                [unit(7, 410000), unit(4, 410000), unit(2, 414000)]
            ),
            Some(((393000, 368000), Hit::Unit(4)))
        );
        let m = vec![vec![0; 30]; 30];
        assert_eq!(
            sweep(&m, (313000, p.1), q, [unit(1, 426000)]),
            Some((q, Hit::Unit(1)))
        );
        assert!(sweep(&m, (313000, p.1), q, [unit(1, 426001)]).is_none());
    }
    #[test]
    fn motion() {
        assert_eq!(along((1, 1), (1, 1), 7000.), None);
        assert_eq!(
            along((500000, 430000), (400000, 430000), 96000.),
            Some((404000, 430000))
        );
        assert!(sweep(
            &grid(),
            (100000, 100000),
            (104000, 100000),
            [(3, (102000, 80000), (102000, 120000), 10000)]
        )
        .is_some());
    }
}
