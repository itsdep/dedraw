//! Things with a front, sides and a top: built from a few bodies, painted like everything else, and turned as one likes.
//!
//! Measures are those of the room in `space.rs`: x to the right, y up, z towards the one who looks; the foot stands on y = 0.
use crate::art::{hex, mixc, Art, Mat, C};
use crate::geom::*;
use crate::space::{Eye, V};
use crate::text::Font;
use std::f32::consts::PI;
use std::sync::Arc;

fn add(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn times(a: V, k: f32) -> V {
    a.map(|v| v * k)
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    times(a, 1.0 / dot(a, a).sqrt().max(1e-6))
}

/// The sides of a body, for [`Solid::on`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
    /// once around a turned body: x runs along its skin, 0 is the middle of the front
    Skin,
}

/// One side of a body as it is seen now. Draw on it in its own measures: x to the right, y down, (0, 0) is its left upper corner.
pub struct Pane<'a> {
    eye: &'a Sight<'a>,
    at: At,
    pub wide: f32,
    pub high: f32,
    /// how large one unit is in the scene
    pub k: f32,
    /// how much lighter (up to 1) or darker (down to -1) this side is than one that looks straight at us
    pub tone: f32,
}
/// An eye, and how large the thing is that it looks at: a cup and a house are drawn by the same hand.
#[derive(Clone, Copy)]
struct Sight<'a> {
    eye: &'a Eye,
    size: f32,
}
impl std::ops::Deref for Sight<'_> {
    type Target = Eye;
    fn deref(&self) -> &Eye {
        self.eye
    }
}
impl Sight<'_> {
    /// How wide a line of 5 is on this thing, when one of its units is `k` of the scene.
    fn line(&self, k: f32) -> f32 {
        (self.size * k / 500.0).sqrt().clamp(0.22, 1.5)
    }
}
enum At {
    Flat { o: V, u: V, v: V },
    /// foot, axis, the two directions across, and the radius at every height
    Skin { foot: V, axis: V, front: V, right: V, high: f32, radius: Vec<(f32, f32)> },
}
impl Pane<'_> {
    /// Where a point of the side is in the scene.
    pub fn go(&self, q: P) -> P {
        see(self.eye, self.place(q))
    }
    fn place(&self, q: P) -> V {
        match &self.at {
            At::Flat { o, u, v } => add(*o, add(times(*u, q[0]), times(*v, q[1]))),
            At::Skin { foot, axis, front, right, high, radius } => {
                let h = high - q[1];
                let r = along(radius, h);
                let (s, c) = (q[0] / r.max(1.0)).sin_cos();
                add(add(*foot, times(*axis, h)), add(times(*front, r * c), times(*right, r * s)))
            }
        }
    }
    /// A shape drawn on this side, as it is seen in the scene.
    pub fn shape(&self, s: &Shape) -> Shape {
        let s = fine(s, 0.12 * self.wide.max(self.high));
        match &self.at {
            At::Flat { .. } => s.map(|q| self.go(q)),
            // what lies round the corner ends at the edge that one sees
            At::Skin { radius, high, .. } => {
                let c = s.center();
                let r = along(radius, high - c[1]).max(1.0);
                let mid = (c[0] / r - self.eye.turn + PI).rem_euclid(2.0 * PI) - PI;
                s.map(|q| self.go(p((self.eye.turn + (mid + (q[0] - c[0]) / r).clamp(-1.5, 1.5)) * along(radius, high - q[1]).max(1.0), q[1])))
            }
        }
    }
    /// On a skin: x of the line that looks straight at us.
    pub fn eye_x(&self) -> f32 {
        self.eye.turn * self.round_at(self.high / 2.0)
    }
    /// On a skin: the radius of the body at y.
    pub fn round_at(&self, y: f32) -> f32 {
        match &self.at {
            At::Skin { radius, high, .. } => along(radius, high - y),
            At::Flat { .. } => 1.0,
        }
    }
    /// On a skin: a stripe that runs over many heights around the angle `mid`. Give every point as angle times the radius there.
    pub fn gore(&self, pts: &[P], mid: f32) -> Shape {
        let m = (mid - self.eye.turn + PI).rem_euclid(2.0 * PI) - PI;
        let go = |q: &P| {
            let r = self.round_at(q[1]).max(0.01);
            self.go(p((self.eye.turn + (m + q[0] / r - mid).clamp(-1.55, 1.55)) * r.max(1.0), q[1]))
        };
        Shape { pts: pts.iter().map(go).collect(), closed: true }
    }
    /// A material in the light of this side.
    pub fn mat(&self, m: &Mat) -> Mat {
        let m = toned(m, self.tone);
        m.round(m.round * self.k)
    }
    /// A colour in the light of this side.
    pub fn color(&self, c: &str) -> C {
        toned(&Mat::new(c), self.tone).base
    }
    /// The frame of this side around one of its points: `a.with(face.frame(q), |a| ...)` draws anything there, lying on it.
    pub fn frame(&self, q: P) -> Aff {
        let (o, x, y) = (self.go(q), self.go(p(q[0] + 1.0, q[1])), self.go(p(q[0], q[1] + 1.0)));
        Aff([x[0] - o[0], x[1] - o[1], y[0] - o[0], y[1] - o[1], o[0], o[1]])
    }
    /// A flat patch of colour on it.
    pub fn tone(&self, a: &mut Art, s: &Shape, c: &str, alpha: f32) {
        a.tone(&self.shape(s), self.color(c), alpha);
    }
    /// A thing that lies on it, with an outline.
    pub fn obj(&self, a: &mut Art, s: &Shape, m: &Mat, width: f32) {
        a.obj(&self.shape(s), &self.mat(m), width * self.eye.line(self.k));
    }
    pub fn pen(&self, a: &mut Art, s: &Shape, width: f32, c: &str) {
        a.pen(&self.shape(s), width * self.k, self.color(c));
    }
    /// Words on it, centred, `at` is the baseline.
    pub fn words(&self, a: &mut Art, f: &Font, text: &str, at: P, size: f32, c: &str) {
        let c = self.color(c);
        a.with(self.frame(at), |a| a.words(f, text, p(0.0, 0.0), size, c));
    }
}
type Drawing = Arc<dyn Fn(&mut Art, &Pane) + Send + Sync>;

