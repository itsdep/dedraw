//! Places on the round of the trunk: for an apron, a bib, a badge, a tie, a stripe of your own.
use super::*;

/// Half of what one sees of an ellipse that is turned by `y`.
pub(super) fn half(y: f32, wide: f32, deep: f32) -> f32 {
    ((wide * y.cos()).powi(2) + (deep * y.sin()).powi(2)).sqrt()
}
/// The trunk at one height: its middle in the scene, which way is up there, half the width, half the depth, its turn.
struct Slice {
    mid: P,
    up: P,
    wide: f32,
    deep: f32,
    yaw: f32,
}
impl Slice {
    /// How far to the right of the middle the angle lies, and how much it faces us.
    fn at(&self, an: f32) -> (f32, f32) {
        let ((s, c), (sy, cy)) = (an.sin_cos(), self.yaw.sin_cos());
        let (x, z) = (c / self.deep.max(1e-3), s / self.wide.max(1e-3));
        (self.wide * s * cy + self.deep * c * sy, (x * cy - z * sy) / x.hypot(z).max(1e-9))
    }
    fn go(&self, x: f32) -> P {
        p(self.mid[0] - self.up[1] * x, self.mid[1] + self.up[0] * x)
    }
    /// The angle that faces us, and how far from it we still see to either side.
    fn sight(&self) -> (f32, f32, f32) {
        let (s, c) = self.yaw.sin_cos();
        let to = (-self.wide * s).atan2(self.deep * c);
        let rim = wrapped((self.wide * c).atan2(self.deep * s) - to).rem_euclid(PI);
        (to, rim - PI, rim)
    }
}
impl Person {
    /// Share of the way from the hem to the neck, half the width, half the depth, how far in front of the spine:
    /// seat and shoulder blades behind it, chest before it.
    pub(super) fn rings(&self) -> &'static [(f32, f32, f32, f32)] {
        match self.wear {
            Wear::Coat => &[
                (0.0, 116.0, 102.0, -6.0),
                (0.2, 103.0, 86.0, -7.0),
                (0.42, 88.0, 69.0, -5.0),
                (0.6, 82.0, 60.0, 3.0),
                (0.78, 88.0, 62.0, 9.0),
                (0.87, 90.0, 58.0, 5.0),
                (0.938, 88.0, 51.0, -3.0),
                (0.968, 66.0, 43.0, -6.0),
                (1.0, 40.0, 33.0, -4.0),
            ],
            // ends at the belt, there the skirt begins
            Wear::Dress | Wear::Robe => &[
                (0.0, 70.0, 55.0, 0.0),
                (0.2, 73.0, 55.0, 4.0),
                (0.55, 82.0, 60.0, 9.0),
                (0.74, 85.0, 57.0, 6.0),
                (0.88, 85.0, 49.0, -3.0),
                (0.935, 62.0, 41.0, -6.0),
                (1.0, 35.0, 31.0, -4.0),
            ],
            Wear::Jacket => &[
                (0.0, 80.0, 64.0, -6.0),
                (0.045, 83.0, 67.0, -7.0),
                (0.11, 93.0, 75.0, -8.0),
                (0.28, 93.0, 73.0, -4.0),
                (0.5, 89.0, 67.0, 3.0),
                (0.7, 91.0, 66.0, 8.0),
                (0.82, 91.0, 60.0, 6.0),
                (0.914, 88.0, 52.0, -2.0),
                (0.955, 67.0, 46.0, -5.0),
                (1.0, 44.0, 38.0, -4.0),
            ],
            Wear::Tee | Wear::Tank | Wear::Shell => &[
                (0.0, 83.0, 66.0, -6.0),
                (0.12, 81.0, 64.0, -7.0),
                (0.42, 75.0, 54.0, 2.0),
                (0.68, 83.0, 60.0, 9.0),
                (0.82, 85.0, 56.0, 5.0),
                (0.914, 85.0, 49.0, -3.0),
                (0.955, 62.0, 41.0, -6.0),
                (1.0, 35.0, 31.0, -4.0),
            ],
            _ => &[
                (0.0, 73.0, 58.0, -6.0),
                (0.055, 75.0, 60.0, -7.0),
                (0.09, 84.0, 67.0, -8.0),
                (0.17, 88.0, 70.0, -7.0),
                (0.43, 79.0, 59.0, 1.0),
                (0.68, 85.0, 63.0, 8.0),
                (0.82, 87.0, 58.0, 5.0),
                (0.914, 86.0, 50.0, -3.0),
                (0.955, 63.0, 42.0, -6.0),
                (1.0, 36.0, 32.0, -4.0),
            ],
        }
    }
    /// The line from the hem to the neck, and which share of it a height on the trunk is.
    pub(super) fn spine(&self, b: &Bones) -> (Shape, impl Fn(f32) -> f32) {
        let coat = self.wear == Wear::Coat;
        let low = if coat {
            210.0 * self.tall
        } else if self.gown() {
            -34.0
        } else {
            58.0
        };
        let mut way = vec![p(0.0, low)];
        if coat {
            way.push(p(0.0, 60.0));
        }
        way.extend([p(b.chest[0] * 0.35, b.chest[1] * 0.45), flat2(b.chest), p(b.neck[0], b.neck[1] + 4.0)]);
        // the measures of the rings are for a coat of the usual length: below the hips it is as long as the legs allow
        let (tall, trunk) = (self.tall, self.trunk);
        let fit = move |u: f32| {
            let y = u * 502.0 - 210.0;
            if coat {
                (y * if y < 0.0 { tall } else { 1.0 } + low) / (low + 292.0 * trunk)
            } else {
                u
            }
        };
        (line(&way), fit)
    }
    fn slice(&self, pose: &Pose, up: f32) -> Slice {
        let pose = self.stands(pose);
        let b = pose.bones(self);
        let (spine, fit) = self.spine(&b);
        let u = up.clamp(0.0, 1.0);
        let r = self.rings();
        let i = r.partition_point(|r| r.0 < u).clamp(1, r.len() - 1);
        let (e, f) = (r[i - 1], r[i]);
        let k = (u - e.0) / (f.0 - e.0);
        let yaw = lerp(b.yaw - pose.twist * 0.35, b.yaw + pose.twist, u);
        let v = fit(u);
        let (q, q0, q1) = (spine.at(v), spine.at((v - 0.03).max(0.0)), spine.at((v + 0.03).min(1.0)));
        let l = dist(q0, q1).max(1e-3);
        let d = p((q1[0] - q0[0]) / l, (q1[1] - q0[1]) / l);
        // above the neck and below the hem it goes straight on
        let over = (up - u) * 290.0 * self.trunk;
        let mid = p(q[0] + lerp(e.3, f.3, k) * yaw.sin() + d[0] * over, q[1] + d[1] * over);
        let broad = lerp(self.build, lerp(self.build, 1.0, 0.8), smooth(0.93, 1.0, u));
        Slice {
            mid: p(pose.at[0] + mid[0] * pose.size, pose.at[1] + mid[1] * pose.size),
            up: d,
            wide: lerp(e.1, f.1, k) * broad * self.girth(u) * pose.size,
            deep: lerp(e.2, f.2, k) * broad.sqrt() * lerp(1.0, self.girth(u), 0.55) * pose.size,
            yaw,
        }
    }
    /// A place on the clothes of the trunk, in the scene: `angle` around it (0 the middle of the chest, PI/2 the left side of the person, PI the
    /// back), `up` from 0 the hem to 1 the neck: 0.15 the belt, 0.45 the waist, 0.7 the chest, 0.9 the shoulders. The second number says how much
    /// it faces us, 1 to -1: below 0 it is on the other side.
    pub fn around_body(&self, pose: &Pose, angle: f32, up: f32) -> (P, f32) {
        let s = self.slice(pose, up);
        let (x, z) = s.at(angle);
        (s.go(x), z)
    }
    /// The frame of a place on the trunk: (0, 0) is the place, x goes round the body to the left side of the person, y down, in units of the figure.
    /// It becomes narrow where the body turns away. A badge, a number, a word on the chest:
    /// `if who.around_body(&q, 0.0, 0.7).1 > 0.1 { a.with(who.on_body(&q, 0.0, 0.7), |a| badge(a)) }` in [`Gap::Body`].
    pub fn on_body(&self, pose: &Pose, angle: f32, up: f32) -> Aff {
        let s = self.slice(pose, up);
        let (x, z) = s.at(angle);
        let (o, k, size) = (s.go(x), z.max(0.02), pose.size);
        Aff([-s.up[1] * k * size, s.up[0] * k * size, -s.up[0] * size, -s.up[1] * size, o[0], o[1]])
    }
    /// A piece of cloth that lies round the trunk: its corners as `(angle, up)` like in [`Person::around_body`], less than half the way round.
    /// What is on the other side is not there; when all of it is, the shape is empty. Paint it in [`Gap::Body`], so that the arms lie over it.
    pub fn patch(&self, pose: &Pose, corners: &[(f32, f32)]) -> Shape {
        let n = corners.len();
        let mid = corners.iter().map(|c| c.0).sum::<f32>() / n.max(1) as f32;
        let mut seen = false;
        let mut pts = vec![];
        for i in 0..n {
            let (e, f) = (corners[i], corners[(i + 1) % n]);
            // straight edges go round the body too
            for j in 0..8 {
                let k = j as f32 / 8.0;
                let s = self.slice(pose, lerp(e.1, f.1, k));
                let (to, lo, hi) = s.sight();
                let an = wrapped(mid - to) + lerp(e.0, f.0, k) - mid;
                seen |= an > lo && an < hi;
                pts.push(s.go(s.at(an.clamp(lo, hi) + to).0));
            }
        }
        Shape { pts: if seen { pts } else { vec![] }, closed: true }
    }
}
