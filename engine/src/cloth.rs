//! What is printed, knitted or sewn on clothes. It lies on the cloth: light, folds and the turn of the body go over it.
use super::*;

/// Which piece of clothing waits for its pattern.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Trunk,
    Sleeve,
    Skirt,
    Leg,
}

/// A piece of cloth on a body. [`Person::pattern`] gets the top, piece by piece, [`Person::print`] trousers or a skirt. Everything you paint
/// is cut off at its edge.
pub struct Cloth<'a> {
    pub part: Part,
    /// 0 its front looks at us, PI/2 to the right, PI away
    pub turn: f32,
    /// how long and how broad it is, in the measures of the figure
    pub long: f32,
    pub wide: f32,
    at: &'a dyn Fn(f32, f32) -> P,
    /// how much a line across hangs down in the middle
    bow: f32,
}
impl Cloth<'_> {
    /// A place on it: `u` 0 at the neck, the shoulder, the waist .. 1 at the hem, `v` -1 to 1 from the left edge to the right one as we see them.
    pub fn at(&self, u: f32, v: f32) -> P {
        (self.at)(u + self.bow * (1.0 - v * v).max(0.0) / self.long.max(1.0), v)
    }
    /// A place on its front, which turns away with the body: `x` in units to the side of its middle. `None` when it is on the far side.
    pub fn front(&self, u: f32, x: f32) -> Option<P> {
        let an = x / (self.wide / 2.0) + self.turn;
        (an.cos() > 0.0).then(|| self.at(u, an.sin()))
    }
    /// The rows of a pattern, one every `step`; the round ends of sleeves and legs reach out before the first and after the last.
    fn rows(&self, step: f32) -> std::ops::RangeInclusive<i32> {
        let more = (70.0 / step).ceil() as i32;
        let before = if matches!(self.part, Part::Sleeve | Part::Leg) { -more } else { -1 };
        before..=(self.long / step) as i32 + more
    }
    /// A band across, from `u` to `to`.
    pub fn band(&self, u: f32, to: f32) -> Shape {
        let run = |u: f32| (0..=10).map(move |i| self.at(u, 1.12 * (i as f32 / 5.0 - 1.0)));
        Shape { pts: run(u).chain(run(to).collect::<Vec<_>>().into_iter().rev()).collect(), closed: true }
    }
    /// Stripes across: one every `step`, `wide` of it in the colour, all in the measures of the figure (the trunk is about 300 long).
    pub fn stripes(&self, a: &mut Art, step: f32, wide: f32, c: C) {
        for i in self.rows(step) {
            let u = (i as f32 + 0.5) * step / self.long;
            a.tone(&self.band(u, u + wide / self.long), c, 1.0);
        }
    }
    /// Stripes down: they turn with the body.
    pub fn lines(&self, a: &mut Art, step: f32, wide: f32, c: C) {
        let n = (self.wide / 2.0 * PI / step).round().max(2.0) as i32;
        for i in 0..2 * n {
            let an = (i as f32 + 0.5) / n as f32 * PI + self.turn;
            let half = wide / self.wide;
            if an.cos() > -0.1 {
                let run = |x: f32| (0..=8).map(move |k| self.at(k as f32 / 8.0 * 1.6 - 0.3, x));
                a.tone(&Shape { pts: run((an - half).sin()).chain(run((an + half).sin()).collect::<Vec<_>>().into_iter().rev()).collect(), closed: true }, c, 1.0);
            }
        }
    }
    /// Checked: bands across and down, darker where they cross.
    pub fn check(&self, a: &mut Art, step: f32, c: C) {
        for i in self.rows(step) {
            let u = (i as f32 + 0.25) * step / self.long;
            a.tone(&self.band(u, u + 0.5 * step / self.long), c, 0.55);
        }
        let n = (self.wide / 2.0 * PI / step).round().max(2.0) as i32;
        for i in 0..2 * n {
            let an = (i as f32 + 0.5) / n as f32 * PI + self.turn;
            if an.cos() > -0.1 {
                let half = 0.25 * PI / n as f32;
                let run = |x: f32| (0..=8).map(move |k| self.at(k as f32 / 8.0 * 1.6 - 0.3, x));
                a.tone(&Shape { pts: run((an - half).sin()).chain(run((an + half).sin()).collect::<Vec<_>>().into_iter().rev()).collect(), closed: true }, c, 0.55);
            }
        }
    }
    /// The same small thing all over it, in rows that are shifted: `f` gets the place, how broad it is seen there (1 in front, less towards the
    /// edge) and its number. Flowers, stars, letters, ducks.
    pub fn spread(&self, a: &mut Art, step: f32, mut f: impl FnMut(&mut Art, P, f32, i32)) {
        let n = (self.wide / 2.0 * 2.0 * PI / step).round().max(4.0) as i32;
        for j in self.rows(step) {
            for i in 0..n {
                let an = (i as f32 + 0.5 * (j & 1) as f32) / n as f32 * 2.0 * PI + self.turn;
                if an.cos() > 0.08 {
                    f(a, self.at((j as f32 + 0.4) * step / self.long, an.sin()), an.cos(), (j + 8) * 40 + i);
                }
            }
        }
    }
    pub fn dots(&self, a: &mut Art, step: f32, r: f32, c: C) {
        self.spread(a, step, |a, q, k, _| a.tone(&oval(q, r * k.max(0.35), r), c, 1.0));
    }
}

/// A place `u` along a limb whose line is `way`, `x` to the side; before its beginning and after its end the limb goes on straight.
pub(super) fn on_limb(way: &Shape, long: f32, u: f32, x: f32) -> P {
    let k = u.clamp(0.0, 1.0);
    let (q, e, f) = (way.at(k), way.at((k - 0.03).max(0.0)), way.at((k + 0.03).min(1.0)));
    let d = dist(e, f).max(1e-3);
    let dir = p((f[0] - e[0]) / d, (f[1] - e[1]) / d);
    p(q[0] + dir[1] * x + dir[0] * (u - k) * long, q[1] - dir[0] * x + dir[1] * (u - k) * long)
}

/// What a pattern is painted with.
pub type Pattern = fn(&mut Art, &Cloth);

impl Person {
    /// Paint the pattern into `edge`, over cloth of the colour `m`, whose light and shade stay.
    pub(super) fn printed(&self, a: &mut Art, f: Pattern, edge: &Shape, m: &Mat, cloth: Cloth) {
        let lines = a.lines;
        a.lines = 912_000 + cloth.part as i32 * 2_000;
        a.dye(edge, m.base, |a| f(a, &cloth));
        a.lines = lines;
    }
}
impl<'a> Cloth<'a> {
    pub(super) fn new(part: Part, turn: f32, [long, wide, bow]: [f32; 3], at: &'a dyn Fn(f32, f32) -> P) -> Cloth<'a> {
        Cloth { part, turn, long, wide, at, bow }
    }
}