#[derive(Clone)]
enum Body {
    /// left upper front corner, and the ways to the right, down and back
    Brick { o: V, u: V, v: V, w: V },
    Pillow { lo: V, hi: V, r: f32 },
    /// a flat shape with thickness along an axis: 2 it is seen from the front, 0 from the right side, 1 from above
    Cut { shape: Shape, axis: usize, from: f32, to: f32 },
    /// a flat drawing without a body of its own: left upper corner, the ways to the right and down
    Sheet { o: V, u: V, v: V },
    /// rings along an axis: height and radius
    Turned { foot: V, axis: V, rings: Vec<(f32, f32)>, inside: Option<(Mat, f32, Option<Mat>)> },
    Ball { mid: V, r: V },
    /// two bodies as flat drawings that always look at us: leaves, smoke
    Card { mid: V, wide: f32, high: f32 },
}
#[derive(Clone)]
struct Part {
    body: Body,
    mat: Mat,
    line: f32,
    on: Vec<(Side, Drawing)>,
    lo: V,
    hi: V,
    /// how large the thing is to which it belongs, 0 if that is the whole
    size: f32,
}

/// A thing built from bodies. Every call puts one more there and gives the thing back, `on` draws on the last one.
#[derive(Clone, Default)]
pub struct Solid {
    parts: Vec<Part>,
    /// how strong the shadow under it is
    shadow: Option<f32>,
}

fn see(eye: &Sight, q: V) -> P {
    // a hand that draws does not draw with a ruler
    let l = eye.size / 9.0;
    let w = |s: i32| if l > 0.0 { (noise(q[0] / l + q[2] / l * 0.8, q[1] / l * 0.9 - q[2] / l * 0.7, s) - 0.5) * l * 0.075 } else { 0.0 };
    let q = [q[0] + w(31), q[1] + w(32), q[2]];
    let d = eye.depth(q).max(1.0);
    let (s, c) = eye.turn.sin_cos();
    let k = eye.zoom / d;
    p(eye.mid[0] + ((q[0] - eye.at[0]) * c - (q[2] - eye.at[2]) * s) * k, eye.mid[1] - (q[1] - eye.at[1]) * k)
}
fn along(rings: &[(f32, f32)], h: f32) -> f32 {
    for w in rings.windows(2) {
        let (a, b) = (w[0], w[1]);
        if h <= b.0 {
            return lerp(a.1, b.1, clamp01((h - a.0) / (b.0 - a.0).max(1e-3)));
        }
    }
    rings.last().map_or(1.0, |r| r.1)
}
/// The same shape with points at least so near to each other, so that a straight edge may bend.
fn fine(s: &Shape, step: f32) -> Shape {
    let n = s.pts.len();
    let mut out = vec![];
    for i in 0..if s.closed { n } else { n - 1 } {
        let (a, b) = (s.pts[i], s.pts[(i + 1) % n]);
        let m = (dist(a, b) / step.max(1.0)).ceil().clamp(1.0, 40.0) as usize;
        out.extend((0..m).map(|j| mix2(a, b, j as f32 / m as f32)));
    }
    if !s.closed {
        out.push(s.pts[n - 1]);
    }
    Shape { pts: out, closed: s.closed }
}
/// A material that is turned to the light (`by` up to 1) or away from it (down to -1).
pub fn toned(m: &Mat, by: f32) -> Mat {
    let mut n = *m;
    if by < 0.0 {
        let u = (-by).min(1.0);
        n.light = mixc(m.light, m.base, u);
        n.base = mixc(m.base, m.dark, u * 0.95);
        n.dark = mixc(m.dark, m.deep, u * 0.7);
    } else {
        let u = by.min(1.0);
        n.dark = mixc(m.dark, m.base, u * 0.6);
        n.base = mixc(m.base, m.light, u * 0.75);
        n.light = mixc(m.light, [1.0, 0.99, 0.94], u * 0.4);
    }
    n
}
fn ring(mid: V, axis: V, r: f32) -> Vec<V> {
    let (x, y) = across(axis);
    (0..28).map(|i| (i as f32 / 28.0 * 2.0 * PI).sin_cos()).map(|(s, c)| add(mid, add(times(x, r * c), times(y, r * s)))).collect()
}
/// Two directions square to an axis: the front and the right one if it stands upright.
fn across(axis: V) -> (V, V) {
    let up = unit(axis);
    let front = if up[2].abs() > 0.9 { [0.0, -up[2].signum(), 0.0] } else { [0.0, 0.0, 1.0] };
    let front = unit(sub(front, times(up, dot(front, up))));
    (front, cross(up, front))
}

