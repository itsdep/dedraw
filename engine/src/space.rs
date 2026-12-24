//! A camera that goes round a hero: places in a room of three dimensions, and flat drawings that stand in it.
use crate::art::{Art, C};
use crate::geom::*;
use crate::person::Pose;

/// A place in the room: x to the right, y up, z towards the one who stands in front. Measures are those of a figure of size 1, about 1100 high.
pub type V = [f32; 3];

/// Where one looks from. It never tilts, so upright things stay upright and figures fit in; for a view from above raise it and put `mid` lower.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub at: V,
    /// 0 looks from the front (from +z), PI/2 from the right side (from +x), PI from behind
    pub turn: f32,
    /// how large a thing one unit away would be; 1400 is a usual lens for a frame 1920 wide, 2600 a long one
    pub zoom: f32,
    /// the point of the frame that lies straight ahead: the horizon runs through it
    pub mid: P,
}
impl Eye {
    /// Stand at `from` and look at `it`, which comes to the point `mid` of the frame.
    pub fn look(from: V, it: V, zoom: f32, mid: P) -> Eye {
        let (x, z) = (from[0] - it[0], from[2] - it[2]);
        let d = x.hypot(z).max(1.0);
        Eye { at: from, turn: x.atan2(z), zoom, mid: p(mid[0], mid[1] - (from[1] - it[1]) * zoom / d) }
    }
    /// Go round `it`: `far` away, at the angle `turn`, the eye `high` above it. For a camera that circles let `turn` grow.
    pub fn round(it: V, far: f32, turn: f32, high: f32, zoom: f32, mid: P) -> Eye {
        Eye { turn, ..Eye::look([it[0] + far * turn.sin(), it[1] + high, it[2] + far * turn.cos()], it, zoom, mid) }
    }
    /// How far a place is in front of the eye.
    pub fn depth(&self, q: V) -> f32 {
        let (s, c) = self.turn.sin_cos();
        (self.at[0] - q[0]) * s + (self.at[2] - q[2]) * c
    }
    /// Where a place is in the frame and how large things are there. Nothing if it is behind the eye.
    pub fn see(&self, q: V) -> Option<(P, f32)> {
        let d = self.depth(q);
        if d < 1.0 {
            return None;
        }
        let (s, c) = self.turn.sin_cos();
        let k = self.zoom / d;
        Some((p(self.mid[0] + ((q[0] - self.at[0]) * c - (q[2] - self.at[2]) * s) * k, self.mid[1] - (q[1] - self.at[1]) * k), k))
    }
    /// The direction in which a point of the frame lies: the ray from `at`. One unit of it goes one unit deep.
    pub fn ray(&self, q: P) -> V {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = ((q[0] - self.mid[0]) / self.zoom, -(q[1] - self.mid[1]) / self.zoom);
        [x * c - s, y, -x * s - c]
    }
    /// Where the ray through a point of the frame meets the plane through `o` with the sides `u` and `v`: the shares of both sides, for
    /// `Art::lay_at` with a painted ground, a wall, a screen. Nothing if it does not.
    pub fn plane(&self, q: P, o: V, u: V, v: V) -> Option<P> {
        let r = self.ray(q);
        let n = cross(u, v);
        let d = dot(r, n);
        if d.abs() < 1e-6 {
            return None;
        }
        let far = dot([o[0] - self.at[0], o[1] - self.at[1], o[2] - self.at[2]], n) / d;
        if far < 1.0 {
            return None;
        }
        let e: V = std::array::from_fn(|i| self.at[i] + r[i] * far - o[i]);
        // the sides need not stand square on each other
        let (uu, uv, vv, eu, ev) = (dot(u, u), dot(u, v), dot(v, v), dot(e, u), dot(e, v));
        let k = uu * vv - uv * uv;
        Some(p((eu * vv - ev * uv) / k, (ev * uu - eu * uv) / k))
    }
    /// `yaw` for the pose of a figure that looks along `heading`: 0 towards +z, PI/2 towards +x.
    pub fn yaw(&self, heading: f32) -> f32 {
        let y = heading - self.turn;
        (y + std::f32::consts::PI).rem_euclid(2.0 * std::f32::consts::PI) - std::f32::consts::PI
    }
    /// For the function you give to `draw`: `q` is the pose of some moment as this eye sees it, `then` the eye of that moment. So the figure
    /// knows that the camera goes on round him: his ear, his backpack come round softly, and his hair does not fly from it.
    /// `who.draw(a, t, |s| eye.goes_on(walk(s, &eye), &eye_at(s)))`
    pub fn goes_on(&self, q: Pose, then: &Eye) -> Pose {
        Pose { yaw: q.yaw + self.turn - then.turn, camera: q.camera + then.turn, ..q }
    }
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// A thing painted once and put up many times, near and far: a tree, a stone, a cloud. It keeps smaller copies of itself, so that it does not
/// flicker when it is small.
pub struct Stamp {
    /// each half as large as the one before: width, height, colours with how solid they are
    all: Vec<(usize, usize, Vec<[f32; 4]>)>,
    /// how solid the least solid pixel of a square of 4, 8, 16... is
    least: Vec<(usize, usize, Vec<f32>)>,
    /// from the scene of the sheet to the first picture
    to: Aff,
}
impl Stamp {
    /// Paint it on a sheet of its own, `wide` x `high` in its own measures; `fine` is how many pixels one of them gets.
    pub fn new(like: &Art, wide: f32, high: f32, fine: f32, f: impl FnOnce(&mut Art)) -> Stamp {
        let mut a = Art::styled(like.style, wide as usize, high as usize, fine);
        (a.ambient, a.lamps) = (like.ambient, like.lamps.clone());
        a.track();
        f(&mut a);
        let (w, h) = (a.w, a.h);
        let mut all = vec![(w, h, a.covered())];
        while all.last().unwrap().0.min(all.last().unwrap().1) > 3 {
            let (w, h, b) = all.last().unwrap();
            let (m, n) = (w.div_ceil(2), h.div_ceil(2));
            let half = (0..m * n)
                .map(|i| {
                    let (x, y) = (i % m * 2, i / m * 2);
                    let at = |x: usize, y: usize| if x < *w && y < *h { b[y * w + x] } else { [0.0; 4] };
                    let q = [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)];
                    std::array::from_fn(|z| (q[0][z] + q[1][z] + q[2][z] + q[3][z]) / 4.0)
                })
                .collect();
            all.push((m, n, half));
        }
        let (mut m, mut n, mut low) = (w, h, all[0].2.iter().map(|c| c[3]).collect::<Vec<f32>>());
        let mut least = vec![];
        while least.len() < 6 && m.min(n) > 3 {
            let (w, h) = (m, n);
            (m, n) = (w.div_ceil(2), h.div_ceil(2));
            low = (0..m * n)
                .map(|i| {
                    let (x, y) = (i % m * 2, i / m * 2);
                    let at = |x: usize, y: usize| if x < w && y < h { low[y * w + x] } else { 0.0 };
                    at(x, y).min(at(x + 1, y)).min(at(x, y + 1)).min(at(x + 1, y + 1))
                })
                .collect();
            if w < all[0].0 {
                least.push((m, n, low.clone()));
            }
        }
        Stamp { all, least, to: Aff([fine, 0.0, 0.0, fine, 0.0, 0.0]) }
    }
    #[inline]
    fn read(&self, n: usize, x: f32, y: f32) -> [f32; 4] {
        let (w, h, b) = &self.all[n];
        let (fx, fy) = (x - 0.5, y - 0.5);
        let (i, j) = (fx.floor(), fy.floor());
        let (u, t) = (fx - i, fy - j);
        let (i, j) = (i as i32, j as i32);
        let mix = |q: [&[f32; 4]; 4]| -> [f32; 4] {
            if q.iter().all(|q| q[3] == 0.0) {
                return [0.0; 4];
            }
            std::array::from_fn(|z| (q[0][z] * (1.0 - u) + q[1][z] * u) * (1.0 - t) + (q[2][z] * (1.0 - u) + q[3][z] * u) * t)
        };
        if i >= 0 && j >= 0 && i + 1 < *w as i32 && j + 1 < *h as i32 {
            let k = j as usize * w + i as usize;
            let (a, b) = (&b[k..k + 2], &b[k + w..k + w + 2]);
            return mix([&a[0], &a[1], &b[0], &b[1]]);
        }
        let none = [0.0; 4];
        let at = |i: i32, j: i32| if i >= 0 && j >= 0 && i < *w as i32 && j < *h as i32 { &b[j as usize * w + i as usize] } else { &none };
        mix([at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)])
    }
}
impl Stamp {
    /// Where it paints in the scene when it is put up at `at`: left, top, right, bottom.
    pub fn bounds(&self, at: Aff) -> [f32; 4] {
        let (w, h, _) = &self.all[0];
        board(0.0, 0.0, *w as f32 / self.to.0[0], *h as f32 / self.to.0[3], 0.0, 1).aff(at).bounds()
    }
}
impl Art {
    /// Paint things from far to near: of each how far away it is, where it paints ([`Stamp::bounds`]), and what `show` needs to know.
    /// When the camera moves, two of them change their order, and at once that would pop. While they are less than `soft` apart in depth, one
    /// goes over into the other.
    pub fn far_to_near<T>(&mut self, mut all: Vec<(f32, [f32; 4], T)>, soft: f32, mut show: impl FnMut(&mut Art, &T)) {
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        for i in 0..all.len() {
            let (d, b, now) = &all[i];
            show(self, now);
            for (e, c, other) in all[..i].iter().rev().take_while(|o| o.0 - d < soft) {
                let both = [b[0].max(c[0]), b[1].max(c[1]), b[2].min(c[2]), b[3].min(c[3])];
                if both[0] < both[2] && both[1] < both[3] {
                    let part = self.part_of(both, 2.0);
                    if part[0] < part[2] && part[1] < part[3] {
                        self.only = Some(part);
                        self.fade_part(part, 0.5 * smooth(1.0, 0.0, (e - d) / soft), |a| show(a, other));
                        self.only = None;
                    }
                }
            }
        }
    }
    /// Put up a stamp: `at` brings its measures into the scene (`Aff::at(place, 0.0, k, k)` with the point (0, 0) of its sheet at `place`).
    /// `air` is the colour of the distance and how much of it lies before the thing; `blur` 1 or 2 is out of focus.
    pub fn stamp(&mut self, s: &Stamp, at: Aff, air: (C, f32), blur: f32) {
        self.stamp_seen(s, at, air, blur, |_, _| true);
    }
    /// The same, but only in those squares of `TILE` pixels where `seen` says so.
    pub(crate) fn stamp_seen(&mut self, s: &Stamp, at: Aff, air: (C, f32), blur: f32, seen: impl Fn(usize, usize) -> bool) {
        let whole = self.view.mul(at);
        let back = s.to.mul(whole.inv());
        let [x0, y0, x1, y1] = s.over(whole, self.only.unwrap_or(self.whole()));
        let level = (back.scale().max(1e-3).log2().max(0.0) + blur).min(s.all.len() as f32 - 1.001).max(0.0);
        let (n, u) = (level as usize, level.fract());
        let k = 0.5f32.powi(n as i32);
        for y in y0..y1 {
            let mut x = x0;
            while x < x1 {
                let end = ((x / TILE + 1) * TILE).min(x1);
                if !seen(x / TILE, y / TILE) {
                    x = end;
                    continue;
                }
                for x in x..end {
                    let q = back.go([x as f32 + 0.5, y as f32 + 0.5]);
                    let mut c = s.read(n, q[0] * k, q[1] * k);
                    if u > 0.02 {
                        let d = s.read(n + 1, q[0] * k * 0.5, q[1] * k * 0.5);
                        for z in 0..4 {
                            c[z] += (d[z] - c[z]) * u;
                        }
                    }
                    if c[3] > 0.004 {
                        let rgb: C = std::array::from_fn(|z| c[z] / c[3] * (1.0 - air.1) + air.0[z] * air.1);
                        self.dot(x, y, rgb, c[3].min(1.0));
                    }
                }
                x = end;
            }
        }
    }
}
/// Pixels of one side of the squares in which [`Hidden`] thinks.
pub(crate) const TILE: usize = 8;
impl Stamp {
    /// The pixels in which it lies when `whole` brings it onto the sheet, inside `part`.
    fn over(&self, whole: Aff, part: [usize; 4]) -> [usize; 4] {
        let (w, h, _) = &self.all[0];
        let (w, h) = (*w as f32 / self.to.0[0], *h as f32 / self.to.0[3]);
        let c = [p(0.0, 0.0), p(w, 0.0), p(w, h), p(0.0, h)].map(|q| whole.go(q));
        let lo = |i: usize| c.iter().map(|q| q[i]).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
        let hi = |i: usize| c.iter().map(|q| q[i]).fold(f32::MIN, f32::max).ceil().max(0.0) as usize;
        [lo(0).clamp(part[0], part[2]), lo(1).clamp(part[1], part[3]), hi(0).clamp(part[0], part[2]), hi(1).clamp(part[1], part[3])]
    }
}
/// What nobody will see, because something solid is painted over it later: for every square of the sheet the number of the last thing that
/// covers all of it. In a wood that is most of it.
pub(crate) struct Hidden {
    wide: usize,
    high: usize,
    last: Vec<u32>,
}
impl Hidden {
    pub fn new(a: &Art) -> Hidden {
        let (wide, high) = (a.w.div_ceil(TILE), a.h.div_ceil(TILE));
        Hidden { wide, high, last: vec![0; wide * high] }
    }
    /// Thing number `n`, counted from 1 in the order of painting, is this stamp.
    pub fn stamp(&mut self, a: &Art, s: &Stamp, at: Aff, n: u32) {
        let whole = a.view.mul(at);
        let back = s.to.mul(whole.inv());
        let [x0, y0, x1, y1] = s.over(whole, a.whole());
        if s.least.is_empty() || x0 >= x1 || y0 >= y1 {
            return;
        }
        // what a pixel takes its colour from reaches a little beyond it
        let more = back.scale().max(1.0) * 2.0;
        for j in y0 / TILE..y1.div_ceil(TILE).min(self.high) {
            for i in x0 / TILE..x1.div_ceil(TILE).min(self.wide) {
                let (l, u) = ((i * TILE) as f32, (j * TILE) as f32);
                let t = TILE as f32;
                let c = [p(l, u), p(l + t, u), p(l + t, u + t), p(l, u + t)].map(|q| back.go(q));
                let lo = |i: usize| c.iter().map(|q| q[i]).fold(f32::MAX, f32::min) - more;
                let hi = |i: usize| c.iter().map(|q| q[i]).fold(f32::MIN, f32::max) + more;
                let (lo, hi) = ([lo(0), lo(1)], [hi(0), hi(1)]);
                if lo[0] < 0.0 || lo[1] < 0.0 {
                    continue;
                }
                let m = (((hi[0] - lo[0]).max(hi[1] - lo[1]) / 8.0).log2().ceil().max(0.0) as usize).min(s.least.len() - 1);
                let (w, h, low) = &s.least[m];
                let k = 0.25 * 0.5f32.powi(m as i32);
                let r = |v: f32| (v * k) as usize;
                if r(hi[0]) < *w && r(hi[1]) < *h && (r(lo[1])..=r(hi[1])).all(|y| (r(lo[0])..=r(hi[0])).all(|x| low[y * w + x] > 0.985)) {
                    let v = &mut self.last[j * self.wide + i];
                    *v = n.max(*v);
                }
            }
        }
    }
    /// Can one see thing `n` in this square at all?
    pub fn seen(&self, n: u32, i: usize, j: usize) -> bool {
        self.last[j * self.wide + i] <= n
    }
    /// The same for a pixel.
    pub fn at(&self, n: u32, q: P) -> bool {
        self.seen(n, (q[0].max(0.0) as usize / TILE).min(self.wide - 1), (q[1].max(0.0) as usize / TILE).min(self.high - 1))
    }
    /// Is there a square in this part of the sheet where one can see thing `n`?
    pub fn any(&self, n: u32, part: [usize; 4]) -> bool {
        part[0] < part[2] && (part[1] / TILE..part[3].div_ceil(TILE)).any(|j| (part[0] / TILE..part[2].div_ceil(TILE)).any(|i| self.seen(n, i, j)))
    }
}
