//! The sheet we paint on: light, matter, brushes, ink, and what happens to the whole picture at the end.
use crate::{geom::*, look::*, raster::*};

pub type C = [f32; 3];
/// "#e8603f", or short "#fff".
pub fn hex(s: &str) -> C {
    let short = s.trim_start_matches('#');
    let v = u32::from_str_radix(short, 16).ok().and_then(|v| match short.len() {
        6 => Some(v),
        3 => Some(((v >> 8 & 15) << 16 | (v >> 4 & 15) << 8 | (v & 15)) * 17),
        _ => None,
    });
    let v = v.unwrap_or_else(|| panic!("a colour like #e8603f, not {s:?}"));
    [(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}
pub fn mixc(a: C, b: C, u: f32) -> C {
    [lerp(a[0], b[0], u), lerp(a[1], b[1], u), lerp(a[2], b[2], u)]
}

/// What a thing is made of. Four tones of one colour; light decides which one a pixel gets.
#[derive(Clone, Copy)]
pub struct Mat {
    pub deep: C,
    pub dark: C,
    pub base: C,
    pub light: C,
    /// How far the edge curves away from us, in pixels. 0 is a flat board, half the width is a ball or a pipe.
    pub round: f32,
    /// How broken the borders between tones are: the brush skipping over the surface.
    pub rough: f32,
    /// Direction of the brush and length and width of its marks.
    pub flow: f32,
    pub mark: [f32; 2],
    pub gloss: f32,
    /// Shines by itself: paper of a lantern, a window.
    pub glow: f32,
    pub seed: i32,
}
impl Mat {
    pub fn new(c: &str) -> Mat {
        Mat::of(hex(c))
    }
    pub fn of(b: C) -> Mat {
        Mat {
            deep: mixc(b, hex("#120a2c"), 0.78),
            dark: mixc(b, hex("#2c1a55"), 0.5),
            base: b,
            light: mixc(b, hex("#fff0c4"), 0.42),
            round: 30.0,
            rough: 0.35,
            flow: 0.4,
            mark: [46.0, 5.0],
            gloss: 0.0,
            glow: 0.0,
            seed: 1,
        }
    }
    pub fn round(mut self, v: f32) -> Mat {
        self.round = v;
        self
    }
    pub fn rough(mut self, v: f32) -> Mat {
        self.rough = v;
        self
    }
    pub fn flow(mut self, a: f32, long: f32, wide: f32) -> Mat {
        self.flow = a;
        self.mark = [long, wide];
        self
    }
    pub fn gloss(mut self, v: f32) -> Mat {
        self.gloss = v;
        self
    }
    pub fn glow(mut self, v: f32) -> Mat {
        self.glow = v;
        self
    }
    pub fn seed(mut self, v: i32) -> Mat {
        self.seed = v;
        self
    }
    pub fn lit(mut self, c: &str) -> Mat {
        self.light = hex(c);
        self
    }
    pub fn shade(mut self, dark: &str, deep: &str) -> Mat {
        self.dark = hex(dark);
        self.deep = hex(deep);
        self
    }
}

/// A lamp. `at` is x, y and height above the picture; `reach` is where it has lost half its strength.
#[derive(Clone, Copy)]
pub struct Lamp {
    pub at: [f32; 3],
    pub color: C,
    pub power: f32,
    pub reach: f32,
}

#[derive(Clone)]
pub struct Art {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 3]>,
    pub body: Vec<f32>,
    pub view: Aff,
    pub lamps: Vec<Lamp>,
    pub ambient: C,
    pub(crate) clips: Vec<std::sync::Arc<Mask>>,
    pub ink: C,
    cover: Option<Vec<[f32; 4]>>,
    /// A finished frame without a background: how solid every pixel is. `px` then holds the colours alone.
    pub(crate) clear: Option<Vec<f32>>,
    pub(crate) meant: bool,
    pub(crate) base: Aff,
    /// pixels of one unit of the scene without a camera
    fine: f32,
    /// see look.rs
    pub style: Look,
    /// where the lines of an engraving run
    pub grain: Vec<f32>,
    solid: bool,
    /// The moment of the film. Set it, and ink lines live a little: their thickness wanders slowly instead of standing still.
    pub time: f32,
    /// How long a loop is, 0 if the film is none. Blinks, breeze in the hair, living lines then fit together where the end meets the beginning.
    pub around: f32,
    /// From when to when the shot lasts that is painted now. Hair, cloth and turning hands look at the moments around `t`: they must not see
    /// what the hero does before or after a cut.
    pub shot: (f32, f32),
    /// The air before what is painted now: its colour, and how much of it, 0 to 1. For things far away.
    pub air: (C, f32),
    /// paint only inside this part of the sheet
    pub(crate) only: Option<[usize; 4]>,
    /// lines drawn so far: every line keeps its own hand from frame to frame
    pub(crate) lines: i32,
    /// something was painted, see `touched`
    wet: bool,
    /// the joints of the figures in it, see steady.rs
    pub(crate) bodies: Vec<crate::steady::Joints>,
    /// for `check`: where two pictures of a figure shine through each other now, and how much of the frame that is
    pub(crate) mixed: Vec<(P, f32)>,
    /// see `gate`
    pub(crate) gates: Gates,
}
/// Where a figure decided what lies in front of what, and which side of a hand one sees.
#[derive(Clone, Default)]
pub(crate) struct Gates {
    /// nothing is painted, only the decisions are written down
    pub dry: bool,
    pub made: Vec<Choice>,
    pub given: Vec<Choice>,
}
/// The place in the code, a number for things of which there are several, and what was decided there.
pub(crate) type Choice = ((&'static str, u32, i32), bool);
/// A decision that changes the picture at once: `gate!(a, i, z > 0.0)`. A figure asks for all of them a little earlier and later too, and lets
/// one picture go over into the other, see `Person::paint`.
macro_rules! gate {
    ($a:expr, $i:expr, $yes:expr) => {{
        let yes = $yes;
        $a.gate((file!(), line!(), $i as i32), yes)
    }};
}
pub(crate) use gate;
/// What was in a part of the sheet at some moment.
pub(crate) struct Before {
    /// from x, y to x, y
    part: [usize; 4],
    px: Vec<C>,
    body: Vec<f32>,
    cover: Option<Vec<[f32; 4]>>,
    grain: Vec<f32>,
    lamps: Vec<Lamp>,
}
/// A drawn line of an engraving stays a line.
pub(crate) const SOLID: f32 = -1e9;

/// How a brush leaves its mark.
#[derive(Clone, Copy)]
pub struct Brush {
    pub width: f32,
    pub color: C,
    pub alpha: f32,
    /// 0 loaded with paint, 1 almost dry: bristles show
    pub dry: f32,
    /// thin at the start and the end
    pub taper: [f32; 2],
    /// how different the bristles are in colour
    pub vary: f32,
    pub seed: i32,
}
impl Brush {
    pub fn new(color: &str, width: f32) -> Brush {
        Brush::of(hex(color), width)
    }
    pub fn of(color: C, width: f32) -> Brush {
        Brush { width, color, alpha: 1.0, dry: 0.35, taper: [0.1, 0.3], vary: 0.08, seed: 1 }
    }
    pub fn a(mut self, v: f32) -> Brush {
        self.alpha = v;
        self
    }
    pub fn dry(mut self, v: f32) -> Brush {
        self.dry = v;
        self
    }
    pub fn taper(mut self, a: f32, b: f32) -> Brush {
        self.taper = [a, b];
        self
    }
    pub fn seed(mut self, v: i32) -> Brush {
        self.seed = v;
        self
    }
}

impl Art {
    pub fn new(w: usize, h: usize, scale: f32) -> Art {
        Art::styled(now(), w, h, scale)
    }
    /// A sheet in a look of its own, whatever look the film has: for a film that changes its look on the way.
    pub fn styled(style: Look, w: usize, h: usize, scale: f32) -> Art {
        let (w, h) = ((w as f32 * scale).round() as usize, (h as f32 * scale).round() as usize);
        let grain =
            if style.print == Print::Hatch { (0..w * h).map(|i| (i / w) as f32 / scale + ((i % w) as f32 / scale) * 0.12).collect() } else { vec![] };
        Art {
            style,
            grain,
            solid: false,
            time: 0.0,
            around: 0.0,
            shot: (f32::MIN, f32::MAX),
            air: ([0.0; 3], 0.0),
            only: None,
            lines: 0,
            wet: false,
            bodies: vec![],
            mixed: vec![],
            gates: Gates::default(),
            w,
            h,
            px: vec![if style.print == Print::None && style.shade != Shade::Neon { [0.0; 3] } else { style.ground }; w * h],
            body: vec![0.5; w * h],
            view: Aff([scale, 0.0, 0.0, scale, 0.0, 0.0]),
            lamps: vec![],
            ambient: [0.3; 3],
            clips: vec![],
            ink: style.ink,
            cover: None,
            clear: None,
            meant: false,
            base: Aff([scale, 0.0, 0.0, scale, 0.0, 0.0]),
            fine: scale,
        }
    }
    /// Look at a part of the scene: `at` comes to the middle of the picture. Call it before painting. A second call replaces the first:
    /// `camera(middle, 1.0)` is the whole scene again.
    pub fn camera(&mut self, at: P, zoom: f32) {
        let k = self.fine * zoom;
        self.base = Aff([k, 0.0, 0.0, k, self.w as f32 / 2.0 - at[0] * k, self.h as f32 / 2.0 - at[1] * k]);
        self.view = self.base;
    }
    /// Draw in a moved, turned or scaled frame.
    pub fn with(&mut self, a: Aff, f: impl FnOnce(&mut Art)) {
        let old = self.view;
        self.view = old.mul(a);
        f(self);
        self.view = old;
    }
    /// What is drawn inside keeps the same hand in every frame, however many lines came before it. Give each thing its own number:
    /// without it a leaf that leaves the picture changes the lines of everything drawn after it.
    pub fn steady(&mut self, thing: i32, f: impl FnOnce(&mut Art)) {
        let lines = std::mem::replace(&mut self.lines, 20_000 + thing.rem_euclid(1 << 16) * 500);
        f(self);
        self.lines = lines;
    }
    pub(crate) fn gate(&mut self, key: (&'static str, u32, i32), yes: bool) -> bool {
        if self.gates.dry {
            if !self.gates.made.iter().any(|q| q.0 == key) {
                self.gates.made.push((key, yes));
            }
            return yes;
        }
        self.gates.given.iter().find(|q| q.0 == key).map_or(yes, |q| q.1)
    }
    /// Remember a part of the sheet, given as x, y, x, y in pixels.
    pub(crate) fn before(&self, part: [usize; 4]) -> Before {
        let [x0, y0, x1, y1] = part;
        fn cut<T: Copy>(v: &[T], w: usize, [x0, y0, x1, y1]: [usize; 4]) -> Vec<T> {
            let mut out = Vec::with_capacity((x1 - x0) * (y1 - y0));
            if !v.is_empty() {
                (y0..y1).for_each(|y| out.extend_from_slice(&v[y * w + x0..y * w + x1]));
            }
            out
        }
        let part = [x0, y0, x1, y1];
        Before {
            part,
            px: cut(&self.px, self.w, part),
            body: cut(&self.body, self.w, part),
            cover: self.cover.as_ref().map(|v| cut(v, self.w, part)),
            grain: cut(&self.grain, self.w, part),
            lamps: self.lamps.clone(),
        }
    }
    /// All of the sheet.
    pub(crate) fn whole(&self) -> [usize; 4] {
        [0, 0, self.w, self.h]
    }
    /// The part of the sheet in which a shape of the present frame lies, with `more` around it.
    pub(crate) fn part_of(&self, [x0, y0, x1, y1]: [f32; 4], more: f32) -> [usize; 4] {
        let q = [[x0 - more, y0 - more], [x1 + more, y0 - more], [x0 - more, y1 + more], [x1 + more, y1 + more]].map(|q| self.view.go(q));
        let end = |z: usize, most: usize| {
            let (lo, hi) = q.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q[z]), hi.max(q[z])));
            ((lo.floor().max(0.0) as usize).min(most), (hi.ceil().max(0.0) as usize).min(most))
        };
        let ((x0, x1), (y0, y1)) = (end(0, self.w), end(1, self.h));
        [x0, y0, x1, y1]
    }
    /// Two pictures of a figure are to go over into each other: how much of the frame differs, and where.
    pub(crate) fn note_mixed(&mut self, o: &Before, k: f32) {
        let [x0, y0, x1, _] = o.part;
        let (mut n, mut mid) = (0.0, p(0.0, 0.0));
        for (i, c) in o.px.iter().enumerate() {
            let (x, y) = (x0 + i % (x1 - x0), y0 + i / (x1 - x0));
            let d = &self.px[y * self.w + x];
            if (0..3).map(|z| (c[z].clamp(0.0, 1.0) - d[z].clamp(0.0, 1.0)).abs()).sum::<f32>() > 0.36 {
                n += 1.0;
                mid = p(mid[0] + x as f32, mid[1] + y as f32);
            }
        }
        if n > 0.0 {
            // half and half is worst
            let much = n / (self.w * self.h) as f32 * 4.0 * k * (1.0 - k);
            self.mixed.push((p(mid[0] / n / self.w as f32, mid[1] / n / self.h as f32), much));
        }
    }
    /// Lay `k` of what was there over what is there now: 1 brings all of it back.
    pub(crate) fn blend(&mut self, o: &Before, k: f32) {
        let [x0, y0, x1, y1] = o.part;
        let wide = x1 - x0;
        for y in y0..y1 {
            let (here, there) = (y * self.w + x0, (y - y0) * wide);
            let (here, there) = (here..here + wide, there..there + wide);
            for (d, c) in self.px[here.clone()].iter_mut().zip(&o.px[there.clone()]) {
                if d != c {
                    *d = mixc(*d, *c, k);
                }
            }
            for (d, c) in self.body[here.clone()].iter_mut().zip(&o.body[there.clone()]) {
                *d += (c - *d) * k;
            }
            // a drawn line of an engraving is there or not
            if k > 0.5 && !o.grain.is_empty() {
                self.grain[here.clone()].copy_from_slice(&o.grain[there.clone()]);
            }
            if let (Some(d), Some(c)) = (&mut self.cover, &o.cover) {
                for (d, c) in d[here].iter_mut().zip(&c[there]) {
                    *d = std::array::from_fn(|z| lerp(d[z], c[z], k));
                }
            }
        }
        if k >= 1.0 {
            self.lamps.clone_from(&o.lamps);
        }
    }
    /// Everything that `f` paints is only there to the share `k`, as one thing: nothing shines through inside it. For what comes, goes or
    /// changes from behind to the front: at once it would pop. With 1 it costs nothing, with 0 nothing is painted.
    pub fn fade(&mut self, k: f32, f: impl FnOnce(&mut Art)) {
        let part = self.whole();
        self.fade_part(part, k, f);
    }
    /// The same with a share for every place: smoke that gets thin at its top. `k` is asked in the present frame, `bounds` is where `f` paints.
    pub(crate) fn fade_by(&mut self, bounds: [f32; 4], k: impl Fn(P) -> f32, f: impl FnOnce(&mut Art)) {
        if self.gates.dry {
            return f(self);
        }
        let old = self.before(self.part_of(bounds, 0.0));
        f(self);
        let ([x0, y0, x1, y1], inv) = (old.part, self.view.inv());
        for (n, (x, y)) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).enumerate() {
            let i = y * self.w + x;
            if self.px[i] == old.px[n] {
                continue;
            }
            let k = 1.0 - clamp01(k(inv.go(p(x as f32 + 0.5, y as f32 + 0.5))));
            if k > 0.0 {
                self.px[i] = mixc(self.px[i], old.px[n], k);
                self.body[i] += (old.body[n] - self.body[i]) * k;
                if k > 0.5 && !old.grain.is_empty() {
                    self.grain[i] = old.grain[n];
                }
                if let (Some(d), Some(c)) = (&mut self.cover, &old.cover) {
                    d[i] = std::array::from_fn(|z| lerp(d[i][z], c[n][z], k));
                }
            }
        }
    }
    /// The same when it is known where `f` paints: faster.
    pub(crate) fn fade_part(&mut self, part: [usize; 4], k: f32, f: impl FnOnce(&mut Art)) {
        if k >= 0.999 || self.gates.dry {
            return f(self);
        }
        if k <= 0.001 {
            return;
        }
        let old = self.before(part);
        f(self);
        self.blend(&old, 1.0 - k);
    }
    /// The lines of a part of a figure count from `n`, and those after it go on as if it was not there: one line more or less in an eye or in
    /// the hair must not change the hand of all that is drawn later.
    pub(crate) fn own(&mut self, n: i32, f: impl FnOnce(&mut Art)) {
        let old = std::mem::replace(&mut self.lines, n);
        f(self);
        self.lines = old;
    }
    /// This frame jumps on purpose: a flash, a blow, words that pop up. `check` then says nothing about jerks right here, so that the real ones
    /// are not lost among them. Not for a hand that jerks.
    pub fn meant(&mut self) {
        self.meant = true;
    }
    /// Everything inside `f` stays within the shape.
    #[track_caller]
    pub fn clip(&mut self, s: &Shape, f: impl FnOnce(&mut Art)) {
        if self.gates.dry {
            return f(self);
        }
        if let Some(m) = raster(s, &self.view, self.w, self.h) {
            self.clips.push(std::sync::Arc::new(m));
            f(self);
            self.clips.pop();
        }
    }
    /// `f` colours a cloth that is painted already and whose own colour is `base`: what it paints within `s` keeps the light and shade that lie there.
    #[track_caller]
    pub fn dye(&mut self, s: &Shape, base: C, f: impl FnOnce(&mut Art)) {
        if self.gates.dry || s.pts.is_empty() {
            return self.clip(s, f);
        }
        let old = self.before(self.part_of(s.bounds(), 2.0));
        self.clip(s, f);
        let [x0, y0, x1, _] = old.part;
        let flat = grey(self.style.mix(base)).max(0.04);
        for (i, o) in old.px.iter().enumerate() {
            let q = &mut self.px[(y0 + i / (x1 - x0)) * self.w + x0 + i % (x1 - x0)];
            if q != o {
                let k = (grey(*o) / flat).clamp(0.25, 1.35);
                *q = q.map(|v| v * k);
            }
        }
    }
    /// Everything inside `f` stays out of the shape.
    #[track_caller]
    pub fn outside(&mut self, s: &Shape, f: impl FnOnce(&mut Art)) {
        let mut all = Mask { x: 0, y: 0, w: self.w as i32, h: self.h as i32, a: vec![1.0; self.w * self.h] };
        if let Some(m) = raster(s, &self.view, self.w, self.h) {
            for j in 0..m.h {
                for i in 0..m.w {
                    all.a[((m.y + j) * all.w + m.x + i) as usize] = 1.0 - m.a[(j * m.w + i) as usize];
                }
            }
        }
        self.clips.push(std::sync::Arc::new(all));
        f(self);
        self.clips.pop();
    }
    /// `f` paints only where the picture stayed as it was from `bare` to `still` and has changed since: what lay there in sight is covered now.
    pub(crate) fn back_over(&mut self, bare: &Before, still: &Before, f: impl FnOnce(&mut Art)) {
        if self.gates.dry {
            return f(self);
        }
        let [x0, y0, x1, y1] = bare.part;
        let at = |k: usize| (y0 + k / (x1 - x0)) * self.w + x0 + k % (x1 - x0);
        let a = bare.px.iter().zip(&still.px).enumerate().map(|(k, (b, s))| if b == s && *s != self.px[at(k)] { 1.0 } else { 0.0 }).collect();
        self.clips.push(std::sync::Arc::new(Mask { x: x0 as i32, y: y0 as i32, w: (x1 - x0) as i32, h: (y1 - y0) as i32, a }));
        f(self);
        self.clips.pop();
    }
    /// A thing at a head whose middle is (0, 0) comes from behind to our side, `on` of it is there. What lies in `round(u)` is still hidden by
    /// the head: first what stands outside of `round(0.0)` fades in, where it lies on what is alike, then the round draws back until
    /// `round(1.0)`, and at 1 all of the thing is there. Only faded in, it would hang before the face like a ghost.
    pub(crate) fn comes_round(&mut self, on: f32, round: impl Fn(f32) -> Shape, f: impl FnOnce(&mut Art)) {
        if on > 0.995 {
            return f(self);
        }
        let part = self.part_of([-320.0, -320.0, 320.0, 460.0], 0.0);
        let hidden = round(((on - 0.3) / 0.5).clamp(0.0, 1.0));
        // what is left of the round at the end shrinks to its middle
        let (c, k) = (hidden.center(), smooth(1.0, 0.8, on));
        self.fade_part(part, smooth(0.0, 0.35, on), |a| a.outside(&hidden.map(|q| mix2(c, q, k)), f));
    }
    /// Does `f` leave anything on the sheet?
    pub(crate) fn touched(&mut self, f: impl FnOnce(&mut Art)) -> bool {
        let old = std::mem::replace(&mut self.wet, false);
        f(self);
        let new = self.wet;
        self.wet |= old;
        new
    }
    /// The colour of the sheet at a point of the present frame.
    pub(crate) fn peek(&self, q: P) -> Option<C> {
        let [x, y] = self.view.go(q);
        (x >= 0.0 && y >= 0.0 && (x as usize) < self.w && (y as usize) < self.h).then(|| self.px[y as usize * self.w + x as usize])
    }
    /// One pixel, within everything that clips.
    #[inline]
    pub(crate) fn dot(&mut self, x: usize, y: usize, c: C, a: f32) {
        self.put(x as i32, y as i32, c, a);
        if a > 0.5 {
            self.body[y * self.w + x] = 0.5;
        }
    }
    /// What was painted on a tracked sheet: colours times how solid they are.
    pub(crate) fn covered(&mut self) -> Vec<[f32; 4]> {
        self.cover.take().unwrap_or_default()
    }
    #[inline]
    fn put(&mut self, x: i32, y: i32, c: C, a: f32) {
        let mut a = a;
        for m in &self.clips {
            a *= m.get(x, y);
        }
        if a <= 0.002 || self.only.is_some_and(|o| (x as usize) < o[0] || (y as usize) < o[1] || x as usize >= o[2] || y as usize >= o[3]) {
            return;
        }
        self.wet = true;
        let c = if self.air.1 > 0.0 { mixc(c, self.air.0, self.air.1) } else { c };
        let i = y as usize * self.w + x as usize;
        let d = &mut self.px[i];
        for k in 0..3 {
            d[k] += (c[k] - d[k]) * a;
        }
        if let Some(v) = &mut self.cover {
            let v = &mut v[i];
            for k in 0..3 {
                v[k] = v[k] * (1.0 - a) + c[k] * a;
            }
            v[3] += (1.0 - v[3]) * a;
        }
    }
    /// From here on remember what gets painted, so that it can be laid over a moving thing with `lay`.
    /// Called on the sheet of the frame itself, before anything is painted, it makes a film without a background: only what is painted is there.
    pub fn track(&mut self) {
        self.cover = Some(vec![[0.0; 4]; self.px.len()]);
    }
    /// The end of a tracked frame: every pixel gets its own colour, without the ground that shone through, and how solid it is.
    /// Light without a body becomes a veil of its colour.
    pub(crate) fn cut_out(&mut self) {
        let Some(cover) = self.cover.take() else { return };
        let mut clear = vec![0f32; self.px.len()];
        for (i, c) in cover.iter().enumerate() {
            let a = c[0].max(c[1]).max(c[2]).max(c[3]).min(1.0);
            (clear[i], self.px[i]) = if a > 0.002 { (a, [c[0] / a, c[1] / a, c[2] / a]) } else { (0.0, [0.0; 3]) };
        }
        self.clear = Some(clear);
    }
    /// Put something under a finished frame that has no background.
    pub(crate) fn lay_over(&mut self, under: impl Fn(usize, usize) -> C) {
        let Some(clear) = self.clear.take() else { return };
        for (i, a) in clear.iter().enumerate() {
            if *a < 1.0 {
                self.px[i] = mixc(under(i % self.w, i / self.w), self.px[i].map(clamp01), *a);
            }
        }
    }
    /// The tracked part of another sheet as a flat shape in one colour.
    pub(crate) fn lay_dark(&mut self, o: &Art, c: C) {
        for (d, v) in self.px.iter_mut().zip(o.cover.iter().flatten()) {
            *d = mixc(*d, c, v[3]);
        }
    }
    /// Lay the tracked part of another sheet over this one, which is as large.
    pub fn lay(&mut self, o: &Art) {
        let Some(v) = &o.cover else { panic!("lay() needs a sheet with track()") };
        assert!((o.w, o.h) == (self.w, self.h), "lay() needs a sheet of the same size, {}x{} and not {}x{}: lay_at() takes any", self.w, self.h, o.w, o.h);
        for i in 0..self.px.len() {
            let c = v[i];
            if c != [0.0; 4] {
                for k in 0..3 {
                    self.px[i][k] = self.px[i][k] * (1.0 - c[3]) + c[k];
                }
                if let Some(v) = &mut self.cover {
                    for k in 0..3 {
                        v[i][k] = v[i][k] * (1.0 - c[3]) + c[k];
                    }
                    v[i][3] += (1.0 - v[i][3]) * c[3];
                }
                if c[3] > 0.5 {
                    self.body[i] = o.body[i];
                    // a sheet in another look has no lines of an engraving
                    if let (Some(d), Some(g)) = (self.grain.get_mut(i), o.grain.get(i)) {
                        *d = *g;
                    }
                }
            }
        }
    }
    /// `t`, but never outside of the shot.
    pub(crate) fn within(&self) -> impl Fn(f32) -> f32 {
        let (from, to) = self.shot;
        move |t| t.min(to - 1e-3).max(from)
    }
    /// The clock of all small restless things: `t`, but in a loop (`around`) it runs forwards for one half and back for the other, so it has no seam.
    pub fn life(&self, t: f32) -> f32 {
        if self.around > 0.0 {
            self.around / 2.0 - (t.rem_euclid(self.around) - self.around / 2.0).abs()
        } else {
            t
        }
    }
    /// Lay the tracked part of a sheet through a rule: `from` says for every point of the present frame which point of the sheet shows there.
    /// `|q| q` lays it as it is, `|q| p(q[0] + camera * 0.3, q[1])` lets a far layer pass slowly, a little noise in it is wind in the leaves.
    /// A sheet without `track()` is laid whole. The camera of the sheet and of the frame may differ: that is how a painted set gets a moving camera.
    pub fn lay_at(&mut self, o: &Art, from: impl Fn(P) -> P) {
        let inv = self.view.inv();
        let (w, h) = (o.w as i32, o.h as i32);
        let there = |x: f32, y: f32| o.base.go(from(inv.go([x, y])));
        // a sheet painted much larger than it is seen now is read at four places for every pixel, or its fine lines flicker
        let (m, n) = (self.w as f32 / 2.0, self.h as f32 / 2.0);
        let dense = dist(there(m, n), there(m + 1.0, n)) > 1.15;
        let taps: &[P] = if dense { &[[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]] } else { &[[0.5, 0.5]] };
        for y in 0..self.h {
            for x in 0..self.w {
                let (mut i, mut j) = (0, 0);
                let mut c = [0f32; 4];
                for tap in taps {
                    let q = there(x as f32 + tap[0], y as f32 + tap[1]);
                    let (fx, fy) = (q[0] - 0.5, q[1] - 0.5);
                    (i, j) = (fx.floor() as i32, fy.floor() as i32);
                    if i < -1 || j < -1 || i >= w || j >= h {
                        continue;
                    }
                    let (u, t) = (fx - i as f32, fy - j as f32);
                    for (di, dj, k) in [(0, 0, (1.0 - u) * (1.0 - t)), (1, 0, u * (1.0 - t)), (0, 1, (1.0 - u) * t), (1, 1, u * t)] {
                        let (i, j) = (i + di, j + dj);
                        if i >= 0 && j >= 0 && i < w && j < h {
                            let n = (j * w + i) as usize;
                            let s = o.cover.as_ref().map_or([o.px[n][0], o.px[n][1], o.px[n][2], 1.0], |v| v[n]);
                            for z in 0..4 {
                                c[z] += s[z] * k / taps.len() as f32;
                            }
                        }
                    }
                }
                if c[3] <= 0.003 && c[0] + c[1] + c[2] <= 0.003 {
                    continue;
                }
                let mut a = 1.0;
                for m in &self.clips {
                    a *= m.get(x as i32, y as i32);
                }
                let k = y * self.w + x;
                for z in 0..3 {
                    self.px[k][z] = self.px[k][z] * (1.0 - c[3] * a) + c[z] * a;
                }
                if let Some(v) = &mut self.cover {
                    for z in 0..3 {
                        v[k][z] = v[k][z] * (1.0 - c[3] * a) + c[z] * a;
                    }
                    v[k][3] += (1.0 - v[k][3]) * c[3] * a;
                }
                if c[3] * a > 0.5 {
                    let n = (j.clamp(0, h - 1) * w + i.clamp(0, w - 1)) as usize;
                    self.body[k] = o.body[n];
                    if let (Some(d), Some(g)) = (self.grain.get_mut(k), o.grain.get(n)) {
                        *d = *g;
                    }
                }
            }
        }
    }
    /// Wet ground: what stands above `y` appears below it, torn by ripples. `f` gives strength 0..1 for a point.
    pub fn mirror(&mut self, y: f32, t: f32, f: impl Fn(P) -> f32) {
        let k = self.base.0[0];
        let (ox, oy) = (self.base.0[4], self.base.0[5]);
        let line = (y * k + oy).max(0.0) as usize;
        let old = self.px.clone();
        for j in line..self.h {
            for i in 0..self.w {
                let q = [(i as f32 - ox) / k, (j as f32 - oy) / k];
                let s = f(q);
                if s <= 0.0 {
                    continue;
                }
                let far = q[1] - y;
                let rip = noise(q[0] / 110.0, q[1] / 11.0 - t * 1.4, 5) - 0.5 + (noise(q[0] / 40.0, q[1] / 5.0 + t * 1.8, 6) - 0.5) * 0.35;
                let mut c = [0f32; 3];
                for n in 0..15 {
                    let yy = ((y - far * 2.7 - (n as f32 - 7.0) * (2.0 + far * 0.07)) * k + oy).max(0.0) as usize;
                    let xx = ((q[0] + rip * (6.0 + far * 0.14)) * k + ox).clamp(0.0, self.w as f32 - 1.0) as usize;
                    for z in 0..3 {
                        c[z] += old[yy.min(self.h - 1) * self.w + xx][z] / 15.0;
                    }
                }
                let d = &mut self.px[j * self.w + i];
                for z in 0..3 {
                    d[z] = d[z] * (1.0 - s * 0.55) + c[z] * s;
                }
            }
        }
    }
    /// Colour and opacity decided for every point: gradients, light, texture.
    #[track_caller]
    pub fn fill(&mut self, s: &Shape, f: impl Fn(P) -> (C, f32)) {
        let Some(m) = raster(s, &self.view, self.w, self.h) else { return };
        let inv = self.view.inv();
        let night = self.night(&m);
        for j in 0..m.h {
            for i in 0..m.w {
                let a = m.a[(j * m.w + i) as usize];
                if a > 0.0 {
                    let (x, y) = (m.x + i, m.y + j);
                    let (c, k) = f(inv.go([x as f32 + 0.5, y as f32 + 0.5]));
                    let c = self.style.mix(c);
                    self.put(x, y, mixc(self.style.ground, c, night), a * k);
                    if a * k > 0.6 && !self.grain.is_empty() && self.clips.iter().all(|c| c.get(x, y) > 0.5) {
                        if grey(c) < 0.34 && m.w * m.h < (self.w * self.h) as i32 / 400 {
                            self.grain[y as usize * self.w + x as usize] = SOLID;
                        } else {
                            self.rest(x, y);
                        }
                    }
                }
            }
        }
    }
    /// Looks on a dark ground keep it dark: large areas give up their light, small ones shine.
    fn night(&self, m: &Mask) -> f32 {
        let part = (m.w * m.h) as f32 / (self.w * self.h) as f32;
        match (self.style.shade, self.style.print) {
            (Shade::Neon, _) => lerp(1.0, 0.16, smooth(0.06, 0.25, part)),
            (_, Print::Chalk) => lerp(1.0, 0.16, smooth(0.1, 0.35, part)),
            _ => 1.0,
        }
    }
    /// Lines of the engraving lie flat here again.
    fn rest(&mut self, x: i32, y: i32) {
        let k = self.w.max(self.h) as f32 / 1920.0;
        self.grain[y as usize * self.w + x as usize] = (y as f32 + x as f32 * 0.12) / k;
    }
    #[track_caller]
    pub fn tone(&mut self, s: &Shape, c: C, a: f32) {
        self.fill(s, |_| (c, a));
    }
    /// A soft-edged tone: cast shadows, blush, haze.
    #[track_caller]
    pub fn soft(&mut self, s: &Shape, c: C, a: f32, r: f32) {
        let a = if grey(c) < 0.35 { a * self.style.soft } else { a };
        let c = self.style.mix(c);
        let k = r * self.view.scale();
        let Some(m) = raster(s, &self.view, self.w, self.h) else { return };
        let e = (k * 2.0).ceil() as i32 + 1;
        let (w, h) = ((m.w + 2 * e) as usize, (m.h + 2 * e) as usize);
        let mut v = vec![0f32; w * h];
        for j in 0..m.h {
            for i in 0..m.w {
                v[(j + e) as usize * w + (i + e) as usize] = m.a[(j * m.w + i) as usize];
            }
        }
        blur(&mut v, w, h, k.max(1.0) as usize);
        for j in 0..h {
            for i in 0..w {
                let (x, y) = (m.x - e + i as i32, m.y - e + j as i32);
                if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h && v[j * w + i] > 0.003 {
                    self.put(x, y, c, v[j * w + i] * a);
                }
            }
        }
    }
    /// Light added to the air around a lamp.
    pub fn glow(&mut self, c: P, r: f32, col: C, a: f32) {
        let a = a * self.style.glow;
        let q = self.view.go(c);
        let r = r * self.view.scale();
        let [l, u, e, b] = self.only.unwrap_or(self.whole()).map(|v| v as i32);
        let (x0, x1) = (((q[0] - r) as i32).max(l), ((q[0] + r) as i32).clamp(l, e));
        for y in ((q[1] - r) as i32).max(u)..((q[1] + r) as i32).clamp(u, b) {
            for x in x0..x1 {
                let d = dist([x as f32, y as f32], q) / r;
                if d >= 1.0 {
                    continue;
                }
                let mut k = (1.0 - d) * (1.0 - d) * (1.0 - d * 0.5) * a;
                for m in &self.clips {
                    k *= m.get(x, y);
                }
                let i = y as usize * self.w + x as usize;
                for z in 0..3 {
                    let v = &mut self.px[i][z];
                    let more = col[z] * k * (1.0 - *v * 0.55);
                    *v += more;
                    if let Some(c) = &mut self.cover {
                        c[i][z] += more; // light without a body: it brightens whatever the sheet is laid over
                    }
                }
            }
        }
    }

    /// The heart of it: a drawn shape becomes a solid thing lit by the lamps, painted with a brush.
    #[track_caller]
    pub fn paint(&mut self, s: &Shape, mt: &Mat) {
        self.form(&[s], mt, None);
    }
    /// Several shapes grown into one body: no seams, one relief. With `fade` it grows out of what lies below:
    /// nothing at the first point, solid at the second.
    #[track_caller]
    pub fn form(&mut self, all: &[&Shape], mt: &Mat, fade: Option<(P, P)>) {
        let Some(s) = all.iter().find(|s| !s.pts.is_empty()) else { return };
        let st = self.style;
        let mut mt = *mt;
        for c in [&mut mt.deep, &mut mt.dark, &mut mt.base, &mut mt.light] {
            *c = st.mix(*c);
        }
        if st.shade == Shade::Paper {
            if fade.is_none() {
                for s in all {
                    // small pieces lie close, or their shadow eats their form
                    let [x0, y0, x1, y1] = s.bounds();
                    let k = ((x1 - x0).min(y1 - y0) / 110.0).clamp(0.22, 1.0);
                    self.soft(&s.mv(4.0 * k, 9.0 * k), hex("#0c0618"), 0.85, 6.0 * k);
                }
            }
            mt.round = 3.0;
            mt.gloss = 0.0;
        }
        let mt = &mt;
        let Some(m) = raster_all(all, &self.view, self.w, self.h, 0) else { return };
        let k = self.view.scale();
        let base = self.base.inv();
        let r = mt.round * k * if st.shade == Shade::Clay { 1.5 } else { 1.0 };
        let (w, h) = (m.w as usize, m.h as usize);
        let night = self.night(&m);
        let small = 0.5 * (1.0 - smooth(0.0008, 0.006, (m.w * m.h) as f32 / (self.w * self.h) as f32));
        // The picture frame is not an edge of the thing, and an edge close behind the frame counts: without it the light on a thing
        // that comes into the picture would jump.
        let cut = m.x == 0 || m.y == 0 || m.x + m.w == self.w as i32 || m.y + m.h == self.h as i32;
        let relief = |r: f32, soft: usize, f: &dyn Fn(f32) -> f32| {
            let more = r.ceil() as i32 + soft as i32 + 2;
            let wide = if cut { raster_all(all, &self.view, self.w, self.h, more) } else { None };
            let o = wide.as_ref().unwrap_or(&m);
            let mut z = depth(o, r);
            z.iter_mut().for_each(|v| *v = f(*v));
            blur(&mut z, o.w as usize, o.h as usize, soft);
            if cut {
                let (x, y) = ((m.x - o.x) as usize, (m.y - o.y) as usize);
                z = (0..h).flat_map(|j| (0..w).map(move |i| (y + j) * o.w as usize + x + i)).map(|i| z[i]).collect();
            }
            z
        };
        let rim = if st.shade == Shade::Wash { relief(9.0 * k, 0, &|v| 1.0 - (v / (9.0 * k)).min(1.0)) } else { vec![] };
        let form = (r > 1.0).then(|| {
            relief(r, (r * 0.13).round() as usize, &|v| {
                let u = 1.0 - (v / r).min(1.0);
                (1.0 - u * u).max(0.0).sqrt() * r
            })
        });
        let inv = self.view.inv();
        let o = s.center();
        let (fs, fc) = mt.flow.sin_cos();
        for j in 0..h {
            for i in 0..w {
                let a = m.a[j * w + i];
                if a <= 0.0 {
                    continue;
                }
                let (x, y) = (m.x + i as i32, m.y + j as i32);
                let q = inv.go([x as f32 + 0.5, y as f32 + 0.5]);
                let a = if let Some((from, to)) = fade {
                    let d = [to[0] - from[0], to[1] - from[1]];
                    a * smooth(0.0, 1.0, ((q[0] - from[0]) * d[0] + (q[1] - from[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-3))
                } else {
                    a
                };
                let n = match &form {
                    None => [0.0, 0.0, 1.0],
                    Some(z) => {
                        let (l, r, u, d) = (i.saturating_sub(1), (i + 1).min(w - 1), j.saturating_sub(1), (j + 1).min(h - 1));
                        let dx = (z[j * w + r] - z[j * w + l]) * 2.0 / (r - l).max(1) as f32;
                        let dy = (z[d * w + i] - z[u * w + i]) * 2.0 / (d - u).max(1) as f32;
                        let l = (dx * dx + dy * dy + 4.0).sqrt();
                        [-dx / l, -dy / l, 2.0 / l]
                    }
                };
                let e = [q[0] - o[0], q[1] - o[1]];
                let (u, v) = (e[0] * fc + e[1] * fs, -e[0] * fs + e[1] * fc);
                let bend = (noise(e[0] / 90.0, e[1] / 90.0, mt.seed + 7) - 0.5) * 22.0;
                let streak = fbm(u / mt.mark[0], (v + bend) / mt.mark[1], mt.seed) - 0.5;
                let grit = hash(x, y, mt.seed + 3) - 0.5;
                let wob = streak * mt.rough + grit * mt.rough * 0.14;
                let at = base.go([x as f32 + 0.5, y as f32 + 0.5]); // lamps hang in the scene, not in the frame of the thing
                let c = match st.shade {
                    Shade::Paint => self.lit(at, n, mt, wob),
                    Shade::Clay => {
                        // thumbs have pressed it here and there
                        let b = |x: f32, y: f32| fbm(x / 34.0, y / 34.0, mt.seed + 5) * 1.5 + noise(x / 6.0, y / 6.0, mt.seed + 6) * 0.04;
                        let (d, z) = (2.0, b(q[0], q[1]));
                        let n = [n[0] - (b(q[0] + d, q[1]) - z) * 1.3, n[1] - (b(q[0], q[1] + d) - z) * 1.3, n[2]];
                        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                        let n = n.map(|v| v / l);
                        let (lum, tint, shine) = self.light(at, n, mt.gloss * 0.12 + 0.12, 10);
                        let c = mixc(mixc(mt.dark, mt.base, smooth(0.0, 0.62, lum)), mt.light, smooth(0.6, 1.7, lum) * 0.75);
                        let gain = 0.62 + 0.5 * lum.min(1.2);
                        std::array::from_fn(|z| {
                            c[z] * lerp(tint[z], 1.0, 0.5 + 0.5 * mt.glow.min(1.0)) * lerp(gain, 1.0, mt.glow.min(1.0)) + shine[z]
                        })
                    }
                    Shade::Cel | Shade::Flat => {
                        let (lum, tint, shine) = self.light(at, n, mt.gloss, 60);
                        let step = |v: f32| smooth(v - 0.03, v + 0.03, lum);
                        let c = mixc(
                            mixc(mt.dark, mt.deep, if st.shade == Shade::Cel { 0.2 } else { 0.0 }),
                            mt.base,
                            step(if st.shade == Shade::Cel { 0.36 } else { 0.26 }),
                        );
                        let c = if st.shade == Shade::Cel { mixc(c, mt.light, step(1.0) * 0.8) } else { c };
                        let s = if st.shade == Shade::Cel { smooth(0.35, 0.45, grey(shine)) * 0.75 } else { 0.0 };
                        let air = if st.shade == Shade::Flat { 1.0 } else { lerp(0.9 + 0.16 * lum.min(1.0), 1.0, mt.glow.min(1.0)) };
                        let hold = if st.shade == Shade::Flat { 0.9 } else { 0.72 };
                        std::array::from_fn(|z| lerp(c[z] * lerp(tint[z], 1.0, hold) * air, 1.0, s))
                    }
                    Shade::Paper => {
                        let (lum, tint, _) = self.light(at, n, 0.0, 8);
                        let fibre = (noise(q[0] / 2.2, q[1] / 2.2, mt.seed) - 0.5) * 0.05 + (fbm(q[0] / 60.0, q[1] / 13.0, mt.seed + 2) - 0.5) * 0.07;
                        let edge = (1.0 - n[2]) * if n[0] + n[1] < 0.0 { 0.3 } else { -0.28 };
                        let c = mixc(mixc(mt.dark, mt.base, smooth(0.02, 0.5, lum)), mt.light, smooth(0.95, 1.9, lum) * 0.6);
                        std::array::from_fn(|z| c[z] * lerp(tint[z], 1.0, 0.7) * (1.0 + fibre + edge))
                    }
                    Shade::Wash => {
                        let (lum, tint, _) = self.light(at, n, 0.0, 8);
                        let pool = fbm(q[0] / 70.0, q[1] / 70.0, mt.seed + 4); // the pigment gathers where the water stood
                        let pig = mixc(mt.dark, mt.base, smooth(0.12, 0.6, lum + (pool - 0.5) * 0.5));
                        let e = rim[j * w + i] * (0.6 + 0.8 * noise(q[0] / 25.0, q[1] / 25.0, mt.seed));
                        let thick = (0.98 - 0.5 * smooth(0.45, 1.6, lum) + (pool - 0.5) * 0.6 + e.powi(3) * 0.55).clamp(0.12, 1.25);
                        std::array::from_fn(|z| (st.ground[z] * (1.0 - thick) + pig[z] * lerp(tint[z], 1.0, 0.75) * thick).clamp(pig[z] * 0.55, 1.0))
                    }
                    Shade::Neon => {
                        let (lum, tint, shine) = self.light(at, n, mt.gloss, 40);
                        let g = mt.glow.min(1.0);
                        let edge = (1.0 - n[2]).powi(2);
                        let c = mixc(st.ground, mt.base, small + 0.05 + 0.13 * lum.min(1.5) + 0.3 * edge + 0.75 * g);
                        std::array::from_fn(|z| c[z] * lerp(tint[z], 1.0, 0.6) + shine[z] * 0.3)
                    }
                };
                let c = if night < 1.0 && st.shade != Shade::Neon { mixc(st.ground, c, night) } else { c };
                if !self.grain.is_empty() && a > 0.5 && self.clips.iter().all(|c| c.get(x, y) > 0.5) {
                    let z = if r > 1.0 {
                        form.as_ref().map_or(0.0, |z| {
                            let u = (z[j * w + i] / r).min(1.0);
                            (1.0 - (1.0 - u * u).sqrt()) * r / k
                        })
                    } else {
                        0.0
                    };
                    self.grain[y as usize * self.w + x as usize] =
                        (v + bend * 0.4 + z.min(70.0) * 0.45) * self.base.0[0] / (self.w.max(self.h) as f32 / 1920.0);
                }
                self.put(x, y, c, a);
                let ix = y as usize * self.w + x as usize;
                if a > 0.5 {
                    self.body[ix] = 0.5 + streak * 0.8 * mt.rough.min(0.6);
                }
            }
        }
    }
    /// Brightness, tint and shine of a point.
    fn light(&self, q: P, n: [f32; 3], gloss: f32, tight: i32) -> (f32, C, C) {
        let sky = 0.75 + 0.25 * -n[1];
        let mut sum = self.ambient.map(|v| v * sky);
        let mut shine = [0f32; 3];
        for l in &self.lamps {
            let d = [l.at[0] - q[0], l.at[1] - q[1], l.at[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1.0);
            let dot = (d[0] * n[0] + d[1] * n[1] + d[2] * n[2]) / len;
            let fall = l.power / (1.0 + (len / l.reach).powi(2));
            for z in 0..3 {
                sum[z] += l.color[z] * (dot * 0.9 + 0.1).max(0.0) * fall;
            }
            if gloss > 0.0 {
                let hz = d[2] / len + 1.0;
                let (hx, hy) = (d[0] / len, d[1] / len);
                let hl = (hx * hx + hy * hy + hz * hz).sqrt();
                let sp = ((hx * n[0] + hy * n[1] + hz * n[2]) / hl).max(0.0).powi(tight);
                for z in 0..3 {
                    shine[z] += l.color[z] * sp * fall * gloss;
                }
            }
        }
        let top = sum[0].max(sum[1]).max(sum[2]).max(1e-3);
        (sum[0] * 0.35 + sum[1] * 0.45 + sum[2] * 0.2, sum.map(|v| v / top), shine)
    }
    fn lit(&self, q: P, n: [f32; 3], mt: &Mat, wob: f32) -> C {
        let mut sum = self.ambient;
        let sky = 0.75 + 0.25 * -n[1]; // a little more from above
        for v in &mut sum {
            *v *= sky;
        }
        let mut shine = [0f32; 3];
        for l in &self.lamps {
            let d = [l.at[0] - q[0], l.at[1] - q[1], l.at[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1.0);
            let dot = (d[0] * n[0] + d[1] * n[1] + d[2] * n[2]) / len;
            let fall = 1.0 / (1.0 + (len / l.reach).powi(2));
            let e = (dot * 0.9 + 0.1).max(0.0) * l.power * fall;
            for z in 0..3 {
                sum[z] += l.color[z] * e;
            }
            if mt.gloss > 0.0 {
                let hz = d[2] / len + 1.0;
                let (hx, hy) = (d[0] / len, d[1] / len);
                let hl = (hx * hx + hy * hy + hz * hz).sqrt();
                let sp = ((hx * n[0] + hy * n[1] + hz * n[2]) / hl).max(0.0).powi(48);
                for z in 0..3 {
                    shine[z] += l.color[z] * sp * fall * l.power * mt.gloss;
                }
            }
        }
        let lum = (sum[0] * 0.35 + sum[1] * 0.45 + sum[2] * 0.2) + mt.glow;
        let v = lum + wob * (0.35 + lum * 0.5);
        let step = |at: f32| smooth(at - 0.045, at + 0.045, v);
        let c = mixc(mixc(mixc(mt.deep, mt.dark, step(0.2)), mt.base, step(0.46)), mt.light, step(0.92));
        // coloured light tints what it falls on
        let top = sum[0].max(sum[1]).max(sum[2]).max(1e-3);
        let warm = [sum[0] / top, sum[1] / top, sum[2] / top];
        let gain = lerp(0.72 + 0.4 * (lum.min(1.4)), 1.0, mt.glow.min(1.0));
        std::array::from_fn(|z| c[z] * lerp(warm[z], 1.0, 0.45 + 0.55 * mt.glow.min(1.0)) * gain + shine[z])
    }

    /// Run along a line and give every touched pixel: distance across (-1..1), share along, length along in pixels.
    #[track_caller]
    fn sweep(&mut self, l: &Shape, width: impl Fn(f32) -> f32, f: impl Fn(f32, f32, f32, i32, i32) -> (C, f32)) {
        if l.pts.len() < 2 {
            return;
        }
        if l.pts.iter().any(|v| self.view.go(*v).iter().any(|c| !c.is_finite())) {
            return lost(std::panic::Location::caller());
        }
        let k = self.view.scale();
        let mut q: Vec<P> = l.pts.iter().map(|v| self.view.go(*v)).collect();
        if l.closed {
            q.push(q[0]);
        }
        let mut at = vec![0f32];
        for i in 1..q.len() {
            at.push(at[i - 1] + dist(q[i], q[i - 1]));
        }
        let total = at.last().unwrap().max(1e-3);
        let mut big = 0f32;
        for i in 0..q.len() {
            big = big.max(width(at[i] / total) * k / 2.0);
        }
        let b = Shape { pts: q.clone(), closed: false }.bounds();
        let e = big + 2.0;
        let (x0, y0) = (((b[0] - e) as i32).max(0), ((b[1] - e) as i32).max(0));
        let (x1, y1) = (((b[2] + e) as i32 + 1).min(self.w as i32), ((b[3] + e) as i32 + 1).min(self.h as i32));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let w = (x1 - x0) as usize;
        // nearest point of the line for every pixel: distance outside the edge, share across, length along
        let mut buf = vec![(1.5f32, 0f32, 0f32, 1f32); w * (y1 - y0) as usize];
        for i in 1..q.len() {
            let (a, c) = (q[i - 1], q[i]);
            let len = at[i] - at[i - 1];
            if len < 1e-4 {
                continue;
            }
            let d = [(c[0] - a[0]) / len, (c[1] - a[1]) / len];
            for y in ((a[1].min(c[1]) - e) as i32).max(y0)..((a[1].max(c[1]) + e) as i32 + 1).min(y1) {
                for x in ((a[0].min(c[0]) - e) as i32).max(x0)..((a[0].max(c[0]) + e) as i32 + 1).min(x1) {
                    let v = [x as f32 + 0.5 - a[0], y as f32 + 0.5 - a[1]];
                    let u = (v[0] * d[0] + v[1] * d[1]).clamp(0.0, len);
                    let o = [v[0] - d[0] * u, v[1] - d[1] * u];
                    let r = (width((at[i - 1] + u) / total) * k / 2.0).max(0.05);
                    let dd = o[0].hypot(o[1]);
                    let g = dd - r + 1.0; // up to 0.5 fully inside, from 1.5 outside
                    let cell = &mut buf[(y - y0) as usize * w + (x - x0) as usize];
                    if g < cell.0 {
                        *cell = (g, (dd / r).min(1.0) * (d[0] * o[1] - d[1] * o[0]).signum(), at[i - 1] + u, (r * 2.0).min(1.0));
                    }
                }
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let (g, across, along, thin) = buf[(y - y0) as usize * w + (x - x0) as usize];
                if g >= 1.5 {
                    continue;
                }
                let (c, a) = f(across, along / total, along / k, x, y);
                self.put(x, y, c, a * clamp01(1.5 - g) * thin);
                if self.solid && a * clamp01(1.5 - g) * thin > 0.4 && self.clips.iter().all(|c| c.get(x, y) > 0.5) {
                    self.grain[y as usize * self.w + x as usize] = SOLID;
                }
            }
        }
    }
    /// One stroke of a bristle brush.
    #[track_caller]
    pub fn brush(&mut self, l: &Shape, b: &Brush) {
        let mut b = *b;
        b.color = self.style.mix(b.color);
        match self.style.shade {
            Shade::Paint => {}
            Shade::Wash => {
                b.vary = 0.02;
                b.alpha *= 0.6;
                b.dry *= 0.7;
            }
            Shade::Neon => {
                b.alpha *= if grey(b.color) > 0.3 { 0.22 } else { 0.7 };
            }
            _ => {
                b.vary = 0.0;
                b.dry = 0.0;
                b.alpha *= 0.65;
            }
        } // clean looks have no bristles
        let w = move |u: f32| {
            b.width
                * (if b.taper[0] > 0.0 { smooth(0.0, b.taper[0], u + 0.02) } else { 1.0 })
                * (if b.taper[1] > 0.0 { smooth(0.0, b.taper[1], 1.02 - u) } else { 1.0 })
        };
        self.sweep(l, w, move |v, u, len, x, y| {
            let hair = noise(v * b.width * 0.42 + 50.0, len / 130.0, b.seed);
            let run = b.dry * (0.35 + 0.9 * u) + v.abs().powi(3) * b.dry * 0.6;
            let a = smooth(run - 0.16, run + 0.16, hair + (hash(x, y, b.seed) - 0.5) * 0.12 + 0.12);
            let k = (hair - 0.5) * 2.0 * b.vary;
            ([b.color[0] + k, b.color[1] + k, b.color[2] + k], a * b.alpha)
        });
    }
    /// A pen line: pressed in the middle, lifted at the ends, never quite even.
    #[track_caller]
    pub fn pen(&mut self, l: &Shape, width: f32, c: C) {
        if l.closed && c == self.ink {
            return self.outline(l, width, c);
        }
        let st = self.style;
        let c = if st.shade == Shade::Neon && grey(c) < 0.3 {
            hex("#4a5cf0")
        } else if st.print == Print::Chalk && c == self.ink {
            hex("#101a17")
        } else {
            st.mix(c)
        };
        self.nib(l, if st.shade == Shade::Clay { width * 1.5 + 1.0 } else { width }, c);
    }
    /// The colour of the lines inside a figure, on the sides of a limb and between fingers: ink, and in a look that has no lines only the depth of
    /// the thing's own colour.
    pub(crate) fn side(&self, m: &Mat) -> C {
        if self.style.line > 0.0 { self.ink } else { mixc(m.deep, m.dark, 0.7) }
    }
    /// The line around a thing. The look decides its width and colour, or leaves it out.
    #[track_caller]
    fn outline(&mut self, l: &Shape, width: f32, own: C) {
        let st = self.style;
        if st.line <= 0.0 {
            return;
        }
        let own = if st.shade == Shade::Neon {
            let c = st.mix(own);
            let top = c[0].max(c[1]).max(c[2]).max(0.05);
            let low = c[0].min(c[1]).min(c[2]);
            c.map(|v| (((v - low * 0.75) / (top - low * 0.75)).max(0.0) * 0.95 + 0.05).min(1.0))
        } else {
            own
        };
        let ink = if st.print == Print::Inks && grey(own) < 0.24 {
            st.colors.get(st.colors.len().saturating_sub(2)).map_or(st.ground, |c| hex(c))
        } else {
            st.ink
        };
        self.nib(l, width * st.line, mixc(ink, own, st.own));
    }
    /// The outline of a thing made of `m`, as the look draws it.
    #[track_caller]
    pub fn contour(&mut self, l: &Shape, m: &Mat, width: f32) {
        self.outline(l, width, m.base);
    }
    #[track_caller]
    fn nib(&mut self, l: &Shape, width: f32, c: C) {
        if self.style.shade == Shade::Neon {
            return self.sweep(l, move |_| width, move |_, _, _, _, _| (c, 1.0));
        } // a glass tube is even
        self.solid = !self.grain.is_empty() && grey(c) < if width < 6.0 { 0.42 } else { 0.24 };
        self.lines += 1;
        let (closed, sd, now) = (l.closed, self.lines * 7 + 3, 0.5 + self.life(self.time) * 1.7);
        let long: f32 = l.pts.windows(2).map(|v| dist(v[0], v[1])).sum();
        // in a sharp tip two lines meet: there the pen is lifted, or an ear gets a bead at its end
        let mut tips: Vec<f32> = vec![];
        if closed && long > width * 6.0 {
            let mut q = l.pts.clone();
            q.dedup_by(|a, b| dist(*a, *b) < 1e-3);
            let n = q.len();
            let mut at = 0.0;
            for i in 0..n {
                let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
                if (u[0] * v[1] - u[1] * v[0]).abs().atan2(u[0] * v[0] + u[1] * v[1]) > 1.8 {
                    tips.push(at);
                }
                at += v[0].hypot(v[1]);
            }
        }
        let w = move |u: f32| {
            let near = tips.iter().map(|s| ((u * long - s).abs()).min(long - (u * long - s).abs())).fold(1e9, f32::min);
            let width = width * (0.42 + 0.58 * smooth(0.0, width * 2.2, near));
            let ends = if closed { 1.0 } else { 0.25 + 0.75 * (smooth(0.0, 0.16, u) * smooth(0.0, 0.22, 1.0 - u)) };
            width * ends * (0.62 + 0.76 * noise(u * long / 58.0, now, sd))
        };
        self.sweep(l, w, move |v, _, len, x, y| {
            let tooth = noise(len / 3.0, v * 2.0, sd + 2) + (hash(x, y, 5) - 0.5) * 0.3;
            (c, 0.97 * smooth(0.02, 0.2, tooth + 0.42 - v.abs() * 0.38))
        });
        self.solid = false;
    }
    /// Like `obj`, for sharply bent tubes: the line is drawn first and only its outer half stays, so no loops at the inside of an elbow.
    #[track_caller]
    pub fn bent(&mut self, s: &Shape, m: &Mat, width: f32) {
        self.outline(s, width * 1.9, m.base);
        self.paint(s, m);
    }
    /// Painted thing with an ink line around it.
    #[track_caller]
    pub fn obj(&mut self, s: &Shape, m: &Mat, width: f32) {
        self.paint(s, m);
        self.outline(s, width, m.base);
    }
    /// An arm, a leg, a wing, a neck or a tail that grows out of the body it lies on: no line, no seam and no rounded end where it begins,
    /// and the shadow that parts it from the body gets stronger on the way. `way` runs from the joint, which lies inside `body`, to the free
    /// end, `wide` is its width at a share of the way. The body is painted already, with the same `m`: a sleeve on its coat, an arm on bare
    /// skin, a wing on feathers. Gives back the shape, for a cuff or a pattern.
    #[track_caller]
    pub fn grow(&mut self, body: &Shape, way: &Shape, wide: impl Fn(f32) -> f32, m: &Mat, width: f32) -> Shape {
        const END: f32 = 0.35;
        let long: f32 = way.pts.windows(2).map(|v| dist(v[0], v[1])).sum::<f32>().max(1e-3);
        let thick = wide(0.0).max(wide(0.2));
        // from here on it is a thing of its own
        let root = (0.8 * thick / long).clamp(0.05, 0.6);
        let all = limb(way, &wide, 1.0, END);
        let free = limb(&way.part(root * 0.6, 1.0), |u| wide(lerp(root * 0.6, 1.0, u)), 0.0, END);
        // without the cut at its beginning
        let edge = Shape { pts: free.pts[..free.pts.len() - 11].to_vec(), closed: false };
        let bare = self.style.line <= 0.0;
        let far = limb(&way.part(root, 1.0), |u| wide(lerp(root, 1.0, u)), 0.4, END);
        self.clip(body, |a| {
            let d = thick * if bare { 0.12 } else { 0.07 };
            a.soft(&far.mv(d * 0.4, d), if bare { mixc(m.deep, [0.05, 0.03, 0.1], 0.5) } else { m.deep }, if bare { 0.95 } else { 0.5 }, thick * 0.09);
            a.outline(&edge, width * 1.9, m.base);
        });
        self.outside(body, |a| {
            if a.style.shade == Shade::Paper {
                a.soft(&all.mv(4.0, 9.0), hex("#0c0618"), 0.85, 6.0);
            }
            a.outline(&all, width * 1.9, m.base)
        });
        // one relief with the body covers the edge of the body under it, its own comes in on the way
        self.clip(&all, |a| a.form(&[body, &all], m, None));
        self.form(&[&all], m, Some((way.at(0.0), way.at(root))));
        all
    }

    /// Out-of-focus copy, for far sets and for things right in front of the lens.
    pub fn defocus(&mut self, r: f32) {
        let k = (r * self.view.scale()).round() as usize;
        for z in 0..3 {
            let mut v: Vec<f32> = self.px.iter().map(|q| q[z]).collect();
            blur(&mut v, self.w, self.h, k);
            for (q, n) in self.px.iter_mut().zip(v) {
                q[z] = n;
            }
        }
        // a tracked sheet gets soft edges too
        if let Some(c) = &mut self.cover {
            for z in 0..4 {
                let mut v: Vec<f32> = c.iter().map(|q| q[z]).collect();
                blur(&mut v, self.w, self.h, k);
                for (q, n) in c.iter_mut().zip(v) {
                    q[z] = n;
                }
            }
        }
    }
    /// Bright places spill over their edges.
    pub fn bloom(&mut self, from: f32, r: f32, a: f32) {
        let (from, a) = if self.style.shade == Shade::Neon { (0.3, 1.1) } else { (from, a * self.style.glow) };
        let (w, h) = (self.w / 4, self.h / 4);
        if w < 2 || h < 2 {
            return;
        }
        let k = (r * self.view.scale() / 4.0).max(1.0) as usize;
        for z in 0..3 {
            let mut v = vec![0f32; w * h];
            for j in 0..h {
                for i in 0..w {
                    let q = self.px[j * 4 * self.w + i * 4 + 2];
                    let l = q[0].max(q[1]).max(q[2]);
                    v[j * w + i] = q[z] * smooth(from, from + 0.35, l);
                }
            }
            blur(&mut v, w, h, k);
            for y in 0..self.h {
                for x in 0..self.w {
                    let (fx, fy) = ((x as f32 / 4.0 - 0.5).clamp(0.0, w as f32 - 1.001), (y as f32 / 4.0 - 0.5).clamp(0.0, h as f32 - 1.001));
                    let (i, j) = (fx as usize, fy as usize);
                    let (i1, j1) = ((i + 1).min(w - 1), (j + 1).min(h - 1));
                    let g = lerp(lerp(v[j * w + i], v[j * w + i1], fx.fract()), lerp(v[j1 * w + i], v[j1 * w + i1], fx.fract()), fy.fract());
                    let d = &mut self.px[y * self.w + x][z];
                    let more = g * a * (1.0 - *d * 0.6);
                    *d += more;
                    if let Some(c) = &mut self.cover {
                        c[y * self.w + x][z] += more;
                    }
                }
            }
        }
    }
    /// Ridges of paint, tooth of the paper, darker corners.
    pub fn finish(&mut self, relief: f32, paper: f32, corners: f32, seed: i32) {
        let seed = if crate::film::STILL.load(std::sync::atomic::Ordering::Relaxed) { 0 } else { seed };
        // a frame without a background has no corners either
        let corners = if self.cover.is_some() { 0.0 } else { corners };
        self.cut_out();
        if self.style.print != Print::None {
            self.print(corners, seed);
            return;
        }
        let corners = if self.style.shade == Shade::Paint { corners } else { corners * 0.45 };
        let relief = if self.style.shade == Shade::Paint { relief } else { 0.0 };
        let paper = if self.style.shade == Shade::Paint { paper } else { paper * 0.3 };
        let k = self.base.0[0];
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                let e =
                    if x + 1 < self.w && y + 1 < self.h { (self.body[i] - self.body[i + 1]) + (self.body[i] - self.body[i + self.w]) } else { 0.0 };
                let (sx, sy) = (x as f32 / k, y as f32 / k);
                let tooth = noise(sx / 2.3, sy / 2.3, 91) * 0.6 + hash(x as i32, y as i32, seed) * 0.4 - 0.5;
                let (u, v) = (x as f32 / self.w as f32 - 0.5, y as f32 / self.h as f32 - 0.5);
                let dim = 1.0 - corners * smooth(0.32, 0.8, (u * u + v * v * 0.9).sqrt());
                let q = &mut self.px[i];
                let g = 1.0 + (e * relief).clamp(-0.12, 0.12) + tooth * paper;
                for c in q.iter_mut() {
                    *c = (*c * g + tooth * paper * 0.06) * dim;
                }
            }
        }
    }
}
