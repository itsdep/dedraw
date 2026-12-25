//! Arms: two bones in space with cloth or flesh around them. They keep their shape from every side, also when they point at us.
use super::*;
use crate::grey;

/// How an arm is painted: with an outline all around, out of the body without a seam, or so that it covers hair and scarf as well.
#[derive(Clone, Copy)]
pub(super) enum Grown<'a> {
    Free,
    On(&'a Shape),
    Over(&'a Shape),
    /// over a trunk that somebody else has painted, and from the figure to the measures in which it was painted
    Own(&'a Shape, Aff),
}
/// What of a hand is painted.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Seen {
    /// first its outline, later the flesh, so that it can grow out of a naked arm
    Ink,
    Flesh,
    All,
    /// over a thing it holds
    Again,
}
/// Things that are nearer to us are a little bigger.
fn near(z: f32) -> f32 {
    (1.0 / (1.0 - z / 1150.0)).clamp(0.86, 1.36)
}

/// A piece of an arm: a round body from one place to another.
#[derive(Clone)]
pub(super) struct Piece {
    pub line: Shape,
    r: [f32; 9],
    pub shape: Shape,
    /// 0 lies in the picture, 1 points at us, -1 away from us
    pub to_us: f32,
}
impl Piece {
    /// `r`: half the width along it. The start is round, the end is cut across, as a sleeve is.
    fn new(a: V3, b: V3, r: impl Fn(f32) -> f32) -> Piece {
        let d = add(b, a, -1.0);
        let long = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
        let to_us = d[2] / long;
        let r: [f32; 9] = std::array::from_fn(|i| r(i as f32 / 8.0) * near(lerp(a[2], b[2], i as f32 / 8.0)));
        let line = Shape { pts: (0..9).map(|i| mix2(flat2(a), flat2(b), i as f32 / 8.0)).collect(), closed: false };
        let turn = d[1].atan2(d[0]);
        // every ring of it is a circle in space and an oval in the picture
        let ring = |i: usize, thin: f32| oval(p(0.0, 0.0), r[i] * thin, r[i]).aff(Aff::at(line.pts[i], turn, 1.0, 1.0)).pts;
        let mut pts = ring(0, 1.0);
        for i in 1..9 {
            pts.extend(ring(i, to_us.abs().max(0.15)));
        }
        Piece { shape: hull(pts), line, r, to_us }
    }
    fn wide(&self, u: f32) -> f32 {
        let f = clamp01(u) * 8.0;
        let i = (f as usize).min(7);
        lerp(self.r[i], self.r[i + 1], f - i as f32)
    }
    /// The direction in the picture; when it points at us there is none, then down.
    fn dir(&self) -> P {
        let (a, b) = (self.line.pts[0], self.line.pts[8]);
        let d = dist(a, b);
        if d < 2.0 {
            p(0.0, 1.0)
        } else {
            p((b[0] - a[0]) / d, (b[1] - a[1]) / d)
        }
    }
    /// A place `u` along it and `x` across, -1 and 1 are the edges.
    pub fn across(&self, u: f32, x: f32) -> P {
        let (q, d, r) = (self.line.at(u), self.dir(), self.wide(u) * x);
        p(q[0] - d[1] * r, q[1] + d[0] * r)
    }
    /// The ink line along an edge. One that is hardly longer than wide would be a blot.
    fn edge(&self, a: &mut Art, m: &Mat, x: f32, from: f32, to: f32, width: f32) {
        if self.long() * (to - from) > width * 2.6 {
            let l = line(&[self.across(from, x), self.across(lerp(from, to, 0.35), x), self.across(lerp(from, to, 0.7), x), self.across(to, x)]);
            a.pen(&l, width, a.side(m));
        }
    }
    fn long(&self) -> f32 {
        dist(self.line.pts[0], self.line.pts[8])
    }
    /// The lower part of it, from `u` on.
    fn from(&self, u: f32) -> Shape {
        let mut pts = vec![];
        for i in 0..=6 {
            let v = lerp(u, 1.0, i as f32 / 6.0);
            let (q, r, d) = (self.line.at(v), self.wide(v), self.dir());
            pts.extend(oval(p(0.0, 0.0), r * self.to_us.abs().max(0.15), r).aff(Aff::at(q, d[1].atan2(d[0]), 1.0, 1.0)).pts);
        }
        hull(pts)
    }
    /// Everything on the far side of its end.
    fn beyond(&self) -> Shape {
        let (q, d) = (self.line.pts[8], self.dir());
        let at = |x: f32, y: f32| p(q[0] + d[0] * x - d[1] * y, q[1] + d[1] * x + d[0] * y);
        Shape { pts: vec![at(0.0, -300.0), at(300.0, -300.0), at(300.0, 300.0), at(0.0, 300.0)], closed: true }
    }
    /// The opening at its end. It begins as a slit: where the sleeve turns from closed to open there is nothing to be seen of it yet, and the one
    /// picture goes over into the other without a jump.
    fn mouth(&self, k: f32) -> Shape {
        let d = self.dir();
        oval(p(0.0, 0.0), self.r[8] * self.to_us.abs() * smooth(0.08, 0.4, self.to_us.abs()) * k, self.r[8] * k).aff(Aff::at(self.line.pts[8], d[1].atan2(d[0]), 1.0, 1.0))
    }
}

/// An arm as it is seen now.
pub(super) struct Arm {
    /// the upper sleeve; with short sleeves that is all of it
    pub upper: Piece,
    /// the lower sleeve and its cuff
    pub rest: Vec<Piece>,
    /// the naked arm under short sleeves, above and below the elbow
    pub flesh: Option<[Piece; 2]>,
    /// what is seen of the lower arm when a long sleeve opens towards us
    bare: Piece,
    /// how much the elbow is bent in the picture
    bend: f32,
    /// which edge of the lower arm lies on the inside of the elbow
    inner: f32,
    /// the lower arm passes in front of the upper one
    front: bool,
}
impl Arm {
    /// Which part lies in front is a decision, see `gate!`.
    pub(super) fn decided(mut self, a: &mut Art, i: usize) -> Arm {
        self.front = gate!(a, i, self.front);
        self.inner = if gate!(a, i, self.inner > 0.0) { 1.0 } else { -1.0 };
        self
    }
    pub fn all(&self) -> Vec<&Shape> {
        std::iter::once(&self.upper).chain(&self.rest).chain(self.flesh.iter().flatten()).map(|q| &q.shape).collect()
    }
    /// The shoulder of a jacket: as much of the sleeve as has the other cloth.
    pub(super) fn yoke(&self) -> Shape {
        limb(&self.upper.line.part(0.0, 0.36), |_| self.upper.r[0] * 2.5, 1.0, 0.0)
    }
    /// Where a sleeve is set in: its seam over the shoulder, a soft bow from the top to the armpit, and everything outside of it.
    fn set_in(&self) -> (Vec<P>, Shape) {
        let (q, r) = (&self.upper, self.upper.wide(0.0) * 1.12);
        let (c, d) = (q.line.at(0.0), q.dir());
        let at = |x: f32, out: f32| p(c[0] + d[0] * out - d[1] * x * r, c[1] + d[1] * out + d[0] * x * r);
        let seam: Vec<P> = (-3..=3).map(|i| i as f32 / 3.0).map(|x| at(x, r * (0.34 * x * x - 0.22))).collect();
        let mut all = line(&seam).pts;
        all.extend([at(3.0, 0.12 * r), at(3.0, 500.0), at(-3.0, 500.0), at(-3.0, 0.12 * r)]);
        (seam, Shape { pts: all, closed: true })
    }
    fn sleeve(&self) -> Vec<&Shape> {
        std::iter::once(&self.upper).chain(&self.rest).map(|q| &q.shape).collect()
    }
}

impl Person {
    pub(super) fn arm(&self, b: &Bones, i: usize) -> Arm {
        let (s, e, h) = (b.shoulder[i], b.elbow[i], b.wrist[i]);
        let k = self.build.sqrt();
        let along = |u: f32| add(e, add(h, e, -1.0), u);
        let hump = |u: f32, c: f32, r: f32| (-((u - c) / r).powi(2)).exp();
        let (sf, ef, hf) = (flat2(s), flat2(e), flat2(h));
        let (d0, d1) = (p(ef[0] - sf[0], ef[1] - sf[1]), p(hf[0] - ef[0], hf[1] - ef[1]));
        let turn = d0[0] * d1[1] - d0[1] * d1[0];
        let bend = turn.abs().atan2(d0[0] * d1[0] + d0[1] * d1[1]);
        // the inside of the elbow is on the side to which the lower arm turns
        let inner = if turn >= 0.0 { 1.0 } else { -1.0 };
        let front = h[2] >= e[2] - 34.0;
        let g = self.muscle;
        let bare = Piece::new(along(0.62), h, |u| lerp(15.5, 13.0, u) * (1.0 + 0.3 * g));
        // the muscle swells when the arm bends
        let hard = 0.45 + 0.55 * smooth(0.5, 1.9, bend);
        let low = Piece::new(e, h, |u| {
            lerp(k, 1.0, smooth(0.5, 1.0, u)) * (lerp(20.4, 13.0, smooth(0.12, 1.0, u)) + 2.6 * hump(u, 0.24, 0.2))
                + g * (lerp(9.0, 5.0, u) + 10.0 * hump(u, 0.26, 0.24))
        });
        if self.wear == Wear::Tank {
            let whole = Piece::new(s, e, |u| {
                k * (lerp(34.0, 21.0, smooth(0.0, 0.55, u)) + 1.6 * hump(u, 0.55, 0.25))
                    + g * (lerp(20.0, 9.0, smooth(0.15, 1.0, u)) + 8.0 * hump(u, 0.12, 0.2) + 17.0 * hard * hump(u, 0.58, 0.22))
            });
            return Arm { upper: whole.clone(), rest: vec![], flesh: Some([whole, low]), bare, bend, inner, front };
        }
        if self.short() {
            let mid = add(s, add(e, s, -1.0), 0.6);
            let upper = Piece::new(s, mid, |u| k * lerp(36.5, 39.0, u) + g * (24.0 + 8.0 * hump(u, 0.3, 0.4)));
            // muscle above, then the elbow; the lower arm is full near it and gets slender to the wrist
            let arm = Piece::new(add(s, add(e, s, -1.0), 0.3), e, |u| {
                k * (24.0 - 3.6 * u + 1.2 * hump(u, 0.45, 0.3)) + g * (lerp(16.0, 9.0, u) + 15.0 * hard * hump(u, 0.45, 0.3))
            });
            return Arm { upper, rest: vec![], flesh: Some([arm, low]), bare, bend, inner, front };
        }
        let upper = Piece::new(s, e, |u| {
            k * (lerp(37.0, 31.5, smooth(0.0, 0.9, u)) + 1.6 * hump(u, 0.3, 0.25)) + g * (lerp(22.0, 12.0, u) + 14.0 * hard * hump(u, 0.55, 0.25))
        });
        let k = k * (1.0 + 0.32 * g);
        let rest = match self.wear {
            // it ends inside the cuff of the glove
            Wear::Robe if self.gloves.is_some() => vec![Piece::new(e, along(0.72), |u| k * lerp(31.5, 50.0, u.powf(1.3)))],
            _ if self.gloves.is_some() => vec![Piece::new(e, along(0.73), |u| k * (31.5 + 1.0 * u + 2.0 * hump(u, 0.6, 0.3)))],
            Wear::Sweater | Wear::Hoodie => {
                // full above the knitted end
                let low = Piece::new(e, along(0.76), |u| k * (31.5 + 1.5 * u + 3.8 * hump(u, 0.72, 0.3)));
                vec![low, Piece::new(along(0.73), along(0.99), |u| k * (26.5 - 1.5 * u))]
            }
            Wear::Jacket => {
                // full, with a strap around the wrist
                let low = Piece::new(e, along(0.86), |u| k * (31.5 + 2.5 * u + 3.0 * hump(u, 0.6, 0.3)));
                vec![low, Piece::new(along(0.83), along(1.0), |_| k * 28.5)]
            }
            Wear::Robe => vec![Piece::new(e, along(0.97), |u| k * lerp(31.5, 56.0, u.powf(1.3)))],
            _ => vec![Piece::new(e, along(0.97), |u| k * lerp(31.5, 36.0, smooth(0.1, 1.0, u)))],
        };
        Arm { upper, rest, flesh: None, bare, bend, inner, front }
    }

    /// Where the hand touches things, in the figure. While it shows us its other side the place moves over smoothly.
    pub(super) fn touches(&self, b: &Bones, i: usize, tip: P) -> P {
        let up = self.thumb_side(b, i);
        self.palm_place(b, i, up >= 0.0).0.go(p(tip[0], tip[1] * smooth(0.0, 0.4, up.abs())))
    }
    /// The hand of the pose, as this being has it.
    pub(super) fn grip(&self, pose: &Pose, i: usize) -> Hand {
        match self.kind {
            Kind::Beast(k) if k.paws => pose.grip[i].as_paw(k.beak.is_none()),
            _ if self.mitts => pose.grip[i].as_paw(false),
            _ => pose.grip[i],
        }
    }
    /// From the hand's own measures to the figure, and whether we see the palm. `side` 1: the thumb is on the right of the way the hand points.
    pub(super) fn palm_seen(&self, a: &mut Art, b: &Bones, i: usize) -> (Aff, bool) {
        let side = gate!(a, i, self.thumb_side(b, i) >= 0.0);
        self.palm_place(b, i, side)
    }
    /// 1 or -1: the hand lies flat in the picture; near 0 we see it from its edge.
    pub(super) fn thumb_side(&self, b: &Bones, i: usize) -> f32 {
        let d = p(b.tip[i][0] - b.wrist[i][0], b.tip[i][1] - b.wrist[i][1]);
        let u = b.thumb[i];
        ((u[0] * d[1] - u[1] * d[0]) / d[0].hypot(d[1]).max(1.0)).clamp(-1.0, 1.0)
    }
    fn palm_place(&self, b: &Bones, i: usize, side: bool) -> (Aff, bool) {
        let (h, tip) = (flat2(b.wrist[i]), flat2(b.tip[i]));
        let d = p(tip[0] - h[0], tip[1] - h[1]);
        let l = d[0].hypot(d[1]);
        let up = self.thumb_side(b, i);
        let palm = side == (i == 1);
        let side = if side { 1.0 } else { -1.0 };
        let size = HAND * near(b.wrist[i][2]);
        let at = Aff::at(h, d[1].atan2(d[0]), size * lerp(0.62, 1.0, (l / 60.0).min(1.0)), side * size * lerp(0.66, 1.0, up.abs()));
        (at, palm)
    }
    /// The glove for a hand of this skin: the far one is as much darker as the skin is.
    fn glove(&self, skin: &Mat) -> Option<Mat> {
        let m = self.gloves?;
        let k = (grey(skin.base) / grey(self.skin.base).max(0.02)).min(1.0);
        Some(if k > 0.98 { m } else { Mat { base: m.base.map(|v| v * k), light: m.light.map(|v| v * k), dark: m.dark.map(|v| v * k), ..m } })
    }
    /// Its cuff, over the end of the sleeve.
    fn cuff(&self, a: &mut Art, b: &Bones, i: usize, skin: &Mat) {
        let Some(m) = self.glove(skin) else { return };
        let (e, h) = (flat2(b.elbow[i]), flat2(b.wrist[i]));
        let to_us = b.wrist[i][2] - b.elbow[i][2];
        let l = dist(e, h);
        if l < 34.0 {
            return; // it points at us: the hand covers the cuff
        }
        let k = near(b.wrist[i][2]) * (1.0 + 0.25 * self.muscle) * lerp(1.0, self.build.sqrt(), 0.6);
        let long = 46.0 * (l / (l * l + to_us * to_us).sqrt()).max(0.3);
        let an = (h[1] - e[1]).atan2(h[0] - e[0]);
        let w = self.line;
        a.lines = 906_000 + i as i32 * 500;
        a.with(Aff::at(h, an, 1.0, k), |a| {
            let s = blob(&[p(9.0, -17.0), p(9.0, -17.0), p(13.0, 0.0), p(9.0, 17.0), p(9.0, 17.0), p(-long, 39.0), p(-long, 39.0), p(-long - 7.0, 0.0), p(-long, -39.0), p(-long, -39.0)]);
            a.obj(&s, &m.round(17.0), w);
            // the hem, and where it is sewn to the hand
            a.clip(&s, |a| {
                a.pen(&line(&[p(13.0 - long, -40.0), p(6.0 - long, 0.0), p(13.0 - long, 40.0)]), w * 0.8, mixc(m.deep, a.side(&m), 0.4));
                a.pen(&line(&[p(-2.0, -22.0), p(3.0, 0.0), p(-2.0, 22.0)]), w * 0.7, mixc(m.deep, a.side(&m), 0.4));
            });
        });
    }
    pub(super) fn palm(&self, a: &mut Art, pose: &Pose, b: &Bones, i: usize, skin: &Mat, what: Seen) {
        let (at, palm) = self.palm_seen(a, b, i);
        let glove = self.glove(skin);
        let skin = glove.as_ref().unwrap_or(skin);
        let (w, g) = (self.line * 0.8 / at.scale(), &self.grip(pose, i));
        a.lines = 904_000 + i as i32 * 500 + if what == Seen::Flesh { 100 } else { 0 };
        a.with(at, |a| match what {
            Seen::Ink => g.ink(a, skin, w),
            Seen::Flesh => g.flesh(a, skin, w, !palm),
            Seen::All => g.draw(a, skin, w, !palm),
            Seen::Again => g.over(a, skin, w, !palm),
        });
    }

    pub(super) fn paint_arm(&self, a: &mut Art, pose: &Pose, b: &Bones, i: usize, v: &Arm, top: &Mat, skin: &Mat, grown: Grown) {
        self.sleeve_and_hand(a, pose, b, i, v, top, skin, grown);
        self.cuff(a, b, i, skin);
    }
    fn sleeve_and_hand(&self, a: &mut Art, pose: &Pose, b: &Bones, i: usize, v: &Arm, top: &Mat, skin: &Mat, grown: Grown) {
        if let (Some(f), Wear::Tank) = (&v.flesh, self.wear) {
            return self.bare_arm(a, pose, b, i, v, f, skin, grown);
        }
        if let Some(f) = &v.flesh {
            return self.naked_arm(a, pose, b, i, v, f, top, skin, grown);
        }
        let w = self.line;
        let whole = matches!(grown, Grown::Free);
        let last = v.rest.last().unwrap();
        // does the sleeve open towards us?
        let open = gate!(a, i, last.to_us > 0.12);
        if !open {
            self.palm(a, pose, b, i, skin, Seen::All);
        }
        a.lines = 902_000 + i as i32 * 500;
        let m = top.round(30.0).seed(i as i32 + 3);
        if matches!(grown, Grown::Over(_) | Grown::Own(..)) && a.style.line > 0.0 {
            // on a broad trunk one sees where the thick line begins: it has to swell
            for x in [-1.0, 1.0] {
                v.upper.edge(a, &m, x, 0.3, 1.0, w * 1.9);
            }
        } else {
            a.contour(&if whole { v.upper.shape.clone() } else { v.upper.from(0.8) }, &m, w * 1.9);
        }
        for q in &v.rest {
            a.contour(&q.shape, &m, w * 1.9);
        }
        // where hair and scarf would show through at the shoulder there is the body
        self.under_arm(a, v, top, grown);
        let all = v.sleeve();
        a.form(&all, &m, if whole { None } else { Some((v.upper.line.at(0.12), v.upper.line.at(0.8))) });
        let low = &v.rest[0];
        if !whole && !v.front {
            // folded back over the shoulder, the lower arm lies where the upper one grows out of the body: it does not fade there
            for q in &v.rest {
                a.clip(&q.shape, |a| a.form(&all, &m, None));
            }
        }
        if self.wear == Wear::Jacket {
            let far = top.base != self.top.base;
            let s = if far { Mat { light: self.shirt.base, base: mixc(self.shirt.base, self.shirt.dark, 0.5), ..self.shirt } } else { self.shirt };
            let grow = if whole { None } else { Some((v.upper.line.at(0.0), v.upper.line.at(0.3))) };
            a.clip(&v.yoke(), |a| a.form(&all, &s.round(30.0).seed(i as i32 + 3), grow));
            a.clip(&v.upper.shape, |a| {
                a.pen(&line(&[v.upper.across(0.36, -1.0), v.upper.across(0.39, 0.0), v.upper.across(0.36, 1.0)]), w * 0.7, s.deep)
            });
        }
        // the pattern of the cloth begins at the seam of the shoulder: before it the sleeve grows out of the trunk
        let set = self.under(v, grown).map_or(0.0, |(_, k)| k);
        let print = |a: &mut Art, q: &Piece, from: f32, before: f32| {
            let Some(f) = self.pattern else { return };
            let edge = if from > 0.0 { q.from(from) } else { q.shape.clone() };
            a.clip(&edge, |a| a.clip(&q.shape, |a| a.form(&all, &m, None)));
            let long = q.long().max(1.0);
            let place = |u: f32, x: f32| on_limb(&q.line, long, u - before / long, q.wide(u.clamp(0.0, 1.0)) * x);
            a.clip(&q.shape, |a| self.printed(a, f, &edge, top, Cloth::new(Part::Sleeve, 0.0, [long, 2.0 * q.r[4], 0.0], &place)));
            if from > 0.0 {
                let seam = [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(|x| q.across(from - 0.05 * (1.0 - x * x), x));
                a.fade(1.0 - set, |a| a.clip(&q.shape, |a| a.pen(&line(&seam), w * 0.6, top.deep)));
            }
        };
        let root = if whole { 0.0 } else { 0.17 };
        self.shoulder_print(a, v, top, grown);
        let print_low = |a: &mut Art| v.rest.iter().take(1).for_each(|q| print(a, q, 0.0, 0.0));
        // edges; on the inside of the elbow the line of the one stops where the other begins
        let gap = (v.bend * 0.5).tan().min(1.3);
        let short = |q: &Piece, r: f32| (r * gap / q.long().max(1.0)).min(1.0);
        let upper_edge = |a: &mut Art| {
            for x in [v.inner, -v.inner] {
                let to = if x == v.inner { 1.0 - short(&v.upper, v.upper.r[8]) * 0.9 } else { 1.0 };
                v.upper.edge(a, &m, x, 0.34, to, w * 0.95);
            }
        };
        let lower_edge = |a: &mut Art| {
            for x in [v.inner, -v.inner] {
                // it lies over the upper arm, so its line goes on for a while, but not around the elbow
                let from = if x == v.inner { (short(low, low.r[0]) * 0.75).min(0.8) } else { 0.12 };
                low.edge(a, &m, x, from, 1.0, w * 0.95);
            }
        };
        if v.front {
            print(a, &v.upper, root, 0.0);
            upper_edge(a);
            if v.bend > 0.3 {
                // the shadow of the lower arm on the upper one, then the lower arm itself, grown out of the elbow
                a.clip(&v.upper.shape, |a| a.soft(&low.shape.mv(4.0, 9.0), top.deep, 0.4 * smooth(0.3, 1.2, v.bend), 6.0));
                let over: Vec<&Shape> = v.rest.iter().map(|q| &q.shape).collect();
                for s in &over {
                    a.clip(s, |a| a.form(&all, &m, None));
                }
                a.form(&over, &m, Some((low.line.at(0.0), low.line.at(0.4))));
            }
            print_low(a);
            lower_edge(a);
        } else {
            print_low(a);
            lower_edge(a);
            if v.bend > 0.3 {
                a.clip(&v.upper.from(0.76), |a| a.form(&all, &m, None));
            }
            print(a, &v.upper, root, 0.0);
            upper_edge(a);
        }
        self.folds(a, v, top);
        if open && self.gloves.is_some() {
            // the cuff of the glove shuts the sleeve
            self.palm(a, pose, b, i, skin, Seen::All);
        } else if open {
            // we look into the sleeve, and the lower arm comes out of it, dark at first, and grows into the hand
            self.opening(a, last, top);
            let (own, bare) = (skin.round(17.0).seed(i as i32), &v.bare.shape);
            let (c, d, r) = (last.line.pts[8], last.dir(), last.r[8]);
            // one window for all of it: the hole and what is in front of it
            let hole = last.mouth(0.8);
            let seen = hull([hole.pts.clone(), hole.mv(d[0] * 200.0, d[1] * 200.0).pts].concat());
            a.lines = 902_300 + i as i32 * 500;
            a.clip(&seen, |a| a.contour(bare, &own, w * 1.6));
            self.palm(a, pose, b, i, skin, Seen::Ink);
            let (at, _) = self.palm_seen(a, b, i);
            let palm = self.grip(pose, i).flat().aff(at);
            a.clip(&seen, |a| a.form(&[bare, &palm], &own, None));
            self.palm(a, pose, b, i, skin, Seen::Flesh);
            self.grow_palm(a, bare, &palm, at, &own);
            // over the hairline at the back end of the palm
            a.clip(&board(-60.0, -80.0, 62.0, 160.0, 0.0, 1).aff(at), |a| a.clip(&seen, |a| a.form(&[bare, &palm], &own, None)));
            // the shade of the sleeve on it, once and last
            // it falls on the side of the elbow; when the arm points at us that is the side where the hand is not
            let (to, e) = (at.go(p(100.0, 0.0)), at.go(p(0.0, 0.0)));
            let (u, l) = (smooth(0.5, 0.95, last.to_us), dist(to, e).max(1.0));
            let d = mix2(d, p((to[0] - e[0]) / l, (to[1] - e[1]) / l), u);
            let long = hull([bare.pts.clone(), bare.mv(d[0] * r * 0.8, d[1] * r * 0.8).pts].concat());
            let shade = oval(p(c[0] - d[0] * r * 0.75, c[1] - d[1] * r * 0.75), r * 0.7, r * 0.7);
            a.clip(&seen, |a| a.clip(&long, |a| a.soft(&shade, mixc(top.deep, skin.deep, 0.65), 0.85, r * 0.36)));
        }
    }

    /// The lower arm with its sleeve, and the hand.
    pub(super) fn forearm(&self, a: &mut Art, pose: &Pose, b: &Bones, i: usize, v: &Arm) -> [Shape; 2] {
        let rest: Vec<P> = match &v.flesh {
            Some([_, low]) => low.shape.pts.clone(),
            None => v.rest.iter().flat_map(|q| q.shape.pts.clone()).collect(),
        };
        let (at, _) = self.palm_seen(a, b, i);
        [hull(rest), self.grip(pose, i).whole().aff(at)]
    }

    /// The root of the palm belongs to the wrist: the relief of the one goes over into that of the other.
    fn grow_palm(&self, a: &mut Art, wrist: &Shape, palm: &Shape, at: Aff, own: &Mat) {
        if self.gloves.is_some() {
            return;
        }
        let way = Some((at.go(p(50.0, 0.0)), at.go(p(4.0, 0.0))));
        a.clip(&board(-60.0, -80.0, 112.0, 160.0, 0.0, 1).aff(at), |a| a.clip(palm, |a| a.form(&[wrist, palm], own, way)));
    }
    /// The body under an arm that grows out of it, and how much of it the arm covers with its own cloth.
    fn under<'a>(&self, v: &Arm, grown: Grown<'a>) -> Option<(&'a Shape, f32)> {
        match grown {
            Grown::Over(trunk) | Grown::Own(trunk, _) => Some((trunk, 1.0)),
            // short in the picture, it has no room to grow out of the body softly
            // nor may the cloth beside a naked shoulder shine through it
            Grown::On(trunk) => Some((trunk, if self.wear == Wear::Tank { 1.0 } else { smooth(0.2, 0.4, v.upper.to_us.abs()) })),
            Grown::Free => None,
        }
    }
    /// The pattern on the shoulder of an arm that covers the body there: a sleeve that is set in, with its seam.
    fn shoulder_print(&self, a: &mut Art, v: &Arm, top: &Mat, grown: Grown) {
        let (Some(f), Some((_, k))) = (self.pattern, self.under(v, grown)) else { return };
        let q = &v.upper;
        let long = q.long().max(1.0);
        let place = |u: f32, x: f32| on_limb(&q.line, long, u, q.wide(u.clamp(0.0, 1.0)) * x);
        let (seam, sleeve) = v.set_in();
        a.fade(k, |a| {
            a.clip(&sleeve, |a| self.printed(a, f, &q.shape, top, Cloth::new(Part::Sleeve, 0.0, [long, 2.0 * q.r[4], 0.0], &place)));
            a.clip(&q.shape, |a| a.pen(&line(&seam), self.line * 0.9, top.deep));
        });
    }
    fn under_arm(&self, a: &mut Art, v: &Arm, top: &Mat, grown: Grown) {
        let Some((trunk, k)) = self.under(v, grown) else { return };
        // the same strokes and stains as on the trunk itself, or one sees a patch
        let (own, round) = if let Grown::Own(_, m) = grown { (m, top.round) } else { (Aff::id(), 46.0) };
        let (trunk, upper) = (&trunk.aff(own), &v.upper.shape.aff(own));
        let paint = |a: &mut Art| a.fade(k, |a| a.with(own.inv(), |a| a.clip(upper, |a| a.form(&[trunk, upper], &top.round(round), None))));
        if self.pattern.is_some() {
            // inside of the seam the trunk keeps its own cloth
            a.clip(&v.set_in().1, paint);
        } else {
            paint(a);
        }
    }

    /// The end of a sleeve that points at us: a rim as thick as the cloth, and the dark inside.
    fn opening(&self, a: &mut Art, q: &Piece, top: &Mat) {
        let w = self.line;
        a.obj(&q.mouth(1.0), &Mat { light: mixc(top.light, top.base, 0.4), ..*top }.round(6.0), w * 0.8);
        let hole = q.mouth(0.8);
        a.tone(&hole, mixc(top.deep, top.dark, 0.45), 1.0);
        // no light gets far into it
        let (c, r) = (q.line.pts[8], q.r[8]);
        a.clip(&hole, |a| {
            a.soft(&oval(p(c[0] - 0.1 * r, c[1] - 0.25 * r), r * 0.8, r * 0.66), mixc(top.deep, [0.04, 0.02, 0.06], 0.45), 0.8, r * 0.3)
        });
        a.pen(&hole, w * 0.55, a.ink);
    }

    /// Cloth gathers in the elbow and above the hand.
    fn folds(&self, a: &mut Art, v: &Arm, top: &Mat) {
        let (w, low) = (self.line, &v.rest[0]);
        // what points at us shows no folds along itself
        let seen = smooth(0.25, 0.65, low.long() / (146.0 * self.trunk * self.arm));
        if self.wear == Wear::Shell {
            // a ring on each side of the elbow, one above the hand
            for (q, u) in [(&v.upper, 0.84), (low, 0.16), (low, 0.86)] {
                if q.long() > 40.0 {
                    a.clip(&q.shape, |a| a.pen(&line(&[q.across(u, -1.0), q.across(u + 0.03, 0.0), q.across(u, 1.0)]), w * 0.8, top.deep));
                }
            }
            return;
        }
        let deepness = smooth(0.25, 0.9, v.bend) * (1.0 - 0.6 * smooth(1.4, 1.9, v.bend)) * seen;
        a.clip(&low.shape, |a| {
            for (u, x, z) in [(0.05, 0.1, 0.16), (0.14, 0.0, 0.3), (0.24, 0.3, 0.44)] {
                let l = [low.across(u, v.inner), low.across(lerp(u, z, 0.4), v.inner * lerp(1.0, x, 0.6)), low.across(z, v.inner * x)];
                a.brush(&line(&l), &Brush::of(top.deep, 9.0).a(0.75 * deepness).dry(0.1).taper(0.05, 0.75));
            }
            for (u, x) in [(0.78, 1.0f32), (0.66, -1.0)] {
                let l = [low.across(u, x), low.across(u + 0.04, x * 0.6), low.across(u + 0.03, x * 0.15)];
                a.brush(&line(&l), &Brush::of(top.dark, 12.0).a(0.65 * seen).dry(0.1).taper(0.1, 0.8));
            }
        });
        // the knitted end of a sleeve, or its turned-up edge
        match v.rest.get(1) {
            Some(c) => {
                a.pen(&line(&[c.across(0.1, -1.0), c.across(0.16, 0.0), c.across(0.1, 1.0)]), w * 0.65, top.deep);
                for x in [-0.72, -0.36, 0.0, 0.36, 0.72] {
                    a.pen(&line(&[c.across(0.24, x), c.across(0.55, x), c.across(0.88, x)]), w * 0.42 * seen.max(0.2), top.dark);
                }
                for x in [-1.0, 1.0] {
                    c.edge(a, top, x, 0.08, 1.0, w * 0.8);
                }
            }
            None if self.gloves.is_some() => {}
            None => a.pen(&line(&[low.across(0.76, -1.0), low.across(0.79, 0.0), low.across(0.76, 1.0)]), w * 0.6 * seen.max(0.2), top.deep),
        }
    }

    /// No sleeve at all: shoulder, upper and lower arm and hand are one skin.
    #[allow(clippy::too_many_arguments)]
    fn bare_arm(&self, a: &mut Art, pose: &Pose, b: &Bones, i: usize, v: &Arm, f: &[Piece; 2], skin: &Mat, grown: Grown) {
        let w = self.line;
        let whole = matches!(grown, Grown::Free);
        let [up, low] = f;
        let own = skin.round(24.0).seed(i as i32 + 3);
        let start = 902_000 + i as i32 * 500;
        let gap = (v.bend * 0.5).tan().min(1.3);
        let shut = |q: &Piece, r: f32| (r * gap / q.long().max(1.0)).min(1.0);
        let on = smooth(0.2, 0.7, self.muscle);
        let upper = |a: &mut Art| {
            a.lines = start;
            a.contour(&if whole { up.shape.clone() } else { up.from(0.7) }, &own, w * 1.9);
            self.under_arm(a, v, skin, grown);
            a.form(&[&up.shape], &own, if whole { None } else { Some((up.line.at(0.0), up.line.at(0.3))) });
        };
        let upper_edge = |a: &mut Art| {
            a.lines = start + 60;
            for x in [v.inner, -v.inner] {
                let to = if x == v.inner { 1.0 - shut(up, up.r[8]) * 0.9 } else { 1.0 };
                up.edge(a, &own, x, 0.3, to, w * 0.95);
            }
            // where the shoulder ends, and the hill of the biceps
            let deep = mixc(skin.dark, skin.deep, 0.5);
            let seen = on * smooth(0.25, 0.6, up.long() / (160.0 * self.trunk * self.arm));
            if seen > 0.0 {
                a.clip(&up.shape, |a| {
                    a.pen(&line(&[up.across(0.2, -0.95), up.across(0.36, -0.45), up.across(0.41, 0.05), up.across(0.34, 0.5)]), w * 0.7 * seen, deep);
                    a.pen(&line(&[up.across(0.42, v.inner * 0.5), up.across(0.6, v.inner * 0.12), up.across(0.82, v.inner * 0.3)]), w * 0.7 * seen, deep);
                });
            }
        };
        let hand = |a: &mut Art| {
            self.palm(a, pose, b, i, skin, Seen::Flesh);
            let (at, _) = self.palm_seen(a, b, i);
            let palm = self.grip(pose, i).flat().aff(at);
            let thin = own.round(17.0);
            a.clip(&board(-52.0, -60.0, 56.0, 120.0, 0.0, 1).aff(at), |a| a.form(&[&low.shape, &palm], &thin, None));
            self.grow_palm(a, &low.shape, &palm, at, &thin);
        };
        let ink = |a: &mut Art| {
            a.lines = start + 300;
            a.contour(&low.shape, &own, w * 1.8);
            self.palm(a, pose, b, i, skin, Seen::Ink);
        };
        let lower_edge = |a: &mut Art| {
            a.lines = start + 340;
            low.edge(a, &own, v.inner, (shut(low, low.r[0]) * 0.8).clamp(0.06, 0.8), 0.96, w * 0.8);
            low.edge(a, &own, -v.inner, 0.12, 0.96, w * 0.8);
        };
        if v.front {
            upper(a);
            upper_edge(a);
            ink(a);
            // the shadow of the lower arm on the upper one, then the lower arm, grown out of the elbow
            if v.bend > 0.3 {
                a.clip(&up.shape, |a| a.soft(&low.shape.mv(4.0, 9.0), skin.deep, 0.4 * smooth(0.3, 1.2, v.bend), 6.0));
            }
            a.form(&[&low.shape], &own, None);
            a.clip(&up.from(0.72), |a| a.form(&[&up.shape, &low.shape], &own, Some((up.line.at(0.72), up.line.at(0.95)))));
            a.clip(&low.shape, |a| a.form(&[&up.shape, &low.shape], &own, Some((low.line.at(0.5), low.line.at(0.2)))));
            hand(a);
            lower_edge(a);
        } else {
            ink(a);
            a.form(&[&low.shape], &own, None);
            hand(a);
            lower_edge(a);
            upper(a);
            a.clip(&low.shape, |a| a.form(&[&up.shape, &low.shape], &own, Some((low.line.at(0.45), low.line.at(0.1)))));
            upper_edge(a);
        }
    }

    /// Short sleeves: the arm comes out of them, and the hand grows out of the arm without a line between them.
    #[allow(clippy::too_many_arguments)]
    fn naked_arm(&self, a: &mut Art, pose: &Pose, b: &Bones, i: usize, v: &Arm, f: &[Piece; 2], top: &Mat, skin: &Mat, grown: Grown) {
        let w = self.line;
        let whole = matches!(grown, Grown::Free);
        let [up, low] = f;
        let own = skin.round(17.0).seed(i as i32);
        let stump = up.from(0.4);
        let open = gate!(a, i, v.upper.to_us > 0.12);
        let start = 902_000 + i as i32 * 500;
        // the outline of lower arm and hand together, and their flesh with one relief across the wrist
        let ink = |a: &mut Art| {
            a.lines = start + 300;
            a.contour(&low.shape, &own, w * 1.8);
            self.palm(a, pose, b, i, skin, Seen::Ink);
        };
        let hand = |a: &mut Art| {
            self.palm(a, pose, b, i, skin, Seen::Flesh);
            let (at, _) = self.palm_seen(a, b, i);
            let palm = self.grip(pose, i).flat().aff(at);
            a.clip(&board(-52.0, -60.0, 56.0, 120.0, 0.0, 1).aff(at), |a| a.form(&[&low.shape, &palm], &own, None));
            self.grow_palm(a, &low.shape, &palm, at, &own);
        };
        let gap = (v.bend * 0.5).tan().min(1.3) * low.r[0] / low.long().max(1.0);
        let edges = |a: &mut Art| {
            // the edge of the lower arm, also where it lies over the upper one
            low.edge(a, &own, v.inner, (gap * 0.85).clamp(0.06, 0.8), 0.96, w * 0.8);
            low.edge(a, &own, -v.inner, 0.14, 0.96, w * 0.8);
        };
        if !v.front {
            ink(a);
            if !open {
                a.contour(&stump, &own, w * 1.8);
            }
            a.form(&if open { vec![&low.shape] } else { vec![&stump, &low.shape] }, &own, None);
            hand(a);
            edges(a);
        } else if !open {
            a.lines = start + 200;
            a.contour(&stump, &own, w * 1.8);
            a.form(&[&stump], &own, None);
        }
        // the sleeve
        a.lines = start;
        let m = top.round(34.0).seed(i as i32 + 3);
        a.contour(&if whole { v.upper.shape.clone() } else { v.upper.from(0.7) }, &m, w * 1.9);
        self.under_arm(a, v, top, grown);
        a.form(&[&v.upper.shape], &m, if whole { None } else { Some((v.upper.line.at(0.1), v.upper.line.at(0.7))) });
        if let Some(f) = self.pattern {
            let q = &v.upper;
            self.shoulder_print(a, v, top, grown);
            let edge = if whole { q.shape.clone() } else { q.from(0.2) };
            a.clip(&edge, |a| a.clip(&q.shape, |a| a.form(&[&q.shape], &m, None)));
            let place = |u: f32, x: f32| on_limb(&q.line, q.long().max(1.0), u, q.wide(u.clamp(0.0, 1.0)) * x);
            a.clip(&q.shape, |a| self.printed(a, f, &edge, top, Cloth::new(Part::Sleeve, 0.0, [q.long().max(1.0), 2.0 * q.r[4], 0.0], &place)));
            if !whole {
                let seam = [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(|x| q.across(0.2 - 0.06 * (1.0 - x * x), x));
                a.fade(1.0 - self.under(v, grown).map_or(0.0, |(_, k)| k), |a| a.clip(&q.shape, |a| a.pen(&line(&seam), w * 0.6, top.deep)));
            }
        }
        for x in [-1.0, 1.0] {
            v.upper.edge(a, &m, x, 0.4, 1.0, w * 0.95);
        }
        let bow = |x: f32| v.upper.across(0.86 + v.upper.to_us * 0.12 * (1.0 - x * x), x);
        a.clip(&v.upper.shape, |a| a.pen(&line(&[-1.0, -0.5, 0.0, 0.5, 1.0].map(bow)), w * 0.5, top.deep));
        if open {
            // we look into it, and the arm comes out
            self.opening(a, &v.upper, top);
            a.contour(&stump, &own, w * 1.8);
            if v.front {
                a.form(&[&stump], &own, None);
            } else {
                a.clip(&stump, |a| a.form(&[&stump, &low.shape], &own, None));
            }
        } else {
            // the shadow of the sleeve on the arm
            let shade = |a: &mut Art| a.soft(&v.upper.mouth(1.0).mv(3.0, 8.0), skin.deep, 0.5, 6.0);
            a.clip(&stump, |a| a.clip(&v.upper.beyond(), shade));
        }
        if v.front {
            ink(a);
            a.form(&[&stump, &low.shape], &own, None);
            hand(a);
            edges(a);
        }
    }
}
