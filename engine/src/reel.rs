//! Drawn animation. A pose is a whole drawing, not a puppet with joints: every line of it is drawn again.
use crate::geom::*;

/// One drawing: its lines by number. All drawings of a character have the same lines with the same number of points.
pub type Drawing = Vec<Vec<P>>;

/// When which drawing is on the screen: (second, number of the drawing, how long the change to it takes).
pub struct Reel<'a> {
    pub keys: &'a [Drawing],
    pub plan: &'a [(f32, usize, f32)],
}

/// Leaves slowly, flies, goes a little too far and settles. 1 is reached at `u` 1, the settling lasts until 2.
fn ease(u: f32) -> f32 {
    const SPEED: f32 = 0.42; // what is left of the speed on arrival
    if u <= 0.0 {
        0.0
    } else if u < 1.0 {
        u * u * (3.0 - SPEED + u * (SPEED - 2.0))
    } else {
        let w = (u - 1.0).min(1.0);
        1.0 + SPEED * w * (1.0 - w) * (1.0 - w)
    }
}

impl Reel<'_> {
    /// The drawing for a moment. Every moment has its own: call it with the time itself and the movement flows,
    /// with `on(t, 12.0)` it is stepped like an old cartoon.
    pub fn at(&self, t: f32) -> Drawing {
        let mut now = self.keys[self.plan[0].1].clone();
        for &(start, k, long) in &self.plan[1..] {
            if t < start {
                break;
            }
            let e = ease((t - start) / long);
            let arc = (e * std::f32::consts::PI).sin() * 0.15; // things move in arcs
            for (n, (now, to)) in now.iter_mut().zip(&self.keys[k]).enumerate() {
                assert_eq!(now.len(), to.len(), "drawing {k}: line {n} has another number of points than in the drawing before");
                for (p, q) in now.iter_mut().zip(to) {
                    let d = [q[0] - p[0], q[1] - p[1]];
                    *p = [p[0] + d[0] * e - d[1] * arc, p[1] + d[1] * e + d[0] * arc];
                }
            }
        }
        now
    }
    /// The same, but not everything arrives at once: `lag` says for each line how many seconds it comes behind.
    /// Body 0, arms 0.05, hands and ears 0.1, tail and cloth 0.15: this is what makes a movement alive.
    pub fn loose(&self, t: f32, lag: impl Fn(usize) -> f32) -> Drawing {
        let mut seen: Vec<(f32, Drawing)> = vec![];
        (0..self.keys[0].len())
            .map(|i| {
                let l = lag(i);
                if !seen.iter().any(|s| s.0 == l) {
                    seen.push((l, self.at(t - l)));
                }
                seen.iter().find(|s| s.0 == l).unwrap().1[i].clone()
            })
            .collect()
    }
    /// One line as a tail, an ear or a ribbon: every next point comes `lag` seconds after the one before, so the line whips.
    pub fn tail(&self, t: f32, line: usize, lag: f32) -> Vec<P> {
        (0..self.keys[0][line].len()).map(|j| self.at(t - lag * j as f32)[line][j]).collect()
    }
}

/// The line of a new drawing never lies exactly on the last one. It wanders, it does not jump.
/// Lines that are not lines but numbers (how far the eyes are open) stay out of it: put them at the end and give `&mut d[..13]`.
pub fn redraw(d: &mut [Vec<P>], t: f32, amount: f32) {
    for (i, l) in d.iter_mut().enumerate() {
        for (j, q) in l.iter_mut().enumerate() {
            let k = (i * 31 + j) as f32;
            q[0] += (noise(k + 0.5, t * 3.0, 4) - 0.5) * 2.6 * amount;
            q[1] += (noise(k + 0.5, t * 3.0, 9) - 0.5) * 2.6 * amount;
        }
    }
}

/// How far the lids are shut, 0..1: they fall fast and rise slowly. `at` are the seconds of the blinks.
pub fn blink(t: f32, at: &[f32]) -> f32 {
    at.iter().map(|b| smooth(b - 0.06, *b, t) * (1.0 - smooth(b + 0.05, b + 0.18, t))).fold(0.0, f32::max)
}
