//! Hands. All of them have the same joints, so one turns into another.
use crate::{art::*, geom::*};

/// Wrist at 0,0, points to +x, thumb up, about 215 long. Fingers: thumb, index, middle, ring, little; for each the root, two joints and the tip.
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    pub palm: [P; 8],
    pub f: [[P; 4]; 5],
    /// where it touches things: the middle of the palm, or the tips of the fingers
    pub tip: P,
    /// 1: what it holds is thin and lies between the thumb and the fingers
    pub thin: f32,
    /// 1: short thick fingers without nails, see [`Hand::as_paw`]
    pub paw: f32,
    /// 1: pink pads on the inside
    pub pads: f32,
}
const fn q(x: f32, y: f32) -> P {
    [x, y]
}
const FIRM: [P; 8] = [q(0., -25.), q(44., -36.), q(88., -39.), q(108., -26.), q(111., 4.), q(100., 27.), q(52., 33.), q(0., 25.)];

/// Fingers spread.
pub const OPEN: Hand = Hand {
    palm: [q(0., -27.), q(34., -40.), q(76., -48.), q(104., -42.), q(114., -6.), q(105., 28.), q(66., 42.), q(0., 27.)],
    f: [
        [q(24., -12.), q(56., -52.), q(84., -76.), q(110., -90.)],
        [q(92., -30.), q(144., -54.), q(175., -67.), q(201., -76.)],
        [q(98., -10.), q(156., -18.), q(192., -22.), q(221., -24.)],
        [q(95., 11.), q(149., 20.), q(183., 26.), q(209., 31.)],
        [q(84., 27.), q(123., 46.), q(148., 58.), q(168., 69.)],
    ],
    tip: q(80., 0.),
    thin: 0.0,
    paw: 0.0,
    pads: 0.0,
};
/// Hollow, carries something.
pub const CUP: Hand = Hand {
    palm: [q(0., -26.), q(34., -38.), q(74., -44.), q(102., -36.), q(112., -6.), q(100., 28.), q(60., 40.), q(0., 28.)],
    f: [
        [q(22., -10.), q(60., -46.), q(98., -64.), q(132., -62.)],
        [q(92., -24.), q(146., -48.), q(172., -82.), q(178., -114.)],
        [q(98., -8.), q(160., -26.), q(191., -60.), q(197., -96.)],
        [q(94., 10.), q(154., 2.), q(186., -28.), q(196., -60.)],
        [q(82., 24.), q(130., 28.), q(160., 8.), q(172., -20.)],
    ],
    tip: q(80., 0.),
    thin: 0.0,
    paw: 0.0,
    pads: 0.0,
};
/// Thumb and index hold something small.
pub const PINCH: Hand = Hand {
    palm: [q(0., -25.), q(44., -36.), q(86., -40.), q(106., -26.), q(110., 4.), q(98., 28.), q(52., 34.), q(0., 26.)],
    f: [
        [q(26., -10.), q(70., -52.), q(118., -66.), q(160., -56.)],
        [q(90., -24.), q(146., -16.), q(176., -26.), q(188., -50.)],
        [q(96., -6.), q(150., 10.), q(172., 2.), q(180., -20.)],
        [q(92., 10.), q(140., 32.), q(161., 28.), q(168., 8.)],
        [q(82., 22.), q(120., 46.), q(139., 46.), q(146., 28.)],
    ],
    tip: q(168., -52.),
    thin: 0.0,
    paw: 0.0,
    pads: 0.0,
};
/// Hangs loose.
pub const REST: Hand = Hand {
    palm: FIRM,
    f: [
        [q(26., -12.), q(60., -40.), q(92., -47.), q(119., -40.)],
        [q(90., -24.), q(142., -26.), q(173., -15.), q(194., 3.)],
        [q(96., -7.), q(150., -4.), q(183., 10.), q(203., 31.)],
        [q(92., 9.), q(144., 14.), q(174., 26.), q(191., 43.)],
        [q(82., 21.), q(126., 30.), q(149., 40.), q(163., 53.)],
    ],
    tip: q(80., 0.),
    thin: 0.0,
    paw: 0.0,
    pads: 0.0,
};
/// Closed around something thin, or simply shut.
pub const FIST: Hand = Hand {
    palm: [q(0., -27.), q(38., -45.), q(88., -54.), q(122., -43.), q(130., -2.), q(120., 38.), q(60., 47.), q(0., 27.)],
    f: [
        [q(24., -14.), q(66., -56.), q(112., -42.), q(130., -6.)],
        [q(98., -38.), q(150., -42.), q(158., -30.), q(98., -26.)],
        [q(102., -14.), q(157., -16.), q(165., -5.), q(100., -1.)],
        [q(98., 9.), q(151., 9.), q(159., 19.), q(97., 22.)],
        [q(90., 30.), q(136., 33.), q(143., 42.), q(90., 43.)],
    ],
    tip: q(80., 0.),
    thin: 0.0,
    paw: 0.0,
    pads: 0.0,
};
/// One finger out: `touch` brings its tip to the point.
pub const POINT: Hand = Hand {
    palm: FIST.palm,
    f: [FIST.f[0], [q(94., -36.), q(150., -42.), q(186., -45.), q(217., -47.)], FIST.f[2], FIST.f[3], FIST.f[4]],
    tip: q(217., -47.),
    thin: 0.0,
    paw: 0.0,
    pads: 0.0,
};
/// A sheet, a card, a plate, a book by its edge: the thumb on one side, the fingers on the other. `touch` brings the edge between them.
pub const HOLD: Hand = Hand {
    palm: FIRM,
    f: [
        [q(26., -12.), q(66., -45.), q(106., -56.), q(143., -50.)],
        [q(90., -26.), q(144., -36.), q(177., -35.), q(202., -29.)],
        [q(96., -8.), q(154., -12.), q(190., -9.), q(215., -1.)],
        [q(92., 9.), q(148., 11.), q(182., 15.), q(205., 23.)],
        [q(82., 23.), q(128., 31.), q(154., 36.), q(173., 43.)],
    ],
    tip: q(132., -24.),
    thin: 1.0,
    paw: 0.0,
    pads: 0.0,
};

