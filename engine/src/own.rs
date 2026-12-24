//! Bodies you draw yourself. The engine lends the bones, so that they walk, reach, hold, speak and blink; every form on them is yours.
use super::*;
use crate::text::Font;
use std::cell::{Cell, RefCell};

/// A being that is built like nobody of the others: a neck like a hose, a shell, knees that bend the other way, no legs at all. You paint all of it.
#[derive(Clone, Copy)]
pub struct Own {
    /// Paints the whole being in the measures of the figure: the hips are at (0, 0), y goes down, its `size` is already in it.
    pub paint: fn(&mut Art, &Body),
    /// `None`: the head sits on the neck and moves by itself. `Some([x, y, size])`: the face is a part of the trunk, there and so large.
    pub face: Option<[f32; 3]>,
}

type More<'a> = &'a mut dyn FnMut(&mut Art, Gap) -> bool;

/// Where the bones of this moment are, in the measures of the figure. `arm[0]` and `leg[0]` are its own right side.
pub struct Body<'a> {
    pub who: &'a Person,
    pub pose: &'a Pose,
    /// The seconds, for what is restless by itself: smoke, flames, a tail.
    pub t: f32,
    /// How the trunk is turned: 0 to us, PI/2 to the right, -PI/2 to the left, PI away. `sin()` is how far its front looks to the right.
    pub turn: f32,
    /// The frame of the trunk: the hips at (0, 0), the neck at (0, -292 x trunk). It leans with the body.
    pub trunk: Aff,
    /// The frame of the head: its middle is (0, 0), its radius 100, the chin points down. It turns away by `face_turn`.
    pub head: Aff,
    pub face_turn: f32,
    pub neck: P,
    /// shoulder, elbow, wrist
    pub arm: [[P; 3]; 2],
    /// the finger tips
    pub tip: [P; 2],
    /// hip, knee, ankle
    pub leg: [[P; 3]; 2],
    pub toe: [P; 2],
    /// The side that is nearer to us: paint the other arm and leg first.
    pub near: usize,
    /// This arm is behind the trunk now: paint it before the trunk.
    pub behind: [bool; 2],
    /// We see its back: no face, and what is on the back lies on top.
    pub away: bool,
    /// How far what hangs loose stays behind, on the head and on the trunk, with the wind in it: add it to the free end of hair, a scarf, smoke.
    pub trail: P,
    pub drag: P,
    skull: Skull,
    bones: &'a Bones,
    more: RefCell<More<'a>>,
    done: Cell<u8>,
    hands: Cell<[bool; 2]>,
}

