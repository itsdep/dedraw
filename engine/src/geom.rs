//! Points, curves and shapes. A shape is a list of points close enough to look smooth.
use std::f32::consts::PI;

pub type P = [f32; 2];
pub const fn p(x: f32, y: f32) -> P {
    [x, y]
}
pub fn lerp(a: f32, b: f32, u: f32) -> f32 {
    a + (b - a) * u
}
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
/// From 0 at `a` to 1 at `b`, softly at both ends.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    if a == b {
        return if x < a { 0.0 } else { 1.0 }; // no time at all: a step, not 0 by 0
    }
    let u = clamp01((x - a) / (b - a));
    u * u * (3.0 - 2.0 * u)
}
/// Progress 0..1 between two moments, with a soft start and stop.
pub fn seg(t: f32, a: f32, b: f32) -> f32 {
    smooth(a, b, t)
}
/// Time in jumps: characters drawn on twos look animated by hand.
pub fn on(t: f32, fps: f32) -> f32 {
    (t * fps + 1e-4).floor() / fps
}
pub fn mix2(a: P, b: P, u: f32) -> P {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u)]
}
pub fn dist(a: P, b: P) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn hash(x: i32, y: i32, s: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393)) ^ (y.wrapping_mul(668265263)) ^ (s.wrapping_mul(1274126177));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f32 / 4294967295.0
}
/// Smooth noise 0..1.
pub fn noise(x: f32, y: f32, s: i32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (u, v) = (x - ix, y - iy);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (i, j) = (ix as i32, iy as i32);
    lerp(lerp(hash(i, j, s), hash(i + 1, j, s), u), lerp(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v)
}
pub fn fbm(x: f32, y: f32, s: i32) -> f32 {
    noise(x, y, s) * 0.55 + noise(x * 2.1 + 7.0, y * 2.1, s + 1) * 0.29 + noise(x * 4.3, y * 4.3 + 3.0, s + 2) * 0.16
}

pub struct Rng(u32);
impl Rng {
    pub fn new(s: u32) -> Self {
        Rng(s.wrapping_mul(2654435761) ^ 0x9e3779b9)
    }
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / 4294967295.0
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        lerp(a, b, self.f())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Aff(pub [f32; 6]);
impl Aff {
    pub fn id() -> Self {
        Aff([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }
    /// Scale and turn around the origin, then move to `at`.
    pub fn at(at: P, rot: f32, sx: f32, sy: f32) -> Self {
        let (s, c) = rot.sin_cos();
        Aff([c * sx, s * sx, -s * sy, c * sy, at[0], at[1]])
    }
    pub fn go(&self, q: P) -> P {
        let m = self.0;
        [m[0] * q[0] + m[2] * q[1] + m[4], m[1] * q[0] + m[3] * q[1] + m[5]]
    }
    /// self after b.
    pub fn mul(&self, b: Aff) -> Aff {
        let (m, n) = (self.0, b.0);
        let o = self.go([n[4], n[5]]);
        Aff([m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], o[0], o[1]])
    }
    pub fn inv(&self) -> Aff {
        let m = self.0;
        let d = m[0] * m[3] - m[1] * m[2];
        let (a, b, c, e) = (m[3] / d, -m[1] / d, -m[2] / d, m[0] / d);
        Aff([a, b, c, e, -(a * m[4] + c * m[5]), -(b * m[4] + e * m[5])])
    }
    pub fn scale(&self) -> f32 {
        let m = self.0;
        (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
    }
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub pts: Vec<P>,
    pub closed: bool,
}

fn spline(pts: &[P], closed: bool) -> Vec<P> {
    let n = pts.len() as i32;
    let get = |i: i32| if closed { pts[i.rem_euclid(n) as usize] } else { pts[i.clamp(0, n - 1) as usize] };
    let mut out = vec![];
    for i in 0..(if closed { n } else { n - 1 }) {
        let (a, b, c, d) = (get(i - 1), get(i), get(i + 1), get(i + 2));
        if dist(b, c) < 1e-3 {
            out.push(b);
            continue;
        } // a doubled point is a sharp corner
        let long = dist(b, c);
        let steps = ((long / 4.0).ceil() as i32).clamp(4, 40);
        // Between two points that lie close together a line that comes from afar would run into a loop or a spike.
        let slope = |p: P, q: P| {
            let m = [(q[0] - p[0]) * 0.5, (q[1] - p[1]) * 0.5];
            let k = (2.0 * long / m[0].hypot(m[1]).max(1e-3)).min(1.0);
            [m[0] * k, m[1] * k]
        };
        let (from, to) = (slope(a, c), slope(b, d));
        for k in 0..steps {
            let u = k as f32 / steps as f32;
            let f = |m: usize| {
                let e = c[m] - b[m];
                b[m] + u * (from[m] + u * (3.0 * e - 2.0 * from[m] - to[m] + u * (from[m] + to[m] - 2.0 * e)))
            };
            out.push([f(0), f(1)]);
        }
    }
    if !closed {
        out.extend(pts.last());
    }
    out
}

/// A smooth closed form through the points.
pub fn blob(pts: &[P]) -> Shape {
    Shape { pts: spline(pts, true), closed: true }
}
/// A smooth open line through the points.
pub fn line(pts: &[P]) -> Shape {
    Shape { pts: spline(pts, false), closed: false }
}
/// Heights over a part of the plane, to cut shapes out of: what is higher than a level is one shape or several.
pub(crate) struct Field {
    at: P,
    step: P,
    nx: usize,
    ny: usize,
    v: Vec<f32>,
}
impl Field {
    /// `f` is asked at `nx` times `ny` places of `[x0, y0, x1, y1]`. At the rim nothing is higher than anything: all shapes are closed.
    pub fn new([x0, y0, x1, y1]: [f32; 4], nx: usize, ny: usize, f: impl Fn(P) -> f32) -> Field {
        let step = p((x1 - x0) / (nx - 1) as f32, (y1 - y0) / (ny - 1) as f32);
        let v = (0..nx * ny)
            .map(|i| (i % nx, i / nx))
            .map(|(i, j)| if i == 0 || j == 0 || i == nx - 1 || j == ny - 1 { -1e3 } else { f(p(x0 + i as f32 * step[0], y0 + j as f32 * step[1])) })
            .collect();
        Field { at: p(x0, y0), step, nx, ny, v }
    }
    /// The outlines of what is higher than `level`, with soft bends. Holes are closed.
    pub fn over(&self, level: f32) -> Vec<Shape> {
        let (nx, ny) = (self.nx, self.ny);
        let up = |i: usize, j: usize| self.v[j * nx + i] > level;
        // an edge of the net is named by the place where it begins: 0 to the right, 1 down
        let name = |i: usize, j: usize, d: usize| (j * nx + i) * 2 + d;
        let mut next = vec![usize::MAX; nx * ny * 2];
        for (i, j) in (0..ny - 1).flat_map(|j| (0..nx - 1).map(move |i| (i, j))) {
            let [top, right, low, left] = [name(i, j, 0), name(i + 1, j, 1), name(i, j + 1, 0), name(i, j, 1)];
            // every line runs so that the higher side lies to its right
            let k = up(i, j) as u8 | (up(i + 1, j) as u8) << 1 | (up(i + 1, j + 1) as u8) << 2 | (up(i, j + 1) as u8) << 3;
            let lines: &[(usize, usize)] = match k {
                1 => &[(top, left)],
                2 => &[(right, top)],
                3 => &[(right, left)],
                4 => &[(low, right)],
                5 => &[(top, left), (low, right)],
                6 => &[(low, top)],
                7 => &[(low, left)],
                8 => &[(left, low)],
                9 => &[(top, low)],
                10 => &[(right, top), (left, low)],
                11 => &[(right, low)],
                12 => &[(left, right)],
                13 => &[(top, right)],
                14 => &[(left, top)],
                _ => &[],
            };
            lines.iter().for_each(|(a, b)| next[*a] = *b);
        }
        let place = |e: usize| {
            let (i, j, d) = (e / 2 % nx, e / 2 / nx, e % 2);
            let (a, b) = (self.v[j * nx + i], if d == 0 { self.v[j * nx + i + 1] } else { self.v[(j + 1) * nx + i] });
            let u = clamp01((level - a.max(level - 1.0)) / (b.max(level - 1.0) - a.max(level - 1.0) + 1e-9));
            p(self.at[0] + (i as f32 + if d == 0 { u } else { 0.0 }) * self.step[0], self.at[1] + (j as f32 + if d == 1 { u } else { 0.0 }) * self.step[1])
        };
        let mut out = vec![];
        for first in 0..next.len() {
            let (mut e, mut way) = (first, vec![]);
            while next[e] != usize::MAX {
                way.push(place(e));
                e = std::mem::replace(&mut next[e], usize::MAX);
            }
            let area: f32 = (0..way.len()).map(|i| (way[i], way[(i + 1) % way.len()])).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f32>() / 2.0;
            if way.len() > 3 && area.abs() > self.step[0] * self.step[1] {
                out.push((area, blob(&way)));
            }
        }
        // the largest is no hole, and whatever runs the same way round is none either
        let sign = out.iter().max_by(|a, b| a.0.abs().total_cmp(&b.0.abs())).map_or(1.0, |o| o.0.signum());
        out.into_iter().filter(|o| o.0 * sign > 0.0).map(|o| o.1).collect()
    }
}
#[test]
fn a_ring_and_a_dot_are_cut_out_of_a_field() {
    let f = Field::new([-10.0, -10.0, 10.0, 10.0], 41, 41, |q| (3.0 - ((q[0] + 3.0).hypot(q[1]) - 4.0).abs() * 2.0).max(1.0 - (q[0] - 8.0).hypot(q[1])));
    let s = f.over(0.0);
    assert_eq!(s.len(), 2, "the hole of the ring is no shape of its own");
    let b = s.iter().map(|s| s.bounds()).max_by(|a, b| (a[2] - a[0]).total_cmp(&(b[2] - b[0]))).unwrap();
    assert!((b[0] + 8.5).abs() < 0.2 && (b[2] - 2.5).abs() < 0.2, "{b:?}");
}
/// Straight sides and corners, a little uneven, as cut from wood. `wob` is the unevenness in pixels.
pub fn cut(pts: &[P], wob: f32, seed: i32) -> Shape {
    let mut out = vec![];
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let n = (dist(a, b) / 9.0).ceil().max(1.0) as i32;
        for k in 0..n {
            let q = mix2(a, b, k as f32 / n as f32);
            out.push([
                q[0] + (noise(q[1] / 37.0 + q[0] / 90.0, i as f32, seed) - 0.5) * 2.0 * wob,
                q[1] + (noise(q[0] / 37.0 + q[1] / 90.0, i as f32 + 9.0, seed + 1) - 0.5) * 2.0 * wob,
            ]);
        }
    }
    Shape { pts: out, closed: true }
}
pub fn board(x: f32, y: f32, w: f32, h: f32, wob: f32, seed: i32) -> Shape {
    cut(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]], wob, seed)
}
/// A speech bubble: `w` x `h` around `mid`, its tail ends at `tip`.
pub fn bubble(mid: P, w: f32, h: f32, tip: P) -> Shape {
    let (rx, ry) = (w / 2.0, h / 2.0);
    // a box with very round corners
    let at = |an: f32| {
        let (s, c) = an.sin_cos();
        p(mid[0] + rx * c.signum() * c.abs().powf(0.55), mid[1] + ry * s.signum() * s.abs().powf(0.55))
    };
    let to = ((tip[1] - mid[1]) / ry).atan2((tip[0] - mid[0]) / rx);
    // the tail is as wide at its root as half the height of the bubble, wherever it grows out: on the long side a small angle is already much
    let wide = (0.42 * w.min(h)).min(0.4 * dist(tip, mid));
    let (mut half, mut most) = (0.0, 0.6);
    for _ in 0..12 {
        let m = (half + most) / 2.0;
        if dist(at(to - m), at(to + m)) < wide {
            half = m;
        } else {
            most = m;
        }
    }
    let mut pts: Vec<P> = (0..=28).map(|i| at(to + half + (2.0 * PI - 2.0 * half) * i as f32 / 28.0)).collect();
    let (a, b) = (pts[0], pts[28]);
    // corners where the tail grows out and at its end
    pts.insert(0, a);
    pts.push(b);
    let bend = |q: P| mix2(mix2(q, tip, 0.55), mid, 0.06);
    pts.extend([bend(b), tip, tip, bend(a)]);
    blob(&pts)
}
/// A star with `n` uneven points, for a blow, a price, a shout.
pub fn burst(mid: P, r: f32, n: usize, seed: i32) -> Shape {
    let pts: Vec<P> = (0..n * 2)
        .map(|i| {
            let an = (i as f32 + 0.4 * (hash(i as i32, 1, seed) - 0.5)) / (n * 2) as f32 * 2.0 * PI;
            let r = r * if i % 2 == 0 { 1.0 - 0.22 * hash(i as i32, 2, seed) } else { 0.6 + 0.08 * hash(i as i32, 3, seed) };
            p(mid[0] + r * an.cos(), mid[1] + r * an.sin())
        })
        .collect();
    cut(&pts, 0.0, seed)
}
/// A rectangle with round corners: phones, cards, screens, buttons.
pub fn card(x: f32, y: f32, w: f32, h: f32, r: f32) -> Shape {
    let r = r.min(w / 2.0).min(h / 2.0);
    let at = |x: f32, y: f32| oval(p(x, y), r, r).pts;
    hull([at(x + r, y + r), at(x + w - r, y + r), at(x + r, y + h - r), at(x + w - r, y + h - r)].concat())
}
/// The rubber band around a heap of points.
pub fn hull(mut v: Vec<P>) -> Shape {
    v.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let turn = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let half = |it: &mut dyn Iterator<Item = &P>| {
        let mut o: Vec<P> = vec![];
        for q in it {
            while o.len() > 1 && turn(o[o.len() - 2], o[o.len() - 1], *q) <= 0.0 {
                o.pop();
            }
            o.push(*q);
        }
        o.pop();
        o
    };
    let mut pts = half(&mut v.iter());
    pts.extend(half(&mut v.iter().rev()));
    Shape { pts, closed: true }
}
pub fn oval(c: P, rx: f32, ry: f32) -> Shape {
    let n = ((rx.max(ry) * 1.6) as i32).clamp(24, 160);
    Shape {
        pts: (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * 2.0 * PI;
                [c[0] + a.cos() * rx, c[1] + a.sin() * ry]
            })
            .collect(),
        closed: true,
    }
}
pub fn arc(c: P, rx: f32, ry: f32, a0: f32, a1: f32) -> Shape {
    Shape {
        pts: (0..=40)
            .map(|i| {
                let a = lerp(a0, a1, i as f32 / 40.0);
                [c[0] + a.cos() * rx, c[1] + a.sin() * ry]
            })
            .collect(),
        closed: false,
    }
}
/// The outline of a line with a changing width: tails, limbs, locks of hair, steam.
pub fn tube(l: &Shape, w: impl Fn(f32) -> f32) -> Shape {
    limb(l, w, 1.0, 1.0)
}
/// How far along the line each of its points lies, 0 to 1. By length, not by number: a line that grows gets a point more now and then, and
/// nothing on it may move because of that.
pub(crate) fn along(q: &[P]) -> Vec<f32> {
    let mut at = vec![0f32; q.len()];
    for i in 1..q.len() {
        at[i] = at[i - 1] + dist(q[i - 1], q[i]);
    }
    let all = at.last().copied().unwrap_or(0.0).max(1e-6);
    at.iter().map(|v| v / all).collect()
}
/// The two sides of a tube as open lines, to draw only a part of its edge.
pub fn sides(l: &Shape, w: impl Fn(f32) -> f32) -> [Shape; 2] {
    let at = along(&l.pts);
    [1.0f32, -1.0].map(|k| Shape { pts: side(&l.pts, |i| w(at[i]) / 2.0, k), closed: false })
}
/// Which way the line runs at its point `i`: from the one before to the one after.
fn runs(q: &[P], i: usize) -> f32 {
    let (s, e) = (q[i.saturating_sub(1)], q[(i + 1).min(q.len() - 1)]);
    (e[1] - s[1]).atan2(e[0] - s[0])
}
/// One edge of a tube, `k` is 1 or -1. Round a sharp bend the outer edge goes in an arc: with one point there the elbow would be cut off.
/// The inner edge has its corner where its two straight lines meet, if they are long enough to meet.
fn side(q: &[P], r: impl Fn(usize) -> f32, k: f32) -> Vec<P> {
    let n = q.len();
    let edge = |i: usize, way: f32, r: f32| [q[i][0] - way.sin() * r * k, q[i][1] + way.cos() * r * k];
    // the way in and how far it turns, only at sharp bends
    let bend = |i: usize| {
        let short = if i > 0 && i + 1 < n { dist(q[i - 1], q[i]).min(dist(q[i], q[i + 1])) } else { 0.0 };
        if short < 1e-3 {
            return None;
        }
        let (from, to) = (runs(&q[i - 1..=i], 0), runs(&q[i..=i + 1], 0));
        let turn = (to - from + PI).rem_euclid(2.0 * PI) - PI;
        (turn.abs() > 0.2).then_some((from, turn, short))
    };
    let v: Vec<P> = (0..n)
        .map(|i| match bend(i) {
            Some((from, turn, short)) if turn * k > 0.0 && r(i) * (turn / 2.0).tan().abs() < short => edge(i, from + turn / 2.0, r(i) / (turn / 2.0).cos()),
            _ => edge(i, runs(q, i), r(i)),
        })
        .collect();
    let keep = uncross(&v, q, &r);
    let mut out = Vec::with_capacity(n);
    for i in (0..n).filter(|i| keep[*i]) {
        match bend(i) {
            Some((from, turn, _)) if turn * k < 0.0 => {
                let steps = (turn.abs() / 0.15).ceil();
                out.extend((0..=steps as usize).map(|j| edge(i, from + turn * j as f32 / steps, r(i))));
            }
            _ => out.push(v[i]),
        }
    }
    out
}
/// On the inside of a sharp bend the edge of a tube runs backwards and ties a loop, which would cut a hole into the shape.
/// Take the loop out: what is left are the two edges as far as the place where they cross. The answer says which points stay.
fn uncross(v: &[P], q: &[P], r: impl Fn(usize) -> f32) -> Vec<bool> {
    let n = q.len();
    let mut keep = vec![true; n];
    let back = |v: &[P], i: usize| (v[i][0] - v[i - 1][0]) * (q[i][0] - q[i - 1][0]) + (v[i][1] - v[i - 1][1]) * (q[i][1] - q[i - 1][1]) < 0.0;
    let inside = |e: P, mut all: std::ops::Range<usize>| all.any(|j| dist(e, q[j]) < r(j) * 0.998);
    let mut i = 1;
    while i < n {
        if !back(v, i) {
            i += 1;
            continue;
        }
        let (from, mut to) = (i - 1, i);
        while to + 1 < n && back(v, to + 1) {
            to += 1;
        }
        keep[from + 1..to].fill(false);
        // what lies inside the other arm of the bend goes too
        let (mut l, mut h) = (from, to);
        while l > 0 && inside(v[l], to..n) {
            keep[l] = false;
            l -= 1;
        }
        while h + 1 < n && inside(v[h], 0..from + 1) {
            keep[h] = false;
            h += 1;
        }
        i = to + 1;
    }
    keep
}
/// A tube whose ends bulge as much as you say: 1 is round, 0 cut straight, 0.2 a sleeve or a trouser leg.
pub fn limb(l: &Shape, w: impl Fn(f32) -> f32, start: f32, end: f32) -> Shape {
    let q = &l.pts;
    let (n, at) = (q.len(), along(q));
    let [mut out, mut b] = [1.0, -1.0].map(|k| side(q, |i| w(at[i]) / 2.0, k));
    let cap = |i: usize, from: f32, bulge: f32| -> Vec<P> {
        let r = w(at[i]) / 2.0;
        let (s, c) = runs(q, i).sin_cos();
        (1..12)
            .map(|k| {
                let t = from - k as f32 / 12.0 * PI;
                let (x, y) = (t.cos() * r * bulge, t.sin() * r);
                [q[i][0] + x * c - y * s, q[i][1] + x * s + y * c]
            })
            .collect()
    };
    out.extend(cap(n - 1, PI / 2.0, end));
    b.reverse();
    out.extend(b);
    out.extend(cap(0, -PI / 2.0, start));
    Shape { pts: out, closed: true }
}
/// A limb is all that lies within half its width of its line, however far it folds: no corner cut off, no hole, nothing sticking out.
#[test]
fn a_folded_limb_has_a_round_elbow() {
    let within = |s: &Shape, q: P| {
        let n = s.pts.len();
        (0..n).map(|i| (s.pts[i], s.pts[(i + 1) % n])).fold(0, |w, (a, b)| {
            let left = (b[0] - a[0]) * (q[1] - a[1]) - (q[0] - a[0]) * (b[1] - a[1]);
            w + (a[1] <= q[1] && b[1] > q[1] && left > 0.0) as i32 - (a[1] > q[1] && b[1] <= q[1] && left < 0.0) as i32
        }) != 0
    };
    let mut bad = vec![];
    for fold in (0..=175).step_by(5) {
        for (kind, thick) in [(0, 80.0), (1, 80.0), (2, 80.0), (0, 30.0), (1, 30.0), (2, 30.0)] {
            let (s, c) = (fold as f32).to_radians().sin_cos();
            let (from, elbow, to) = (p(-150.0, 0.0), p(0.0, 0.0), p(130.0 * c, 130.0 * s));
            let way = match kind {
                0 => Shape { pts: vec![from, elbow, to], closed: false },
                1 => line(&[from, elbow, to]),
                _ => line(&(0..=12).map(|i| i as f32 / 12.0).map(|u| mix2(mix2(from, elbow, u), mix2(elbow, to, u), u)).collect::<Vec<_>>()),
            };
            let body = tube(&way, |_| thick);
            let far = |q: P| {
                let d = |a: P, b: P| {
                    let k = clamp01(((q[0] - a[0]) * (b[0] - a[0]) + (q[1] - a[1]) * (b[1] - a[1])) / dist(a, b).powi(2).max(1e-6));
                    dist(q, mix2(a, b, k))
                };
                way.pts.windows(2).map(|v| d(v[0], v[1])).fold(1e9, f32::min)
            };
            let (mut hole, mut over) = (0f32, 0f32);
            for i in 0..9000 {
                let q = p(-200.0 + 4.0 * (i % 100) as f32 + 0.37, -180.0 + 4.0 * (i / 100) as f32 + 0.21);
                let d = far(q) - thick / 2.0;
                if within(&body, q) { over = over.max(d) } else { hole = hole.max(-d) }
            }
            if hole > thick * 0.04 || over > thick * 0.04 {
                bad.push(format!("fold {fold} way {kind} thick {thick}: missing {hole:.1}, too much {over:.1}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} of 216:\n{}", bad.len(), bad.join("\n"));
}
impl Shape {
    pub fn map(&self, f: impl Fn(P) -> P) -> Shape {
        Shape { pts: self.pts.iter().map(|q| f(*q)).collect(), closed: self.closed }
    }
    pub fn mv(&self, x: f32, y: f32) -> Shape {
        self.map(|q| [q[0] + x, q[1] + y])
    }
    pub fn aff(&self, a: Aff) -> Shape {
        self.map(|q| a.go(q))
    }
    pub fn bounds(&self) -> [f32; 4] {
        self.pts.iter().fold([1e9, 1e9, -1e9, -1e9], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])])
    }
    pub fn center(&self) -> P {
        let b = self.bounds();
        [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0]
    }
    /// The point at a share of the line, 0 its beginning, 1 its end, measured by length.
    pub fn at(&self, u: f32) -> P {
        self.at_share(u, &along(&self.pts))
    }
    fn at_share(&self, u: f32, at: &[f32]) -> P {
        if at.len() < 2 {
            return self.pts.first().copied().unwrap_or(p(0.0, 0.0));
        }
        let u = clamp01(u);
        let i = at.partition_point(|v| *v < u).clamp(1, at.len() - 1);
        mix2(self.pts[i - 1], self.pts[i], clamp01((u - at[i - 1]) / (at[i] - at[i - 1]).max(1e-9)))
    }
    /// The part of an open line between two shares of it.
    pub fn part(&self, a: f32, b: f32) -> Shape {
        let n = (self.pts.len() as f32 * (b - a)).ceil().max(3.0) as i32;
        let at = along(&self.pts);
        Shape { pts: (0..=n).map(|i| self.at_share(lerp(a, b, i as f32 / n as f32), &at)).collect(), closed: false }
    }
}