/// How long the fingers of a paw are against those of a hand.
const SHORT: f32 = 0.62;

impl Hand {
    pub fn to(&self, o: &Hand, u: f32) -> Hand {
        Hand {
            palm: std::array::from_fn(|i| mix2(self.palm[i], o.palm[i], u)),
            f: std::array::from_fn(|i| std::array::from_fn(|j| mix2(self.f[i][j], o.f[i][j], u))),
            tip: mix2(self.tip, o.tip, u),
            thin: lerp(self.thin, o.thin, u),
            paw: lerp(self.paw, o.paw, u),
            pads: lerp(self.pads, o.pads, u),
        }
    }
    /// The same gesture made by a paw: a thumb and three short thick fingers. Animals do this by themselves (`Beast::paws`).
    pub fn as_paw(&self, pads: bool) -> Hand {
        let mut h = Hand { paw: 1.0, pads: if pads { 1.0 } else { 0.0 }, ..*self };
        // two fingers become one
        h.f[2] = std::array::from_fn(|j| mix2(self.f[2][j], self.f[3][j], 0.5));
        h.f[3] = h.f[2];
        for (i, f) in h.f.iter_mut().enumerate() {
            let (r, k) = (f[0], if i == 0 { 0.8 } else { SHORT });
            for q in &mut f[1..] {
                *q = mix2(r, *q, k);
            }
        }
        for q in &mut h.palm {
            q[1] *= 1.0 + 0.14 * smooth(10.0, 60.0, q[0]);
        }
        if self.tip[0] > 90.0 {
            h.tip = mix2(p(90.0, -26.0), self.tip, SHORT);
        }
        h
    }
    /// A finger: full at the root, a knot at each joint, slim between them, a round tip.
    fn thick(&self, i: usize) -> impl Fn(f32) -> f32 {
        const T: [f32; 5] = [31.0, 28.0, 29.0, 27.5, 24.0];
        let f = &self.f[i];
        let l = [dist(f[0], f[1]), dist(f[1], f[2]), dist(f[2], f[3])];
        let s = (l[0] + l[1] + l[2]).max(1.0);
        let j = [l[0] / s, (l[0] + l[1]) / s];
        // a folded finger shows its broad side
        let short = lerp(1.0, SHORT, self.paw);
        let fat = 1.0 + self.paw * if i == 0 { 0.25 } else { 0.42 };
        let t = T[i] * fat * (1.0 + 0.2 * (1.0 - self.paw) * (1.0 - smooth(45.0, 105.0, dist(f[0], f[3]) / short)));
        let hump = |u: f32, c: f32, r: f32| (-((u - c) / r).powi(2)).exp();
        move |u: f32| {
            let root = if i == 0 { 0.5 * (1.0 - clamp01(u / 0.42)).powf(1.5) } else { 0.0 };
            t * (1.06 - 0.2 * u + 0.06 * hump(u, j[0], 0.07) + 0.05 * hump(u, j[1], 0.06) + root)
        }
    }
    fn folded(&self, i: usize) -> bool {
        i > 0 && dist(self.f[i][0], self.f[i][3]) < 70.0 * lerp(1.0, SHORT, self.paw)
    }
    /// The palm with the wrist.
    pub(crate) fn flat(&self) -> Shape {
        let mut rim = vec![p(-20.0, -24.0)];
        rim.extend(self.palm);
        rim.push(p(-20.0, 24.0));
        blob(&rim)
    }
    /// All of it in one simple outline.
    pub(crate) fn whole(&self) -> Shape {
        let b = self.built();
        hull(b.flesh.iter().chain(&b.knob).chain([&b.palm]).flat_map(|s| s.pts.clone()).collect())
    }
    fn built(&self) -> Built {
        let bone: [Shape; 5] = std::array::from_fn(|i| line(&self.f[i]));
        let flesh = std::array::from_fn(|i| tube(&bone[i], self.thick(i)));
        // where a finger folds back, the knuckle is round
        let knob = std::array::from_fn(|i| {
            let far = |k: &i32| dist(bone[i].at(*k as f32 / 24.0), self.f[i][0]);
            let u = (0..=24).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap() as f32 / 24.0;
            let r = self.thick(i)(u) * 0.5;
            oval(bone[i].at(u), r, r)
        });
        Built { bone, flesh, knob, palm: self.flat() }
    }
    /// Paint it in the present frame. `back`: we see the back of the hand. `width` is the line in units of the hand.
    pub fn draw(&self, a: &mut Art, m: &Mat, width: f32, back: bool) {
        self.ink(a, m, width);
        self.flesh(a, m, width, back);
    }
    /// The same at the end of a bare arm that is painted already: no line runs across the wrist, the skin of the one fades into that of the other.
    pub(crate) fn grown(&self, a: &mut Art, m: &Mat, w: f32, back: bool) {
        a.clip(&board(-14.0, -300.0, 600.0, 600.0, 0.0, 1), |a| self.ink(a, m, w));
        a.form(&[&limb(&line(&[p(-60.0, 0.0), p(20.0, 0.0)]), |_| 47.0, 0.0, 1.0)], &m.round(13.0), Some((p(-46.0, 0.0), p(-20.0, 0.0))));
        a.clip(&board(-8.0, -300.0, 600.0, 600.0, 0.0, 1), |a| self.flesh(a, m, w, back));
    }
    /// The outline alone, so that something else can become one body with the hand before the flesh comes.
    pub(crate) fn ink(&self, a: &mut Art, m: &Mat, w: f32) {
        let b = self.built();
        a.contour(&b.palm, m, w * 1.9);
        for f in b.flesh.iter().chain(&b.knob) {
            a.contour(f, m, w * 1.9);
        }
    }
    fn edges(&self, a: &mut Art, m: &Mat, w: f32, bone: &Shape, i: usize) {
        for s in sides(bone, self.thick(i)).iter().filter(|_| !self.folded(i)) {
            a.pen(&s.part(0.3, 0.97), w * 0.75, mixc(m.deep, a.side(m), 0.5));
        }
    }
    pub(crate) fn flesh(&self, a: &mut Art, m: &Mat, w: f32, back: bool) {
        let b = self.built();
        let m = m.round(13.0);
        if back {
            a.form(&[&b.flesh[0], &b.knob[0]], &m, None);
        }
        self.fingers(a, &m, w, back, &b);
        if !back {
            // folded fingers come back down and lie on the palm
            for i in (1..5).filter(|i| self.folded(*i)) {
                let (k, e) = (b.knob[i].center(), self.f[i][3]);
                let way = line(&[k, mix2(k, e, 0.5), e]);
                let t = self.thick(i)(0.5);
                let end = tube(&way, |u| t * (1.04 - 0.1 * u));
                a.form(&[&end, &b.knob[i]], &m.seed(i as i32), None);
                let rim = Shape { pts: end.pts.clone(), closed: false };
                let c = mixc(m.deep, a.side(&m), 0.5);
                a.clip(&board(-50.0, -200.0, 50.0 + k[0], 400.0, 0.0, 1), |a| a.pen(&rim.part(0.12, 0.88), w * 0.75, c));
            }
            // pads, or the lines of the palm, as far as the fingers leave them free
            if self.pads > 0.0 {
                let c = mixc(m.base, hex("#e88890"), 0.72);
                if !self.folded(3) {
                    a.tone(&blob(&[p(44.0, -8.0), p(62.0, -24.0), p(84.0, -12.0), p(88.0, 8.0), p(66.0, 25.0), p(46.0, 12.0)]), c, self.pads);
                }
                for i in [1, 2, 4].into_iter().filter(|i| !self.folded(*i)) {
                    let r = self.thick(i)(0.8) * 0.27;
                    a.tone(&oval(b.bone[i].at(0.84), r * 1.1, r), c, self.pads);
                }
            }
            for l in [[p(66.0, -40.0), p(68.0, -12.0), p(38.0, 22.0)], [p(74.0, 10.0), p(92.0, 2.0), p(106.0, 6.0)]].iter().take(if self.paw > 0.5 {
                0
            } else {
                2 - self.folded(3) as usize
            }) {
                a.pen(&line(l), w * 0.6, m.dark);
            }
            self.thumb(a, &m, w, &b);
        }
    }
    /// Fingers and palm, without the thumb.
    fn fingers(&self, a: &mut Art, m: &Mat, w: f32, back: bool, b: &Built) {
        for i in if back { [4, 3, 2, 1] } else { [1, 2, 3, 4] } {
            a.form(&[&b.flesh[i], &b.knob[i]], &m.seed(i as i32), None);
            self.edges(a, m, w, &b.bone[i], i);
            if back && !self.folded(i) && self.paw < 0.5 {
                // a nail
                let (e, d) = (b.bone[i].at(0.94), b.bone[i].at(0.86));
                let an = (e[1] - d[1]).atan2(e[0] - d[0]);
                let t = self.thick(i)(0.9);
                a.with(Aff::at(e, an, 1.0, 1.0), |a| a.tone(&oval(p(1.0, -1.0), t * 0.3, t * 0.26), mixc(m.base, m.light, 0.8), 0.9));
            }
        }
        let shut: Vec<usize> = (1..4).filter(|i| back && self.folded(*i) && self.folded(i + 1)).collect();
        // the palm closes over the roots: one body with the fingers, so no edge across the knuckles
        let all = [&b.palm, &b.flesh[1], &b.flesh[2], &b.flesh[3], &b.flesh[4]];
        let inner = b.palm.map(|v| p(v[0] - 3.0 + 7.0 * smooth(60.0, 100.0, v[0]), v[1] * 0.985));
        a.clip(&inner, |a| a.form(&all, m, None));
        for i in shut {
            // between two knuckles
            let (e, f) = (b.knob[i].center(), b.knob[i + 1].center());
            if dist(e, f) < 4.0 {
                continue;
            }
            let y = (e[1] + f[1]) / 2.0;
            let x = (e[0] + f[0]) / 2.0;
            a.pen(&line(&[p(x + 9.0, y), p(x - 16.0, y - 1.0), p(x - 44.0, y - 1.0)]), w * 0.75, mixc(m.deep, a.side(m), 0.5));
        }
    }
    /// The thumb grows out of the palm that lies below it.
    fn thumb(&self, a: &mut Art, m: &Mat, w: f32, b: &Built) {
        let r = self.f[0][0];
        a.form(&[&b.flesh[0]], m, Some((p(r[0] - 4.0, r[1] + 12.0), p(r[0] + 16.0, r[1] - 12.0))));
        self.edges(a, m, w, &b.bone[0], 0);
    }
    /// What of the hand lies over the thing it holds. Something thin lies between thumb and fingers:
    /// of those only the ones on our side are seen.
    pub(crate) fn over(&self, a: &mut Art, m: &Mat, w: f32, back: bool) {
        let free = board(9.0, -200.0, 400.0, 400.0, 0.0, 1); // what the sleeve hides stays hidden
        if self.thin < 0.5 {
            return a.clip(&free, |a| self.draw(a, m, w, back));
        }
        let b = self.built();
        let m = m.round(13.0);
        if back {
            a.clip(&free, |a| {
                a.contour(&b.palm, &m, w * 1.9);
                for f in b.flesh[1..].iter().chain(&b.knob[1..]) {
                    a.contour(f, &m, w * 1.9);
                }
                self.fingers(a, &m, w, true, &b);
            });
        } else {
            let top = b.bone[0].part(0.42, 1.0);
            a.soft(&tube(&top, |_| 25.0).mv(5.0, 9.0), m.deep, 0.4, 6.0);
            a.contour(&tube(&top, |u| self.thick(0)(0.42 + 0.58 * u)), &m, w * 1.9);
            self.thumb(a, &m, w, &b);
            if self.paw > 0.5 {
                return;
            }
            // a nail, for its back is towards us
            let (e, d) = (b.bone[0].at(0.93), b.bone[0].at(0.84));
            let an = (e[1] - d[1]).atan2(e[0] - d[0]);
            a.with(Aff::at(e, an, 1.0, 1.0), |a| a.tone(&oval(p(0.0, -1.0), 9.0, 7.5), mixc(m.base, m.light, 0.8), 0.9));
        }
    }
}
/// The shapes of a hand, ready to be painted.
struct Built {
    bone: [Shape; 5],
    flesh: [Shape; 5],
    knob: [Shape; 5],
    palm: Shape,
}