impl Body<'_> {
    /// The face of the engine on the head: eyes, brows and a mouth that speaks, smiles, blinks and turns with it. `iris`, `gaze`, `lashes`, `brows`,
    /// `eyes` and `lips` of the person shape it. Nose, muzzle and cheeks are yours: paint them on `head` first.
    pub fn face(&self, a: &mut Art) {
        self.face_in(a, self.head);
    }
    /// The same somewhere else, in a frame of your own whose radius is 100: on a belly, on a screen.
    pub fn face_in(&self, a: &mut Art, at: Aff) {
        if self.face_turn.abs() > 1.7 {
            return;
        }
        let w = self.who.line / at.scale().max(1e-3);
        a.with(at, |a| self.who.features(a, &self.skull, &self.pose.face, w, self.t, 0.0));
    }
    /// One eye of the engine alone, wherever you want it: on a stalk, on the back of a hand. `size` 1 is 50 wide; `side` -1 the left one in the picture, 1 the right.
    pub fn eye(&self, a: &mut Art, at: P, size: f32, side: f32) {
        let w = self.who.line / size.max(1e-3);
        a.with(Aff::at(at, 0.0, size, size), |a| self.who.whole_eye(a, p(0.0, 0.0), side, 1.0, 0.0, &self.pose.face, w, self.t));
    }
    /// How far the lids are open now, 0 shut to 1.7 like plates, with the blinking in it: for eyes you paint yourself.
    pub fn lids(&self) -> f32 {
        let f = &self.pose.face;
        f.eyes * (1.0 - self.who.blinking(f, self.t))
    }
    /// The opening of a mouth that you paint yourself, about `wide` to each side of `at`: it follows the voice and the smile. Shut it is a thin slit.
    /// For a beak or a jaw take `pose.face.open`, 0 to 1, as the angle.
    pub fn lips(&self, at: P, wide: f32) -> Shape {
        let f = &self.pose.face;
        let round = 1.0 - smooth(0.05, 0.3, f.wide);
        let half = wide * (0.66 + 0.6 * f.wide - 0.2 * round * smooth(0.03, 0.2, f.open));
        let (lift, deep) = (wide * 0.34 * f.smile, wide * (0.05 + 1.05 * f.open.max(0.0).powf(0.9)));
        let corner = |s: f32| p(at[0] + s * half, at[1] - lift);
        let over = |s: f32| p(at[0] + s * half * 0.55, at[1] - lift * 0.3 - deep * 0.32 * round);
        let under = |s: f32| p(at[0] + s * half * lerp(0.6, 0.72, round), at[1] - lift * 0.25 + deep * 0.8);
        blob(&[corner(-1.0), over(-1.0), p(at[0], at[1] + lift * 0.1 - deep * 0.4 * round), over(1.0), corner(1.0), under(1.0), p(at[0], at[1] + lift * 0.15 + deep), under(-1.0)])
    }
    /// The hand of the engine at the end of arm `i`, with the grip of the pose, in the colour of `skin`. What it holds comes into `Gap::Held`, and the
    /// fingers close over it. After a bare arm of the same colour it grows out of it without a seam; before a sleeve the sleeve covers the wrist.
    /// Claws, fins and the ends of tentacles you paint yourself at `arm[i][2]`.
    pub fn hand(&self, a: &mut Art, i: usize) {
        let mut on = self.hands.get();
        on[i] = true;
        self.hands.set(on);
        let lines = a.lines;
        let (at, palm) = self.who.palm_seen(a, self.bones, i);
        a.lines = 904_000 + i as i32 * 500;
        a.with(at, |a| self.who.grip(self.pose, i).grown(a, &self.who.skin, self.who.line * 0.8 / at.scale(), !palm));
        a.lines = lines;
    }
    /// The whole arm `i` of the engine, sleeve and hand, on a trunk of your own: it grows out of `trunk`, which you have painted with the same `m`,
    /// or stands free (`None`), for the arm that is `behind` and comes before the trunk. The cut of the sleeve is that of `who.wear`, a naked arm is
    /// `Wear::Tank`, `who.pattern` is on it, and the grip of the pose holds what comes into `Gap::Held`.
    pub fn sleeve(&self, a: &mut Art, i: usize, trunk: Option<&Shape>, m: &Mat) {
        let mut on = self.hands.get();
        on[i] = true;
        self.hands.set(on);
        let lines = a.lines;
        let arm = self.who.arm(self.bones, i).decided(a, i);
        if let Some(trunk) = trunk {
            // a trunk need not reach the shoulder: beside it the arm has its line from the beginning, on it its shadow
            a.lines = 901_800 + i as i32 * 60;
            let w = self.who.line;
            a.outside(trunk, |a| a.contour(&arm.upper.shape, m, w * 1.9));
            a.clip(trunk, |a| arm.rest.iter().chain(arm.flesh.iter().flatten().skip(1)).for_each(|q| a.soft(&q.shape.mv(3.0, 9.0), m.deep, 0.5, 7.0)));
        }
        self.who.paint_arm(a, self.pose, self.bones, i, &arm, m, &self.who.hide(), trunk.map_or(Grown::Free, Grown::Over));
        a.lines = lines;
    }
    /// `who.pattern` on a coat, a body, a wing that you have painted with `m`: the same cloth as on its sleeves.
    pub fn pattern(&self, a: &mut Art, s: &Shape, m: &Mat) {
        let Some(f) = self.who.pattern else { return };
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
        self.who.printed(a, f, s, m, Cloth::new(Part::Trunk, self.turn, [long, wide, 14.0], &place));
    }
    /// One more hand, for a third and a fourth arm, painted after its arm: `angle` is where it points (0 to the right, PI/2 down), `side` 1 or -1 which
    /// way the thumb lies.
    pub fn hand_at(&self, a: &mut Art, grip: &Hand, at: P, angle: f32, side: f32) {
        let g = if self.who.mitts { grip.as_paw(false) } else { *grip };
        let w = self.who.line * 0.8 / HAND;
        a.with(Aff::at(at, angle, HAND, HAND * side), |a| g.grown(a, &self.who.skin, w, true));
    }
    /// The place where things given to `draw_between` are painted now. What you do not call comes at the end, in the order body, table, neck, head,
    /// held. Call `Gap::Body` before the arms and `Gap::Table` before the lower arms if this being wears an apron or sits at a table.
    pub fn gap(&self, a: &mut Art, gap: Gap) {
        let bit = 1u8 << gap as u8;
        if self.done.get() & bit != 0 {
            return;
        }
        self.done.set(self.done.get() | bit);
        let some = (self.more.borrow_mut())(a, gap);
        if gap == Gap::Held && some {
            for i in (0..2).filter(|i| self.hands.get()[*i]) {
                self.who.palm(a, self.pose, self.bones, i, &self.who.skin, Seen::Again);
            }
        }
    }
}

