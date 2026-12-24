//! What people wear besides trousers and tops: skirts, dresses, robes, hats.
use super::*;

/// What the legs wear, cut from the cloth `legs`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Low {
    Pants,
    Shorts,
    /// to the knee
    Skirt,
    /// wide trousers with pockets on the sides, gathered above the shoe
    Cargo,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hat {
    /// knitted, turned up at the edge
    Beanie,
    /// with a peak
    Cap,
    /// a brim all around: straw hat, fedora, sheriff
    Brim,
    /// high and pointed, with a brim: wizard, witch
    Cone,
    /// soft, hangs over, a fur edge and a ball of the cloth `shirt`: Santa, dwarf, sleeper
    Floppy,
    /// building site, bicycle, rescue
    Helmet,
    Crown,
    /// the cook's
    Toque,
    /// a knight's: a steel dome with a guard over the nose; its rim is of `shirt`
    Helm,
}

/// Cloth that hangs around both legs: its two edges from the waist down.
pub(super) struct Drape {
    left: Vec<P>,
    right: Vec<P>,
    /// where one sits: no edge may cut that corner
    seat: Shape,
    /// how much the way of the cloth bends, 0 straight .. 1 around a corner
    bent: f32,
    yaw: f32,
}
impl Drape {
    /// A place on the cloth: `v` 0 at the waist .. 1 at the hem, `x` -1..1 from edge to edge. The near side hangs lower: one looks at it from above.
    pub(super) fn at(&self, v: f32, x: f32) -> P {
        let n = self.left.len() - 1;
        let k = v.clamp(0.0, 1.0) * n as f32;
        let i = (k as usize).min(n - 1);
        let u = k - i as f32;
        let (l, r) = (mix2(self.left[i], self.left[i + 1], u), mix2(self.right[i], self.right[i + 1], u));
        let sag = 0.13 * (1.0 - x * x).max(0.0).sqrt();
        let q = mix2(l, r, 0.5 + 0.5 * x);
        p(q[0] - (r[1] - l[1]) * sag, q[1] + (r[0] - l[0]) * sag)
    }
    fn hem(&self) -> Vec<P> {
        (0..=28)
            .map(|i| {
                let x = (i as f32 / 28.0 * PI - PI / 2.0).sin();
                // the edge goes up and down with the pleats, and these turn with the body
                let q = self.at(1.0, x);
                p(q[0], q[1] + 4.5 * ((x.asin() - self.yaw) * 9.0).cos() * (1.0 - x * x).max(0.0).sqrt())
            })
            .collect()
    }
    fn shape(&self) -> Shape {
        let mut pts = line(&self.left).pts;
        pts.extend(self.hem());
        pts.extend(line(&self.right).pts.iter().rev());
        pts.extend((1..8).map(|i| self.at(0.0, 1.0 - i as f32 / 4.0)));
        Shape { pts, closed: true }
    }
}

/// Where a hat sits: a stack of level rings that turns with the head.
struct Seat {
    yaw: f32,
    nod: f32,
    tilt: f32,
    /// height of the edge, radius there
    y: f32,
    r: f32,
}
impl Seat {
    /// Head space (to the left hand of the person, down, forward) to the picture, and how near it is.
    fn put(&self, x: f32, y: f32, z: f32) -> (P, f32) {
        let (s, c) = self.tilt.sin_cos();
        let (y1, z1) = (y * c - z * s, z * c + y * s);
        let (sy, cy) = self.yaw.sin_cos();
        let (x2, z2) = (x * cy + z1 * sy, z1 * cy - x * sy);
        let (sn, cn) = self.nod.sin_cos();
        (p(x2 - 10.0 * sy, y1 * cn - z2 * sn + 0.12 * z2), z2 * cn + y1 * sn)
    }
    /// A place on a ring: `h` above the edge, `k` times as wide, at an angle that turns with the head (0 is the forehead).
    fn on(&self, h: f32, k: f32, an: f32) -> (P, f32) {
        self.put(self.r * k * an.sin(), self.y - h, self.r * k * an.cos())
    }
    /// The near half of a ring, from left to right.
    fn arc(&self, h: f32, k: f32) -> Vec<P> {
        (0..=24).map(|i| self.on(h, k, (i as f32 / 24.0 - 0.5) * PI - self.yaw).0).collect()
    }
    /// The outline of a pile of rings `(height, width)`; `off` moves a ring aside.
    fn pile(&self, rings: &[P], off: impl Fn(f32) -> P) -> Shape {
        // when the head looks up, the far edge would show below the near one: there the head is
        let edge = self.arc(rings[0][0], rings[0][1]);
        let floor = |x: f32| {
            let i = edge.partition_point(|q| q[0] < x).clamp(1, edge.len() - 1);
            let (l, r) = (edge[i - 1], edge[i]);
            lerp(l[1], r[1], clamp01((x - l[0]) / (r[0] - l[0]).max(1e-3)))
        };
        let mut v = vec![];
        for q in rings {
            let o = off(q[0]);
            v.extend((0..40).map(|i| {
                let (e, z) = self.on(q[0], q[1], i as f32 / 40.0 * 2.0 * PI);
                p(e[0] + o[0], if z < 0.0 { e[1].min(floor(e[0])) } else { e[1] } + o[1])
            }));
        }
        hull(v)
    }
    /// A band around the head between two rings.
    fn band(&self, lo: P, hi: P) -> Shape {
        let mut pts = self.arc(lo[0], lo[1]);
        pts.extend(self.arc(hi[0], hi[1]).iter().rev());
        Shape { pts, closed: true }
    }
}
/// A smooth way through a few rings.
fn rings(v: &[P]) -> Vec<P> {
    let l = line(v);
    (0..=14).map(|i| l.at(i as f32 / 14.0)).collect()
}