impl Solid {
    pub fn new() -> Solid {
        Solid::default()
    }
    fn put(mut self, body: Body, m: &Mat, lo: V, hi: V) -> Solid {
        self.parts.push(Part { body, mat: *m, line: 5.0, on: vec![], lo, hi, size: 0.0 });
        self
    }
    /// A box between two corners: left lower back, right upper front.
    pub fn block(self, lo: V, hi: V, m: &Mat) -> Solid {
        let d = sub(hi, lo);
        self.put(Body::Brick { o: [lo[0], hi[1], hi[2]], u: [d[0], 0.0, 0.0], v: [0.0, -d[1], 0.0], w: [0.0, 0.0, -d[2]] }, m, lo, hi)
    }
    /// A box that stands at an angle: its left upper front corner, and the ways to the right, down and back. A roof, an open lid, a ramp.
    pub fn slat(self, o: V, u: V, v: V, w: V, m: &Mat) -> Solid {
        let all: Vec<V> = (0..8).map(|i| add(o, add(times(u, (i & 1) as f32), add(times(v, (i >> 1 & 1) as f32), times(w, (i >> 2) as f32))))).collect();
        let (lo, hi) = bounds(&all);
        self.put(Body::Brick { o, u, v, w }, m, lo, hi)
    }
    /// A box with round edges: a cushion, a loaf, a bus.
    pub fn pillow(self, lo: V, hi: V, r: f32, m: &Mat) -> Solid {
        let least = sub(hi, lo).into_iter().fold(f32::MAX, f32::min);
        self.put(Body::Pillow { lo, hi, r: r.min(least * 0.5) }, m, lo, hi)
    }
    /// A flat shape with thickness, seen from the front: drawn as always, y goes down, y = 0 is the ground. From `back` to `front` along z.
    pub fn cut(self, shape: &Shape, back: f32, front: f32, m: &Mat) -> Solid {
        let [x0, y0, x1, y1] = shape.bounds();
        self.put(Body::Cut { shape: shape.clone(), axis: 2, from: back, to: front }, m, [x0, -y1, back], [x1, -y0, front])
    }
    /// The same seen from the right side (from +x), with its thickness from `left` to `right`.
    pub fn cut_across(self, shape: &Shape, left: f32, right: f32, m: &Mat) -> Solid {
        let [x0, y0, x1, y1] = shape.bounds();
        self.put(Body::Cut { shape: shape.clone(), axis: 0, from: left, to: right }, m, [left, -y1, -x1], [right, -y0, -x0])
    }
    /// The same lying: seen from above, y of the shape comes towards us (+z), from the height `low` to `high`.
    pub fn cut_flat(self, shape: &Shape, low: f32, high: f32, m: &Mat) -> Solid {
        let [x0, y0, x1, y1] = shape.bounds();
        self.put(Body::Cut { shape: shape.clone(), axis: 1, from: low, to: high }, m, [x0, low, y0], [x1, high, y1])
    }
    /// A flat drawing in the room without a body: a wheel of wire, a flag, a fence. Its left upper corner, the ways to the right and down. Draw it
    /// with [`Solid::on`], `Side::Front`; from behind one sees it the other way round.
    pub fn sheet(self, o: V, u: V, v: V) -> Solid {
        let (lo, hi) = bounds(&[o, add(o, u), add(o, v), add(add(o, u), v)]);
        self.put(Body::Sheet { o, u, v }, &Mat::new("#808080"), lo, hi)
    }
    /// A round body that stands on `foot`: height and radius of its rings from below: a cup, a bottle, a lamp, a trunk.
    pub fn turned(self, foot: V, rings: &[(f32, f32)], m: &Mat) -> Solid {
        self.turned_along(foot, [0.0, 1.0, 0.0], rings, m)
    }
    /// The last turned body has no edges: its rings flow into each other. A bulb, a bun, a balloon.
    pub fn smooth(mut self) -> Solid {
        if let Some(Part { body: Body::Turned { rings, .. }, .. }) = self.parts.last_mut() {
            let n = rings.len();
            let at = |i: i32| rings[i.clamp(0, n as i32 - 1) as usize];
            let mut out = vec![rings[0]];
            for i in 0..n as i32 - 1 {
                let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
                for j in 1..=5 {
                    let u = j as f32 / 5.0;
                    let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u + (3.0 * b - a - 3.0 * c + d) * u * u * u);
                    out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1).max(0.0)));
                }
            }
            *rings = out;
        }
        self
    }
    /// The same along any direction: a wheel, a lens, a pencil that lies.
    pub fn turned_along(self, foot: V, axis: V, rings: &[(f32, f32)], m: &Mat) -> Solid {
        let axis = unit(axis);
        let all: Vec<V> = rings.iter().flat_map(|r| ring(add(foot, times(axis, r.0)), axis, r.1)).collect();
        let (lo, hi) = bounds(&all);
        self.put(Body::Turned { foot, axis, rings: rings.to_vec(), inside: None }, m, lo, hi)
    }
    /// A leg, a post, a pole from one place to the other.
    pub fn pole(self, from: V, to: V, r: f32, m: &Mat) -> Solid {
        let d = sub(to, from);
        self.turned_along(from, d, &[(0.0, r), (dot(d, d).sqrt(), r)], m)
    }
    /// The last turned body is open at its end: what it is made of inside, how high it is filled (its own height), and with what.
    pub fn open(mut self, inner: &Mat, level: f32, fill: Option<&Mat>) -> Solid {
        if let Some(Part { body: Body::Turned { inside, .. }, .. }) = self.parts.last_mut() {
            *inside = Some((*inner, level, fill.copied()));
        }
        self
    }
    pub fn ball(self, mid: V, r: f32, m: &Mat) -> Solid {
        self.egg(mid, [r, r, r], m)
    }
    /// A ball with a radius of its own along every direction.
    pub fn egg(self, mid: V, r: V, m: &Mat) -> Solid {
        self.put(Body::Ball { mid, r }, m, sub(mid, r), add(mid, r))
    }
    /// A flat drawing that always looks at us: leaves of a plant, a flame, smoke. Draw it with [`Solid::on`], `Side::Front`.
    pub fn card(self, mid: V, wide: f32, high: f32) -> Solid {
        let r = [wide / 2.0, high / 2.0, wide / 2.0];
        self.put(Body::Card { mid, wide, high }, &Mat::new("#808080"), sub(mid, r), add(mid, r))
    }
    /// Draw on a side of the last body: `.on(Side::Front, |a, f| f.words(a, &font, "Hi", p(f.wide / 2.0, 90.0), 60.0, "#fff"))`.
    pub fn on(mut self, side: Side, f: impl Fn(&mut Art, &Pane) + Send + Sync + 'static) -> Solid {
        if let Some(q) = self.parts.last_mut() {
            q.on.push((side, Arc::new(f)));
        }
        self
    }
    /// How wide the outline of the last body is, 5 if nothing is said.
    pub fn line(mut self, width: f32) -> Solid {
        if let Some(q) = self.parts.last_mut() {
            q.line = width;
        }
        self
    }
    /// How large the hand is that draws the last body, if it is not to be as large as the whole thing: a small one draws straighter lines.
    pub fn hand(mut self, size: f32) -> Solid {
        if let Some(q) = self.parts.last_mut() {
            q.size = size;
        }
        self
    }
    /// How strong the shadow under it is; 0 for things that hang, fly or lie in a hand.
    pub fn shadow(mut self, k: f32) -> Solid {
        self.shadow = Some(k);
        self
    }
    /// Another thing on, in or beside this one.
    pub fn with(mut self, o: &Solid, at: V, size: f32) -> Solid {
        let go = |q: V| add(at, times(q, size));
        let long = o.long();
        for q in &o.parts {
            let mut q = q.clone();
            q.size = if q.size > 0.0 { q.size } else { long } * size;
            q.body = match q.body {
                Body::Brick { o, u, v, w } => Body::Brick { o: go(o), u: times(u, size), v: times(v, size), w: times(w, size) },
                Body::Pillow { lo, hi, r } => Body::Pillow { lo: go(lo), hi: go(hi), r: r * size },
                Body::Cut { shape, axis, from, to } => {
                    let (x, y, z) = [(-at[2], -at[1], at[0]), (at[0], at[2], at[1]), (at[0], -at[1], at[2])][axis];
                    Body::Cut { shape: shape.map(|e| p(e[0] * size + x, e[1] * size + y)), axis, from: from * size + z, to: to * size + z }
                }
                Body::Sheet { o, u, v } => Body::Sheet { o: go(o), u: times(u, size), v: times(v, size) },
                Body::Turned { foot, axis, rings, inside } => Body::Turned {
                    foot: go(foot),
                    axis,
                    rings: rings.iter().map(|r| (r.0 * size, r.1 * size)).collect(),
                    inside: inside.map(|i| (i.0, i.1 * size, i.2)),
                },
                Body::Ball { mid, r } => Body::Ball { mid: go(mid), r: times(r, size) },
                Body::Card { mid, wide, high } => Body::Card { mid: go(mid), wide: wide * size, high: high * size },
            };
            // what is drawn on it was drawn in the old measures
            q.on = q.on.into_iter().map(|(s, f)| (s, scaled(f, size))).collect();
            (q.lo, q.hi) = (go(q.lo), go(q.hi));
            self.parts.push(q);
        }
        self
    }
    fn long(&self) -> f32 {
        let (lo, hi) = self.bounds();
        sub(hi, lo).into_iter().fold(1.0, f32::max)
    }
    /// From the left lower back to the right upper front corner.
    pub fn bounds(&self) -> (V, V) {
        bounds(&self.parts.iter().flat_map(|q| [q.lo, q.hi]).collect::<Vec<_>>())
    }
}
fn scaled(f: Drawing, size: f32) -> Drawing {
    Arc::new(move |a, face| {
        let at = match &face.at {
            At::Flat { o, u, v } => At::Flat { o: *o, u: times(*u, size), v: times(*v, size) },
            At::Skin { foot, axis, front, right, high, radius } => At::Skin {
                foot: *foot,
                axis: times(*axis, size),
                front: times(*front, size),
                right: times(*right, size),
                high: high / size,
                radius: radius.iter().map(|r| (r.0 / size, r.1 / size)).collect(),
            },
        };
        f(a, &Pane { eye: face.eye, at, wide: face.wide / size, high: face.high / size, k: face.k * size, tone: face.tone })
    })
}
fn bounds(all: &[V]) -> (V, V) {
    all.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |(lo, hi), q| (std::array::from_fn(|i| lo[i].min(q[i])), std::array::from_fn(|i| hi[i].max(q[i]))))
}