impl Person {
    /// A being you draw yourself, from the ground up. It has the bones of the others: poses, `walk`, `touch`, `grab`, `Talk::on`, `cast` and `check`
    /// work, and `tall`, `trunk`, `arm`, `head` and `build` set how long the bones are. `skin` is the colour of hands you take from the engine.
    pub fn own(paint: fn(&mut Art, &Body)) -> Person {
        Person { kind: Kind::Own(Own { paint, face: None }), style: Hair::Bald, lashes: 0.0, ..Person::new() }
    }
    /// The face is a part of the trunk of a being of your own (a crab, a ghost, a blob), at (x, y) of its trunk and so large.
    pub fn face_on(self, x: f32, y: f32, size: f32) -> Person {
        let Kind::Own(k) = self.kind else { panic!("face_on() is for Person::own()") };
        Person { kind: Kind::Own(Own { face: Some([x, y, size]), ..k }), ..self }
    }
    /// The frame of the trunk of a being of your own.
    fn own_trunk(&self, b: &Bones) -> Aff {
        let up = p(b.neck[0], b.neck[1]);
        let long = (up[0].hypot(up[1]) / (292.0 * self.trunk).max(1.0)).clamp(0.5, 1.15);
        Aff::at(p(0.0, 0.0), up[0].atan2(-up[1]), 1.0, long)
    }
    pub(super) fn own_head(&self, k: &Own, pose: &Pose, b: &Bones) -> (Skull, Aff) {
        let Some([x, y, z]) = k.face else { return self.skull(pose, b) };
        let turn = Skull { yaw: b.yaw, nod: 0.0 }.turn();
        (Skull { yaw: turn + pose.head[0] * 0.6, nod: pose.head[1] }, self.own_trunk(b).mul(Aff::at(p(x, y), pose.head[2] * 0.6, z, z)))
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn whole_own(&self, a: &mut Art, k: &Own, t: f32, pose: &Pose, b: &Bones, loose: &Loose, more: More) {
        let turned = b.yaw.sin().abs();
        let near = if gate!(a, 0, b.shoulder[0][2] >= b.shoulder[1][2]) { 0 } else { 1 };
        let behind = [0, 1].map(|i| {
            let far = i != near && turned > 0.4 && b.wrist[i][2] < b.wrist[near][2] + 40.0;
            gate!(a, i, far || b.wrist[i][2].max(b.elbow[i][2]) < -70.0)
        });
        let away = gate!(a, 0, b.yaw.cos() < -0.2);
        for i in 0..2 {
            self.palm_seen(a, b, i);
            if a.gates.dry {
                let arm = self.arm(b, i).decided(a, i);
                self.paint_arm(a, pose, b, i, &arm, &self.top, &self.hide(), Grown::Free);
            }
        }
        if a.gates.dry {
            return; // only asked what lies in front
        }
        let (skull, head) = self.own_head(k, pose, b);
        let three = |v: [V3; 3]| v.map(flat2);
        let body = Body {
            who: self,
            pose,
            t,
            turn: Skull { yaw: b.yaw, nod: 0.0 }.turn(),
            trunk: self.own_trunk(b),
            head,
            face_turn: skull.turn(),
            neck: flat2(b.neck),
            arm: [0, 1].map(|i| three([b.shoulder[i], b.elbow[i], b.wrist[i]])),
            tip: b.tip.map(flat2),
            leg: [0, 1].map(|i| three([b.hip[i], b.knee[i], b.ankle[i]])),
            toe: b.toe.map(flat2),
            near,
            behind,
            away,
            trail: loose.hair,
            drag: loose.cloth,
            skull,
            bones: b,
            more: RefCell::new(more),
            done: Cell::new(0),
            hands: Cell::new([false; 2]),
        };
        (k.paint)(a, &body);
        for gap in [Gap::Body, Gap::Table, Gap::Neck, Gap::Head, Gap::Held] {
            body.gap(a, gap);
        }
    }
}

/// The bones with their names and measures, to draw on: `Person::own(bones)` shows what you have to cover.
pub fn bones(a: &mut Art, b: &Body) {
    let (ink, red) = (hex("#3c5a9c"), hex("#d8483c"));
    let f = Font::find("sans");
    let mut stick = |v: &[P]| a.pen(&line(v), 9.0, ink);
    stick(&[p(0.0, 0.0), b.neck, b.head.go(p(0.0, 0.0))]);
    for i in 0..2 {
        stick(&[b.neck, b.arm[i][0]]);
        stick(&b.arm[i][..2]);
        stick(&b.arm[i][1..]);
        stick(&[b.arm[i][2], b.tip[i]]);
        stick(&b.leg[i][..2]);
        stick(&b.leg[i][1..]);
        stick(&[b.leg[i][2], b.toe[i]]);
    }
    a.with(b.head, |a| a.pen(&oval(p(0.0, 0.0), 100.0, 100.0), 7.0, ink));
    let near = b.near;
    let named = [("hips", p(0.0, 0.0)), ("neck", b.neck), ("shoulder", b.arm[near][0]), ("elbow", b.arm[near][1]), ("wrist", b.arm[near][2]), ("knee", b.leg[near][1]), ("ankle", b.leg[near][2])];
    for (name, q) in named {
        a.tone(&oval(q, 11.0, 11.0), red, 1.0);
        a.words(&f, &format!("{name} {:.0} {:.0}", q[0], q[1]), p(q[0] + 92.0, q[1] - 14.0), 22.0, red);
    }
}

/// A limb with one joint from `from` to `to`, its two parts so long: where it begins, its knee or elbow, where it ends. `side` 1 or -1 says to which
/// side it bends, a number between them is a joint that comes towards us. What is too far away it points at.
pub fn bend(from: P, to: P, first: f32, second: f32, side: f32) -> [P; 3] {
    let far = dist(from, to).max(1e-3);
    let n = p((to[0] - from[0]) / far, (to[1] - from[1]) / far);
    let d = far.clamp((first - second).abs() + 1e-3, first + second);
    let along = (first * first + d * d - second * second) / (2.0 * d);
    let out = (first * first - along * along).max(0.0).sqrt() * side.clamp(-1.0, 1.0);
    let joint = p(from[0] + n[0] * along - n[1] * out, from[1] + n[1] * along + n[0] * out);
    [from, joint, p(from[0] + n[0] * d, from[1] + n[1] * d)]
}
/// A limb without bones from `from` to `to`, always `long` units of line: tentacle, trunk, hose, tail, a neck like a swan's. What is too much hangs out
/// in a bow, to the one side with `side` 1, to the other with -1; `turns` 1 is one bow, 2 an S. Then `tube` gives it its body.
pub fn rope(from: P, to: P, long: f32, side: f32, turns: f32) -> Shape {
    let d = dist(from, to);
    let n = if d < 1e-3 { p(0.0, 1.0) } else { p((to[0] - from[0]) / d, (to[1] - from[1]) / d) };
    const N: usize = 48;
    let made = |h: f32| -> Vec<P> {
        (0..=N)
            .map(|i| {
                let u = i as f32 / N as f32;
                let (e, x) = (mix2(from, to, u), h * side * (u * PI * turns.max(1.0)).sin());
                p(e[0] - n[1] * x, e[1] + n[0] * x)
            })
            .collect()
    };
    let (mut lo, mut hi) = (0.0, long);
    for _ in 0..18 {
        let mid = (lo + hi) / 2.0;
        let v = made(mid);
        if v.windows(2).map(|e| dist(e[0], e[1])).sum::<f32>() > long { hi = mid } else { lo = mid }
    }
    Shape { pts: made(lo), closed: false }
}
/// One of many feet: how far it is from its place under the body (x ahead, y is minus when it is lifted) after the body has come `way` far.
/// `stride` is the way of one cycle, `phase` 0..1 makes the legs differ: 0 and 0.5 for two, quarters for four, `i as f32 * 0.21` for a millipede.
/// A foot on the ground stays where it is, nothing slides. `bend` finds the knee.
pub fn step(way: f32, stride: f32, phase: f32) -> P {
    const DOWN: f32 = 0.62;
    let v = (way / stride + phase).rem_euclid(1.0);
    let half = stride * DOWN / 2.0;
    if v < DOWN {
        return p(half - stride * v, 0.0);
    }
    let z = (v - DOWN) / (1.0 - DOWN);
    // it leaves and lands with the speed of the ground
    let e = z - (z * 2.0 * PI).sin() * 0.09;
    p(lerp(-half, half, e), -0.2 * stride * (z * PI).sin().powf(1.3))
}