impl Person {
    /// Short sleeves?
    pub(super) fn short(&self) -> bool {
        matches!(self.wear, Wear::Tee | Wear::Tank | Wear::Dress)
    }
    /// One piece from the neck down over the legs?
    pub(super) fn gown(&self) -> bool {
        matches!(self.wear, Wear::Dress | Wear::Robe)
    }
    /// The skirt this person wears, if any.
    pub(super) fn cloth(&self, pose: &Pose, b: &Bones, loose: &Loose) -> Option<Drape> {
        match (self.wear, self.low) {
            (Wear::Dress, _) => Some(self.drape(pose, b, loose, 218.0 * self.tall, 44.0)),
            (Wear::Robe, _) => Some(self.drape(pose, b, loose, 452.0 * self.tall, 46.0)),
            (_, Low::Skirt) => Some(self.drape(pose, b, loose, 222.0 * self.tall, 38.0)),
            _ => None,
        }
    }
    fn drape(&self, pose: &Pose, b: &Bones, loose: &Loose, long: f32, flare: f32) -> Drape {
        let q = self.build.sqrt();
        let yaw = b.yaw - pose.twist * 0.35;
        // a point of a leg, `s` down from the hip along the bones
        let leg = |i: usize, s: f32| {
            let (h, k, n) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
            let (up, low) = (252.0 * self.tall, 246.0 * self.tall);
            if s < up {
                mix2(h, k, s / up)
            } else {
                mix2(k, n, ((s - up) / low).min(1.0))
            }
        };
        let hip = mix2(flat2(b.hip[0]), flat2(b.hip[1]), 0.5);
        let mid = |s: f32| if s <= 0.0 { mix2(hip, flat2(b.chest), -s / 170.0) } else { mix2(leg(0, s), leg(1, s), 0.5) };
        let from = -34.0;
        let n = (long / 26.0).max(9.0) as usize;
        let (mut left, mut right): (Vec<P>, Vec<P>) = (vec![], vec![]);
        let mut first = p(0.0, 1.0);
        let mut bent = 0f32;
        for i in 0..=n {
            let v = i as f32 / n as f32;
            let s = lerp(from, long, v);
            let (c, e, f) = (mid(s), mid((s - 26.0).max(from)), mid((s + 26.0).min(long)));
            let d = dist(e, f).max(1e-3);
            let t = p((f[0] - e[0]) / d, (f[1] - e[1]) / d); // down along the cloth
            let nn = p(t[1], -t[0]); // to its right
                                     // a ring that opens towards the hem; around thighs that lie level it is only as wide as they are
            let fall = smooth(0.25, 0.9, t[1]);
            let hips = smooth(from, 46.0, s);
            let open = flare * smooth(0.12, 1.0, v).powf(0.8) * fall;
            let (wide, deep) = (lerp(69.0, 88.0, hips) + open, lerp(55.0, 72.0, hips) + open);
            let h = q * ((wide * yaw.cos()).powi(2) + (deep * yaw.sin()).powi(2)).sqrt() * lerp(0.75, 1.0, fall);
            // never narrower than the legs in it
            let need = |k: f32| {
                (0..2)
                    .map(|i| {
                        let l = leg(i, s.max(0.0));
                        ((l[0] - c[0]) * nn[0] + (l[1] - c[1]) * nn[1]) * k + q * lerp(56.0, 46.0, s / (252.0 * self.tall))
                    })
                    .fold(0.0, f32::max)
                    * smooth(10.0, 90.0, s)
            };
            let hang = v.powf(1.5) * 0.8;
            let sw = p(loose.cloth[0] * hang, loose.cloth[1] * hang * 0.5);
            let (along, over) = (sw[0] * t[0] + sw[1] * t[1], sw[0] * nn[0] + sw[1] * nn[1]);
            let r = (h + over * if over > 0.0 { 1.0 } else { 0.35 }).max(need(1.0));
            let l = (h - over * if over < 0.0 { 1.0 } else { 0.35 }).max(need(-1.0));
            // on the inside of a corner the edge waits until the cloth has come around
            let edge = |side: &mut Vec<P>, x: f32| {
                let q = p(c[0] + nn[0] * x + t[0] * along, c[1] + nn[1] * x + t[1] * along);
                side.push(match side.last() {
                    Some(o) if (q[0] - o[0]) * t[0] + (q[1] - o[1]) * t[1] < 0.0 => *o,
                    _ => q,
                });
            };
            edge(&mut right, r);
            edge(&mut left, -l);
            if i == n / 3 {
                first = t;
            }
            if i > n / 3 {
                bent = bent.max(1.0 - first[0] * t[0] - first[1] * t[1]);
            }
        }
        let round = q * ((84.0 * yaw.cos()).powi(2) + (70.0 * yaw.sin()).powi(2)).sqrt();
        Drape { left, right, seat: oval(p(hip[0], hip[1] + 2.0), round, 52.0 * q), bent: bent.min(1.0), yaw }
    }
    /// The shadow of the hem on the legs: painted inside a leg.
    pub(super) fn hem_shadow(&self, a: &mut Art, d: &Drape, c: C) {
        let h = d.hem();
        let mut pts: Vec<P> = h.iter().map(|q| p(q[0], q[1] - 60.0)).collect();
        pts.extend(h.iter().rev().map(|q| p(q[0], q[1] + 24.0)));
        a.soft(&Shape { pts, closed: true }, c, 0.75, 8.0);
    }
    pub(super) fn skirt(&self, a: &mut Art, d: &Drape) {
        a.lines = 908_000;
        let w = self.line;
        let m = if self.gown() { self.top } else { self.legs };
        let s = d.shape();
        a.contour(&d.seat, &m, w * 1.9);
        a.contour(&s, &m, w * 1.9);
        a.form(&[&s, &d.seat], &m.round(52.0), None);
        if let Some(f) = if self.gown() { self.pattern } else { self.print } {
            let place = |v: f32, x: f32| d.at(v, x);
            let long = dist(d.at(0.0, 0.0), d.at(1.0, 0.0));
            self.printed(a, f, &s, &m, Cloth::new(Part::Skirt, d.yaw, [long, dist(d.at(0.6, -1.0), d.at(0.6, 1.0)), 0.0], &place));
        }
        let lift = mixc(m.base, m.light, 0.75);
        a.clip(&s, |a| {
            // pleats: they are sewn to the cloth and turn with it
            for j in 0..13 {
                let an = (j as f32 + 0.5 * hash(j, 2, 4)) / 13.0 * 2.0 * PI + d.yaw;
                let on = smooth(0.06, 0.36, an.cos());
                if on <= 0.0 {
                    continue;
                }
                let x = an.sin();
                // around a knee they fade out before the corner
                let top = lerp(0.16 + 0.34 * hash(j, 5, 4), 0.74, smooth(0.1, 0.5, d.bent));
                let l = line(&[d.at(1.02, x), d.at(lerp(1.0, top, 0.5), x * 0.98), d.at(top, x * 0.94)]);
                let wide = lerp(10.0, 20.0, an.cos());
                a.brush(&l, &Brush::of(m.dark, wide).a(0.72 * on).dry(0.1).taper(0.03, 0.85).seed(j));
                a.brush(&l.mv(-wide * 0.85, 0.0), &Brush::of(lift, wide * 0.55).a(0.42 * on).dry(0.2).taper(0.05, 0.8).seed(j + 20));
                if j % 2 == 0 {
                    a.lines = 908_020 + j;
                    a.pen(&l.part(0.0, 0.5), w * 0.62 * on, m.deep);
                }
            }
            let seam: Vec<P> = (0..=12).map(|i| d.at(0.965, i as f32 / 6.0 - 1.0)).collect();
            a.pen(&line(&seam), w * 0.45, m.dark);
        });
    }
    /// The belt lies over the seam between the upper part and the skirt of a dress.
    pub(super) fn belt(&self, a: &mut Art, d: &Drape) {
        let l = line(&[-1.0, -0.6, 0.0, 0.6, 1.0].map(|x| d.at(0.0, x)));
        a.bent(&limb(&l, |_| 25.0, 0.25, 0.25), &self.shirt.round(8.0).seed(12), self.line * 0.9);
        let x = (-d.yaw).sin();
        let (k, on) = ((-d.yaw).cos(), smooth(0.05, 0.4, (-d.yaw).cos()));
        if on > 0.0 {
            let q = d.at(0.0, -x);
            a.obj(&oval(q, 15.0 * k, 13.0 * on), &Mat::new("#e8bc54").gloss(0.7).round(6.0), self.line * 0.7 * on);
        }
    }