/// The light on a thing: from where it comes, in the directions of the frame (right, down, towards us).
struct Light(V);
impl Light {
    /// How much lighter a side is than one that looks straight at us. `n` is its normal in the room.
    fn on(&self, eye: &Eye, n: V) -> f32 {
        let (s, c) = eye.turn.sin_cos();
        let n = [n[0] * c - n[2] * s, -n[1], n[0] * s + n[2] * c];
        (dot(n, self.0) - self.0[2]).clamp(-1.0, 1.0)
    }
}

impl Art {
    /// Put a thing up in a scene without a camera of its own: the middle of its foot stands at `at`, `size` 1 is its own measure. `turn` goes
    /// round it (0 from the front, 0.6 a bit from its right side), `above` is how steeply one looks down: 0 at eye level, 0.25 as on a table,
    /// 0.6 from high up.
    pub fn stand(&mut self, s: &Solid, at: P, size: f32, turn: f32, above: f32) {
        let (lo, hi) = s.bounds();
        let long = s.long();
        let far = long * 6.0;
        let eye = Eye::round([(lo[0] + hi[0]) / 2.0, 0.0, (lo[2] + hi[2]) / 2.0], far, turn, far * above, far * size, at);
        self.solid(s, &eye);
    }
    /// Put a thing up in a room with a camera, see `space.rs`: where it stands, how large it is, and which way its front looks.
    pub fn stand_in(&mut self, s: &Solid, eye: &Eye, at: V, size: f32, heading: f32) {
        let d = times(sub(eye.at, at), 1.0 / size);
        let (n, c) = heading.sin_cos();
        // the room turned round the thing instead of the thing
        let own = Eye { at: [d[0] * c - d[2] * n, d[1], d[0] * n + d[2] * c], turn: eye.turn - heading, zoom: eye.zoom, mid: eye.mid };
        if own.depth([0.0; 3]) > 1.0 {
            self.solid(s, &own);
        }
    }
    /// The heart of it: a thing seen by an eye that stands in its own room.
    pub fn solid(&mut self, s: &Solid, eye: &Eye) {
        if s.parts.is_empty() {
            return;
        }
        let (lo, hi) = s.bounds();
        let mid = times(add(lo, hi), 0.5);
        let sight = &Sight { eye, size: 0.0 };
        let k = eye.zoom / eye.depth(mid).max(1.0);
        let q = self.base.inv().go(self.view.go(see(sight, mid)));
        let mut d = [0.0; 3];
        for l in &self.lamps {
            let way = [l.at[0] - q[0], l.at[1] - q[1], l.at[2]];
            let far = dot(way, way).sqrt();
            d = add(d, times(unit(way), l.power / (1.0 + (far / l.reach).powi(2))));
        }
        let light = Light(if dot(d, d) > 0.0 { unit(d) } else { unit([-0.5, -0.6, 0.6]) });
        let shade = s.shadow.unwrap_or(0.5);
        if shade > 0.0 {
            // only what comes near the ground
            let near = lo[1] + (hi[1] - lo[1]) * 0.12;
            let mut under: Vec<P> = vec![];
            for q in s.parts.iter().filter(|q| q.lo[1] <= near) {
                let (m, r) = (times(add(q.lo, q.hi), 0.5), times(sub(q.hi, q.lo), 0.53));
                let round = |r: [f32; 2]| (0..24).map(|i| (i as f32 / 24.0 * 2.0 * PI).sin_cos()).map(|(s, c)| see(sight, [m[0] + c * r[0], lo[1], m[2] + s * r[1]])).collect::<Vec<_>>();
                under.extend(match &q.body {
                    Body::Card { .. } if s.parts.len() > 1 => vec![],
                    Body::Card { .. } => round([r[0] * 0.62, r[2] * 0.5]),
                    Body::Turned { .. } | Body::Ball { .. } | Body::Cut { axis: 1, .. } => round([r[0], r[2]]),
                    _ => [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|(x, z)| see(sight, [m[0] + x * r[0], lo[1], m[2] + z * r[2]])).collect(),
                });
            }
            let long = (hi[1] - lo[1]).min(hi[0] - lo[0]) * 0.12 * k;
            if under.len() > 2 {
                self.soft(&hull(under).mv(-light.0[0] * long, 3.0 * k), hex("#1c1030"), shade, (14.0 * k).max(2.0));
            }
        }
        for i in order(&s.parts, eye) {
            let q = &s.parts[i];
            let eye = Sight { eye, size: if q.size > 0.0 { q.size } else { s.long() } };
            self.steady(7000 + i as i32, |a| part(a, q, &eye, &light, i as i32));
        }
    }
}
/// Which body is painted first: no guess by distance, but what can hide what.
fn order(all: &[Part], eye: &Eye) -> Vec<usize> {
    let n = all.len();
    // can b hide a? Not if a plane lies between them and the eye is on the side of a
    let hides = |b: &Part, a: &Part| -> bool {
        (0..3).all(|i| {
            let e = eye.at[i];
            !((a.lo[i] >= b.hi[i] - 0.6 && e > b.hi[i] - 0.6) || (a.hi[i] <= b.lo[i] + 0.6 && e < b.lo[i] + 0.6))
        })
    };
    let far = |q: &Part| {
        let m = sub(times(add(q.lo, q.hi), 0.5), eye.at);
        dot(m, m)
    };
    let place: Vec<[f32; 4]> = all
        .iter()
        .map(|q| Shape { pts: (0..8).map(|i| see(&Sight { eye, size: 0.0 }, std::array::from_fn(|j| if i >> j & 1 == 0 { q.lo[j] } else { q.hi[j] }))).collect(), closed: true }.bounds())
        .collect();
    let mut before: Vec<Vec<usize>> = vec![vec![]; n]; // what has to be painted before it
    for i in 0..n {
        for j in 0..i {
            let (b, c) = (place[i], place[j]);
            if b[0] > c[2] || c[0] > b[2] || b[1] > c[3] || c[1] > b[3] {
                continue;
            }
            match (hides(&all[i], &all[j]), hides(&all[j], &all[i])) {
                (true, false) => before[i].push(j),
                (false, true) => before[j].push(i),
                (false, false) => {}
                // they reach into each other: what was put there later lies on top, if it is not clearly behind
                (true, true) => {
                    if far(&all[i]) <= far(&all[j]) * 1.02 {
                        before[i].push(j)
                    } else {
                        before[j].push(i)
                    }
                }
            }
        }
    }
    let mut done = vec![false; n];
    let mut out = vec![];
    while out.len() < n {
        let free = (0..n).filter(|i| !done[*i]);
        let ready = free.clone().filter(|i| before[*i].iter().all(|j| done[*j]));
        // nothing is ready: a ring of things that hide each other. The farthest goes first
        let next = ready.min().unwrap_or_else(|| free.max_by(|i, j| far(&all[*i]).total_cmp(&far(&all[*j]))).unwrap());
        done[next] = true;
        out.push(next);
    }
    out
}
fn part(a: &mut Art, q: &Part, eye: &Sight, light: &Light, seed: i32) {
    let mid = times(add(q.lo, q.hi), 0.5);
    let k = eye.zoom / eye.depth(mid).max(1.0);
    let width = q.line * eye.line(k);
    let m = q.mat.seed(q.mat.seed + seed);
    let m = m.round(m.round * k);
    let brush = (eye.size * k / 420.0).clamp(0.3, 2.0);
    let m = m.flow(m.flow, m.mark[0] * brush, m.mark[1] * brush.sqrt());
    let seen = |at: V, n: V| dot(n, sub(eye.at, at)) > 0.0;
    let draw = |a: &mut Art, side: Side, f: Pane, edge: &Shape| {
        if q.on.iter().any(|o| o.0 == side) {
            a.clip(edge, |a| q.on.iter().filter(|o| o.0 == side).for_each(|o| o.1(a, &f)));
        }
    };
    // straight lines are drawn by a hand too
    let quad = |o: V, u: V, v: V| -> Shape {
        let c = [o, add(o, u), add(add(o, u), v), add(o, v)];
        let step = |a: V, b: V| (dot(sub(a, b), sub(a, b)).sqrt() / (eye.size * 0.05)).ceil().clamp(1.0, 12.0) as usize;
        let pts = (0..4)
            .flat_map(|i| {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                let n = step(a, b);
                (0..n).map(move |j| add(a, times(sub(b, a), j as f32 / n as f32)))
            })
            .map(|q| see(eye, q))
            .collect();
        Shape { pts, closed: true }
    };
    match &q.body {
        Body::Brick { o, u, v, w } => {
            let neg = |a: V| times(a, -1.0);
            let sides = [
                (Side::Front, *o, *u, *v),
                (Side::Right, add(*o, *u), *w, *v),
                (Side::Left, add(*o, *w), neg(*w), *v),
                (Side::Back, add(add(*o, *u), *w), neg(*u), *v),
                (Side::Top, add(*o, *w), *u, neg(*w)),
                (Side::Bottom, add(*o, *v), *u, *w),
            ];
            let there: Vec<_> = sides
                .iter()
                .map(|(s, o, x, y)| (*s, *o, *x, *y, unit(cross(*y, *x))))
                .filter(|(_, o, _, _, n)| seen(*o, *n))
                .map(|(s, o, x, y, n)| (s, o, x, y, light.on(eye, n), quad(o, x, y)))
                .collect();
            for f in &there {
                a.contour(&f.5, &m, width * 1.7);
            }
            // the darkest first, so that nothing shines through where two sides meet
            for (_, _, _, _, tone, s) in &there {
                a.tone(s, a.style.mix(toned(&m, *tone).base), 1.0);
            }
            for (side, o, x, y, tone, s) in &there {
                let (wide, high) = (dot(*x, *x).sqrt(), dot(*y, *y).sqrt());
                a.paint(s, &toned(&m, *tone).round(m.round.min(0.16 * wide.min(high) * k)));
                draw(a, *side, Pane { eye, at: At::Flat { o: *o, u: unit(*x), v: unit(*y) }, wide, high, k, tone: *tone }, s);
            }
            for f in &there {
                a.contour(&f.5, &m, width * 0.55);
            }
        }
        Body::Pillow { lo, hi, r } => {
            let corner = |i: usize, r: f32| -> V { std::array::from_fn(|j| if i >> j & 1 == 0 { lo[j] + r } else { hi[j] - r }) };
            let round = |all: &[V], r: f32| -> Shape {
                hull(all.iter().flat_map(|c| {
                    let q = see(eye, *c);
                    let r = r * eye.zoom / eye.depth(*c).max(1.0);
                    (0..20).map(move |i| (i as f32 / 20.0 * 2.0 * PI).sin_cos()).map(move |(s, c)| p(q[0] + c * r, q[1] + s * r))
                }).collect())
            };
            let all: Vec<V> = (0..8).map(|i| corner(i, *r)).collect();
            let body = round(&all, *r);
            a.obj(&body, &m.round(r * k * 1.3), width);
            let d = sub(*hi, *lo);
            // left upper front corner of every side, its two ways
            let sides = [
                (Side::Front, [lo[0], hi[1], hi[2]], [d[0], 0.0, 0.0], [0.0, -d[1], 0.0]),
                (Side::Right, *hi, [0.0, 0.0, -d[2]], [0.0, -d[1], 0.0]),
                (Side::Left, [lo[0], hi[1], lo[2]], [0.0, 0.0, d[2]], [0.0, -d[1], 0.0]),
                (Side::Back, [hi[0], hi[1], lo[2]], [-d[0], 0.0, 0.0], [0.0, -d[1], 0.0]),
                (Side::Top, [lo[0], hi[1], lo[2]], [d[0], 0.0, 0.0], [0.0, 0.0, d[2]]),
                (Side::Bottom, [lo[0], lo[1], hi[2]], [d[0], 0.0, 0.0], [0.0, 0.0, -d[2]]),
            ];
            let there: Vec<_> = sides.iter().map(|s| (*s, unit(cross(s.3, s.2)))).filter(|(s, n)| seen(s.1, *n)).collect();
            a.clip(&body, |a| {
                for ((_, o, x, y), n) in &there {
                    let tone = light.on(eye, *n);
                    let c = toned(&m, tone);
                    // the flat part of the side, without its round edge
                    let (ux, uy) = (times(unit(*x), r * 0.75), times(unit(*y), r * 0.75));
                    let s = quad(add(*o, add(ux, uy)), sub(*x, times(ux, 2.0)), sub(*y, times(uy, 2.0)));
                    a.soft(&s, a.style.mix(if tone < -0.35 { c.base } else { mixc(c.base, m.base, 0.25) }), 0.8, (r * k * 0.55).max(1.0));
                }
            });
            for ((side, o, x, y), n) in there {
                let (wide, high) = (dot(x, x).sqrt(), dot(y, y).sqrt());
                draw(a, side, Pane { eye, at: At::Flat { o, u: unit(x), v: unit(y) }, wide, high, k, tone: light.on(eye, n) }, &body);
            }
        }
        Body::Cut { shape, axis, from, to } => {
            let put = |q: P, z: f32| -> V { [[z, -q[1], -q[0]], [q[0], z, q[1]], [q[0], -q[1], z]][*axis] };
            let n: V = std::array::from_fn(|i| if i == *axis { 1.0 } else { 0.0 });
            let s = fine(shape, eye.size * 0.05);
            let front = seen(put(s.pts[0], *to), n);
            let back = seen(put(s.pts[0], *from), times(n, -1.0));
            let cap = |z: f32| s.map(|q| see(eye, put(q, z)));
            let area: f32 = (0..s.pts.len()).map(|i| (s.pts[i], s.pts[(i + 1) % s.pts.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum();
            // the walls one sees, from far to near
            let mut walls: Vec<(f32, Shape, f32)> = vec![];
            let n_all = s.pts.len();
            let mut there = vec![false; n_all];
            for i in 0..n_all {
                let (b, c) = (s.pts[i], s.pts[(i + 1) % s.pts.len()]);
                let e = [c[0] - b[0], c[1] - b[1]];
                if e[0].hypot(e[1]) < 0.05 {
                    continue;
                }
                let o = if area > 0.0 { [e[1], -e[0]] } else { [-e[1], e[0]] };
                let n = unit(sub(put(o, 0.0), put([0.0, 0.0], 0.0)));
                if !seen(put(b, *from), n) {
                    continue;
                }
                there[i] = true;
                let w = [put(b, *from), put(c, *from), put(c, *to), put(b, *to)];
                let mid = times(add(w[0], w[2]), 0.5);
                walls.push((eye.depth(mid), Shape { pts: w.iter().map(|q| see(eye, *q)).collect(), closed: true }, light.on(eye, n)));
            }
            walls.sort_by(|a, b| b.0.total_cmp(&a.0));
            let ends: Vec<Shape> = [(front, *to), (back, *from)].iter().filter(|e| e.0).map(|e| cap(e.1)).collect();
            // walls that follow each other have one line around them
            let first = (0..n_all).find(|i| !there[*i]).unwrap_or(0);
            let mut strip: Vec<P> = vec![];
            let mut strips: Vec<Shape> = vec![];
            for j in 0..=n_all {
                let i = (first + j) % n_all;
                if there[i] && j < n_all {
                    if strip.is_empty() {
                        strip.push(s.pts[i]);
                    }
                    strip.push(s.pts[(i + 1) % n_all]);
                } else if !strip.is_empty() {
                    let all = strip.iter().map(|q| see(eye, put(*q, *from))).chain(strip.iter().rev().map(|q| see(eye, put(*q, *to))));
                    strips.push(Shape { pts: all.collect(), closed: true });
                    strip.clear();
                }
            }
            for s in strips.iter().chain(&ends) {
                a.contour(s, &m, width * 1.8);
            }
            if !walls.is_empty() {
                // one body without seams, then the light on every wall
                let mean = walls.iter().map(|w| w.2).sum::<f32>() / walls.len() as f32;
                a.form(&walls.iter().map(|w| &w.1).collect::<Vec<_>>(), &toned(&m, mean).round(0.0), None);
                for (_, s, tone) in &walls {
                    // a little over the edge, or the one below shines through between two of them
                    let c = s.center();
                    let long = |i: usize| dist(s.pts[i], s.pts[(i + 1) % 4]).max(0.01);
                    let (u, v) = (long(0).max(long(2)), long(1).max(long(3)));
                    let (dx, dy) = ([(s.pts[1][0] - s.pts[0][0]) / long(0), (s.pts[1][1] - s.pts[0][1]) / long(0)], [(s.pts[2][0] - s.pts[1][0]) / long(1), (s.pts[2][1] - s.pts[1][1]) / long(1)]);
                    let e = 0.6;
                    let grown = Shape {
                        pts: s.pts.iter().zip([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]).map(|(q, (x, y))| p(q[0] + (dx[0] * x + dy[0] * y) * e, q[1] + (dx[1] * x + dy[1] * y) * e)).collect(),
                        closed: true,
                    };
                    let _ = c;
                    if (tone - mean).abs() > 0.03 && u.min(v) > 0.3 {
                        a.tone(&grown, a.style.mix(toned(&m, *tone).base), 1.0);
                    }
                }
                // edges where the wall turns sharply
                for (_, s, tone) in walls.iter().filter(|w| w.1.bounds()[3] - w.1.bounds()[1] > 5.0 && w.1.bounds()[2] - w.1.bounds()[0] > 5.0) {
                    let big = dist(s.pts[0], s.pts[1]) * dist(s.pts[1], s.pts[2]);
                    if big > (eye.size * k * 0.1).powi(2) && m.round > 0.0 {
                        a.paint(s, &toned(&m, *tone).round(0.0));
                    }
                }
            }
            for (i, e) in [(front, *to, n, Side::Front), (back, *from, times(n, -1.0), Side::Back)].iter().filter(|e| e.0).enumerate() {
                let (_, z, n, side) = *e;
                let tone = light.on(eye, n);
                a.paint(&ends[i], &toned(&m, tone));
                a.contour(&ends[i], &m, width * 0.6);
                let [x0, y0, x1, y1] = shape.bounds();
                let (o, u) = if side == Side::Front { (put(p(x0, y0), z), put(p(1.0, 0.0), 0.0)) } else { (put(p(x1, y0), z), put(p(-1.0, 0.0), 0.0)) };
                draw(a, side, Pane { eye, at: At::Flat { o, u, v: put(p(0.0, 1.0), 0.0) }, wide: x1 - x0, high: y1 - y0, k, tone }, &ends[i]);
            }
        }
        Body::Turned { foot, axis, rings, inside } => {
            let at = |h: f32| add(*foot, times(*axis, h));
            let look = |h: f32, r: f32| -> Vec<P> { ring(at(h), *axis, r).into_iter().map(|q| see(eye, q)).collect() };
            let hoops: Vec<Vec<P>> = rings.iter().map(|r| look(r.0, r.1)).collect();
            let skin: Vec<Shape> = hoops.windows(2).map(|w| hull(w.iter().flatten().copied().collect())).collect();
            let most = rings.iter().map(|r| r.1).fold(0.0, f32::max);
            for s in &skin {
                a.contour(s, &m, width * 1.8);
            }
            let round = m.round(most * k);
            a.form(&skin.iter().collect::<Vec<_>>(), &round, None);
            let (first, last) = (rings[0], rings[rings.len() - 1]);
            if q.on.iter().any(|o| o.0 == Side::Skin) {
                let (front, right) = across(*axis);
                let whole = hull(hoops.iter().flatten().copied().collect());
                let f = Pane {
                    eye,
                    at: At::Skin { foot: *foot, axis: *axis, front, right, high: last.0, radius: rings.clone() },
                    wide: 2.0 * PI * most,
                    high: last.0 - first.0,
                    k,
                    tone: 0.0,
                };
                draw(a, Side::Skin, f, &whole);
            }
            let (front, right) = across(*axis);
            for (h, r, n, side) in [(first.0, first.1, times(*axis, -1.0), Side::Bottom), (last.0, last.1, *axis, Side::Top)] {
                if r * k < 1.6 || r < most * 0.03 || !seen(at(h), n) {
                    continue;
                }
                let s = Shape { pts: look(h, r), closed: true };
                let tone = light.on(eye, n);
                match inside {
                    Some((inner, level, fill)) if side == Side::Top => {
                        a.paint(&s, &toned(inner, -0.45).round(r * 0.5 * k));
                        a.clip(&s, |a| {
                            // the far wall catches some light
                            a.soft(&s.mv(0.0, -r * 0.5 * k), a.style.mix(inner.base), 0.55, (r * 0.2 * k).max(1.0));
                            if let Some(fill) = fill {
                                let r = along(rings, *level) * 0.94;
                                let s = Shape { pts: look(*level, r), closed: true };
                                a.paint(&s, &toned(fill, light.on(eye, *axis)).round(5.0 * k));
                                a.contour(&s, fill, width * 0.45);
                            }
                        });
                    }
                    _ => a.paint(&s, &toned(&m, tone).round(4.0 * k)),
                }
                a.contour(&s, &m, width * 0.6);
                // on an end one looks at from the front, up is up
                let up = if axis[1].abs() > 0.7 { times(front, if side == Side::Top { 1.0 } else { -1.0 }) } else { [0.0, -1.0, 0.0] };
                let x = if axis[1].abs() > 0.7 { right } else { cross(n, up).map(|v| -v) };
                let o = sub(at(h), add(times(x, r), times(up, r)));
                draw(a, side, Pane { eye, at: At::Flat { o, u: x, v: up }, wide: 2.0 * r, high: 2.0 * r, k, tone }, &s);
            }
        }
        Body::Ball { mid, r } => {
            let c = see(eye, *mid);
            let (s, n) = eye.turn.sin_cos();
            let wide = ((r[0] * n).powi(2) + (r[2] * s).powi(2)).sqrt() * k;
            let s = oval(c, wide, r[1] * k);
            a.obj(&s, &m.round(wide.min(r[1] * k)), width);
            let f = Pane { eye, at: At::Flat { o: add(*mid, [-wide / k * n, r[1], wide / k * s_of(eye)]), u: [n, 0.0, -s_of(eye)], v: [0.0, -1.0, 0.0] }, wide: 2.0 * wide / k, high: 2.0 * r[1], k, tone: 0.0 };
            draw(a, Side::Front, f, &s);
        }
        Body::Sheet { o, u, v } => {
            let (wide, high) = (dot(*u, *u).sqrt(), dot(*v, *v).sqrt());
            let n = unit(cross(*v, *u));
            let tone = light.on(eye, if seen(*o, n) { n } else { times(n, -1.0) });
            let f = Pane { eye, at: At::Flat { o: *o, u: unit(*u), v: unit(*v) }, wide, high, k, tone };
            q.on.iter().for_each(|o| o.1(a, &f));
        }
        Body::Card { mid, wide, high } => {
            let (s, c) = eye.turn.sin_cos();
            let o = add(*mid, [-wide / 2.0 * c, high / 2.0, wide / 2.0 * s]);
            let f = Pane { eye, at: At::Flat { o, u: [c, 0.0, -s], v: [0.0, -1.0, 0.0] }, wide: *wide, high: *high, k, tone: 0.0 };
            q.on.iter().for_each(|o| o.1(a, &f));
        }
    }
}
fn s_of(eye: &Eye) -> f32 {
    eye.turn.sin()
}
