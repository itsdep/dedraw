//! Animals on four legs. They have the head, the fur, the ears and the tail of a [`Beast`], and a body of their own: they stand, walk,
//! trot, gallop, sit, lie and jump. `Pose` is for those who go upright, [`Paws`] for these.
use super::*;

/// How an animal on four legs holds itself. Units are those of the figure, as for people: the back of a usual one is about 380 above the ground.
#[derive(Clone, Copy, Debug)]
pub struct Paws {
    /// on the ground, below the middle of the body
    pub at: P,
    pub size: f32,
    /// PI/2 goes to the right, -PI/2 to the left, 0 comes to us, PI goes away
    pub yaw: f32,
    /// where the feet are, away from their place under shoulder and hip: ahead, up. Right fore, left fore, right hind, left hind
    pub feet: [P; 4],
    /// where the chest is and where the hips are, away from their usual place: ahead, up
    pub spine: [P; 2],
    /// 0 straight, 1 a cat's hunch, -1 hollow
    pub arch: f32,
    /// 0 the head low at the ground, 0.6 usual, 1 held high
    pub neck: f32,
    /// turn (from the body, plus is towards its left), nod (plus is down), tilt
    pub head: [f32; 3],
    pub face: Face,
    /// 0 hangs down, 1 stands up
    pub tail: f32,
    /// how much it wags, 0 to 1
    pub wag: f32,
    pub wind: P,
}
impl Paws {
    pub fn stand(at: P, size: f32, yaw: f32) -> Paws {
        Paws {
            at,
            size,
            yaw,
            feet: [[8.0, 0.0], [-10.0, 0.0], [-12.0, 0.0], [10.0, 0.0]],
            spine: [[0.0; 2]; 2],
            arch: 0.0,
            neck: 0.6,
            head: [0.0; 3],
            face: Face::CALM,
            tail: 0.6,
            wag: 0.15,
            wind: [0.0; 2],
        }
    }
    /// Sits on its hind legs, straight in front.
    pub fn sit(at: P, size: f32, yaw: f32) -> Paws {
        Paws {
            feet: [[-6.0, 0.0], [-16.0, 0.0], [118.0, 0.0], [130.0, 0.0]],
            spine: [[-26.0, 40.0], [66.0, -176.0]],
            neck: 0.86,
            tail: 0.12,
            ..Paws::stand(at, size, yaw)
        }
    }
    /// Lies on its belly, the paws ahead, like a sphinx.
    pub fn lie(at: P, size: f32, yaw: f32) -> Paws {
        Paws {
            feet: [[150.0, 0.0], [136.0, 0.0], [92.0, 0.0], [106.0, 0.0]],
            spine: [[0.0, -186.0], [18.0, -196.0]],
            neck: 0.72,
            tail: 0.04,
            ..Paws::stand(at, size, yaw)
        }
    }
    /// Goes at a walk. `way` is the distance it has gone, in units: `(x - x0) / (size * yaw.sin() * who.tall)`. So its feet stay where they are.
    pub fn walk(at: P, size: f32, yaw: f32, way: f32) -> Paws {
        Paws::gait(at, size, yaw, way / Paws::WALK, [0.25, 0.75, 0.0, 0.5], 0.64, 46.0, 7.0)
    }
    /// The quick step of a dog that has something to do: two legs across at a time.
    pub fn trot(at: P, size: f32, yaw: f32, way: f32) -> Paws {
        let mut q = Paws::gait(at, size, yaw, way / Paws::TROT, [0.0, 0.5, 0.5, 0.0], 0.46, 70.0, 16.0);
        (q.neck, q.tail) = (0.75, 0.8);
        q
    }
    /// Flat out: it stretches, flies, pulls all four together and flies again.
    pub fn gallop(at: P, size: f32, yaw: f32, way: f32) -> Paws {
        let u = way / Paws::GALLOP;
        let mut q = Paws::gait(at, size, yaw, u, [0.42, 0.54, 0.0, 0.1], 0.27, 96.0, 0.0);
        let turn = |k: f32| ((u - k) * 2.0 * PI).cos();
        // the back swings: hips under it and up when the hind feet reach ahead, stretched when they have pushed off
        let (hop, pull) = (turn(0.42), turn(0.92));
        q.spine = [[-14.0 * pull, 22.0 + 26.0 * hop], [22.0 * pull, 22.0 - 30.0 * hop]];
        q.arch = 0.5 * pull;
        q.head[1] = -0.12 * hop;
        (q.neck, q.tail, q.wag) = (0.45, 0.55, 0.0);
        q
    }
    const WALK: f32 = 290.0 / 0.64;
    const TROT: f32 = 330.0 / 0.46;
    const GALLOP: f32 = 420.0 / 0.27;
    /// `u` in turns of the legs. A foot stands for the share `stance` of a turn and goes back under the body, then it swings ahead `lift` high.
    fn gait(at: P, size: f32, yaw: f32, u: f32, when: [f32; 4], stance: f32, lift: f32, bounce: f32) -> Paws {
        let turn = if stance > 0.6 { Paws::WALK } else if stance > 0.4 { Paws::TROT } else { Paws::GALLOP };
        let half = turn * stance / 2.0;
        let mut q = Paws::stand(at, size, yaw);
        for i in 0..4 {
            let k = (u - when[i]).rem_euclid(1.0);
            q.feet[i] = if k < stance {
                p(half - turn * k, 0.0)
            } else {
                let s = (k - stance) / (1.0 - stance);
                // it leaves the ground as fast as it stood back, and comes down as fast
                let v = -turn * (1.0 - stance);
                let (h1, h2) = (2.0 * s.powi(3) - 3.0 * s * s + 1.0, -2.0 * s.powi(3) + 3.0 * s * s);
                let (g1, g2) = (s.powi(3) - 2.0 * s * s + s, s.powi(3) - s * s);
                p(-half * h1 + half * h2 + v * (g1 + g2), lift * (s * PI).sin().powf(1.3))
            };
        }
        let beat = (u * 4.0 * PI).cos();
        q.spine = [p(0.0, bounce * beat), p(0.0, -bounce * beat * if stance > 0.6 { 1.0 } else { -1.0 })];
        q.head[1] = 0.05 * (u * 4.0 * PI + 0.6).sin();
        q
    }
    /// Between two poses.
    pub fn to(&self, o: &Paws, u: f32) -> Paws {
        let m = |a: f32, b: f32| lerp(a, b, u);
        Paws {
            at: mix2(self.at, o.at, u),
            size: m(self.size, o.size),
            yaw: self.yaw + wrapped(o.yaw - self.yaw) * u,
            feet: std::array::from_fn(|i| mix2(self.feet[i], o.feet[i], u)),
            spine: std::array::from_fn(|i| mix2(self.spine[i], o.spine[i], u)),
            arch: m(self.arch, o.arch),
            neck: m(self.neck, o.neck),
            head: std::array::from_fn(|i| m(self.head[i], o.head[i])),
            face: self.face.to(&o.face, u),
            tail: m(self.tail, o.tail),
            wag: m(self.wag, o.wag),
            wind: mix2(self.wind, o.wind, u),
        }
    }
    /// Breath and small movements, so that nobody stands like a toy. `who` is any number, another one for each animal.
    pub fn alive(mut self, t: f32, who: f32) -> Paws {
        let b = (t * 2.3 + who * 2.0).sin();
        self.spine[0][1] += 2.2 * b;
        self.head[0] += 0.05 * (t * 0.7 + who * 3.0).sin();
        self.head[1] += 0.022 * (t * 2.3 + who * 2.0 - 1.0).sin();
        self.head[2] += 0.025 * (t * 0.9 + who * 5.0).sin();
        self
    }
}