    /// Hair under a hat is flat, and above its edge there is none.
    pub(super) fn covered(&self) -> bool {
        self.hat.is_some_and(|h| h.0 != Hat::Crown)
    }
    fn seat(&self, kind: Hat, skull: &Skull) -> Seat {
        let r = match self.style {
            Hair::Bald => 100.0,
            Hair::Short => 104.0,
            _ => 113.0,
        };
        let (tilt, y, k) = match kind {
            // high enough to leave the brows free: half of the acting is there
            Hat::Beanie => (0.16, -53.0, 1.0),
            Hat::Cap => (0.09, -61.0, 1.0),
            Hat::Brim => (0.02, -71.0, 0.98),
            Hat::Cone => (0.03, -71.0, 0.98),
            Hat::Floppy => (0.12, -58.0, 1.0),
            Hat::Helmet => (0.05, -63.0, 1.04),
            Hat::Crown => (0.06, -80.0, 0.92),
            Hat::Toque => (0.08, -64.0, 0.97),
            Hat::Helm => (0.06, -56.0, 1.06),
        };
        Seat { yaw: skull.yaw, nod: skull.nod, tilt, y, r: r * k }
    }
    /// Where hair may be seen: below the edge of the hat.
    pub(super) fn under_hat(&self, skull: &Skull) -> Option<Shape> {
        let kind = self.hat?.0;
        if kind == Hat::Crown {
            return None;
        }
        let mut pts = self.seat(kind, skull).arc(4.0, 1.0);
        let (l, r) = (pts[0], pts[pts.len() - 1]);
        pts.insert(0, p(l[0] - 60.0, l[1] + 60.0));
        pts.push(p(r[0] + 60.0, r[1] + 60.0));
        pts.extend([p(r[0] + 700.0, r[1] + 60.0), p(r[0] + 700.0, 1200.0), p(l[0] - 700.0, 1200.0), p(l[0] - 700.0, l[1] + 60.0)]);
        Some(Shape { pts, closed: true })
    }
    pub(super) fn put_hat(&self, a: &mut Art, skull: &Skull, loose: &Loose) {
        let Some((kind, _)) = self.hat else { return };
        a.lines = 909_000;
        let s = self.seat(kind, skull);
        // its shadow on forehead and hair
        let mut shade = s.arc(8.0, 0.99);
        shade.extend(s.arc(-15.0, 0.97).iter().rev());
        if kind != Hat::Crown {
            a.soft(&Shape { pts: shade, closed: true }, self.skin.deep, 0.42, 5.0);
        }
        self.hat_itself(a, &s, loose, false);
    }
    /// Headphones: a band from ear to ear over whatever is on the head, a cup on each ear, a microphone before the mouth.
    /// `front` is what lies on our side of the head, the rest goes behind it and looks out where it stands off.
    pub(super) fn put_headset(&self, a: &mut Art, skull: &Skull, front: bool) {
        let Some(m) = self.headset else { return };
        let w = self.line / self.head;
        let (hard, soft) = (m.round(12.0).rough(0.08).seed(71), Mat::new("#34303f").round(11.0).rough(0.3).seed(72));
        // how far hair and hat stand off
        let r = match self.style {
            Hair::Bald => 108.0,
            Hair::Short => 114.0,
            Hair::Curly => 124.0,
            _ => 119.0,
        };
        let top = r + match (self.hat.map(|h| h.0), self.style) {
            (Some(Hat::Beanie), _) => 42.0,
            (Some(Hat::Cap), _) => 26.0,
            (_, Hair::Curly) => 26.0,
            (_, Hair::Short) => 20.0,
            _ => 8.0,
        };
        // the band: u from -1 at the right ear over the crown to 1 at the left one, and above 0 what of it is painted before the head. Seen
        // straight from the front or from behind all of it is; when the head turns, the far half goes from the ear up to the crown
        let far_end = lerp(1.03, 0.04, clamp01((skull.yaw.sin().abs() - 0.15) / 0.4));
        let band = |u: f32| {
            let an = u * PI / 2.0;
            let (side, far) = (if u < 0.0 { -PI / 2.0 } else { PI / 2.0 }, r * an.sin().abs());
            (skull.at(side, 12.0 - top * an.cos().max(0.0).powf(0.8) * 1.04, far).0, if (side + skull.yaw).cos() >= 0.0 { 1.0 } else { far_end - u.abs() })
        };
        // the pieces of a way that lie before the head; behind it all of it is painted, and looks out where it stands off
        let part = |a: &mut Art, way: &[(P, f32)], wide: f32, m: &Mat, ink: f32, only: bool| {
            let mut run: Vec<P> = vec![];
            let mut runs: Vec<Vec<P>> = vec![];
            let mut last: Option<(P, f32)> = None;
            for &now in way {
                let on = !only || now.1 >= 0.0;
                if let Some(l) = last.filter(|l| only && (l.1 >= 0.0) != on) {
                    run.push(mix2(l.0, now.0, -l.1 / (now.1 - l.1)));
                    if !on {
                        runs.push(std::mem::take(&mut run));
                    }
                }
                if on {
                    run.push(now.0);
                }
                last = Some(now);
            }
            runs.push(run);
            for l in runs.iter().filter(|l| l.len() > 2) {
                let t = tube(&line(l), |_| wide);
                a.contour(&t, m, ink * 1.9);
                a.paint(&t, m);
            }
        };
        a.own(910_000, |a| {
            let way = |half: f32| (0..=40).map(|i| band(lerp(-half, half, i as f32 / 40.0))).collect::<Vec<_>>();
            part(a, &way(0.97), 19.0, &hard, w, front);
            part(a, &way(0.62), 25.0, &soft, w * 0.7, front);
        });
        let cup = |s: f32, far: f32| skull.at(s * PI / 2.0, 14.0, far);
        for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
            let (near, far) = (cup(s, 0.0), cup(s, 100.0));
            let z = (far.1 - near.1) / 100.0; // 1 looks at us, 0 is on the edge of the head, -1 behind it
            if front && z < -0.55 {
                continue;
            }
            a.own(910_100 + 20 * i as i32, |a| {
                let round = |far: f32, r: f32| {
                    let (q, _) = cup(s, far);
                    oval(p(0.0, 0.0), r * z.abs().max(0.14), r).mv(q[0], q[1])
                };
                let body = |a: &mut Art| {
                    // what is nearer to us comes last: the cushion on the head, the shell outside
                    let mut all = [(hull([round(r - 12.0, 41.0).pts, round(r - 1.0, 43.0).pts].concat()), &soft), (hull([round(r + 13.0, 40.0).pts, round(r + 19.0, 30.0).pts].concat()), &hard)];
                    if z < 0.0 {
                        all.reverse();
                    }
                    // from the edge both are seen side by side: no one lies over the other
                    let beside = z.abs() < 0.12;
                    for (s, m) in all.iter().filter(|_| beside) {
                        a.contour(s, m, w * 1.7);
                    }
                    for (s, m) in &all {
                        if !beside {
                            a.contour(s, m, w * 1.7);
                        }
                        a.paint(s, m);
                    }
                    if z > 0.02 {
                        let ring = oval(p(0.0, 0.0), 17.0 * z, 17.0).mv(cup(s, r + 19.0).0[0], cup(s, r + 19.0).0[1]);
                        a.contour(&ring, &hard, w * 0.9 * smooth(0.0, 0.25, z));
                        a.paint(&ring, &Mat { light: [1.0; 3], base: hard.light, dark: hard.base, ..hard }.round(6.0));
                    }
                };
                if front && z < 0.0 {
                    // the head comes before it bit by bit
                    let side = far.0[0].signum();
                    let edge = lerp(40.0, 190.0, smooth(0.0, -0.55, z));
                    let (x0, x1) = if side > 0.0 { (edge, 400.0) } else { (-400.0, -edge) };
                    a.clip(&board(x0, -400.0, x1 - x0, 800.0, 0.0, 1), body);
                } else {
                    body(a);
                }
            });
        }
        // the microphone hangs at the right cup and ends before the corner of the mouth
        let arm = line(&[p(-PI / 2.0, 52.0), p(-1.25, 78.0), p(-0.85, 90.0), p(-0.5, 89.0)]);
        let n = arm.pts.len() - 1;
        // it is before the head on our side, and where it stands out beyond cheek and chin
        let way: Vec<(P, f32)> = (0..=n)
            .map(|i| skull.at(arm.pts[i][0], arm.pts[i][1], r + 6.0 * (1.0 - i as f32 / n as f32)))
            .map(|(q, z)| (q, (z + 6.0).max(((q[0] / 100.0).powi(2) + (q[1] / 122.0).powi(2) - 1.0) * 200.0)))
            .collect();
        a.own(910_200, |a| {
            part(a, &way, 6.5, &soft, w * 0.8, front);
            let (tip, on) = way[n];
            if !front || on > 0.0 {
                let foam = blob(&[p(-14.0, 0.0), p(-8.0, -10.0), p(8.0, -10.0), p(14.0, 0.0), p(8.0, 10.0), p(-8.0, 10.0)]).mv(tip[0], tip[1]);
                a.contour(&foam, &soft, w * 1.5);
                a.paint(&foam, &soft);
            }
        });
    }
    /// The hat of this person without the person: taken off, thrown, blown away by the wind. `at` is the middle of its edge, `size` that of the pose.
    /// `turn`: around itself, nod (minus shows the top, plus the inside), in the picture.
    pub fn draw_hat(&self, a: &mut Art, at: P, size: f32, turn: [f32; 3]) {
        let Some((kind, _)) = self.hat else { return };
        let on_head = self.seat(kind, &Skull { yaw: turn[0], nod: turn[1] });
        let s = Seat { y: 0.0, tilt: 0.0, ..on_head };
        // what lies nearer to us comes last: seen from below that is the edge and the dark inside
        let below = s.on(0.0, 1.0, -s.yaw).0[1] < s.on(0.0, 1.0, PI - s.yaw).0[1] - 2.0;
        let k = size * self.head;
        a.with(Aff::at(at, turn[2], k, k), |a| {
            self.hat_itself(a, &s, &Loose::default(), below);
            if below {
                let inside = hull((0..48).map(|i| s.on(0.0, 0.97, i as f32 / 48.0 * 2.0 * PI).0).collect());
                let m = self.hat.map_or(self.shirt, |h| h.1);
                a.obj(&inside, &Mat { light: m.dark, base: m.deep, ..m }.round(20.0), self.line * 0.8);
            }
        });
    }
    fn hat_itself(&self, a: &mut Art, s: &Seat, loose: &Loose, below: bool) {
        let Some((kind, cloth)) = self.hat else { return };
        let w = self.line / self.head;
        let m = cloth.round(44.0).seed(31);
        let still = |_: f32| p(0.0, 0.0);
        // a line on the hat at one angle of the head, where one can see it
        let rib = |a: &mut Art, an: f32, way: &[P], width: f32, c: C| {
            let (pts, on) = before(&way.iter().map(|q| s.on(q[0], q[1], an)).collect::<Vec<_>>(), 6.0);
            // every line has its own hand, whether the others are seen or not
            a.own(909_100 + (an * 40.0) as i32, |a| {
                if pts.len() > 1 {
                    a.pen(&line(&pts), width * smooth(0.0, 24.0, on), c);
                }
            });
        };
        let strip = |a: &mut Art, lo: P, hi: P, m: &Mat, width: f32| {
            let b = s.band(lo, hi);
            a.contour(&b, m, width * 1.9);
            a.paint(&b, m);
            b
        };
        // a flat ring around the head
        let brim = |a: &mut Art, out: f32, curl: f32| {
            let v = |drop: f32| {
                hull(
                    (0..64)
                        .map(|i| {
                            let an = i as f32 / 64.0 * 2.0 * PI;
                            s.on(curl * an.sin().powi(2) - drop, out, an).0
                        })
                        .collect(),
                )
            };
            let (under, top) = (v(9.0), v(0.0));
            a.contour(&under, &m, w * 1.9);
            a.contour(&top, &m, w * 1.9);
            a.paint(&under, &Mat { light: m.dark, base: m.dark, dark: m.deep, ..m }.round(6.0));
            a.paint(&top, &m.round(14.0));
        };
        let body = |a: &mut Art, r: &[P], m: &Mat| {
            let o = s.pile(r, still);
            a.contour(&o, m, w * 1.9);
            a.paint(&o, m);
            o
        };
        match kind {
            Hat::Beanie => {
                let r = rings(&[p(0.0, 1.0), p(34.0, 1.05), p(66.0, 0.97), p(94.0, 0.72), p(110.0, 0.36), p(115.0, 0.0)]);
                body(a, &r, &m);
                for i in 0..18 {
                    rib(a, i as f32 / 18.0 * 2.0 * PI, &r, w * 0.55, m.dark);
                }
                strip(a, p(-9.0, 1.05), p(27.0, 1.09), &m.round(13.0).seed(3), w);
                for i in 0..26 {
                    rib(a, (i as f32 + 0.5) / 26.0 * 2.0 * PI, &[p(-5.0, 1.06), p(9.0, 1.08), p(23.0, 1.09)], w * 0.6, m.deep);
                }
            }
            Hat::Cap => {
                let r = rings(&[p(0.0, 1.0), p(38.0, 1.02), p(68.0, 0.9), p(92.0, 0.62), p(102.0, 0.3), p(105.0, 0.0)]);
                let peak = |a: &mut Art| {
                    let edge = |an: f32, out: f32| {
                        let k = (an / 1.12 * PI / 2.0).cos().max(0.0).powf(0.62);
                        let far = s.r + 92.0 * k * out;
                        s.put(far * an.sin(), s.y + 5.0 + 17.0 * k * out * out, far * an.cos()).0
                    };
                    let an = |i: i32| (i as f32 / 12.0 - 1.0) * 1.12;
                    let mut pts: Vec<P> = (0..=24).map(|i| edge(an(i), 0.0)).collect();
                    pts.extend((0..=24).rev().map(|i| edge(an(i), 1.0)));
                    let o = Shape { pts, closed: true };
                    a.contour(&o, &m, w * 1.9);
                    a.paint(&o, &m.round(12.0).seed(4));
                    a.clip(&o, |a| {
                        let stitch: Vec<P> = (2..=22).map(|i| edge(an(i), 0.8)).collect();
                        a.pen(&line(&stitch), w * 0.5, m.deep);
                    });
                };
                peak(a);
                body(a, &r, &m);
                for i in 0..6 {
                    rib(a, i as f32 / 6.0 * 2.0 * PI, &r, w * 0.6, m.deep);
                }
                a.obj(&oval(s.on(105.0, 0.0, 0.0).0, 9.0, 6.0), &m.round(5.0), w * 0.7);
            }
            Hat::Brim => {
                if !below {
                    brim(a, 1.66, 13.0);
                }
                let r = [p(0.0, 1.0), p(30.0, 0.99), p(62.0, 0.95), p(84.0, 0.86), p(95.0, 0.7), p(97.0, 0.45)];
                let o = body(a, &r, &m);
                // the dent on top
                let q = s.on(90.0, 0.0, 0.0).0;
                a.clip(&o, |a| a.soft(&oval(p(q[0], q[1] - 4.0), 50.0, 9.0), m.deep, 0.5, 5.0));
                strip(a, p(1.0, 1.01), p(25.0, 1.005), &self.shirt.round(8.0).seed(2), w * 0.8);
                if below {
                    brim(a, 1.66, 13.0);
                }
            }
            Hat::Cone => {
                if !below {
                    brim(a, 1.56, 8.0);
                }
                let r = rings(&[p(0.0, 1.0), p(46.0, 0.79), p(104.0, 0.54), p(164.0, 0.32), p(214.0, 0.14), p(246.0, 0.03)]);
                // the tip is soft: it hangs back and swings
                let side = lerp(1.0, -1.0, smooth(-0.05, 0.6, s.yaw.sin()));
                let off = |h: f32| {
                    let u = (h / 246.0).powi(2);
                    p((side * 46.0 + loose.hair[0] * 0.6) * u, (22.0 + loose.hair[1] * 0.3) * u)
                };
                let o = s.pile(&r, off);
                a.contour(&o, &m, w * 1.9);
                a.paint(&o, &m);
                a.clip(&o, |a| {
                    for (h, k, x) in [(74.0, 0.66, -0.5f32), (128.0, 0.44, 0.55), (176.0, 0.27, -0.6)] {
                        let c = off(h);
                        let e = |x: f32, up: f32| {
                            let q = s.on(h + up, k, x * PI / 2.0 - s.yaw).0;
                            p(q[0] + c[0], q[1] + c[1])
                        };
                        let l = line(&[e(x.signum(), 9.0), e(x, -3.0), e(-0.15 * x.signum(), 4.0)]);
                        a.brush(&l, &Brush::of(m.deep, 12.0).a(0.6).dry(0.1).taper(0.05, 0.8));
                    }
                });
                strip(a, p(1.0, 1.01), p(25.0, 0.895), &self.shirt.round(8.0).seed(2), w * 0.8);
                let (q, z) = s.on(13.0, 0.97, 0.0);
                let on = smooth(4.0, 44.0, z);
                if on > 0.0 {
                    let k = z / s.r;
                    let clasp = board(q[0] - 17.0 * k, q[1] - 14.0 * on, 34.0 * k, 28.0 * on, 0.5, 2);
                    a.obj(&clasp, &Mat::new("#e8bc54").gloss(0.7).round(5.0), w * 0.8 * on);
                }
                if below {
                    brim(a, 1.56, 8.0);
                }
            }
            Hat::Floppy => {
                let r = rings(&[p(0.0, 1.0), p(38.0, 0.98), p(72.0, 0.82), p(98.0, 0.6), p(112.0, 0.36), p(116.0, 0.0)]);
                let side = lerp(1.0, -1.0, smooth(0.0, 0.65, s.yaw.sin()));
                let top = s.on(84.0, 0.1, 0.0).0;
                let e = loose.hair;
                // on its way from one side to the other it goes over the top, not over the face
                let over = |up: f32, down: f32| lerp(up, down, side * side);
                let tail = line(&[
                    top,
                    p(top[0] + side * 62.0 + e[0] * 0.2, top[1] - 26.0 + e[1] * 0.2),
                    p(top[0] + side * 124.0 + e[0] * 0.7, top[1] + over(-58.0, 20.0) + e[1] * 0.5),
                    p(top[0] + side * 146.0 + e[0] * 1.2, top[1] + over(-84.0, 96.0) + e[1] * 0.8),
                ]);
                let long = limb(&tail, |u| lerp(118.0, 30.0, u.powf(0.7)), 0.6, 0.4);
                let o = s.pile(&r, still);
                a.contour(&long, &m, w * 1.9);
                a.contour(&o, &m, w * 1.9);
                a.form(&[&o, &long], &m, None);
                a.form(&[&long, &o], &m, None);
                a.clip(&long, |a| {
                    for u in [0.42, 0.62] {
                        let (q, d) = (tail.at(u), tail.at(u + 0.04));
                        let n = p(-(d[1] - q[1]), d[0] - q[0]);
                        let l = dist(q, d).max(1e-3);
                        let g = |k: f32| p(q[0] + n[0] / l * k, q[1] + n[1] / l * k);
                        a.brush(&line(&[g(-44.0), g(-20.0), g(6.0)]), &Brush::of(m.deep, 11.0).a(0.6).dry(0.1).taper(0.05, 0.8));
                    }
                });
                let fur = self.shirt.rough(0.6).round(14.0);
                a.obj(&oval(tail.at(1.0), 27.0, 26.0), &fur.seed(7), w);
                strip(a, p(-13.0, 1.07), p(24.0, 1.09), &fur, w);
            }
            Hat::Helmet => {
                let r = rings(&[p(0.0, 1.0), p(40.0, 1.0), p(76.0, 0.86), p(100.0, 0.56), p(108.0, 0.28), p(110.0, 0.0)]);
                let hard = Mat { gloss: m.gloss.max(0.5), ..m };
                let disc = |drop: f32| {
                    hull(
                        (0..64)
                            .map(|i| {
                                let an = i as f32 / 64.0 * 2.0 * PI;
                                s.on(-drop, 1.12 + 0.3 * an.cos().max(0.0).powi(2), an).0
                            })
                            .collect(),
                    )
                };
                let (under, top) = (disc(9.0), disc(0.0));
                a.contour(&under, &m, w * 1.9);
                a.contour(&top, &m, w * 1.9);
                a.paint(&under, &Mat { light: m.dark, base: m.dark, dark: m.deep, ..m }.round(6.0));
                a.paint(&top, &hard.round(10.0));
                let o = body(a, &r, &hard);
                // ridges from the forehead over the top
                a.clip(&o, |a| {
                    for x in [-34.0f32, 0.0, 34.0] {
                        let ridge: Vec<(P, f32)> = (0..=20)
                            .map(|i| {
                                let q = r[(i as usize * 14 / 20).min(14)];
                                let far = ((s.r * q[1]).powi(2) - x * x).max(0.0).sqrt();
                                s.put(x, s.y - q[0] - 3.0, far)
                            })
                            .collect();
                        let (run, on) = before(&ridge, -4.0);
                        if run.len() > 2 {
                            let k = smooth(0.0, 30.0, on);
                            let l = line(&run);
                            a.brush(&l.mv(4.0, 0.0), &Brush::of(m.dark, 13.0).a(0.7 * k).dry(0.05).taper(0.02, 0.98));
                            a.brush(&l, &Brush::of(m.light, 9.0).a(0.8 * k).dry(0.05).taper(0.02, 0.98));
                        }
                    }
                });
            }
            Hat::Crown => {
                let gold = Mat { gloss: m.gloss.max(0.6), ..m }.round(12.0);
                let n = 8.0;
                let tooth = |an: f32| {
                    let v = (an / (2.0 * PI) * n).rem_euclid(1.0);
                    (1.0 - (v - 0.5).abs() * 2.0).powf(1.15)
                };
                let mut pts = s.arc(-6.0, 1.0);
                pts.extend((0..=96).rev().map(|i| {
                    let an = (i as f32 / 96.0 - 0.5) * PI - s.yaw;
                    s.on(26.0 + 46.0 * tooth(an), 1.0 + 0.1 * tooth(an), an).0
                }));
                let o = Shape { pts, closed: true };
                a.contour(&o, &gold, w * 1.9);
                a.paint(&o, &gold);
                a.clip(&o, |a| {
                    a.pen(&line(&s.arc(3.0, 1.0)), w * 0.6, m.deep);
                    a.pen(&line(&s.arc(20.0, 1.0)), w * 0.6, m.deep);
                });
                for i in 0..8 {
                    let an = (i as f32 + 0.5) / n * 2.0 * PI;
                    let (q, z) = s.on(77.0, 1.11, an);
                    let on = smooth(-18.0, 14.0, z);
                    a.lines = 909_200 + 4 * i;
                    a.fade_part(a.part_of(oval(q, 14.0, 14.0).bounds(), w), on, |a| a.obj(&oval(q, 9.0, 9.0), &gold.round(7.0), w * 0.8));
                    let (q, z) = s.on(11.0, 1.0, an);
                    let on = smooth(4.0, 40.0, z);
                    a.lines = 909_202 + 4 * i;
                    if on > 0.0 {
                        let c = if i % 2 == 0 { "#d8384c" } else { "#3c7cc8" };
                        a.obj(&oval(q, 9.0 * (z / s.r).sqrt(), 9.0 * on), &Mat::new(c).gloss(0.8).round(6.0), w * 0.6 * on);
                    }
                }
            }
            Hat::Toque => {
                let puff = [p(40.0, 1.0), p(62.0, 1.24), p(92.0, 1.36), p(122.0, 1.28), p(142.0, 0.94), p(150.0, 0.5)];
                let o = body(a, &puff, &m);
                a.clip(&o, |a| {
                    for i in 0..15 {
                        let an = (i as f32 + 0.4 * hash(i, 3, 9)) / 15.0 * 2.0 * PI;
                        let far = 74.0 + 50.0 * hash(i, 4, 9);
                        rib(a, an, &[p(38.0, 0.99), p(56.0, 1.2), p(far, 1.34)], w * 0.7, m.dark);
                    }
                });
                strip(a, p(-3.0, 1.0), p(48.0, 1.01), &m.round(16.0).seed(6), w);
            }
            Hat::Helm => {
                let steel = Mat { gloss: m.gloss.max(0.8), ..m };
                let r = rings(&[p(0.0, 1.0), p(38.0, 1.01), p(72.0, 0.88), p(100.0, 0.6), p(118.0, 0.28), p(126.0, 0.0)]);
                let o = body(a, &r, &steel);
                a.clip(&o, |a| {
                    for i in 0..4 {
                        rib(a, (i as f32 + 0.5) / 4.0 * 2.0 * PI, &r, w * 0.8, m.deep);
                    }
                });
                let rim = self.shirt.round(9.0).seed(8);
                strip(a, p(-8.0, 1.02), p(18.0, 1.05), &rim, w);
                for i in 0..12 {
                    let (q, z) = s.on(5.0, 1.05, (i as f32 + 0.5) / 12.0 * 2.0 * PI);
                    let on = smooth(8.0, 50.0, z);
                    if on > 0.0 {
                        a.tone(&oval(q, 4.6 * on, 4.6), m.light, on);
                    }
                }
                // the guard goes down before the nose; from the side it is a thin bar
                let at = |x: f32, down: f32, out: f32| s.put(x, s.y + down, s.r * 1.05 + out);
                let on = smooth(-20.0, 20.0, at(0.0, 20.0, 0.0).1);
                if on > 0.0 {
                    let pts = [(-13.0, 0.0, 4.0), (13.0, 0.0, 4.0), (13.0, 0.0, -8.0), (-13.0, 0.0, -8.0), (-11.0, 62.0, 12.0), (11.0, 62.0, 12.0), (11.0, 62.0, 0.0), (-11.0, 62.0, 0.0), (0.0, 72.0, 8.0)];
                    let guard = hull(pts.map(|q| at(q.0, q.1, q.2).0).to_vec());
                    a.fade_part(a.part_of(guard.bounds(), w * 2.0), on, |a| a.obj(&guard, &steel.round(8.0).seed(9), w));
                }
            }
        }
    }
}

/// The part of a line that lies nearer to us than `deep`, ended exactly where it goes behind, and how near its nearest point comes.
fn before(way: &[(P, f32)], deep: f32) -> (Vec<P>, f32) {
    let mut out = vec![];
    for (i, (q, z)) in way.iter().enumerate() {
        let last = i.checked_sub(1).map(|i| way[i]);
        if let Some((e, y)) = last.filter(|l| (l.1 > deep) != (*z > deep)) {
            out.push(mix2(e, *q, (deep - y) / (z - y)));
        }
        if *z > deep {
            out.push(*q);
        }
    }
    (out, way.iter().map(|q| q.1 - deep).fold(0.0, f32::max))
}
