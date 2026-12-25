//! A ready arm for whatever you draw without bones.
use super::*;

/// An arm from a shoulder to a place, for a body that you paint shape by shape: see [`Person::arm_on`]. `Reach::to` for one that points, touches or
/// waves, `Reach::grab` for one that holds. It is the arm of a person: upper arm 160 long, lower arm 146, the hand 100. It finds its elbow, comes towards
/// us when the place is near, and no joint bends further than ours do.
#[derive(Clone, Copy)]
pub struct Reach {
    /// 0 its right arm, on the left in the picture while it looks at us; 1 its left one
    pub arm: usize,
    /// the shoulder: at the outer edge of the trunk, a little below the root of the neck
    pub from: P,
    /// where the finger tip, the palm or the middle of the fist is
    pub to: P,
    /// 1 is the arm of a person who is 1100 high
    pub size: f32,
    /// how the body is turned: 0 to us, PI/2 to the right, PI away
    pub yaw: f32,
    pub grip: Hand,
    /// direction and thickness of what it holds, in the picture
    pub handle: Option<[f32; 2]>,
    /// how the wrist is bent, -0.8 to 0.8, and how the hand is rolled about the lower arm
    pub wrist: f32,
    pub roll: f32,
    /// where the elbow is: 0 low at the ribs, 1 out to the side. `None`: low, and as high as the hand needs it for what it takes
    pub elbow: Option<f32>,
}
impl Reach {
    pub fn to(arm: usize, from: P, to: P, size: f32, grip: Hand) -> Reach {
        Reach { arm, from, to, size, yaw: 0.0, grip, handle: None, wrist: 0.0, roll: 0.0, elbow: None }
    }
    /// The hand closes round a stick, a handle, a cable, the edge of a thing: `along` is its direction in the picture, 0 lies and PI/2 stands, `thick`
    /// how thick it is there. The grip follows from that.
    pub fn grab(arm: usize, from: P, to: P, size: f32, along: f32, thick: f32) -> Reach {
        Reach { handle: Some([along, thick]), ..Reach::to(arm, from, to, size, HOLD) }
    }
}