/// One leg, bones in the picture: from the body to the toes, and how near it is.
struct Leg {
    way: Vec<P>,
    wide: Vec<f32>,
    paw: P,
    depth: f32,
    /// where its place in the row is: 0, 1 fore, 2, 3 hind
    i: usize,
    /// a hind leg folded under it, 0 to 1
    low: f32,
}
/// The body in the picture.
struct Trunk {
    /// chest, middle, hips: place, how near
    line: Vec<(P, f32)>,
    legs: [Leg; 4],
    neck: [(P, f32); 2],
    head: P,
    skull: Skull,
    tilt: f32,
    rump: (V3, f32),
}

impl Person {
    /// Where the feet of an animal on four legs belong and how high its back is: half the length between shoulder and hip, height of both.
    fn frame4(&self) -> (f32, f32) {
        (138.0 * self.trunk, 300.0 * self.tall)
    }
    fn four_bones(&self, q: &Paws) -> Trunk {
        let (half, high) = self.frame4();
        let (sy, cy) = q.yaw.sin_cos();
        // ahead, up, to its left -> the picture, and how near
        let see = |v: V3| (p(v[0] * sy + v[2] * cy, -v[1]), v[0] * cy - v[2] * sy);
        let b = self.build;
        let k = self.tall;
        let chest: V3 = [half + q.spine[0][0], high + 4.0 + q.spine[0][1] * k, 0.0];
        let hips: V3 = [-half + q.spine[1][0], high + 2.0 + q.spine[1][1] * k, 0.0];
        let mid = |u: f32| -> V3 {
            let sag = 4.0 * u * (1.0 - u) * (46.0 * q.arch - 6.0);
            [lerp(chest[0], hips[0], u), lerp(chest[1], hips[1], u) + sag, 0.0]
        };
        let line = (0..=8).map(|i| see(mid(i as f32 / 8.0))).collect();
        let bone = |from: V3, to: V3, a: f32, c: f32, ahead: f32| -> V3 {
            // the joint between two bones in the plane of the leg, on the side `ahead`
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let d = dx.hypot(dy).max(1.0);
            let e = d.min((a + c) * 0.999);
            let x = ((a * a - c * c + e * e) / (2.0 * e)).clamp(-a, a);
            let y = (a * a - x * x).max(0.0).sqrt();
            let (ux, uy) = (dx / d, dy / d);
            let s = (x + (d - e) * 0.5) / 1.0;
            [from[0] + ux * s - uy * y * ahead, from[1] + uy * s + ux * y * ahead, lerp(from[2], to[2], 0.5)]
        };
        let legs = std::array::from_fn(|i| {
            let fore = i < 2;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let out = if fore { 40.0 } else { 44.0 } * b * side;
            let top = if fore { chest } else { hips };
            let foot: V3 = [if fore { half } else { -half } + q.feet[i][0] * k + if fore { 6.0 } else { -6.0 }, q.feet[i][1] * k, out * 1.04];
            // a foot in the air hangs
            let up = smooth(0.0, 40.0, q.feet[i][1]);
            let low = if fore { 0.0 } else { smooth(165.0 * k, 75.0 * k, top[1]) };
            // no joint goes through the ground
            let above = |v: V3, r: f32| -> V3 { [v[0], v[1].max(r + foot[1].min(0.0)), v[2]] };
            let (way, wide): (Vec<V3>, Vec<f32>) = if fore {
                let start: V3 = [top[0] - 4.0, top[1] - 26.0 * b, out];
                let wrist: V3 = [foot[0] - 8.0 - 26.0 * up * k, foot[1] + 44.0 * k + 6.0, foot[2]];
                let elbow = above(bone(start, wrist, 118.0 * k, 126.0 * k, -1.0), 27.0);
                (vec![start, elbow, wrist, [foot[0] - 2.0, foot[1] + 16.0, foot[2]]], vec![104.0 * b, 66.0 * b.sqrt(), 44.0, 42.0])
            } else {
                let start: V3 = [top[0] + 4.0, top[1] - 16.0 * b, out];
                let hock: V3 = [foot[0] - lerp(34.0, 78.0, low) * k - 14.0 * up * k, foot[1] + lerp(92.0, 30.0, low) * k + 10.0 * up * k, foot[2]];
                let knee = bone(start, hock, 128.0 * k, 122.0 * k, 1.0);
                // folded, the knee points ahead and up
                let knee = mix3(knee, [start[0] + 84.0 * k.sqrt(), (start[1] - 6.0).max(52.0), start[2]], low);
                let knee = above(knee, 40.0);
                (vec![start, knee, hock, [foot[0] - 4.0, foot[1] + 16.0, foot[2]]], vec![136.0 * b, 92.0 * b.sqrt(), 42.0, 40.0])
            };
            Leg { way: way.iter().map(|v| see(*v).0).collect(), wide, paw: see(foot).0, depth: see(way[1]).1, i, low }
        });
        // the neck grows out of the chest; its head is ahead of it, and higher the higher it is held
        let r = 110.0 * self.head;
        let up = lerp(-0.75, 1.15, q.neck);
        let long = 96.0 * self.trunk.sqrt() * self.arm + 0.62 * r;
        let root: V3 = [chest[0] + 16.0, chest[1] + 30.0 * b, 0.0];
        let top: V3 = [root[0] + long * up.cos(), root[1] + long * up.sin() + 8.0, 0.0];
        let yaw = q.yaw + q.head[0];
        let turn = Skull { yaw, nod: 0.0 }.turn();
        let (s, c) = (turn * lerp(0.76, 1.0, smooth(1.3, PI, turn.abs()))).sin_cos();
        Trunk {
            line,
            legs,
            neck: [see(root), see(top)],
            head: see(top).0,
            skull: Skull { yaw, nod: q.head[1] * c },
            tilt: q.head[2] - q.head[1] * s,
            rump: (hips, high),
        }
    }
    /// The frame of the head of an animal on four legs, in the scene: middle (0, 0), radius 100. As `on_head` for people.
    pub fn on_head4(&self, q: &Paws) -> Aff {
        let b = self.four_bones(q);
        Aff::at(q.at, 0.0, q.size, q.size).mul(Aff::at(b.head, b.tilt, self.head, self.head))
    }
    /// The middle of its mouth in the scene: for a ball, a stick, a leash it carries.
    pub fn mouth_at4(&self, q: &Paws) -> P {
        let b = self.four_bones(q);
        let sf = self.facing(&b.skull);
        let (m, _) = self.lips(&sf);
        let c = sf.at(0.0, 69.0, 91.0).0;
        self.on_head4(q).go(p(c[0] + m[0], c[1] + m[1]))
    }
    /// Where a collar sits, in the scene: for the end of a leash.
    pub fn collar_at(&self, q: &Paws) -> P {
        let b = self.four_bones(q);
        let c = mix2(b.neck[0].0, b.neck[1].0, 0.42);
        p(q.at[0] + c[0] * q.size, q.at[1] + (c[1] + 40.0 * self.head) * q.size)
    }
    /// The middle of its back, in the scene: for a rider, a bird, a saddle.
    pub fn back_at(&self, q: &Paws) -> P {
        let b = self.four_bones(q);
        p(q.at[0] + b.line[4].0[0] * q.size, q.at[1] + (b.line[4].0[1] - 72.0 * self.build) * q.size)
    }