impl Person {
    /// The pose of somebody who stands so that this arm begins at its shoulder.
    fn reaching(&self, r: &Reach) -> Pose {
        let i = r.arm.min(1);
        let mut q = Pose::stand(p(0.0, 0.0), r.size, r.yaw);
        q.grip[i] = r.grip;
        q.arms[i][4] = r.wrist.clamp(-0.9, 0.9);
        q.arms[i][5] = r.roll;
        let s = self.stands(&q);
        let b = s.bones(self).shoulder[i];
        q.at = p(q.at[0] + r.from[0] - s.at[0] - b[0] * r.size, q.at[1] + r.from[1] - s.at[1] - b[1] * r.size);
        let from = |high: f32| {
            let mut q = q;
            match r.handle {
                Some([along, thick]) => self.grab_with(&mut q, i, r.to, along, thick, Some(high)),
                None => self.touch_with(&mut q, i, r.to, Some(high)),
            }
            q
        };
        if let Some(high) = r.elbow {
            return from(high);
        }
        let Some([along, _]) = r.handle else { return from(0.25) };
        // the lower arm goes across what the hand takes, then the wrist stays straight: the good heights of the elbow share, so that nothing jumps.
        // From which side the hand comes is not asked here, for that turns over at once
        let (mut sum, mut all) = (0.0, 0.0);
        for high in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let mut q = q;
            self.touch_with(&mut q, i, r.to, Some(high));
            let b = self.stands(&q).bones(self);
            let d = p(b.wrist[i][0] - b.elbow[i][0], b.wrist[i][1] - b.elbow[i][1]);
            let across = (d[1] * along.cos() - d[0] * along.sin()).abs() / d[0].hypot(d[1]).max(60.0);
            let w = ((across - 0.15 * high) / 0.22).exp();
            sum += w * high;
            all += w;
        }
        from(sum / all)
    }
    /// The arm of the engine on a body you paint yourself, without any bones: sleeve, elbow and hand in one, grown out of `trunk`, which is painted
    /// already with the cloth `self.top`. `None` before the trunk is painted: an arm that comes from behind it. The person says only how the arm is
    /// dressed: `wear` (`Tank` is a naked arm), `top`, `skin`, `gloves`, `pattern`, `build`, `muscle`, `line`. `held` paints what is in the hand, in the
    /// measures of the scene: it lies under the fingers. What comes back: shoulder, elbow, wrist and the place of the hand.
    pub fn arm_on(&self, a: &mut Art, trunk: Option<&Shape>, r: &Reach, held: impl FnOnce(&mut Art)) -> [P; 4] {
        let who = self.plain_shoulders();
        let i = r.arm.min(1);
        let pose = who.stands(&who.reaching(r));
        let b = pose.bones(&who);
        let frame = Aff::at(pose.at, 0.0, pose.size, pose.size);
        let all = [b.shoulder[i], b.elbow[i], b.wrist[i]].map(|v| frame.go(flat2(v)));
        let all = [all[0], all[1], all[2], frame.go(who.touches(&b, i, who.grip(&pose, i).tip))];
        if a.gates.dry {
            return all;
        }
        // what a figure decided about its own arms is not meant for this one
        let given = std::mem::take(&mut a.gates.given);
        let lines = a.lines;
        let arm = who.arm(&b, i);
        // we see the back of the hand: it lies on the thing with the whole lower arm. Otherwise the thing lies in the palm, and the fingers over it
        let (_, palm) = who.palm_seen(a, &b, i);
        let mut held = Some(held);
        if !palm {
            a.touched(held.take().unwrap());
        }
        a.with(frame, |a| {
            let trunk = trunk.map(|t| t.map(|q| p((q[0] - pose.at[0]) / pose.size, (q[1] - pose.at[1]) / pose.size)));
            if let Some(trunk) = &trunk {
                who.beside(a, trunk, &arm, i, &who.top);
            }
            who.paint_arm(a, &pose, &b, i, &arm, &who.top, &who.hide(), trunk.as_ref().map_or(Grown::Free, |t| Grown::Own(t, frame)));
        });
        if held.is_some_and(|f| a.touched(f)) {
            a.with(frame, |a| who.palm(a, &pose, &b, i, &who.hide(), Seen::Again));
        }
        a.lines = lines;
        a.gates.given = given;
        all
    }
    /// `self.pattern` on a coat, a skirt, a flag that you have painted with `m`: the same cloth as on the sleeves of [`Person::arm_on`]. `turn` 0: its
    /// front looks at us.
    pub fn print_on(&self, a: &mut Art, s: &Shape, m: &Mat, turn: f32) {
        let Some(f) = self.pattern else { return };
        let [x0, y0, x1, y1] = s.bounds();
        let (long, wide) = ((y1 - y0).max(1.0), (x1 - x0).max(1.0));
        // from edge to edge, as broad as it is at that height
        let rows: Vec<[f32; 2]> = (0..=24)
            .map(|i| {
                let y = lerp(y0, y1, (i as f32 + 0.2) / 24.4);
                let (mut lo, mut hi) = (x1, x0);
                for (k, q) in s.pts.iter().enumerate() {
                    let e = s.pts[(k + 1) % s.pts.len()];
                    if (q[1] > y) != (e[1] > y) {
                        let x = lerp(q[0], e[0], (y - q[1]) / (e[1] - q[1]));
                        (lo, hi) = (lo.min(x), hi.max(x));
                    }
                }
                if lo < hi { [(lo + hi) / 2.0, (hi - lo) / 2.0] } else { [(x0 + x1) / 2.0, 0.0] }
            })
            .collect();
        let place = |u: f32, x: f32| {
            let k = u.clamp(0.0, 1.0) * 24.0;
            let (e, g) = (rows[k as usize], rows[(k as usize + 1).min(24)]);
            let q = mix2(p(e[0], e[1]), p(g[0], g[1]), k.fract());
            p(q[0] + q[1] * x, y0 + u * long)
        };
        self.printed(a, f, s, m, Cloth::new(Part::Trunk, turn, [long, wide, 14.0], &place));
    }
    /// On a trunk of one's own nothing continues the shoulders of a jacket.
    pub(super) fn plain_shoulders(&self) -> Person {
        Person { shirt: if self.wear == Wear::Jacket { self.top } else { self.shirt }, ..*self }
    }
    /// A trunk of one's own need not reach the shoulder: beside it the arm has its line from the beginning, on it its shadow.
    pub(super) fn beside(&self, a: &mut Art, trunk: &Shape, arm: &Arm, i: usize, m: &Mat) {
        a.lines = 901_800 + i as i32 * 60;
        a.outside(trunk, |a| a.contour(&arm.upper.shape, m, self.line * 1.9));
        a.clip(trunk, |a| arm.rest.iter().chain(arm.flesh.iter().flatten().skip(1)).for_each(|q| a.soft(&q.shape.mv(3.0, 9.0), m.deep, 0.5, 7.0)));
    }
}