    /// Paints an animal on four legs at time `t`: `Person::beast(Beast::dog(), "#b88850")`. `act` gives its pose for any time, ears and tail look
    /// back at where they came from. `trunk` is the length of its body, `tall` that of its legs, `build` how fat it is; `scarf` is a collar.
    pub fn draw_four(&self, a: &mut Art, t: f32, act: impl Fn(f32) -> Paws) {
        let shot = a.within();
        let act = |t: f32| act(shot(t));
        let q = act(t);
        let s = q.size;
        let place = |t: f32| {
            let o = act(t);
            let b = self.four_bones(&o);
            [o.at[0] / s + b.head[0], o.at[1] / s + b.head[1], q.yaw + wrapped(o.yaw - q.yaw) + o.head[0], o.at[0] / s, o.at[1] / s]
        };
        let (now, lag, slow) = (place(t), spring(place, t, 2.1, 0.32), spring(place, t, 1.7, 0.45));
        let far = |v: f32, m: f32| m * (v / m).tanh();
        let t = a.life(t);
        let loose = Loose {
            hair: p(far(lag[0] - now[0], 120.0) + q.wind[0], far(lag[1] - now[1], 80.0) + q.wind[1]),
            hair_yaw: far(lag[2] - now[2], 0.7),
            cloth: p(far(slow[3] - now[3], 90.0) + q.wind[0] * 0.6, far(slow[4] - now[4], 60.0) + q.wind[1] * 0.6),
            scarf: [0.0; 2],
        };
        let lines = a.lines;
        a.with(Aff::at(q.at, 0.0, s, s), |a| self.four_body(a, &q, &loose, t));
        a.lines = lines + 1;
    }
    fn four_body(&self, a: &mut Art, q: &Paws, loose: &Loose, t: f32) {
        let Kind::Beast(k) = self.kind else { return };
        let b = self.four_bones(q);
        let w = self.line;
        let fat = self.build;
        let (sy, cy) = q.yaw.sin_cos();
        let fur = self.skin.round(46.0).seed(21);
        let dim = |m: Mat| Mat { light: mixc(m.light, m.base, 0.6), base: mixc(m.base, m.dark, 0.6), dark: mixc(m.dark, m.deep, 0.5), ..m };
        // ---- shapes ----
        // a deep chest, a waist, round hips
        let r = |u: f32| fat * (lerp(88.0, 80.0, u) - 16.0 * smooth(0.25, 0.68, u) * smooth(1.0, 0.74, u));
        let trunk = hull_of(&b, r);
        let head_r = 100.0 * self.head;
        let neck = {
            let (u, v) = (b.neck[0].0, b.neck[1].0);
            tube(&line(&[u, mix2(u, v, 0.5), v]), |x| lerp(148.0 * fat, 1.2 * head_r, smooth(0.0, 0.8, x)))
        };
        // ---- from the back to the front ----
        let tail_first = 1.0 - smooth(0.0, 0.35, -cy);
        let mut order: Vec<&Leg> = b.legs.iter().collect();
        order.sort_by(|x, y| x.depth.total_cmp(&y.depth));
        self.four_tail(a, &k, q, &b, loose, t, 1.0);
        for l in &order {
            // the two on the far side are darker
            let near = smooth(-60.0, 10.0, l.depth);
            let m = mix_mat(&dim(fur), &fur, near);
            self.four_leg(a, &k, l, &m, None);
        }
        // seen from behind the head is beyond the body
        let away = smooth(-0.35, -0.6, cy);
        let head = |a: &mut Art| {
            a.with(Aff::at(b.head, b.tilt, self.head, self.head), |a| {
                let mut pose = Pose::stand([0.0; 2], 1.0, q.yaw);
                pose.face = q.face;
                a.lines = 905_000;
                self.put_headset(a, &b.skull, false);
                self.hair_mass(a, false, &b.skull, loose, t);
                self.coat(a, false, &b.skull, &q.face, loose, t);
                self.head_of(a, &b.skull, &pose, loose, t);
                self.put_hat(a, &b.skull, loose);
                self.put_headset(a, &b.skull, true);
            });
        };
        a.lines = 904_000;
        a.contour(&trunk, &fur, w * 1.9);
        a.contour(&neck, &fur, w * 1.9);
        a.form(&[&trunk, &neck], &fur, None);
        // from behind one sees the hips round before the neck
        let behind = smooth(-0.45, -0.75, cy);
        if behind > 0.0 {
            a.fade(behind, |a| a.outside(&trunk, |a| a.contour(&trunk, &fur, w * 1.9)));
        }
        self.four_marks(a, &k, &b, &trunk, sy, cy);
        for l in &order {
            let on = smooth(-6.0, 26.0, l.depth);
            if on > 0.0 {
                a.fade(on, |a| self.four_leg(a, &k, l, &fur, Some(&trunk)));
            }
        }
        if tail_first < 1.0 {
            self.four_tail(a, &k, q, &b, loose, t, 1.0 - tail_first);
        }
        if let (Some(m), true) = (&self.scarf, away < 1.0) {
            // a collar round the neck
            a.lines = 904_600;
            let (u, v) = (b.neck[0].0, b.neck[1].0);
            let c = mix2(u, v, 0.34);
            let d = p((v[0] - u[0]) / dist(u, v).max(1.0), (v[1] - u[1]) / dist(u, v).max(1.0));
            let half = 0.5 * lerp(148.0 * fat, 1.2 * head_r, smooth(0.0, 0.8, 0.34)) + 3.0;
            let sag = 26.0;
            let at = |x: f32| p(c[0] - d[1] * half * x - d[0] * sag * (1.0 - x * x), c[1] + d[0] * half * x - d[1] * sag * (1.0 - x * x));
            let band = tube(&line(&[at(-1.0), at(-0.5), at(0.0), at(0.5), at(1.0)]), |_| 26.0);
            a.obj(&band, &m.round(9.0), w * 0.9);
        }
        if away <= 0.0 {
            head(a);
        } else {
            // the body with its line stands before the head
            let wide = hull_of(&b, |u| r(u) + w * 0.95);
            a.outside(&wide, head);
            if away < 1.0 {
                a.clip(&wide, |a| a.fade(1.0 - away, head));
            }
        }
    }
    /// One leg with its paw. `on` is the body it grows out of: there it has no line and fades into the fur.
    fn four_leg(&self, a: &mut Art, k: &Beast, l: &Leg, m: &Mat, on: Option<&Shape>) {
        a.lines = 904_100 + 40 * l.i as i32;
        let w = self.line;
        let way = line(&l.way);
        let at = along(&way.pts);
        // where the joints lie on the way
        let joint: Vec<f32> = l.way.iter().map(|q| at[(0..way.pts.len()).min_by(|x, y| dist(way.pts[*x], *q).total_cmp(&dist(way.pts[*y], *q))).unwrap_or(0)]).collect();
        let wide = |u: f32| {
            let i = joint.iter().rposition(|j| u >= *j).unwrap_or(0).min(2);
            lerp(l.wide[i], l.wide[i + 1], smooth(0.0, 1.0, (u - joint[i]) / (joint[i + 1] - joint[i]).max(1e-3)))
        };
        // rounds along the way with skins between them: however sharp it bends, nothing folds over
        let n = 12;
        let bead: Vec<Shape> = (0..=n).map(|i| i as f32 / n as f32).map(|u| oval(way.at(u), wide(u) / 2.0, wide(u) / 2.0)).collect();
        let leg: Vec<Shape> = bead.windows(2).map(|v| hull([v[0].pts.clone(), v[1].pts.clone()].concat())).collect();
        let (sole, r) = (l.paw, 30.0 * self.build.sqrt());
        // the paw stands out ahead
        let c = p(sole[0] + (l.way[3][0] - l.way[2][0]).clamp(-9.0, 9.0), sole[1] - 17.0);
        let paw = blob(&[p(c[0] - r * 1.05, c[1] + 9.0), p(c[0] - r * 0.8, c[1] - 12.0), p(c[0], c[1] - 21.0), p(c[0] + r * 0.85, c[1] - 11.0), p(c[0] + r * 1.05, c[1] + 8.0), p(c[0] + r * 0.7, c[1] + 17.0), p(c[0] - r * 0.7, c[1] + 17.0)]);
        let line_of = |a: &mut Art| {
            let first = a.lines;
            for l in &leg {
                // one thing, one hand
                a.lines = first;
                a.contour(l, m, w * 1.9);
            }
            a.contour(&paw, m, w * 1.9);
        };
        let all: Vec<&Shape> = leg.iter().chain([&paw]).collect();
        match on {
            Some(body) => {
                a.outside(body, |a| {
                    line_of(a);
                    a.form(&all, m, None);
                });
                a.clip(body, |a| a.form(&all, m, Some((l.way[0], mix2(l.way[0], l.way[1], 0.75)))));
                // the edge of the thigh is a crease in the fur, open above
                let c = mixc(m.deep, a.side(&m), 0.5);
                let [x, y] = sides(&way, wide);
                a.clip(body, |a| {
                    a.fade(1.0 - smooth(0.3, 0.7, l.low), |a| {
                        for s in [&x, &y] {
                            a.pen(&s.part(lerp(joint[0], joint[1], 0.62), joint[1] + 0.06), w * 0.7, c);
                        }
                    });
                });
                if l.low > 0.3 {
                    // of a leg that is folded one sees the round of the thigh
                    let (o, r) = (mix2(l.way[0], l.way[1], 0.46), 72.0 * self.build.sqrt());
                    let side = if l.way[1][0] < l.way[0][0] { -1.0 } else { 1.0 };
                    let arc: Vec<P> = (0..=10).map(|i| lerp(-2.0, 1.15, i as f32 / 10.0)).map(|an: f32| p(o[0] + side * r * 1.06 * an.cos(), o[1] + r * 0.92 * an.sin())).collect();
                    a.fade(smooth(0.3, 0.7, l.low), |a| a.pen(&line(&arc), w * 0.85, c));
                }
            }
            None => {
                line_of(a);
                a.form(&all, m, None);
            }
        }
        if !k.paws {
            // a hoof
            let hoof = blob(&[p(c[0] - r * 0.7, c[1] - 14.0), p(c[0] + r * 0.7, c[1] - 14.0), p(c[0] + r * 1.05, c[1] + 17.0), p(c[0], c[1] + 19.0), p(c[0] - r * 1.05, c[1] + 17.0)]);
            a.obj(&hoof, &self.shoes.round(10.0), w * 0.8);
            return;
        }
        // socks
        a.clip(&paw, |a| a.form(&[&paw], &k.pale.round(14.0), Some((p(c[0], c[1] - 24.0), p(c[0], c[1] - 6.0)))));
        for x in [-0.34f32, 0.3] {
            a.pen(&line(&[p(c[0] + r * x, c[1] + 2.0), p(c[0] + r * x * 1.08, c[1] + 15.0)]), w * 0.6, mixc(m.deep, a.side(&m), 0.5));
        }
    }
    /// Light belly and chest, stripes over the back.
    fn four_marks(&self, a: &mut Art, k: &Beast, b: &Trunk, trunk: &Shape, sy: f32, cy: f32) {
        a.lines = 904_300;
        let fat = self.build;
        let side = sy.abs();
        a.clip(trunk, |a| {
            // the belly from the side, the chest from the front
            let low: Vec<P> = b.line.iter().map(|v| p(v.0[0], v.0[1] + 74.0 * fat)).collect();
            if side > 0.2 && cy > -0.7 {
                a.fade(smooth(0.2, 0.6, side) * smooth(-0.7, -0.4, cy), |a| a.form(&[&tube(&line(&low).part(0.0, lerp(1.0, 0.56, b.legs[2].low)), |_| 58.0 * fat)], &k.pale.round(24.0), None));
            }
            // between the legs it is dark
            a.soft(&tube(&line(&b.line.iter().map(|v| p(v.0[0], v.0[1] + 92.0 * fat)).collect::<Vec<_>>()), |_| 34.0), self.skin.deep, 0.45, 12.0);
        });
        if cy > 0.02 {
            // it goes round the chest with the body
            let (c, h) = (b.line[0].0, 48.0 * fat * cy.powf(0.7));
            let c = p(c[0] + sy * 72.0 * fat, c[1]);
            let bib = blob(&[p(c[0] - h, c[1] - 56.0 * fat * cy), p(c[0] + h, c[1] - 56.0 * fat * cy), p(c[0] + h * 0.9, c[1] + 24.0 * fat), p(c[0], c[1] + 66.0 * fat), p(c[0] - h * 0.9, c[1] + 24.0 * fat)]);
            a.clip(trunk, |a| a.fade(smooth(0.02, 0.2, cy), |a| a.form(&[&bib], &k.pale.round(30.0), None)));
        }
        if let Some(c) = k.stripes {
            a.fade(smooth(0.12, 0.4, side), |a| a.clip(trunk, |a| {
                let l = line(&b.line.iter().map(|v| v.0).collect::<Vec<_>>());
                for i in 0..7 {
                    let u = 0.12 + 0.13 * i as f32;
                    let (q, d) = (l.at(u), l.at((u + 0.03).min(1.0)));
                    let z = dist(q, d).max(1e-3);
                    let n = p((d[1] - q[1]) / z, -(d[0] - q[0]) / z);
                    let n = if n[1] > 0.0 { p(-n[0], -n[1]) } else { n };
                    let h = 90.0 * fat;
                    let long = if i % 2 == 0 { 0.2 } else { -0.05 };
                    let (s, e) = (p(q[0] + n[0] * h, q[1] + n[1] * h), p(q[0] - n[0] * h * long + 8.0 * sy, q[1] - n[1] * h * long));
                    a.brush(&line(&[s, p((s[0] + e[0]) / 2.0 - 7.0 * sy, (s[1] + e[1]) / 2.0), e]), &Brush::of(c, 21.0).dry(0.1).taper(0.0, 0.9).seed(i));
                }
            }));
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn four_tail(&self, a: &mut Art, k: &Beast, q: &Paws, b: &Trunk, loose: &Loose, t: f32, on: f32) {
        a.lines = 908_000;
        let w = self.line;
        let fat = self.build;
        let (sy, cy) = q.yaw.sin_cos();
        let (hips, _) = b.rump;
        let see = |v: V3| p(v[0] * sy + v[2] * cy, -v[1]);
        let m = self.skin.round(18.0);
        let lag = p(loose.cloth[0] * 1.2, loose.cloth[1] * 0.8);
        let root: V3 = [hips[0] - 58.0 * fat, hips[1] + 34.0 * fat, 0.0];
        // it swings to its left and right; from the side one sees that as a tail that gets shorter and longer
        let (long, curl) = match k.tail {
            Tail::None => return,
            Tail::Ball => {
                let c = see([root[0] - 8.0, root[1] + 4.0, 0.0]);
                a.fade(on, |a| a.obj(&oval(c, 34.0, 32.0), &k.pale.round(20.0), w));
                return;
            }
            Tail::Thin => (300.0, 1.5),
            Tail::Bushy => (270.0, 0.7),
            Tail::Up => (170.0, 0.9),
        };
        let beat = t * if q.wag > 0.0 { 15.0 } else { 2.0 };
        let mut at = root;
        let mut pts = vec![see([root[0] + 34.0, root[1] - 10.0, 0.0]), see(root)];
        const N: usize = 8;
        for i in 1..=N {
            let u = i as f32 / N as f32;
            // the angle above the line of the back: it rises from its root and bends at the end
            let up = lerp(-1.25, 0.95, q.tail) + curl * (u - 0.35) * lerp(0.9, 0.7, q.tail) + 0.12 * (t * 1.7 - u * 2.0).sin();
            let out = q.wag * 1.0 * (beat - u * 1.6).sin() + 0.12 * (t * 1.1 - u).sin();
            // near the ground it lies down on it
            let up = up.max(-((at[1] - 13.0) / 80.0).clamp(0.0, 1.0).asin());
            let step = long * self.trunk.sqrt() / N as f32;
            at = [at[0] - step * up.cos() * out.cos(), at[1] + step * up.sin(), at[2] + step * up.cos().abs().max(0.45) * out.sin()];
            let s = see(at);
            pts.push(p(s[0] + lag[0] * u * u, s[1] + lag[1] * u * u));
        }
        let l = line(&pts);
        a.fade(on, |a| match k.tail {
            Tail::Bushy => {
                let s = limb(&l, |u| 26.0 + 74.0 * (smooth(0.05, 0.65, u) - smooth(0.7, 1.0, u) * 0.85), 1.0, 1.0);
                a.obj(&s, &m, w);
                a.clip(&s, |a| a.form(&[&s], &k.pale.round(18.0), Some((l.at(0.66), l.at(0.8)))));
            }
            _ => {
                let thick = if k.tail == Tail::Thin { 30.0 } else { 40.0 };
                let s = limb(&l, |u| thick * lerp(1.0, 0.62, u), 1.0, 1.0);
                a.obj(&s, &m, w);
                if let Some(c) = k.stripes {
                    a.clip(&s, |a| {
                        for i in 2..7 {
                            let u = i as f32 / 7.0;
                            let (q, d) = (l.at(u), l.at(u + 0.03));
                            let z = dist(q, d).max(1e-3);
                            let n = p(-(d[1] - q[1]) / z * 20.0, (d[0] - q[0]) / z * 20.0);
                            a.pen(&line(&[p(q[0] - n[0], q[1] - n[1]), q, p(q[0] + n[0], q[1] + n[1])]), 13.0, c);
                        }
                    });
                }
            }
        });
    }
}
/// The body with the half width `r`.
fn hull_of(b: &Trunk, r: impl Fn(f32) -> f32) -> Shape {
    // seen from the side a sausage, seen from the front a round
    if dist(b.line[0].0, b.line[8].0) > 60.0 {
        limb(&line(&b.line.iter().map(|v| v.0).collect::<Vec<_>>()), |u| 2.0 * r(u), 1.0, 1.0)
    } else {
        hull(b.line.iter().enumerate().flat_map(|(i, v)| oval(v.0, r(i as f32 / 8.0), r(i as f32 / 8.0)).pts).collect())
    }
}
fn mix3(a: V3, b: V3, u: f32) -> V3 {
    std::array::from_fn(|z| lerp(a[z], b[z], u))
}
fn mix_mat(a: &Mat, b: &Mat, u: f32) -> Mat {
    Mat { light: mixc(a.light, b.light, u), base: mixc(a.base, b.base, u), dark: mixc(a.dark, b.dark, u), deep: mixc(a.deep, b.deep, u), ..*b }
}
