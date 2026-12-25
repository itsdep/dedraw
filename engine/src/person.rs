//! People. A person is described once (`Person`), moves by poses (`Pose`), and everything loose on them follows by itself.
//! The body is built in space and then drawn as one flowing outline, so it can turn; hair, scarf and hems lag behind and swing.
use crate::{art::*, geom::*, hand::*};
use std::f32::consts::PI;
#[path = "arm.rs"]
mod arm;
#[path = "cloth.rs"]
mod cloth;
#[path = "dress.rs"]
mod dress;
#[path = "four.rs"]
mod four;
#[path = "kind.rs"]
mod kind;
#[path = "own.rs"]
mod own;
#[path = "reach.rs"]
mod reach;
#[path = "worn.rs"]
mod worn;
use arm::{Arm, Grown, Seen};
use cloth::on_limb;
use dress::Drape;
use worn::half;
pub use cloth::{Cloth, Part, Pattern};
pub use dress::{Hat, Low};
pub use four::Paws;
pub use kind::{Beast, Coat, Ears, Gaze, Kind, Robot, Tail, Thing};
pub use own::{bend, bones, rope, step, Body, Own};
pub use reach::Reach;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hair {
    Bob,
    Short,
    Long,
    Tail,
    Curly,
    Bald,
}
/// What the upper body wears.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wear {
    Sweater,
    /// hood on the back, pocket on the belly
    Hoodie,
    /// down to the knees, open at the front over `shirt`
    Coat,
    /// short sleeves
    Tee,
    /// no sleeves: straps over naked shoulders, for the gym, the beach, a summer night
    Tank,
    /// short sleeves, a belt of the cloth `shirt`, a skirt to the knee; all of it is `top`
    Dress,
    /// wide sleeves, a belt, down to the ankles: wizard, monk, princess
    Robe,
    /// for the mountains and for the city: smooth cloth, a zip up to the chin, a hood, shoulders of the cloth `shirt`
    Jacket,
    /// no cloth but a smooth body of metal or plastic with seams and joints; the lamp on the chest is `shirt`
    Shell,
}

/// Who it is. Start from `Person::new()` and change what differs.
#[derive(Clone, Copy)]
pub struct Person {
    /// a human, or an animal, a robot, a thing that has come to life: see `Person::beast`, `Person::robot`, `Person::thing`
    pub kind: Kind,
    pub skin: Mat,
    pub hair: Mat,
    pub style: Hair,
    pub iris: C,
    pub top: Mat,
    pub wear: Wear,
    /// the second cloth: under a coat, the belt of a dress, the band of a hat
    pub shirt: Mat,
    pub legs: Mat,
    /// trousers, shorts or a skirt, cut from `legs`
    pub low: Low,
    /// tights; without them the legs under a skirt or shorts are bare
    pub hose: Option<Mat>,
    pub shoes: Mat,
    pub scarf: Option<Mat>,
    pub bag: Option<Mat>,
    /// size of the head, 1 is a youth, 1.25 a child, 0.88 a grown-up
    pub head: f32,
    /// width of the body, 1 is slim
    pub build: f32,
    /// muscles: 0 usual, 0.5 an athlete, 1 a bodybuilder with a chest like a wardrobe, 1.5 a caricature of one. They show best in `Wear::Tank`.
    /// Everything else follows: such arms hang away from the body by themselves, and fists on the hips look twice as proud
    pub muscle: f32,
    /// length of the legs, 1 is usual, 0.8 a child, 0.5 a toddler, a gnome or a plump little animal, 1.2 a beanpole.
    /// The feet stay on the ground by themselves. Steps change with it: `way = x / (size * yaw.sin() * tall)`
    pub tall: f32,
    /// length of the trunk and the arms: 1 is usual, 0.65 a small round animal or a baby, 1.1 somebody with a long back
    pub trunk: f32,
    /// length of the arms beside that trunk: 1 is usual. A small animal with a large head needs 1.5 to 2 to hold something above it; 1.3 is an ape
    pub arm: f32,
    /// outline in units of the figure (the figure is about 1100 high)
    pub line: f32,
    /// 1 is a small nose, 2 a big round one
    pub nose: f32,
    /// size of the eyes: 1.1 a child, 1 a youth, 0.85 a grown-up
    pub eyes: f32,
    /// the kind of eyes: full, dots, slim
    pub gaze: Gaze,
    /// -1 a pointed chin, 0 usual, 1 a broad jaw
    pub jaw: f32,
    /// -1 a short round face, 0 usual, 1 a long one
    pub long: f32,
    /// 1 a dark lid that ends in lashes, 0 a plain one
    pub lashes: f32,
    /// how thick the brows are, 1.6 are bushy
    pub brows: f32,
    /// wrinkles: 0 none, 0.4 a father, 1 a grandmother
    pub age: f32,
    /// colour of the lips, if one sees them
    pub lips: Option<C>,
    pub freckles: bool,
    pub beard: bool,
    /// 1 is a bushy one that covers the upper lip, 0.5 a small one. Goes with a beard and without
    pub moustache: f32,
    /// 0..1: a day without a razor, three days. Goes with `t` if a night flies by
    pub stubble: f32,
    pub glasses: bool,
    /// hands like mittens, a thumb and three thick fingers: for things and for figures in paper or clay. Animals have `Beast::paws`
    pub mitts: bool,
    /// sports glasses, one bent lens before both eyes: its colour. [`Person::lens`] is where it is, to paint what it mirrors
    pub shades: Option<Mat>,
    pub hat: Option<(Hat, Mat)>,
    /// headphones with a microphone, over hair and hat: a player, a pilot, somebody at a hotline
    pub headset: Option<Mat>,
    /// stripes, checks, flowers or whatever you paint on the top with its sleeves, on a dress, a robe: `Some(|a, c| c.stripes(a, 44.0, 20.0, hex("#28407c")))`
    pub pattern: Option<Pattern>,
    /// the same on trousers, shorts or a skirt
    pub print: Option<Pattern>,
    /// gloves with a cuff over the end of the sleeve: copper ones, white ones, boxing red
    pub gloves: Option<Mat>,
}

/// Angles in radians, 0 hangs straight down. `arms` and `legs`: first the right one of the person, then the left.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// where the hips are, in the scene
    pub at: P,
    /// one unit of the figure in the scene; 1.0 makes a person about 1100 high
    pub size: f32,
    /// 0 looks at us, PI/2 to the right, -PI/2 to the left
    pub yaw: f32,
    /// forward, to the side, shoulders against the hips
    pub lean: f32,
    pub side: f32,
    pub twist: f32,
    /// swing forward, away from the body, bend of the elbow, lower arm to the outside (minus: across the chest), wrist, roll of the hand
    pub arms: [[f32; 6]; 2],
    /// swing forward, away from the middle, bend of the knee, foot (0 is flat when the shin is upright)
    pub legs: [[f32; 4]; 2],
    /// turn against the body, nod (plus looks up), tilt
    pub head: [f32; 3],
    pub grip: [Hand; 2],
    pub face: Face,
    /// air that blows hair and cloth, in units of the figure
    pub wind: P,
    /// Numbers of your own for a body you paint yourself ([`Person::own`]): how far a claw is open, a shell shut, how much has burnt, where a third
    /// hand is. They go from pose to pose with the rest of it
    pub own: [f32; 12],
    /// how far a camera has gone round him: that is in `yaw`, but his hair does not feel it. See [`crate::Eye::goes_on`]
    pub camera: f32,
}
/// Where something of your own can be painted into a figure, see [`Person::draw_between`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gap {
    /// In front of the body and the legs, behind the lower arms with their sleeves: a table, a counter, a desk, a wheel.
    Table,
    /// Over the shoulders, behind the head: a hood, a collar, horns that go back.
    Neck,
    /// On the head, under a hand that comes in front of it: horns, a crown, a mask, a flower.
    Head,
    /// Over the sleeves, under the fingers: what the hands hold.
    Held,
    /// On the clothes, behind both arms: an apron, a bib, a tie, a badge, a stripe. It comes first of all; [`Person::patch`] makes the shape.
    Body,
}
/// 0..1 unless noted.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    /// 0 shut, 0.35 half asleep, 1 normal, 1.3 wide with surprise, 1.7 like plates. From 1.1 on nobody blinks
    pub eyes: f32,
    /// the cheek pushes the lower lid up. Shut eyes: below 0.5 they sleep, above they laugh
    pub squint: f32,
    /// -1..1
    pub look: P,
    /// brows up, brows angry (minus: sad)
    pub brow: f32,
    pub frown: f32,
    /// 0 shut, 1 a laugh or a shout, 1.5 a yawn
    pub open: f32,
    /// -1 sad .. 1 happy
    pub smile: f32,
    pub wide: f32,
    pub blush: f32,
    /// 0..1 fright: the iris shrinks to a point in the white, an animal lays its ears flat
    pub fear: f32,
    /// 0..1 a night without sleep: rings under the eyes, red rims
    pub tired: f32,
}
impl Face {
    pub const CALM: Face = Face { eyes: 0.9, squint: 0.12, look: [0.0, 0.0], brow: 0.0, frown: 0.0, open: 0.0, smile: 0.45, wide: 0.42, blush: 0.35, fear: 0.0, tired: 0.0 };
    pub const JOY: Face = Face { eyes: 1.0, squint: 0.45, look: [0.0, 0.0], brow: 0.5, frown: 0.0, open: 0.75, smile: 1.0, wide: 0.9, blush: 0.7, fear: 0.0, tired: 0.0 };
    pub const LAUGH: Face = Face { eyes: 0.0, squint: 1.0, look: [0.0, 0.0], brow: 0.6, frown: 0.0, open: 1.0, smile: 1.0, wide: 1.0, blush: 0.9, fear: 0.0, tired: 0.0 };
    pub const WOW: Face = Face { eyes: 1.28, squint: 0.0, look: [0.0, 0.0], brow: 1.0, frown: -0.2, open: 0.7, smile: 0.0, wide: 0.15, blush: 0.4, fear: 0.0, tired: 0.0 };
    /// More than WOW: the jaw falls, the eyes are plates with points in them.
    pub const SHOCK: Face =
        Face { eyes: 1.65, squint: 0.0, look: [0.0, 0.0], brow: 1.2, frown: -0.3, open: 1.2, smile: -0.1, wide: 0.2, blush: 0.0, fear: 1.0, tired: 0.0 };
    pub const SAD: Face = Face { eyes: 0.72, squint: 0.0, look: [0.0, 0.35], brow: 0.3, frown: -1.0, open: 0.0, smile: -0.8, wide: 0.35, blush: 0.2, fear: 0.0, tired: 0.0 };
    pub const EFFORT: Face =
        Face { eyes: 0.85, squint: 0.3, look: [0.0, 0.0], brow: -0.2, frown: 0.7, open: 0.4, smile: -0.2, wide: 0.6, blush: 0.8, fear: 0.0, tired: 0.0 };
    /// The lids are heavy, the brows hang.
    pub const SLEEPY: Face =
        Face { eyes: 0.36, squint: 0.0, look: [0.0, 0.3], brow: 0.1, frown: -0.35, open: 0.0, smile: -0.15, wide: 0.3, blush: 0.25, fear: 0.0, tired: 0.0 };
    pub const YAWN: Face = Face { eyes: 0.0, squint: 0.0, look: [0.0, 0.0], brow: 0.8, frown: -0.5, open: 1.5, smile: -0.1, wide: 0.2, blush: 0.35, fear: 0.0, tired: 0.0 };
    pub fn to(&self, o: &Face, u: f32) -> Face {
        let m = |a: f32, b: f32| lerp(a, b, u);
        Face {
            eyes: m(self.eyes, o.eyes),
            squint: m(self.squint, o.squint),
            look: mix2(self.look, o.look, u),
            brow: m(self.brow, o.brow),
            frown: m(self.frown, o.frown),
            open: m(self.open, o.open),
            smile: m(self.smile, o.smile),
            wide: m(self.wide, o.wide),
            blush: m(self.blush, o.blush),
            fear: m(self.fear, o.fear),
            tired: m(self.tired, o.tired),
        }
    }
    pub fn look(mut self, x: f32, y: f32) -> Face {
        self.look = [x, y];
        self
    }
}
impl Pose {
    /// Stands at ease, weight on one leg. `ground` is the point between the feet; the `at` of the pose it makes are the hips, 547 higher at size 1.
    pub fn stand(ground: P, size: f32, yaw: f32) -> Pose {
        Pose {
            at: [ground[0] - 16.0 * size * yaw.cos(), ground[1] - 547.0 * size],
            size,
            yaw,
            lean: 0.02,
            side: 0.075,
            twist: 0.06,
            arms: [[-0.08, 0.27, 0.26, -0.14, -0.05, 0.0], [-0.02, 0.21, 0.36, -0.1, -0.08, 0.0]],
            legs: [[-0.03, 0.0, 0.02, 0.0], [0.17, 0.13, 0.32, 0.02]],
            head: [0.0, 0.0, -0.05],
            grip: [REST; 2],
            face: Face::CALM,
            wind: [0.0, 0.0],
            own: [0.0; 12],
            camera: 0.0,
        }
    }
    pub fn to(&self, o: &Pose, u: f32) -> Pose {
        let m = |a: f32, b: f32| lerp(a, b, u);
        Pose {
            at: mix2(self.at, o.at, u),
            size: m(self.size, o.size),
            yaw: m(self.yaw, o.yaw),
            lean: m(self.lean, o.lean),
            side: m(self.side, o.side),
            twist: m(self.twist, o.twist),
            arms: std::array::from_fn(|i| std::array::from_fn(|k| m(self.arms[i][k], o.arms[i][k]))),
            legs: std::array::from_fn(|i| std::array::from_fn(|k| m(self.legs[i][k], o.legs[i][k]))),
            head: std::array::from_fn(|k| m(self.head[k], o.head[k])),
            grip: std::array::from_fn(|i| self.grip[i].to(&o.grip[i], clamp01(u))),
            face: self.face.to(&o.face, u),
            wind: mix2(self.wind, o.wind, u),
            own: std::array::from_fn(|k| m(self.own[k], o.own[k])),
            camera: lerp(self.camera, o.camera, u),
        }
    }
}

/// Swing and bend of a leg whose ankle is `f` in front of the hip and `y` below it.
fn knee(f: f32, y: f32) -> (f32, f32) {
    const A: f32 = 252.0;
    const B: f32 = 246.0;
    let d = f.hypot(y).clamp(60.0, A + B - 0.5);
    let up = ((d * d + A * A - B * B) / (2.0 * d * A)).clamp(-1.0, 1.0).acos();
    let bend = PI - ((A * A + B * B - d * d) / (2.0 * A * B)).clamp(-1.0, 1.0).acos();
    (f.atan2(y) + up, bend)
}
/// A smooth way through places, each at its share of the time: `[when, x, y, z]`.
fn through(way: &[[f32; 4]], t: f32) -> [f32; 3] {
    let i = way.iter().rposition(|k| t >= k[0]).unwrap_or(0).min(way.len() - 2);
    // the speed at a place is that between its neighbours
    let v = |j: usize, c: usize| {
        let (a, b) = (way[j.saturating_sub(1)], way[(j + 1).min(way.len() - 1)]);
        (b[c] - a[c]) / (b[0] - a[0])
    };
    let long = way[i + 1][0] - way[i][0];
    let u = clamp01((t - way[i][0]) / long);
    std::array::from_fn(|c| {
        let c = c + 1;
        let (u2, u3) = (u * u, u * u * u);
        way[i][c] * (2.0 * u3 - 3.0 * u2 + 1.0)
            + way[i + 1][c] * (3.0 * u2 - 2.0 * u3)
            + long * (v(i, c) * (u3 - 2.0 * u2 + u) + v(i + 1, c) * (u3 - u2))
    })
}
impl Pose {
    /// Walking. `way` is how far the person has come along the line they walk on, in units of the figure:
    /// `x / (size * yaw.sin())`, with the same yaw for the whole walk, and the feet never slide.
    /// One cycle, two steps, is 530 units. A stroll is 500 a second.
    pub fn walk(ground: P, size: f32, yaw: f32, way: f32) -> Pose {
        Pose::gait(ground, size, yaw, way, 530.0, 0.6)
    }
    /// Running: both feet leave the ground. A cycle is 1150 units, 1500 a second is a good speed.
    pub fn run(ground: P, size: f32, yaw: f32, way: f32) -> Pose {
        Pose::stride(ground, size, yaw, way / 1150.0, 1150.0, 0.0)
    }
    /// Running from a stand: `way` counts from where the person stood. The first steps are short, low and leaning far forward,
    /// each one is longer than the one before, and after about 2500 units it is `run`. Let the speed grow with them: `way = speed * (t - 0.4 * (1.0 - (-t / 0.4).exp()))`.
    pub fn dash(ground: P, size: f32, yaw: f32, way: f32) -> Pose {
        let way = way.max(0.0);
        Pose::stride(ground, size, yaw, Pose::steps(way) / 2.0, Pose::cycle(way), (-way / 750.0).exp())
    }
    /// How many steps of `dash` that is: a foot comes down whenever it passes a whole number. Sounds and dust get their times from it.
    pub fn steps(way: f32) -> f32 {
        // the integral of 2 / cycle
        let way = way.max(0.0);
        2.0 * (way + 750.0 * (Pose::cycle(way) / 430.0).ln()) / 1150.0
    }
    /// The length of a cycle after so much of a dash: 430 at first, 1150 in the end.
    fn cycle(way: f32) -> f32 {
        1150.0 - 720.0 * (-way / 750.0).exp()
    }
    /// One moment of running. `u` counts cycles, `cycle` is how long one is now, `push` 1 the first step out of a stand, 0 full speed.
    fn stride(ground: P, size: f32, yaw: f32, u: f32, cycle: f32, push: f32) -> Pose {
        let mut q = Pose::stand(ground, size, yaw);
        // slow steps stay longer on the ground
        let stance = lerp(0.3, 0.46, push);
        // a foot lands a little in front of the hips and leaves the ground far behind them
        let (front, back) = (cycle * stance * lerp(0.32, 0.12, push), -cycle * stance * lerp(0.68, 0.88, push));
        // on the ground the leg is a spring, in the air the body is a thrown stone
        let step = (u * 2.0).rem_euclid(1.0);
        let down = stance * 2.0;
        let bob = if down >= 1.0 || step < down {
            40.0 * (step / down.min(1.0) * PI).sin()
        } else {
            let z = (step - down) / (1.0 - down);
            -4.0 * 24.0 * z * (1.0 - z)
        } * lerp(1.0, 0.45, push);
        let high = lerp(452.0, 418.0, push);
        q.at[1] = ground[1] - (high + 40.0 - bob) * size;
        for i in 0..2 {
            let v = (u + i as f32 * 0.5).rem_euclid(1.0);
            // the ankle against the hips: how far in front, how high over the ground, how far the toes point up
            let (f, lift, pitch) = if v < stance {
                let z = v / stance;
                let heel = smooth(0.5, 1.0, z);
                (lerp(front, back, z), 74.0 * heel, 0.16 * (1.0 - push) * (1.0 - smooth(0.0, 0.2, z)) - 0.95 * heel)
            } else {
                let z = (v - stance) / (1.0 - stance);
                // the heel flies up behind, the knee comes through bent, the shin swings out and the foot comes down already going back
                let far = lerp(1.0, 0.62, push);
                let way: [[f32; 4]; 7] = [
                    [0.0, back, 74.0, -0.95],
                    [0.16, back - 26.0 * far, 170.0 * far, -1.25],
                    [0.36, back * 0.52, 262.0 * far, -1.3],
                    [0.56, 40.0 * far, 252.0 * far, -0.8],
                    [0.76, 205.0 * far, 170.0 * far, -0.2],
                    [0.91, 190.0 * far.max(0.8), 52.0 * far, 0.16],
                    [1.0, front, 0.0, 0.16 * (1.0 - push)],
                ];
                let q = through(&way, z);
                (q[0], q[1].max(0.0), q[2])
            };
            let (a, bend) = knee(f, high - bob - lift);
            q.legs[i] = [a, 0.03, bend, pitch - a + bend];
            // the elbow is driven back hard and comes forward by itself; in front the arm is bent more
            let sw = |d: f32| -(2.0 * PI * (v - d - 0.05)).cos();
            let hard = lerp(1.0, 1.25, push);
            q.arms[i] = [0.86 * hard * sw(0.0) - 0.3 - 0.3 * push, 0.2, 1.5 + 0.24 * sw(0.06), -0.25, 0.0, 0.0];
        }
        let turn = (2.0 * PI * (u - 0.05)).cos();
        q.twist = 0.3 * turn;
        q.lean = lerp(0.36, 0.74, push) + 0.025 * (4.0 * PI * u).sin();
        q.side = 0.03 * (2.0 * PI * (u - 0.25)).cos() * yaw.cos();
        // the eyes stay on where one runs to
        q.head = [-q.twist * 0.8, 0.12 + 0.2 * push + 0.03 * (4.0 * PI * (u - 0.1)).cos(), 0.0];
        q.grip = [FIST; 2];
        q
    }
    fn gait(ground: P, size: f32, yaw: f32, way: f32, cycle: f32, stance: f32) -> Pose {
        let mut q = Pose::stand(ground, size, yaw);
        let u = way / cycle;
        let half = cycle * stance / 2.0;
        // lowest just after a foot lands, highest over the standing leg
        let bob = 13.0 * ((u * 2.0 - 0.08) * 2.0 * PI).cos();
        let high = 483.0;
        q.at[1] = ground[1] - (high + 40.0 - bob) * size;
        for i in 0..2 {
            let v = (u + i as f32 * 0.5).rem_euclid(1.0);
            let (f, lift, pitch) = if v < stance {
                let z = v / stance;
                // heel, whole foot, toes
                let heel = smooth(0.62, 1.0, z);
                (half - z * 2.0 * half, heel * 44.0, 0.34 * (1.0 - smooth(0.0, 0.18, z)) - 0.75 * heel)
            } else {
                let z = (v - stance) / (1.0 - stance);
                let e = z - (z * 2.0 * PI).sin() * 0.09;
                // the knee has done its work by the middle, then the shin swings out and the leg lands long
                let up = 66.0 * (z.powf(0.6) * PI).sin().max(0.0).powf(1.6);
                (-half + 2.0 * half * e, 44.0 * (1.0 - z).powi(2) + up, lerp(-0.75, 0.34, smooth(0.0, 0.85, z)))
            };
            let (a, bend) = knee(f, high - bob - lift);
            q.legs[i] = [a, 0.03, bend, pitch - a + bend];
            // the arm goes with the other leg, the lower arm comes a little later
            let sw = |d: f32| -(2.0 * PI * (v - d - 0.02)).cos();
            q.arms[i] = [0.42 * sw(0.0) + 0.04, 0.12, 0.34 + 0.22 * sw(0.08), 0.0, 0.05 + 0.12 * sw(0.18), 0.0];
        }
        let turn = (2.0 * PI * (u - 0.02)).cos();
        q.twist = 0.12 * turn;
        q.lean = 0.05 + 0.02 * (4.0 * PI * u).sin();
        q.side = 0.03 * (2.0 * PI * (u - 0.25)).cos() * yaw.cos();
        q.head = [-q.twist * 0.8, 0.03 * (4.0 * PI * (u - 0.1)).cos() - 0.02, 0.0];
        q
    }
    /// A body is never quite still: breath, weight, small moves of the head. `who` makes two people differ.
    pub fn alive(mut self, t: f32, who: f32) -> Pose {
        let b = (t * 1.9 + who * 2.0).sin();
        self.at[1] += (0.5 - 0.5 * b) * 2.4 * self.size;
        self.lean += b * 0.008;
        self.side += (t * 0.8 + who).sin() * 0.012;
        for i in 0..2 {
            self.arms[i][0] += (t * 1.9 + who * 2.0 - 0.7).sin() * 0.018;
            self.arms[i][1] += b * 0.012;
            self.arms[i][4] += (t * 1.3 + who + i as f32).sin() * 0.04;
        }
        self.head[0] += (t * 0.7 + who * 3.0).sin() * 0.035;
        self.head[1] += (t * 1.9 + who * 2.0 - 1.0).sin() * 0.014;
        self.head[2] += (t * 0.9 + who * 5.0).sin() * 0.018;
        self
    }
}
/// Poses at their moments, played without a stop: `(second when it is reached, pose)`. Two equal poses in a row are a hold.
/// Parts do not arrive together: eyes first, then the body, the lower arms and hands last, a little too far and back.
pub fn play(keys: &[(f32, Pose)], t: f32) -> Pose {
    let at = |t: f32| -> Pose {
        let n = keys.len();
        if t <= keys[0].0 {
            return keys[0].1;
        }
        for i in 1..n {
            if t < keys[i].0 {
                let u = (t - keys[i - 1].0) / (keys[i].0 - keys[i - 1].0).max(1e-3);
                // most of the way in the first two thirds, then it settles
                let e = u * u * (3.0 - 2.0 * u);
                let e = lerp(e, 1.0 - (1.0 - u).powi(3) * (1.0 + 3.0 * u) / 1.0, 0.35).clamp(0.0, 1.0);
                let mut q = keys[i - 1].1.to(&keys[i].1, e);
                // hands travel in arcs
                let arc = (u * PI).sin();
                for z in 0..2 {
                    let d: f32 = (0..4).map(|k| (keys[i].1.arms[z][k] - keys[i - 1].1.arms[z][k]).abs()).sum();
                    q.arms[z][1] += 0.07 * arc * d.min(2.0);
                }
                return q;
            }
        }
        keys[n - 1].1
    };
    let mut q = at(t);
    // arms and head hang on springs behind the plan
    let part = |hz: f32, damp: f32| {
        spring(
            |t| {
                let p = at(t);
                let mut o = [0f32; 16];
                for i in 0..2 {
                    o[i * 6..i * 6 + 6].copy_from_slice(&p.arms[i]);
                }
                o[12..15].copy_from_slice(&p.head);
                o[15] = p.twist;
                o
            },
            t,
            hz,
            damp,
        )
    };
    let (soon, late) = (part(4.6, 0.62), part(3.4, 0.55));
    for i in 0..2 {
        for k in 0..6 {
            q.arms[i][k] = if k < 2 { soon[i * 6 + k] } else { late[i * 6 + k] };
        }
    }
    q.head = [soon[12], soon[13], soon[14]];
    q.face = at(t + 0.07).face;
    q
}

/// A value that hangs on a spring behind `f`: swings past and settles. `hz` how fast, `damp` 0.2 rubbery .. 1 heavy.
pub fn spring<const N: usize>(f: impl Fn(f32) -> [f32; N], t: f32, hz: f32, damp: f32) -> [f32; N] {
    let w = hz * 2.0 * PI;
    let d = damp.min(0.98);
    let wd = w * (1.0 - d * d).sqrt();
    let (mut sum, mut all) = ([0f32; N], 0f32);
    let long = (5.0 / (w * d)).min(2.0);
    let n = 40;
    for i in 0..n {
        let s = (i as f32 + 0.5) / n as f32 * long;
        let k = (-d * w * s).exp() * (wd * s).sin();
        let v = f(t - s);
        for z in 0..N {
            sum[z] += v[z] * k;
        }
        all += k;
    }
    sum.map(|v| v / all)
}

type V3 = [f32; 3];
/// An angle between -PI and PI.
fn wrapped(an: f32) -> f32 {
    (an + PI).rem_euclid(2.0 * PI) - PI
}
fn add(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-4);
    a.map(|v| v / l)
}

/// How long a hand is, against the figure.
const HAND: f32 = 0.48;

/// The body in space: x to the right, y down, z towards us; units of the figure around the hips.
struct Bones {
    hip: [V3; 2],
    knee: [V3; 2],
    ankle: [V3; 2],
    toe: [V3; 2],
    chest: V3,
    neck: V3,
    shoulder: [V3; 2],
    elbow: [V3; 2],
    wrist: [V3; 2],
    tip: [V3; 2],
    thumb: [V3; 2],
    head: V3,
    yaw: f32,
}
impl Pose {
    /// Elbow, wrist, tip of the hand and where its thumb points, for an arm that begins at `from`.
    fn arm_bones(&self, who: &Person, i: usize, arm: [f32; 6], from: V3) -> [V3; 4] {
        let (sn, cs) = (self.yaw + self.twist).sin_cos();
        let s = if i == 0 { -1.0f32 } else { 1.0 };
        // forward, down, to the left hand of the person -> space
        let dir = |f: f32, y: f32, s: f32| -> V3 { [f * sn + s * cs, y, f * cs - s * sn] };
        let [a, out, bend, turn, hand, roll] = arm;
        let a = a + self.lean * 0.6;
        let (ts, tc) = turn.sin_cos();
        let elbow = add(from, dir(a.sin() * out.cos(), a.cos() * out.cos(), out.sin() * s), 160.0 * who.trunk * who.arm);
        let e = a + bend;
        let wrist = add(elbow, dir(e.sin() * tc, e.cos() * tc, ts * s), 146.0 * who.trunk * who.arm);
        let e = e + hand;
        let d = dir(e.sin() * tc, e.cos() * tc, ts * s);
        let tip = add(wrist, d, 60.0);
        // the thumb leads a hanging hand and is on top of a hand held forward
        let u = dir(e.cos(), -e.sin(), -0.45 * s);
        let k = u[0] * d[0] + u[1] * d[1] + u[2] * d[2];
        let u = unit(add(u, d, -k));
        let v = cross(d, u);
        [elbow, wrist, tip, add(u.map(|c| c * roll.cos()), v, roll.sin() * s)]
    }
    fn bones(&self, who: &Person) -> Bones {
        // forward, down, to the left hand of the person -> space
        let dir = |yaw: f32, f: f32, y: f32, s: f32| -> V3 { [f * yaw.sin() + s * yaw.cos(), y, f * yaw.cos() - s * yaw.sin()] };
        let b = who.build;
        let hy = self.yaw - self.twist * 0.35;
        let sy = self.yaw + self.twist;
        let side = |i: usize| if i == 0 { -1.0f32 } else { 1.0 };
        // the legs of a broad thing come out of its bottom, not out of the air beside it
        let apart = if matches!(who.kind, Kind::Thing(_)) { b.min(1.2) } else { b };
        let hip: [V3; 2] = std::array::from_fn(|i| dir(hy, 0.0, 10.0, side(i) * 48.0 * apart));
        let mut knee = hip;
        let mut ankle = hip;
        let mut toe = hip;
        for i in 0..2 {
            let [a, out, bend, foot] = self.legs[i];
            let (o, s) = (out.cos(), out.sin() * side(i));
            knee[i] = add(hip[i], dir(hy, a.sin() * o, a.cos() * o, s), 252.0 * who.tall);
            let k = a - bend;
            ankle[i] = add(knee[i], dir(hy, k.sin() * o, k.cos() * o, s * 0.6), 246.0 * who.tall);
            // short legs lift the heel less, so the foot tips less, or its toes would go into the ground
            let q = (k + foot) * who.tall.min(1.0) + PI / 2.0;
            toe[i] = add(ankle[i], dir(hy + side(i) * 0.22, q.sin(), q.cos(), 0.0), 84.0);
        }
        let (l, m, k) = (self.lean, self.side, who.trunk);
        let chest = dir(self.yaw, l.sin() * 160.0 * k, -l.cos() * 160.0 * k, m.sin() * 160.0 * k);
        let l2 = l * 1.25;
        let neck = add(chest, dir(self.yaw, l2.sin(), -l2.cos(), m.sin()), 132.0 * k);
        let shoulder: [V3; 2] =
            std::array::from_fn(|i| add(neck, dir(sy, -l2.sin() * 54.0, 62.0 * who.trunk.min(1.0) + side(i) * m * 60.0, side(i) * (71.0 * b + 50.0 * who.muscle)), 1.0));
        let mut elbow = shoulder;
        let mut wrist = shoulder;
        let mut tip = shoulder;
        let mut thumb = shoulder;
        for i in 0..2 {
            [elbow[i], wrist[i], tip[i], thumb[i]] = self.arm_bones(who, i, self.arms[i], shoulder[i]);
        }
        let head = add(neck, dir(self.yaw, l2.sin() * 60.0 + 16.0, -116.0 * who.head.powf(0.7) - 12.0, m.sin() * 70.0), 1.0);
        Bones { hip, knee, ankle, toe, chest, neck, shoulder, elbow, wrist, tip, thumb, head, yaw: self.yaw }
    }
}

/// The convex outline of a shape, wider by `e` all around.
fn fatter(s: &Shape, e: f32) -> Shape {
    hull(s.pts.iter().flat_map(|z| [[-e, 0.0], [e, 0.0], [0.0, -e], [0.0, e]].map(|d| p(z[0] + d[0], z[1] + d[1]))).collect())
}
/// What `draw_between` was given.
type Add<'a> = Option<&'a mut dyn FnMut(&mut Art, Gap)>;
/// Lets it paint in the scene; says whether there was anything.
fn fill_gap(a: &mut Art, gap: Gap, scene: Aff, f: &mut dyn FnMut(&mut Art, Gap)) -> bool {
    let (view, lines) = (std::mem::replace(&mut a.view, scene), a.lines);
    a.lines = 940_000 + gap as i32 * 2_000;
    let wet = a.touched(|a| f(a, gap));
    (a.view, a.lines) = (view, lines);
    wet
}

/// Places on a round head: angle around it, height, distance from its axis.
struct Skull {
    yaw: f32,
    nod: f32,
}
impl Skull {
    /// How far it is turned from us, -PI to PI.
    fn turn(&self) -> f32 {
        wrapped(self.yaw)
    }
    /// No face to be seen.
    fn gone(&self, a: &mut Art) -> bool {
        gate!(a, 0, self.turn().abs() > 2.0)
    }
    fn at(&self, angle: f32, y: f32, r: f32) -> (P, f32) {
        let (x, z) = (r * (angle + self.yaw).sin(), r * (angle + self.yaw).cos());
        let (s, c) = self.nod.sin_cos();
        ([x, y * c - z * s], z * c + y * s)
    }
    /// The parts of a ring around the head from one angle to another that lie nearer to us than `deep`, `n` steps each. They end exactly
    /// where the head hides them, so nothing jumps when it turns.
    fn seen(&self, from: f32, to: f32, y: f32, r: f32, deep: f32) -> Vec<(f32, f32)> {
        let (s, c) = self.nod.sin_cos();
        let k = (deep - y * s) / (r * c).max(1e-3);
        if k >= 1.0 {
            return vec![];
        }
        let (half, mid) = (if k <= -1.0 { PI } else { k.acos() }, -self.turn());
        (-1..=2).map(|z| mid + z as f32 * 2.0 * PI).map(|m| (from.max(m - half), to.min(m + half))).filter(|q| q.1 - q.0 > 1e-3).collect()
    }
}

/// Outlines of the head seen from the front, half from the side, from the side. The same sixteen points.
const HEAD: [[P; 16]; 3] = [
    [
        [0., -118.],
        [60., -106.],
        [92., -62.],
        [96., -12.],
        [94., 18.],
        [87., 44.],
        [71., 73.],
        [40., 102.],
        [0., 114.],
        [-40., 102.],
        [-71., 73.],
        [-87., 44.],
        [-94., 18.],
        [-96., -12.],
        [-92., -62.],
        [-60., -106.],
    ],
    [
        [2., -120.],
        [62., -106.],
        [92., -66.],
        [88., -14.],
        [93., 16.],
        [89., 42.],
        [77., 70.],
        [58., 98.],
        [32., 111.],
        [-8., 101.],
        [-46., 77.],
        [-70., 48.],
        [-86., 18.],
        [-100., -14.],
        [-100., -64.],
        [-62., -108.],
    ],
    [
        [-4., -120.],
        [58., -108.],
        [89., -68.],
        [84., -12.],
        [108., 29.],
        [91., 44.],
        [90., 61.],
        [83., 94.],
        [60., 109.],
        [16., 98.],
        [-12., 79.],
        [-40., 60.],
        [-78., 36.],
        [-106., -4.],
        [-111., -60.],
        [-68., -110.],
    ],
];
fn head_line(yaw: f32) -> Vec<P> {
    let u = (yaw.abs() / (PI / 2.0)).min(1.0) * 2.0;
    let sgn = if yaw < 0.0 { -1.0 } else { 1.0 };
    // a parabola through the three drawings, so nothing jerks in the middle
    let (a, b, c) = ((u - 1.0) * (u - 2.0) / 2.0, u * (2.0 - u), u * (u - 1.0) / 2.0);
    let v: Vec<P> = (0..16)
        .map(|i| [sgn * (HEAD[0][i][0] * a + HEAD[1][i][0] * b + HEAD[2][i][0] * c), HEAD[0][i][1] * a + HEAD[1][i][1] * b + HEAD[2][i][1] * c])
        .collect();
    v
}

/// One lock of hair: angle, end height, width, distance of the tip, sideways bend.
type Lock = (f32, f32, f32, f32, f32);
fn locks(style: Hair) -> Vec<Lock> {
    let d = PI / 180.0;
    let mut o: Vec<Lock> = vec![];
    let ring = |o: &mut Vec<Lock>, from: f32, to: f32, n: i32, end: f32, wide: f32, out: f32| {
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            o.push((lerp(from, to, u) * d, end + (hash(i, 3, 5) - 0.5) * 16.0, wide, out, (hash(i, 4, 5) - 0.5) * 10.0));
        }
    };
    let fringe = |o: &mut Vec<Lock>, end: f32| {
        for (a, e, w, b) in [
            (-56.0, 14.0, 44.0, 6.0),
            (-38.0, -4.0, 46.0, 9.0),
            (-18.0, -12.0, 46.0, 12.0),
            (2.0, -16.0, 44.0, 13.0),
            (22.0, -10.0, 46.0, 12.0),
            (42.0, -2.0, 44.0, 6.0),
            (58.0, 12.0, 42.0, 0.0),
        ] {
            o.push((a * d, e + end, w, 101.0, b));
        }
    };
    match style {
        Hair::Bald => {}
        Hair::Bob => {
            for i in 0..8 {
                let u = (i as f32 + 0.5) / 8.0;
                let end = [84.0, 96.0, 90.0, 99.0, 94.0, 100.0, 89.0, 85.0][i];
                o.push((lerp(88.0, 272.0, u) * d, end, 80.0 + 12.0 * hash(i as i32, 7, 5), 104.0, if i % 2 == 0 { 7.0 } else { -9.0 }));
            }
            fringe(&mut o, -14.0);
            o.push((-82.0 * d, 86.0, 56.0, 108.0, 9.0));
            o.push((82.0 * d, 86.0, 56.0, 108.0, -9.0));
        }
        Hair::Short => {
            // close at the sides and the back, in front brushed up and to one side
            ring(&mut o, 110.0, 250.0, 9, 28.0, 56.0, 90.0);
            ring(&mut o, 76.0, 108.0, 3, -10.0, 34.0, 94.0);
            ring(&mut o, 252.0, 284.0, 3, -10.0, 34.0, 94.0);
            for (a, e, w, b) in [
                (-62.0, -36.0, 40.0, 4.0),
                (-46.0, -58.0, 50.0, 10.0),
                (-28.0, -68.0, 56.0, 16.0),
                (-8.0, -72.0, 58.0, 20.0),
                (13.0, -70.0, 58.0, 20.0),
                (34.0, -62.0, 52.0, 14.0),
                (54.0, -44.0, 44.0, 4.0),
            ] {
                o.push((a * d, e, w, 95.0, b));
            }
            o.push((-72.0 * d, 16.0, 24.0, 96.0, 0.0));
            o.push((72.0 * d, 16.0, 24.0, 96.0, 0.0));
        }
        Hair::Long => {
            for i in 0..9 {
                let u = (i as f32 + 0.5) / 9.0;
                let long = [236.0, 274.0, 250.0, 290.0, 262.0, 284.0, 246.0, 278.0, 232.0][i];
                o.push((lerp(88.0, 272.0, u) * d, long, 82.0 + 14.0 * hash(i as i32, 7, 5), 116.0, if i % 2 == 0 { 20.0 } else { -16.0 }));
            }
            fringe(&mut o, -14.0);
            o.push((-82.0 * d, 172.0, 46.0, 110.0, 16.0));
            o.push((82.0 * d, 172.0, 46.0, 110.0, -16.0));
        }
        Hair::Tail => {
            ring(&mut o, 86.0, 274.0, 11, 22.0, 56.0, 104.0);
            fringe(&mut o, -20.0);
            o.push((-72.0 * d, 58.0, 24.0, 108.0, 8.0));
            o.push((72.0 * d, 58.0, 24.0, 108.0, -8.0));
        }
        Hair::Curly => {}
    }
    o
}

/// What lags behind: offsets of loose things in units of the figure, and the turn the hair still has.
#[derive(Default)]
struct Loose {
    hair: P,
    hair_yaw: f32,
    cloth: P,
    scarf: P,
}

impl Person {
    pub fn new() -> Person {
        Person {
            kind: Kind::Human,
            gaze: Gaze::Full,
            jaw: 0.0,
            long: 0.0,
            skin: Mat::new("#f2b48e").shade("#cf7a68", "#8a4456").lit("#ffdcb8").rough(0.05).flow(0.9, 70.0, 18.0),
            hair: Mat::new("#5a3434").shade("#3a2034", "#1e1026").lit("#b8704c").rough(0.3).flow(1.3, 80.0, 6.0),
            style: Hair::Bob,
            iris: hex("#7a4a28"),
            top: Mat::new("#e8a02c").shade("#b8602c", "#5e2c3c").lit("#ffd77a").rough(0.22).flow(1.2, 80.0, 9.0),
            legs: Mat::new("#3c4a78").shade("#262c56", "#141432").lit("#7a8cc0").rough(0.25).flow(1.4, 80.0, 8.0),
            shoes: Mat::new("#f0e6d2").shade("#a894a8", "#4c3c5c").rough(0.15),
            wear: Wear::Sweater,
            shirt: Mat::new("#efe4d0").shade("#a898ac", "#54486a").rough(0.15),
            scarf: None,
            bag: None,
            head: 1.0,
            build: 1.0,
            muscle: 0.0,
            tall: 1.0,
            trunk: 1.0,
            arm: 1.0,
            line: 6.0,
            nose: 1.0,
            eyes: 1.0,
            lashes: 1.0,
            brows: 1.0,
            age: 0.0,
            lips: None,
            freckles: false,
            beard: false,
            moustache: 0.0,
            stubble: 0.0,
            glasses: false,
            mitts: false,
            shades: None,
            low: Low::Pants,
            hose: None,
            hat: None,
            headset: None,
            pattern: None,
            print: None,
            gloves: None,
        }
    }

    /// Poses are made for legs of the usual length. With others the hips move so that the lower foot stays where it was;
    /// who sits stays on the seat, and short legs dangle.
    fn stands(&self, pose: &Pose) -> Pose {
        let down = pose.legs.map(|[a, out, bend, _]| (252.0 * a.cos() + 246.0 * (a - bend).cos()) * out.cos());
        let (least, most) = (pose.legs[0][0].min(pose.legs[1][0]), pose.legs[0][2].max(pose.legs[1][2]));
        let sits = smooth(0.9, 1.25, least) * (1.0 - smooth(1.75, 2.1, most));
        let mut q = *pose;
        q.at[1] += (1.0 - self.tall) * down[0].max(down[1]) * (1.0 - sits) * q.size;
        q
    }
    /// Where a hand is in the scene: put things there. 0 right, 1 left.
    pub fn hand(&self, pose: &Pose, i: usize) -> P {
        let pose = &self.stands(pose);
        let q = self.touches(&pose.bones(self), i, self.grip(pose, i).tip);
        p(pose.at[0] + q[0] * pose.size, pose.at[1] + q[1] * pose.size)
    }
    /// The arm that brings the palm, `palm` past the wrist, to `w`, a point of the picture as seen from the shoulder: straight from the measures of its bones, without
    /// a choice between two ways, so that it never jumps. The hand comes in front of the body the further it goes from where it was; the elbow
    /// points out and down, or where it points in `start`.
    fn reaches(&self, q: &Pose, i: usize, w: P, start: &[V3; 2], palm: f32, elbow: Option<f32>) -> [f32; 6] {
        let (sn, cs) = (q.yaw + q.twist).sin_cos();
        let s = if i == 0 { -1.0f32 } else { 1.0 };
        let (ahead, out): (V3, V3) = ([sn, 0.0, cs], [s * cs, 0.0, -s * sn]);
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        // forearm and hand are one bone, bent at the wrist: this long, and it points so much aside of the forearm
        let hand = q.arms[i][4];
        let (far, aside) = (146.0 * self.trunk * self.arm + palm * hand.cos(), palm * hand.sin());
        let (l1, l2) = (160.0 * self.trunk * self.arm, far.hypot(aside));
        let [first, rest] = *start;
        let gone = smooth(20.0, 190.0, dist(w, flat2(rest)));
        let (f, o) = (lerp(dot(rest, ahead), dot(rest, ahead).max(105.0), gone), lerp(dot(rest, out), 25.0, gone));
        let r = w[0] - (f * ahead[0] + o * out[0]);
        let mut z = (f + ahead[0] * r) * ahead[2] + (o + out[0] * r) * out[2];
        // an arm cannot fold up altogether: near the shoulder the hand comes out of the picture towards the side where the chest is
        let (flat, least, most) = (w[0].hypot(w[1]), 0.62 * l1, (l1 + l2) * 0.99);
        // seen from the side the chest is on neither: there it may fold up, and nothing pushes it from one side to the other at once
        let chest = ahead[2] + 0.6 * out[2];
        let bound = if flat < least { (least * least - flat * flat).sqrt() } else { (least - flat) * 6.0 };
        let bound = lerp(-1.3 * most, bound, smooth(0.0, 0.5, chest.abs()));
        z = if chest >= 0.0 { z.max(bound) } else { z.min(-bound) };
        // no further than it is long: first it goes less deep, then it is stretched
        let deep = (most * most - flat * flat).max(0.0).sqrt();
        let k = (most / flat.max(1.0)).min(1.0);
        let to: V3 = [w[0] * k, w[1] * k, z.clamp(-deep, deep)];
        let (d, along) = (dot(to, to).sqrt(), unit(to));
        let c = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
        let own = add(first, unit(rest), -dot(first, unit(rest)));
        let pole: V3 = std::array::from_fn(|z| match elbow {
            None => out[z] + [0.0, 0.7, 0.0][z] + own[z] * 1.5 / l1,
            Some(high) => out[z] * lerp(0.3, 1.3, high) + [0.0, lerp(1.0, 0.0, high), 0.0][z] - ahead[z] * 0.15,
        });
        let side = unit(add(pole, along, -dot(pole, along)));
        let elbow: V3 = std::array::from_fn(|z| l1 * (along[z] * c + side[z] * (1.0 - c * c).sqrt()));
        let angles = |v: V3| (dot(v, ahead).atan2(v[1]), dot(v, out).clamp(-1.0, 1.0).asin());
        let ((a, away), (e, turn)) = (angles(unit(elbow)), angles(unit(add(to, elbow, -1.0))));
        // the same turn has two numbers: those that follow each other smoothly
        let a = if a < -1.9 { a + 2.0 * PI } else { a };
        let bend = if e - a < -1.6 { e - a + 2.0 * PI } else { e - a };
        [a - q.lean * 0.6, away, bend - aside.atan2(far), turn, hand, q.arms[i][5]]
    }
    /// Bring a hand to a point of the scene: the arm finds its own way, starting from how it is in `pose`. It keeps to one way of
    /// reaching, so a pose and a point that move smoothly give an arm that moves smoothly. What is too far away it points at.
    pub fn touch(&self, pose: &mut Pose, i: usize, to: P) {
        self.touch_with(pose, i, to, None)
    }
    /// `elbow`: 0 low at the ribs, 1 out to the side; `None` finds it from how the arm is in `pose`.
    pub(super) fn touch_with(&self, pose: &mut Pose, i: usize, to: P, elbow: Option<f32>) {
        let stands = self.stands(pose);
        let (mut b, tip) = (stands.bones(self), self.grip(pose, i).tip);
        let from = b.shoulder[i];
        let start = [b.elbow[i], b.wrist[i]].map(|v| add(v, from, -1.0));
        let goal = p((to[0] - stands.at[0]) / pose.size, (to[1] - stands.at[1]) / pose.size);
        // The palm lies beside the bone, and a hand that points at us is not as short in the picture as it is: so look where it comes and aim
        // that much past the point. Some soft steps, always the same number of them: near its own shoulder an arm has no exact answer, there it
        // stays close to the point and does not jump about in search of a better one
        let palm = tip[0] * 0.48;
        let start = [start[0], add(start[1], add(b.tip[i], b.wrist[i], -1.0), palm / 60.0)];
        let mut miss = |g: P| {
            let arm = self.reaches(&stands, i, g, &start, palm, elbow);
            [b.elbow[i], b.wrist[i], b.tip[i], b.thumb[i]] = stands.arm_bones(self, i, arm, from);
            let h = self.touches(&b, i, tip);
            // a hand that points at us or away from us turns about at a touch: there one does not ask where it lies
            let flat = smooth(0.1, 0.35, dist(flat2(b.tip[i]), flat2(b.wrist[i])) / 60.0);
            (p(h[0] - goal[0], h[1] - goal[1]), flat, arm)
        };
        let to = p(goal[0] - from[0], goal[1] - from[1]);
        let mut aim = p(0.0, 0.0);
        let mut arm = pose.arms[i];
        for _ in 0..16 {
            let k = 20.0 / (400.0 + aim[0] * aim[0] + aim[1] * aim[1]).sqrt();
            let (d, flat, now) = miss(p(to[0] + aim[0] * k, to[1] + aim[1] * k));
            arm = now;
            aim = p(lerp(aim[0] * 0.7, aim[0] - 0.3 * d[0], flat), lerp(aim[1] * 0.7, aim[1] - 0.3 * d[1], flat));
        }
        pose.arms[i] = arm;
    }
    /// The hand closes round a handle, a stick, a bar, a knob: `at` is where, `along` the direction of the handle in the picture (0 lies, PI/2
    /// stands), `thick` how thick it is in the scene. The fingers go across it, the grip follows from the thickness. What it holds is painted
    /// in `Gap::Held`; when it turns, `along` turns and the hand goes with it.
    pub fn grab(&self, pose: &mut Pose, i: usize, at: P, along: f32, thick: f32) {
        self.grab_with(pose, i, at, along, thick, None)
    }
    pub(super) fn grab_with(&self, pose: &mut Pose, i: usize, at: P, along: f32, thick: f32, elbow: Option<f32>) {
        let t = thick / pose.size;
        pose.grip[i] = if t < 9.0 { PINCH } else if t < 50.0 { FIST } else { HOLD };
        // the hand points away from the shoulder, across the handle; when the arm goes along the handle, neither side is better
        let from = pose.bones(self).shoulder[i];
        let way = p(at[0] - pose.at[0] - from[0] * pose.size, at[1] - pose.at[1] - from[1] * pose.size);
        let n = p(-along.sin(), along.cos());
        let side = (n[0] * way[0] + n[1] * way[1]) / way[0].hypot(way[1]).max(1.0);
        let side = 2.0 * smooth(-0.35, 0.35, side) - 1.0;
        let n = p(n[0] * side, n[1] * side);
        // something thick is taken by its near edge: the thumb lies in front of it, the fingers behind
        let deep = (thick / 2.0 - 26.0 * pose.size).max(0.0);
        let at = p(at[0] - n[0] * deep, at[1] - n[1] * deep);
        // how far the wrist bends for that: its angles are tried, and the good ones share, so that nothing jumps. A bend with which the hand no
        // longer gets there is not good
        let (mut sum, mut all) = (0.0, 0.0);
        for k in -5..=5 {
            let bend = k as f32 * 0.21;
            let mut q = *pose;
            q.arms[i][4] = bend;
            self.touch_with(&mut q, i, at, elbow);
            let b = self.stands(&q).bones(self);
            let d = p(b.tip[i][0] - b.wrist[i][0], b.tip[i][1] - b.wrist[i][1]);
            let good = (d[0] * n[0] + d[1] * n[1]) / 60.0;
            let h = self.hand(&q, i);
            let miss = (h[0] - at[0]).hypot(h[1] - at[1]) / pose.size;
            let w = ((good - 0.12 * bend * bend - (miss / 40.0).powi(2)) / 0.03).exp().max(1e-9);
            sum += w * bend;
            all += w;
        }
        pose.arms[i][4] = sum / all;
        self.touch_with(pose, i, at, elbow);
    }
    /// The middle of the head in the scene.
    pub fn face_at(&self, pose: &Pose) -> P {
        self.on_head(pose).go(p(0.0, 0.0))
    }
    /// The head of the pose: how it is turned, and from its measures to the scene.
    fn head_of_pose(&self, pose: &Pose) -> (Skull, Aff) {
        let pose = &self.stands(pose);
        let b = pose.bones(self);
        let (skull, hold) = match self.kind {
            Kind::Thing(k) => {
                let [x, y, z] = k.face;
                (self.thing_look(&k, pose, &b), self.thing_frame(&k, &b).mul(Aff::at(p(x, y), pose.head[2] * 0.6, z, z)))
            }
            Kind::Own(k) => self.own_head(&k, pose, &b),
            _ => self.skull(pose, &b),
        };
        (skull, Aff::at(pose.at, 0.0, pose.size, pose.size).mul(hold))
    }
    /// The frame of the head in the scene: its middle is (0, 0), its radius about 100, the chin points down along y. It moves, tilts and
    /// grows with the head: `a.with(who.on_head(&q), |a| ...)` paints a crown, a flower, a sticking plaster. On a thing it is the face.
    pub fn on_head(&self, pose: &Pose) -> Aff {
        self.head_of_pose(pose).1
    }
    /// The frame in which a living thing is painted, in the scene: what `Thing::paint` draws at (x, y) is at `who.on_thing(&q).go(p(x, y))`.
    /// Sparks, a cable, a flag on it: they move, lean and stretch with it.
    pub fn on_thing(&self, pose: &Pose) -> Aff {
        let Kind::Thing(k) = self.kind else { panic!("on_thing() is for Person::thing()") };
        let pose = &self.stands(pose);
        Aff::at(pose.at, 0.0, pose.size, pose.size).mul(self.thing_frame(&k, &pose.bones(self)))
    }
    /// A place on the round of the head, in the frame of `on_head`: `angle` around it (0 the nose, PI/2 the left ear of the person,
    /// PI the back), `y` from -100 the top to 100 the chin, `far` from the axis (100 is the skin, more stands off).
    /// The second number says how much it is on our side, 1 to -1: below 0 it is behind the head, paint it in `Gap::Neck` or before the figure.
    pub fn around_head(&self, pose: &Pose, angle: f32, y: f32, far: f32) -> (P, f32) {
        let (q, z) = self.head_of_pose(pose).0.at(angle, y, far);
        (q, z / far.max(1.0))
    }
    /// Foot `i` flat on a place `ahead` of the hips and `down` below them (units of the figure), the knee bends as it must: for sitting down,
    /// getting up, stairs, a foot on a ball. `down` is at most `44.0 + 498.0 * tall`, that is a stretched leg.
    pub fn step_to(&self, pose: &mut Pose, i: usize, ahead: f32, down: f32) {
        let (a, bend) = knee(ahead / self.tall, (down - 44.0) / self.tall);
        pose.legs[i] = [a, pose.legs[i][1], bend, bend - a];
    }
    /// The hips in the scene. Those of short or long legs (`tall`) are not at `pose.at`: the feet stay on the ground, the hips come lower or higher.
    pub fn hips(&self, pose: &Pose) -> P {
        self.stands(pose).at
    }
    /// Shoulder, elbow and wrist of arm `i` in the scene: to lay something of your own along an arm, a sleeve, a snake, a bandage, or to join
    /// a body you draw yourself to the hands of the engine.
    pub fn arm_at(&self, pose: &Pose, i: usize) -> [P; 3] {
        let q = self.stands(pose);
        let b = q.bones(self);
        [b.shoulder[i], b.elbow[i], b.wrist[i]].map(|v| p(q.at[0] + v[0] * q.size, q.at[1] + v[1] * q.size))
    }
    /// The tip of the nose in the scene.
    pub fn nose_at(&self, pose: &Pose) -> P {
        let (y, far, less) = match self.kind {
            Kind::Beast(k) if k.beak.is_some() => (48.0, 112.0 + 64.0 * k.muzzle, 0.86),
            Kind::Beast(k) => (34.0, 86.0 + 62.0 * k.muzzle, 0.86),
            _ => (34.0, 100.0, 0.76),
        };
        self.on_face(pose, y, far, less)
    }
    /// Where the lips are in the scene: bring the rim of a cup there.
    pub fn mouth_at(&self, pose: &Pose) -> P {
        let (y, far, less) = match self.kind {
            Kind::Beast(k) if k.beak.is_some() => (56.0, 100.0 + 60.0 * k.muzzle, 0.86),
            Kind::Beast(k) => (68.0, 78.0 + 58.0 * k.muzzle, 0.86),
            Kind::Thing(_) | Kind::Own(_) => (51.0, 91.0, 1.0),
            _ => (72.0, 93.0, 0.76),
        };
        self.on_face(pose, y, far, less)
    }
    /// Hand `i` takes a cup, a glass, a can to the lips and tips it. `u` is 0 while it waits and 1 while one drinks: `from` is where the middle of its
    /// rim waits, `size` how large it is. What comes back is its frame for `Gap::Held`: the middle of the rim is (0, 0), the bottom (0, 100), the
    /// sides are at -40 and 40. Set `yaw`, `lean` and `head` first, and call it all the time the cup is in the hand.
    pub fn sip(&self, pose: &mut Pose, i: usize, from: P, size: f32, u: f32) -> Aff {
        let (go, drinks) = (smooth(0.0, 0.75, u), smooth(0.5, 1.0, u));
        pose.head[1] += 0.24 * drinks;
        // seen from the side the edge of the rim is at the lips and the bottom goes up, from the front one sees it straight
        let side = (pose.yaw + pose.head[0]).sin();
        let turn = -1.2 * side * drinks;
        let (s, c) = turn.sin_cos();
        let lips = self.mouth_at(pose);
        let rim = p(lips[0] + 40.0 * side * size * c, lips[1] + 40.0 * side * size * s);
        let out = 200.0 * side * size * go * (1.0 - go);
        let cup = Aff::at(p(lerp(from[0], rim[0], go) + out, lerp(from[1], rim[1], go)), turn, size, size);
        pose.arms[i] = [0.9, 0.35, 1.8, -0.3, 0.0, -0.4];
        pose.grip[i] = HOLD;
        self.touch(pose, i, cup.go(p(0.0, 56.0)));
        cup
    }
    /// Features turn a little less than the head.
    fn on_face(&self, pose: &Pose, y: f32, far: f32, less: f32) -> P {
        let (mut skull, frame) = self.head_of_pose(pose);
        skull.yaw = skull.turn() * less;
        frame.go(skull.at(0.0, y, far).0)
    }
    /// How the head is turned, and the way from its measures to the figure. One nods around the line from ear to ear:
    /// from the front the face goes up and down, from the side the whole head turns in the picture.
    fn skull(&self, pose: &Pose, b: &Bones) -> (Skull, Aff) {
        let yaw = b.yaw + pose.head[0];
        let turn = Skull { yaw, nod: 0.0 }.turn();
        // the features turn a little less than the head, see `face`
        let (s, c) = (turn * lerp(0.76, 1.0, smooth(1.3, PI, turn.abs()))).sin_cos();
        let tilt = pose.head[2] + pose.side * 0.5 + pose.lean * 0.25 * b.yaw.sin() - pose.head[1] * s;
        (Skull { yaw, nod: pose.head[1] * c }, Aff::at(flat2(b.head), tilt, self.head, self.head))
    }
    /// How far the lower foot reaches below the hips: `at.y = ground - reach * size` puts it on the ground.
    pub fn reach(&self, pose: &Pose) -> f32 {
        let b = pose.bones(&Person { tall: 1.0, ..*self });
        (0..2).map(|i| (b.ankle[i][1] + 44.0).max(b.toe[i][1] + 20.0)).fold(0.0, f32::max)
    }

    /// Paint the person at time `t`. `act` gives the pose for any time: hair and cloth look back at where they came from.
    pub fn draw(&self, a: &mut Art, t: f32, act: impl Fn(f32) -> Pose) {
        self.paint(a, t, act, None);
    }
    /// The same with a thing in the hands: `held` paints it in the scene, it comes in front of the body and the sleeves and behind the hands.
    pub fn draw_holding(&self, a: &mut Art, t: f32, act: impl Fn(f32) -> Pose, mut held: impl FnMut(&mut Art)) {
        self.paint(
            a,
            t,
            act,
            Some(&mut |a, gap| {
                if gap == Gap::Held {
                    held(a)
                }
            }),
        );
    }
    /// The same with things in several places: `add` is called once for every [`Gap`], from the back to the front, and paints in the scene
    /// what belongs there. Somebody at a table with a cup: `|a, gap| match gap { Gap::Table => table(a), Gap::Held => cup(a), _ => {} }`.
    pub fn draw_between(&self, a: &mut Art, t: f32, act: impl Fn(f32) -> Pose, mut add: impl FnMut(&mut Art, Gap)) {
        self.paint(a, t, act, Some(&mut add));
    }
    fn paint(&self, a: &mut Art, t: f32, act: impl Fn(f32) -> Pose, add: Add) {
        let shot = a.within();
        let act = |t: f32| self.stands(&act(shot(t)));
        let pose = act(t);
        let s = pose.size;
        let place = |t: f32| {
            // what turns him is he himself and not the camera
            let q = act(t);
            let p = Pose { yaw: pose.yaw + wrapped(q.yaw + q.camera - pose.yaw - pose.camera), ..q };
            let b = p.bones(self);
            [p.at[0] / s + b.head[0], p.at[1] / s + b.head[1], p.yaw + p.head[0], p.at[0] / s + b.chest[0], p.at[1] / s + b.chest[1]]
        };
        let (now, lag, slow) = (place(t), spring(place, t, 2.1, 0.32), spring(place, t, 1.7, 0.45));
        let long = if self.scarf.is_some() { spring(place, t, 1.05, 0.42) } else { now };
        let far = |v: f32, m: f32| m * (v / m).tanh();
        // from here on `t` only moves what is restless by itself
        let now_t = t;
        let t = a.life(t);
        let gust = |k: f32| 0.72 + 0.28 * (t * 8.0 + k).sin() + 0.16 * (t * 13.0 + k * 2.0).sin();
        let loose = Loose {
            hair: p(far(lag[0] - now[0], 120.0) + pose.wind[0] * gust(0.0), far(lag[1] - now[1], 80.0) + pose.wind[1] * gust(1.0)),
            hair_yaw: far(lag[2] - now[2], 0.7),
            cloth: p(far(slow[3] - now[3], 90.0) + pose.wind[0] * 0.6 * gust(2.0), far(slow[4] - now[4], 60.0) + pose.wind[1] * 0.6),
            scarf: {
                let d = p(long[3] - now[3], long[4] - now[4]);
                let drag = lerp(0.3, 1.0, smooth(40.0, 190.0, d[0].hypot(d[1])));
                p(far(d[0], 120.0) * 1.6 * drag + pose.wind[0] * 1.5 * gust(3.0), far(d[1], 70.0) * 1.3 * drag + pose.wind[1] * 1.2)
            },
        };
        let b = pose.bones(self);
        // the lines of a person are the same in every frame, whatever was drawn before
        let (scene, lines) = (a.view, a.lines);
        a.lines = 900_000;
        if crate::steady::NOTES.load(std::sync::atomic::Ordering::Relaxed) {
            self.note(a, &pose, &b);
        }
        let ways = self.ways(a, t, now_t, &act, &loose, scene);
        let mut add = add;
        let mut one = |a: &mut Art| {
            a.lines = 900_000;
            let add: Add = match &mut add {
                Some(f) => Some(&mut **f),
                None => None,
            };
            a.with(Aff::at(pose.at, 0.0, s, s), |a| self.body(a, t, &pose, &b, &loose, add, scene));
        };
        if ways.len() < 2 {
            a.gates.given = ways.into_iter().next().map_or(vec![], |w| w.0);
            one(a);
            a.gates.given.clear();
        } else {
            // a part goes from behind to the front just now, or a hand shows its other side: both pictures, one going over into the other
            let ground = a.before(a.whole());
            let (mut sum, mut all): (Option<Before>, f32) = (None, 0.0);
            for (given, much) in ways {
                a.blend(&ground, 1.0);
                a.gates.given = given;
                one(a);
                all += much;
                if let Some(sum) = &sum {
                    if crate::steady::NOTES.load(std::sync::atomic::Ordering::Relaxed) {
                        a.note_mixed(sum, much / all);
                    }
                    a.blend(sum, 1.0 - much / all);
                }
                sum = Some(a.before(a.whole()));
            }
            a.gates.given.clear();
        }
        a.lines = lines + 1;
    }
    /// What the figure decides (what lies in front, which side one sees) in the moments around this one, and how much each of them counts.
    /// What is decided for a moment only and then taken back, because a hand trembles just where it would change, does not count: more than
    /// half of the time around says what is true. Mostly it is always the same: then the answer is empty.
    fn ways(&self, a: &Art, life: f32, t: f32, act: &impl Fn(f32) -> Pose, loose: &Loose, scene: Aff) -> Vec<(Vec<Choice>, f32)> {
        const STEP: f32 = 0.055 / 4.0;
        // the pictures of so many moments before and after go over into each other, and so many more say what counts there
        const SOFT: i32 = 4;
        const SURE: i32 = 18;
        let mut dry = Art::styled(a.style, 1, 1, 1.0);
        dry.gates.dry = true;
        dry.around = a.around;
        let mut ask = |q: &Pose| {
            dry.gates.made.clear();
            dry.lamps.clear();
            dry.with(Aff::at(q.at, 0.0, q.size, q.size), |a| self.body(a, life, q, &q.bones(self), loose, None, scene));
            dry.gates.made.clone()
        };
        // a jump of the pose is a cut: what is on its other side does not count
        let far = |p: &Pose, q: &Pose| {
            let (b, c) = (p.bones(self), q.bones(self));
            let d = |a: V3, b: V3| (0..3).map(|z| (a[z] - b[z]).powi(2)).sum::<f32>().sqrt();
            (0..2).map(|i| d(b.wrist[i], c.wrist[i]).max(d(b.ankle[i], c.ankle[i]))).fold(d(b.head, c.head), f32::max) > 110.0
                || wrapped(p.head[0] + p.yaw - q.head[0] - q.yaw).abs() > 0.6
        };
        let here = act(t);
        let side = |s: i32| {
            let mut out = vec![];
            let mut last = here;
            for k in 1..=SOFT + SURE {
                let q = act(t + (k * s) as f32 * STEP);
                if far(&last, &q) {
                    break;
                }
                out.push(q);
                last = q;
            }
            out
        };
        let (back, ahead) = (side(-1), side(1));
        let mine = ask(&here);
        let few = [back.last(), ahead.last(), back.get(SOFT as usize - 1), ahead.get(SOFT as usize - 1)];
        if few.iter().flatten().all(|q| ask(q) == mine) {
            return vec![];
        }
        // everything in the order of time
        let zero = back.len() as i32;
        let made: Vec<Vec<Choice>> = back.iter().rev().chain([&here]).chain(&ahead).map(ask).collect();
        let mut keys: Vec<(&'static str, u32, i32)> = vec![];
        for c in made.iter().flatten() {
            if !keys.contains(&c.0) {
                keys.push(c.0);
            }
        }
        let counts = |at: i32| -> Vec<Choice> {
            keys.iter()
                .map(|key| {
                    let (mut yes, mut all) = (0.0, 0.0);
                    for d in -SURE..=SURE {
                        let Some(c) = usize::try_from(at + d).ok().and_then(|i| made.get(i)).and_then(|m| m.iter().find(|c| c.0 == *key)) else {
                            continue;
                        };
                        let much = 0.5 + 0.5 * (d as f32 / (SURE + 1) as f32 * PI).cos();
                        all += much;
                        yes += if c.1 { much } else { 0.0 };
                    }
                    (*key, yes * 2.0 > all)
                })
                .collect()
        };
        // Two pictures in one are seen as a ghost, and the faster it goes the farther apart they are. A quick move hides the change by itself: there
        // it takes hardly more than a frame.
        let moved = |p: &Pose, q: &Pose| {
            let (b, c) = (p.bones(self), q.bones(self));
            let d = |a: V3, b: V3| (0..3).map(|z| (a[z] - b[z]).powi(2)).sum::<f32>().sqrt();
            let turn = 100.0 * wrapped(p.head[0] + p.yaw - q.head[0] - q.yaw).abs();
            (0..2).map(|i| d(b.tip[i], c.tip[i]).max(d(b.wrist[i], c.wrist[i]))).fold(turn, f32::max)
        };
        let near = |v: &[Pose]| v.get(..SOFT as usize).or(Some(v)).and_then(|v| v.last()).copied().unwrap_or(here);
        let soft = (SOFT + 1) as f32 * lerp(1.0, 0.3, smooth(25.0, 90.0, moved(&near(&back), &near(&ahead))));
        let mut out: Vec<(Vec<Choice>, f32)> = vec![(counts(zero), 1.0)];
        for k in (1..=SOFT).flat_map(|k| [-k, k]).filter(|k| (k.abs() as f32) < soft && (0..made.len() as i32).contains(&(zero + k))) {
            let much = 0.5 + 0.5 * (k as f32 / soft * PI).cos();
            let made = counts(zero + k);
            match out.iter_mut().find(|o| o.0 == made) {
                Some(o) => o.1 += much,
                None => out.push((made, much)),
            }
        }
        out
    }

    fn note(&self, a: &mut Art, pose: &Pose, b: &Bones) {
        let q = a.view.go(mix2(pose.at, p(pose.at[0] + b.neck[0] * pose.size, pose.at[1] + b.neck[1] * pose.size), 0.7));
        let head = if let Kind::Thing(_) | Kind::Own(_) = self.kind {
            (p(0.0, 0.0), 0.0)
        } else {
            let h = a.view.mul(Aff::at(pose.at, 0.0, pose.size, pose.size)).mul(self.skull(pose, b).1);
            (h.go(p(0.0, 0.0)), 100.0 * h.scale())
        };
        a.bodies.push(crate::steady::Joints { place: p(q[0] / a.w as f32, q[1] / a.h as f32), head, ..self.joints(pose) });
    }
    /// Where the joints are: give those of all frames to [`crate::steady::jerks`].
    pub fn joints(&self, pose: &Pose) -> crate::steady::Joints {
        let b = pose.bones(self);
        let c = |m: &Mat| m.base.iter().fold(7u32, |n, v| n.wrapping_mul(31).wrapping_add((v * 255.0) as u32));
        // things without clothes differ in where their face is
        let own = match self.kind {
            Kind::Thing(k) => k.face,
            Kind::Own(k) => [(k.paint as usize as u32 & 0xffff) as f32, 0.0, 0.0],
            _ => [0.0; 3],
        };
        let size = [self.tall, self.trunk, self.head, self.build + self.muscle]
            .iter()
            .chain(&own)
            .fold(7u32, |n, v| n.wrapping_mul(31).wrapping_add((v * 255.0) as i32 as u32));
        let who = [c(&self.top), c(&self.skin), c(&self.hair), size].iter().fold(7u32, |n, v| n.wrapping_mul(31).wrapping_add(*v));
        let at = [b.head, b.elbow[0], b.elbow[1], b.wrist[0], b.wrist[1], b.tip[0], b.tip[1], b.ankle[0], b.ankle[1]].map(flat2);
        crate::steady::Joints { who, at, place: p(0.5, 0.5), head: (p(0.0, 0.0), 0.0) }
    }
    fn body(&self, a: &mut Art, t: f32, pose: &Pose, b: &Bones, loose: &Loose, mut own: Add, scene: Aff) {
        let w = self.line;
        let filled = own.is_some();
        let mut more = |a: &mut Art, gap: Gap| own.as_mut().is_some_and(|f| fill_gap(a, gap, scene, f));
        let flat = |v: V3| p(v[0], v[1]);
        let shadowed = |m: &Mat, k: f32| Mat { light: mixc(m.light, m.base, k), base: mixc(m.base, m.dark, k), dark: mixc(m.dark, m.deep, k), ..*m };
        let near = if gate!(a, 0, b.shoulder[0][2] >= b.shoulder[1][2]) { 0 } else { 1 };
        let turned = b.yaw.sin().abs();
        // an arm goes behind the body when its elbow and hand are behind the chest
        let hidden = |i: usize| (i != near && turned > 0.4 && b.wrist[i][2] < b.wrist[near][2] + 40.0) || b.wrist[i][2].max(b.elbow[i][2]) < -70.0;
        let hidden = [0, 1].map(|i| gate!(a, i, hidden(i)));
        let behind = |i: usize| hidden[i];
        let late = [0, 1].map(|i| gate!(a, i, b.wrist[i][1].min(b.tip[i][1]) < b.neck[1] - 20.0));
        let (skull, hold) = self.skull(pose, b);
        if let Kind::Thing(k) = self.kind {
            return self.whole_thing(a, &k, t, pose, b, &mut more);
        }
        if let Kind::Own(k) = self.kind {
            return self.whole_own(a, &k, t, pose, b, loose, &mut more);
        }
        let away = gate!(a, 0, b.yaw.cos() < -0.2);
        let gone = skull.gone(a);
        if !away {
            self.tail(a, b, pose, loose, t);
        }
        if !away {
            a.with(hold, |a| {
                self.hair_mass(a, false, &skull, loose, t);
                self.coat(a, false, &skull, &pose.face, loose, t);
            });
        }
        let arms: Vec<Arm> = (0..2).map(|i| self.arm(b, i).decided(a, i)).collect();
        for i in 0..2 {
            if behind(i) {
                self.paint_arm(a, pose, b, i, &arms[i], &shadowed(&self.top, 0.45 * turned), &shadowed(&self.hide(), 0.4 * turned), Grown::Free);
            }
        }
        // the hands of the far arms, before body and legs come over them
        let round = |i: usize| {
            let (x, y) = (b.wrist[i][0], b.wrist[i][1]);
            [x - 130.0, y - 130.0, x + 130.0, y + 130.0]
        };
        let bare = [0, 1].map(|i| (filled && behind(i)).then(|| a.before(a.part_of(round(i), 0.0))));
        if let (Some(m), false) = (&self.scarf, away) {
            self.scarf_end(a, m, b, loose, t);
        }
        if let (Some(m), false) = (&self.bag, away) {
            self.backpack(a, m, pose, b, loose);
        }
        let cloth = self.cloth(pose, b, loose);
        a.lines = 910_200;
        self.legs(a, pose, b, 0.5 * turned, cloth.as_ref());
        a.lines = 910_100;
        // from the front the chin lies over the neck, from behind the neck grows out of the head
        let foot = flat(add(b.neck, [0.0, 34.0, 0.0], 1.0));
        // whoever trains has hardly any neck between shoulders and jaw
        let wide = |u: f32| 54.0 * self.head.min(1.0) + self.muscle * lerp(62.0, 30.0, smooth(0.0, 0.8, u));
        // a machine wears its head on a pipe: that ends under the head from every side
        let pipe = matches!(self.kind, Kind::Robot(_));
        if gone && !pipe {
            a.with(hold, |a| {
                if away {
                    self.coat(a, false, &skull, &pose.face, loose, t);
                }
                self.head_of(a, &skull, pose, loose, t)
            });
            // hair hides where the neck begins; in fur it only just reaches into the head
            let top = hold.go(p(-8.0 * skull.yaw.sin(), if matches!(self.kind, Kind::Beast(_)) { 92.0 } else { 50.0 }));
            let way = line(&[foot, mix2(flat(b.neck), top, 0.45), top]);
            a.form(&[&limb(&way, wide, 0.0, 0.4)], &self.skin.round(20.0), Some((top, mix2(top, flat(b.neck), 0.35))));
            for e in sides(&way, wide) {
                a.pen(&e.part(0.0, 0.62), w * 0.9, a.side(&self.skin));
            }
        } else {
            let way = line(&[foot, mix2(flat(b.neck), flat(b.head), 0.3), mix2(flat(b.neck), flat(b.head), 0.8)]);
            let neck = limb(&way, wide, 0.1, 0.1);
            a.obj(&neck, &shadowed(&self.skin, 0.22).round(20.0), w);
            // the chin keeps the light off its upper part only, or the neck looks like a red collar
            let under = mix2(flat(b.neck), flat(b.head), 0.36);
            a.clip(&neck, |a| a.soft(&oval(under, 46.0, 30.0), self.skin.deep, 0.5, 9.0));
            if gone {
                a.with(hold, |a| self.head_of(a, &skull, pose, loose, t));
            }
        }
        if let Some(d) = &cloth {
            self.skirt(a, d);
        }
        let front: Vec<usize> = (0..2).filter(|i| !behind(*i)).collect();
        let trunk = self.torso(a, pose, b, loose, &front.iter().map(|i| &arms[*i]).collect::<Vec<_>>());
        if cloth.is_none() {
            self.lap(a, pose, b, 0.5 * turned);
        }
        if let (Some(d), true) = (&cloth, self.gown()) {
            self.belt(a, d);
        }
        more(a, Gap::Body);
        if let Some(m) = &self.scarf {
            self.scarf_loop(a, m, b);
        }
        for &i in &front {
            if !late[i] {
                self.paint_arm(a, pose, b, i, &arms[i], &self.top, &self.hide(), Grown::On(&trunk));
            }
        }
        // The table hides the arms as far as the elbow, the lower arms lie on it. So they are painted once more, and only they.
        let elbow = |a: &Art, i: usize| a.peek(arms[i].upper.line.at(0.8));
        let old = [elbow(a, 0), elbow(a, 1)];
        let table = more(a, Gap::Table);
        // where the table hides the upper arm, the lower one is closed by a line at the elbow
        let alone = [0, 1].map(|i| table && elbow(a, i) != old[i]);
        let lower = |a: &mut Art, i: usize| {
            let far = if i == near { 0.0 } else { 0.45 * turned };
            let (top, skin) = (shadowed(&self.top, far), shadowed(&self.hide(), far));
            for (k, s) in self.forearm(a, pose, b, i, &arms[i]).iter().enumerate() {
                let shut = alone[i] && k == 0;
                if shut {
                    a.lines = 903_500 + i as i32;
                    a.contour(s, &top, w * 1.9);
                }
                a.clip(&if shut { s.clone() } else { fatter(s, w * 1.2) }, |a| {
                    self.paint_arm(a, pose, b, i, &arms[i], &top, &skin, Grown::On(&trunk))
                });
            }
        };
        // an arm that hangs down stays under the table; one with its hand high up lies on it, also when it reaches less far ahead
        let ahead = |i: usize| (b.wrist[i][0] - b.shoulder[i][0]) * b.yaw.sin() + (b.wrist[i][2] - b.shoulder[i][2]) * b.yaw.cos();
        let low = [0, 1].map(|i| gate!(a, i, ahead(i) < lerp(25.0, 75.0, smooth(150.0, 260.0, (b.wrist[i][1] - b.shoulder[i][1]) / self.trunk))));
        let under = [0, 1].map(|i| table && !late[i] && low[i]);
        if table {
            for i in (0..2).filter(|i| !under[*i] && !late[*i]) {
                lower(a, i);
            }
        }
        // from behind the end of the scarf hangs under the hair, but over a backpack
        if let (Some(m), true, None) = (&self.scarf, away, &self.bag) {
            self.scarf_end(a, m, b, loose, t);
        }
        more(a, Gap::Neck);
        a.with(hold, |a| {
            self.put_headset(a, &skull, false);
            if away {
                self.hair_mass(a, false, &skull, loose, t);
                if !gone {
                    self.coat(a, false, &skull, &pose.face, loose, t);
                }
            }
            if gone {
                self.coat(a, true, &skull, &pose.face, loose, t);
                self.hair_mass(a, true, &skull, loose, t);
            } else {
                self.head_of(a, &skull, pose, loose, t);
            }
            // a band goes over a cap or a woolly hat, and under everything that is higher or wider
            let over = self.hat.is_none_or(|h| matches!(h.0, Hat::Beanie | Hat::Cap));
            if !over {
                self.put_headset(a, &skull, true);
            }
            self.put_hat(a, &skull, loose);
            if over {
                self.put_headset(a, &skull, true);
            }
        });
        more(a, Gap::Head);
        for &i in &front {
            if late[i] && alone[i] {
                lower(a, i);
            } else if late[i] {
                self.paint_arm(a, pose, b, i, &arms[i], &self.top, &self.hide(), Grown::Over(&trunk));
            }
        }
        // a thing in the hands lies over the sleeves, and the fingers over the thing
        let still = [0, 1].map(|i| bare[i].as_ref().map(|_| a.before(a.part_of(round(i), 0.0))));
        if more(a, Gap::Held) {
            for i in (0..2).filter(|i| !under[*i]) {
                if let (Some(bare), Some(still)) = (&bare[i], &still[i]) {
                    // the hand on the far side reaches past the body: its fingers go over the thing just where the thing has covered them
                    a.back_over(bare, still, |a| self.palm(a, pose, b, i, &shadowed(&self.hide(), 0.4 * turned), Seen::Again));
                } else {
                    self.palm(a, pose, b, i, &self.hide(), Seen::Again);
                }
            }
        }
        if let (Some(m), true) = (&self.bag, away) {
            self.backpack(a, m, pose, b, loose);
        }
        if let (Some(m), true, Some(_)) = (&self.scarf, away, &self.bag) {
            self.scarf_end(a, m, b, loose, t);
        }
        if away {
            self.tail(a, b, pose, loose, t);
        }
    }

    /// The top. The sleeves in front of it grow out of the same body, so there is no seam at the shoulder.
    fn torso(&self, a: &mut Art, pose: &Pose, b: &Bones, loose: &Loose, arms: &[&Arm]) -> Shape {
        let w = self.line;
        a.lines = 901_000;
        let (sy, hy) = (b.yaw + pose.twist, b.yaw - pose.twist * 0.35);
        let coat = self.wear == Wear::Coat;
        let (spine, fit) = self.spine(b);
        let rings = self.rings();
        // half the width of the trunk with its muscles, for what lies on it
        let around = |u: f32| half(lerp(hy, sy, u), 86.0 * self.build * self.girth(u), 62.0 * self.build.sqrt() * lerp(1.0, self.girth(u), 0.55));
        let (mut l, mut r) = (vec![], vec![]);
        for &(u, wide, deep, ahead) in rings {
            let v = fit(u);
            let (q, q0, e) = (spine.at(v), spine.at((v - 0.03).max(0.0)), spine.at((v + 0.03).min(1.0)));
            let q = p(q[0] + ahead * lerp(hy, sy, u).sin(), q[1]);
            let d = dist(q0, e).max(1e-3);
            let n = p(-(e[1] - q0[1]) / d, (e[0] - q0[0]) / d); // to the right of a spine that goes up
                                                                // a broad person has no broader neck
            let broad = lerp(self.build, lerp(self.build, 1.0, 0.8), smooth(0.93, 1.0, u));
            let h = half(lerp(hy, sy, u), wide * broad * self.girth(u), deep * broad.sqrt() * lerp(1.0, self.girth(u), 0.55));
            let hang = (1.0 - u / if coat { 0.62 } else { 0.4 }).max(0.0).powf(1.3)
                * match self.wear {
                    Wear::Coat => 1.0,
                    Wear::Dress | Wear::Robe => 0.0,
                    _ => 0.35,
                };
            let sw = p(loose.cloth[0] * 0.6 * hang, loose.cloth[1] * 0.3 * hang);
            let (kl, kr) = (if sw[0] < 0.0 { 1.0 } else { 0.35 }, if sw[0] > 0.0 { 1.0 } else { 0.35 });
            r.push(p(q[0] + n[0] * h + sw[0] * kr, q[1] + n[1] * h + sw[1] * kr));
            l.push(p(q[0] - n[0] * h + sw[0] * kl, q[1] - n[1] * h + sw[1] * kl));
        }
        // the hem is a corner, not a bag
        let hem = |k: f32| {
            let c = mix2(l[0], r[0], k);
            p(c[0], c[1] + 26.0 * k * (1.0 - k) * 4.0 * 0.5)
        };
        let mut pts = vec![l[0], l[0], hem(0.25), hem(0.5), hem(0.75), r[0], r[0]];
        pts.extend(&r[1..]);
        pts.extend(l[1..].iter().rev());
        let s = blob(&pts);
        let bare = self.wear == Wear::Tank;
        let m = if bare { self.hide() } else { self.top }.round(46.0);
        a.contour(&s, &m, w * 1.9);
        for v in arms {
            for s in v.all() {
                a.contour(s, &m, w * 1.9);
            }
        }
        let mut all = vec![&s];
        all.extend(arms.iter().map(|v| &v.upper.shape));
        a.form(&all, &m, None);
        let (dark, lift) = (self.top.dark, mixc(self.top.base, self.top.light, 0.7));
        let k = sy.sin();
        // a place on the trunk: how high from the hem to the neck, how far to the side
        let at = |u: f32, x: f32| {
            let q = spine.at(fit(u));
            p(q[0] + x * around(u), q[1])
        };
        if bare {
            // the neck grows out of the shoulders, there is no line between them
            let (n, r) = (flat2(b.neck), 25.0 * self.head.min(1.0) + 22.0 * self.muscle);
            let root = limb(&line(&[n.add2(0.0, 60.0), n, n.add2(4.0 * sy.sin(), -34.0)]), |_| 2.0 * r, 1.0, 0.0);
            a.form(&[&root, &s], &m, Some((n.add2(0.0, -34.0), n.add2(0.0, 4.0))));
            self.tank(a, &s, &all, &at, sy);
        } else if self.muscle > 0.2 && matches!(self.wear, Wear::Tee | Wear::Shell) {
            self.chest(a, &s, &at, sy, self.top.dark);
        }
        if let (Some(f), false) = (self.pattern, bare) {
            let place = |u: f32, x: f32| at(1.0 - u, x);
            let long = dist(at(0.0, 0.0), at(1.0, 0.0));
            self.printed(a, f, &s, &m, Cloth::new(Part::Trunk, sy, [long, 2.0 * around(0.6), 14.0], &place));
        }
        if self.wear == Wear::Jacket {
            // the shoulders are of another cloth, on the sleeves too
            let seam = |x: f32| at(0.71, x).add2(0.0, 13.0 * (1.0 - x * x) * sy.cos());
            let mut top: Vec<P> = (0..=8).map(|i| seam(lerp(-1.4, 1.4, i as f32 / 8.0))).collect();
            let edge = line(&top);
            top.extend([at(1.0, 1.4).add2(0.0, -60.0), at(1.0, -1.4).add2(0.0, -60.0)]);
            let other = self.shirt.round(46.0).seed(6);
            a.clip(&cut(&top, 0.0, 1), |a| a.form(&all, &other, None));
            for v in arms {
                a.clip(&v.yoke(), |a| a.form(&all, &other, None));
            }
            a.clip(&s, |a| a.pen(&edge, w * 0.75, self.shirt.deep));
        }
        a.clip(&s, |a| {
            let ribbed = matches!(self.wear, Wear::Sweater | Wear::Hoodie);
            if ribbed {
                // the knitted band at the hem
                let (p0, p1) = (l[2], r[2]);
                let band = |v: f32| -> P {
                    let q = mix2(p0, p1, v);
                    p(q[0], q[1] + 13.0 * 4.0 * v * (1.0 - v))
                };
                a.pen(&line(&[band(0.0), band(0.25), band(0.5), band(0.75), band(1.0)]), w * 0.7, self.top.deep);
                for i in 1..12 {
                    // closer together where the body turns away
                    let v = 0.5 - 0.5 * (i as f32 / 12.0 * PI).cos();
                    let (e, f) = (band(v), hem(v));
                    a.pen(&line(&[p(e[0], e[1] + 5.0), mix2(e, f, 0.5), p(f[0], f[1] - 4.0)]), w * 0.45, dark);
                }
            }
            if self.wear == Wear::Shell {
                return self.plates(
                    a,
                    &|u, x| {
                        let q = spine.at(u);
                        p(q[0] + x * around(u), q[1])
                    },
                    sy,
                    b,
                    arms,
                );
            }
            if self.wear == Wear::Jacket {
                self.zips(a, &at, sy);
            }
            // cloth gathers above the hem on the side the body leans to, and hangs from the shoulders
            let fold = |a: &mut Art, q: [P; 3], wide: f32| {
                a.brush(&line(&q), &Brush::of(dark, wide * 1.5).a(0.6).dry(0.1).taper(0.2, 0.75));
                a.brush(&line(&q.map(|v| p(v[0] - wide * 0.8, v[1] - wide * 0.3))), &Brush::of(lift, wide * 0.7).a(0.4).dry(0.2).taper(0.3, 0.7));
            };
            let (b0, b1) = if coat { (0.45, 0.6) } else { (0.14, 0.3) };
            fold(a, [at(b0, 0.92), at(b0 + 0.02, 0.62), at(b0 + 0.055, 0.3)], 9.0);
            fold(a, [at(b0 + 0.02, -0.92), at(b0 + 0.03, -0.66), at(b0 + 0.07, -0.42)], 8.0);
            fold(a, [at(b1, 0.95), at(b1 - 0.02, 0.72), at(b1 - 0.01, 0.5)], 7.0);
            for v in arms {
                // from the armpit across the chest
                let q = v.upper.line.at(0.4);
                let c = spine.at(0.6);
                let e = p(q[0] + (c[0] - q[0]) * 0.3, q[1] + 14.0);
                fold(a, [e, p(lerp(e[0], c[0], 0.35), e[1] + 22.0), p(lerp(e[0], c[0], 0.5), e[1] + 56.0)], 8.0);
            }
            // what hangs over the chest darkens it
            let q = p(b.neck[0] + 10.0 * k, b.neck[1] + if self.scarf.is_some() { 40.0 } else { 16.0 });
            a.soft(&oval(q, 74.0, 26.0), m.deep, if bare { 0.35 } else { 0.5 }, 9.0);
            for v in arms {
                // a naked shoulder throws no shadow on itself
                for s in &v.all()[if bare { 2 } else { 1 }..] {
                    a.soft(&s.mv(5.0, 9.0), self.top.deep, 0.42, 7.0);
                }
            }
            let front = sy.cos();
            if self.wear == Wear::Hoodie && gate!(a, 0, front > 0.1) {
                let c = |u: f32, x: f32| at(u, (x * front + 0.75 * k).clamp(-0.98, 0.98));
                let pocket = blob(&[
                    c(0.17, -0.62),
                    c(0.17, -0.62),
                    c(0.165, 0.0),
                    c(0.17, 0.62),
                    c(0.17, 0.62),
                    c(0.3, 0.6),
                    c(0.42, 0.34),
                    c(0.42, 0.34),
                    c(0.42, -0.34),
                    c(0.42, -0.34),
                    c(0.3, -0.6),
                ]);
                a.obj(&pocket, &self.top.round(9.0), w * 0.7);
            }
            if coat && gate!(a, 0, front > 0.0) {
                let c = |u: f32, x: f32| at(u, (x * front + 0.8 * k).clamp(-0.98, 0.98));
                let sw = loose.cloth[0] * 0.4;
                let shirt =
                    blob(&[c(1.0, -0.36), c(1.0, 0.36), c(0.86, 0.17), c(0.68, 0.07), c(0.6, 0.04), c(0.6, 0.02), c(0.68, -0.03), c(0.86, -0.14)]);
                a.obj(&shirt, &self.shirt.round(8.0), w * 0.8);
                a.pen(&line(&[c(0.975, -0.3), c(0.94, -0.12), c(0.93, 0.02), c(0.94, 0.14), c(0.975, 0.3)]), w * 0.6, self.shirt.deep);
                // closed down to the last button, then it opens on the lining
                a.pen(&line(&[c(0.63, 0.04), c(0.5, 0.06), c(0.36, 0.07)]), w * 0.95, a.ink);
                let slit = blob(&[
                    c(0.37, 0.07),
                    c(0.37, 0.07),
                    c(0.2, 0.15).add2(sw * 0.5, 0.0),
                    c(0.0, 0.3).add2(sw, 0.0),
                    c(-0.05, 0.3).add2(sw, 20.0),
                    c(-0.05, -0.1).add2(sw, 20.0),
                    c(0.0, -0.1).add2(sw, 0.0),
                    c(0.2, 0.01).add2(sw * 0.5, 0.0),
                ]);
                let lining = Mat { light: self.top.dark, base: mixc(self.top.dark, self.top.deep, 0.6), dark: self.top.deep, ..self.top };
                a.obj(&slit, &lining.round(20.0), w * 0.8);
                for (s, x) in [(-1.0, -0.36), (1.0, 0.36)] {
                    let lapel = blob(&[
                        c(1.02, x),
                        c(1.02, x),
                        c(0.93, x + 0.34 * s),
                        c(0.86, x + 0.3 * s),
                        c(0.7, 0.06 * s),
                        c(0.7, 0.06 * s),
                        c(0.86, 0.15 * s),
                    ]);
                    a.obj(&lapel, &self.top.round(8.0).seed(5), w * 0.75);
                }
                for u in [0.55, 0.41] {
                    a.obj(&oval(c(u, 0.22), 7.0, 7.0), &Mat::of(self.top.deep).round(5.0), w * 0.4);
                }
            }
        });
        // lines that are there only from the front must not change the hand of what comes after them
        a.lines = 901_200;
        if self.bag.is_some() && gate!(a, 0, sy.cos() > 0.15) {
            self.straps(a, &s, &at, sy);
        }
        a.lines = 901_250;
        // collar or hood
        let c = p(b.neck[0], b.neck[1] + 6.0);
        match self.wear {
            Wear::Jacket => self.high_collar(a, c, sy),
            Wear::Hoodie => {
                let hood = blob(&[
                    p(c[0] - 62.0 - 20.0 * k, c[1] + 8.0),
                    p(c[0] - 46.0 - 30.0 * k, c[1] - 26.0),
                    p(c[0] + 46.0 - 30.0 * k, c[1] - 26.0),
                    p(c[0] + 62.0 - 20.0 * k, c[1] + 8.0),
                    p(c[0] + 34.0 + 10.0 * k, c[1] + 34.0),
                    p(c[0] + 14.0 * k, c[1] + 48.0),
                    p(c[0] - 34.0 + 10.0 * k, c[1] + 34.0),
                ]);
                a.obj(&hood, &self.top.round(18.0).seed(8), w);
                let hole = oval(p(c[0] + 8.0 * k, c[1] - 12.0), 38.0, 22.0);
                a.obj(&hole, &Mat::of(self.top.deep).round(2.0), w * 0.6);
                let q = add(b.neck, b.head, 0.0);
                let _ = q;
                a.obj(
                    &limb(
                        &line(&[p(c[0] + 4.0 * k, c[1] + 6.0), p(c[0] + 6.0 * k, c[1] - 14.0), p(c[0] + 10.0 * k, c[1] - 40.0)]),
                        |_| 52.0,
                        0.35,
                        0.1,
                    ),
                    &Mat { light: self.skin.base, base: self.skin.dark, dark: self.skin.deep, ..self.skin }.round(18.0),
                    0.0,
                );
                let on = smooth(0.12, 0.4, sy.cos());
                if on > 0.0 {
                    for x in [-18.0f32, 18.0] {
                        let q = p(c[0] + x * sy.cos() + 26.0 * k, c[1] + 34.0);
                        let sw = loose.cloth[0] * 0.25;
                        a.pen(&line(&[q, p(q[0] + sw * 0.4, q[1] + 34.0), p(q[0] + sw, q[1] + 66.0)]), w * 1.2 * on, self.top.deep);
                        a.pen(&line(&[q, p(q[0] + sw * 0.4, q[1] + 34.0), p(q[0] + sw, q[1] + 66.0)]), w * 0.6 * on, self.shirt.base);
                    }
                }
            }
            Wear::Sweater | Wear::Tee | Wear::Dress | Wear::Robe | Wear::Shell => {
                let thick = self.wear == Wear::Sweater;
                let r = if thick { 40.0 } else { 38.0 };
                let ring = line(&[
                    p(c[0] - r, c[1] - 6.0),
                    p(c[0] - r * 0.6 + 4.0 * k, c[1] + 9.0),
                    p(c[0] + 6.0 * k, c[1] + 14.0),
                    p(c[0] + r * 0.6 + 4.0 * k, c[1] + 9.0),
                    p(c[0] + r, c[1] - 6.0),
                ]);
                a.bent(&limb(&ring, |_| if thick { 21.0 } else { 13.0 }, 0.5, 0.5), &self.top.round(8.0).seed(9), w * 0.9);
            }
            Wear::Tank => {}
            Wear::Coat => {
                // stands around the neck, high at the back, open in front
                for (from, to) in (Skull { yaw: sy, nod: 0.0 }).seen(0.55, 2.0 * PI - 0.55, 0.0, 1.0, -0.12) {
                    let run: Vec<P> = (0..=20)
                        .map(|i| lerp(from, to, i as f32 / 20.0))
                        .map(|an| {
                            p(
                                c[0] - 4.0 * k + 37.0 * (an + sy).sin(),
                                c[1] - 6.0 - 17.0 * (0.5 - 0.5 * an.cos()) + 12.0 * (1.0 - smooth(0.55, 1.2, an.min(2.0 * PI - an))),
                            )
                        })
                        .collect();
                    a.lines = 901_260 + (from > PI) as i32;
                    a.fade(smooth(0.0, 0.3, to - from), |a| a.bent(&limb(&line(&run), |_| 25.0, 0.4, 0.4), &self.top.round(9.0).seed(9), w * 0.9));
                }
            }
        }
        s
    }
    /// How much broader muscles make the trunk, from the hips (0) to the neck (1).
    fn girth(&self, u: f32) -> f32 {
        1.0 + self.muscle * (0.66 * smooth(0.22, 0.8, u) - 0.06 * smooth(0.5, 0.2, u) - 0.2 * smooth(0.9, 1.0, u))
    }
    /// A place on the round of the trunk: `an` 0 is the middle of the chest, PI the spine. And how much we see of it.
    fn round_him(at: &dyn Fn(f32, f32) -> P, sy: f32, u: f32, an: f32) -> (P, f32) {
        (at(u, (an + sy).sin()), (an + sy).cos())
    }
    /// The edges of the muscles on chest and belly, or the groove of the spine.
    fn chest(&self, a: &mut Art, trunk: &Shape, at: &dyn Fn(f32, f32) -> P, sy: f32, c: C) {
        let (w, on) = (self.line, smooth(0.2, 0.7, self.muscle));
        a.lines = 901_300;
        a.clip(trunk, |a| {
            let stroke = |a: &mut Art, way: &[(f32, f32)], wide: f32| {
                let v: Vec<(P, f32)> = way.iter().map(|(u, an)| Self::round_him(at, sy, *u, *an)).collect();
                // it goes round the side with the body and thins out there
                let seen = v.iter().map(|q| q.1).fold(1.0f32, f32::min);
                let k = smooth(-0.05, 0.35, seen);
                a.lines += 1;
                if k > 0.0 {
                    a.pen(&line(&v.iter().map(|q| q.0).collect::<Vec<_>>()), wide * k, c);
                }
            };
            for s in [-1.0f32, 1.0] {
                stroke(a, &[(0.655, s * 0.1), (0.615, s * 0.42), (0.64, s * 0.8), (0.72, s * 1.05)], w * 0.8 * on);
                for u in [0.46, 0.33] {
                    stroke(a, &[(u, s * 0.08), (u - 0.012, s * 0.28), (u + 0.012, s * 0.46)], w * 0.55 * on);
                }
                stroke(a, &[(0.82, PI - s * 0.2), (0.7, PI - s * 0.55), (0.6, PI - s * 0.75)], w * 0.6 * on);
            }
            stroke(a, &[(0.8, 0.0), (0.72, 0.0), (0.62, 0.0)], w * 0.6 * on);
            stroke(a, &[(0.84, PI), (0.6, PI), (0.3, PI)], w * 0.6);
        });
    }
    /// A shirt without sleeves over naked shoulders: low in front and under the arms, two straps.
    fn tank(&self, a: &mut Art, trunk: &Shape, all: &[&Shape], at: &dyn Fn(f32, f32) -> P, sy: f32) {
        let w = self.line;
        // muscles are the same skin above the cloth
        if self.muscle > 0.2 {
            self.chest(a, trunk, at, sy, mixc(self.hide().dark, self.hide().deep, 0.4));
        }
        // how high the cloth reaches at an angle around the body
        let edge = |an: f32| {
            let z = wrapped(an).abs();
            let front = 0.77 + 0.36 * (z / 0.36).powi(2);
            let back = 0.85 + 0.3 * ((PI - z) / 0.36).powi(2);
            let side = lerp(1.16, 0.62, smooth(0.36, 1.0, z)).max(lerp(1.16, 0.62, smooth(PI - 0.36, PI - 1.0, z)));
            front.min(back).min(side)
        };
        let n = 72;
        let rim: Vec<P> = (0..=n)
            .map(|i| {
                let x = (i as f32 / n as f32 * PI - PI / 2.0).sin();
                at(edge(x.asin() - sy), x * 1.04)
            })
            .collect();
        let rim = Shape { pts: rim, closed: false };
        let mut cloth = rim.pts.clone();
        cloth.extend([at(0.0, 1.5).add2(0.0, 80.0), at(0.0, -1.5).add2(0.0, 80.0)]);
        let cloth = Shape { pts: cloth, closed: true };
        a.lines = 901_340;
        a.clip(trunk, |a| {
            a.soft(&cloth.mv(0.0, -5.0), self.hide().deep, 0.35, 5.0);
            a.clip(&cloth, |a| a.form(all, &self.top.round(46.0), None));
            if let Some(f) = self.pattern {
                let place = |u: f32, x: f32| at(1.0 - u, x);
                let (long, wide) = (dist(at(0.0, 0.0), at(1.0, 0.0)), dist(at(0.4, -1.0), at(0.4, 1.0)));
                self.printed(a, f, &cloth, &self.top, Cloth::new(Part::Trunk, sy, [long, wide, 14.0], &place));
            }
            a.pen(&rim, w * 0.9, a.side(&self.top));
            if self.muscle > 0.2 {
                a.clip(&cloth, |a| self.chest(a, trunk, at, sy, mixc(self.top.dark, self.top.deep, 0.3)));
            }
        });
    }
    /// What one sees on a jacket: the zip under its flap, pockets, the drawn-in hem, a mark on the chest. `at` is a place on the trunk.
    fn zips(&self, a: &mut Art, at: &dyn Fn(f32, f32) -> P, sy: f32) {
        let (w, front, k) = (self.line, sy.cos(), sy.sin());
        let (dark, deep) = (self.top.dark, self.top.deep);
        let hem: Vec<P> = (0..=6).map(|i| (i as f32 / 3.0 - 1.0, i)).map(|(x, _)| at(0.052, x).add2(0.0, 12.0 * (1.0 - x * x))).collect();
        a.pen(&line(&hem), w * 0.7, deep);
        // x counts from the zip, over the round of the body
        let c = |u: f32, x: f32| at(u, (x * front.abs() + 0.8 * k * front.signum()).clamp(-0.99, 0.99));
        let (on, behind) = (smooth(0.06, 0.34, front), smooth(0.2, 0.45, -front));
        if on <= 0.0 {
            // a seam down the back
            if behind > 0.0 {
                a.pen(&line(&[c(0.68, 0.0), c(0.4, 0.0), c(0.06, 0.0)]), w * 0.5 * behind, dark);
            }
            return;
        }
        let w = w * on;
        for (s, from) in [(-1.0f32, 0.62f32), (1.0, 0.62)] {
            let (p0, p1) = (c(0.19, from * s), c(0.42, (from - 0.17) * s));
            a.pen(&line(&[p0, mix2(p0, p1, 0.5).add2(2.0 * s, 0.0), p1]), w * 1.3, deep);
            a.pen(&line(&[p1, p1.add2(-1.0, 15.0)]), w * 1.1, self.shirt.light);
        }
        let way = |x: f32| line(&[c(0.0, x), c(0.25, x), c(0.5, x), c(0.75, x), c(1.0, x)]);
        a.pen(&way(0.0), w * 2.0, deep);
        a.pen(&way(0.0), w * 0.55, mixc(self.shirt.light, [1.0; 3], 0.3));
        a.pen(&way(0.11), w * 0.55, dark);
        // three small peaks
        let m = c(0.8, 0.52);
        let f = front.max(0.4);
        let peaks = [p(-17.0, 8.0), p(-8.0, -7.0), p(-3.0, 1.0), p(4.0, -12.0), p(17.0, 8.0)].map(|q| p(m[0] + q[0] * f, m[1] + q[1]));
        a.tone(&cut(&peaks, 0.0, 1), self.top.base, on);
    }
    /// The bands of the backpack over the shoulders.
    fn straps(&self, a: &mut Art, trunk: &Shape, at: &dyn Fn(f32, f32) -> P, sy: f32) {
        let Some(m) = self.bag else { return };
        let (front, k) = (sy.cos(), sy.sin());
        a.clip(trunk, |a| {
            for s in [-1.0f32, 1.0] {
                let c = |u: f32, x: f32| at(u, (x * s * front + 0.62 * k).clamp(-1.05, 1.05));
                let way = line(&[c(1.0, 0.4), c(0.93, 0.5), c(0.78, 0.56), c(0.6, 0.6), c(0.46, 0.86)]);
                a.obj(&tube(&way, |u| lerp(23.0, 17.0, u) * front.max(0.6)), &m.round(6.0).seed(4), self.line * 0.7);
                let q = way.at(0.62);
                a.tone(&board(q[0] - 9.0 * front, q[1] - 5.0, 18.0 * front, 10.0, 0.0, 1), m.deep, 0.9);
            }
        });
    }
    /// A hood on the back and a collar that is shut up to the chin.
    fn high_collar(&self, a: &mut Art, c: P, sy: f32) {
        let (w, k, front) = (self.line, sy.sin(), sy.cos());
        let hood = self.top.round(24.0).seed(8);
        let behind = gate!(a, 0, front <= -0.25);
        if !behind {
            let q = p(c[0] - 34.0 * k, c[1] - 8.0);
            let back = 1.0 + 0.1 * k.abs();
            let s = blob(&[
                p(q[0] - 82.0 * back, q[1] + 12.0),
                p(q[0] - 62.0, q[1] - 24.0),
                p(q[0], q[1] - 34.0),
                p(q[0] + 62.0, q[1] - 24.0),
                p(q[0] + 82.0 * back, q[1] + 12.0),
                p(q[0] + 40.0, q[1] + 30.0),
                p(q[0] - 40.0, q[1] + 30.0),
            ]);
            a.obj(&s, &hood, w);
        }
        let (r, y0, y1) = (47.0, c[1] + 17.0, c[1] - 34.0);
        let x = c[0] + 5.0 * k;
        let s = blob(&[
            p(x - r - 4.0, y0 - 12.0),
            p(x - r, y1 + 4.0),
            p(x - r, y1 + 4.0),
            p(x, y1 + 12.0),
            p(x + r, y1 + 4.0),
            p(x + r, y1 + 4.0),
            p(x + r + 4.0, y0 - 12.0),
            p(x + 24.0, y0 + 2.0),
            p(x, y0 + 5.0),
            p(x - 24.0, y0 + 2.0),
        ]);
        a.obj(&s, &self.shirt.round(20.0).seed(9), w);
        let on = smooth(0.05, 0.3, front);
        if on > 0.0 {
            let z = x + 40.0 * k;
            let way = line(&[p(z - 2.0 * k, y0 + 6.0), p(z, (y0 + y1) / 2.0 + 6.0), p(z, y1 + 10.0)]);
            a.clip(&s, |a| {
                a.pen(&way, w * 1.9 * on, self.shirt.deep);
                a.pen(&way, w * 0.55 * on, mixc(self.shirt.light, [1.0; 3], 0.3));
            });
            a.pen(&line(&[p(z, y1 + 14.0), p(z + 1.0, y1 + 32.0)]), w * 1.3 * on, self.top.base);
        }
        if behind {
            let q = p(c[0] - 20.0 * k, c[1]);
            let s = blob(&[
                p(q[0] - 50.0, q[1] - 26.0),
                p(q[0] + 50.0, q[1] - 26.0),
                p(q[0] + 76.0, q[1] + 6.0),
                p(q[0] + 58.0, q[1] + 58.0),
                p(q[0], q[1] + 86.0),
                p(q[0] - 58.0, q[1] + 58.0),
                p(q[0] - 76.0, q[1] + 6.0),
            ]);
            a.obj(&s, &hood, w);
            a.clip(&s, |a| {
                let fold = |d: f32| line(&[p(q[0] - 60.0, q[1] - 14.0 + d), p(q[0], q[1] + 20.0 + d * 1.6), p(q[0] + 60.0, q[1] - 14.0 + d)]);
                a.pen(&fold(0.0), w * 0.8, self.top.deep);
                a.brush(&fold(17.0), &Brush::of(self.top.dark, 13.0).a(0.6).dry(0.1).taper(0.3, 0.3));
                a.pen(&line(&[p(q[0], q[1] + 24.0), p(q[0], q[1] + 90.0)]), w * 0.5, self.top.dark);
            });
        }
    }
    fn legs(&self, a: &mut Art, pose: &Pose, b: &Bones, dim: f32, cloth: Option<&Drape>) {
        let w = self.line;
        let q = self.build.sqrt();
        let near = if gate!(a, 0, b.hip[0][2] >= b.hip[1][2]) { 0 } else { 1 };
        let far = |m: &Mat| Mat { light: mixc(m.light, m.base, dim), base: mixc(m.base, m.dark, dim), dark: mixc(m.dark, m.deep, dim), ..*m };
        if cloth.is_some() || self.low == Low::Shorts {
            self.bare_legs(a, b, near, &far, cloth);
            if cloth.is_some() {
                return;
            }
        }
        let far_m = &far(&self.legs);
        // shorts are trousers that end above the knee
        let short = self.low == Low::Shorts;
        let cargo = self.low == Low::Cargo;
        // shorts end above the knee also when the thigh points at us and is short
        let share: [f32; 2] = std::array::from_fn(|i| {
            let (h, k, n) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
            let thigh = dist(p(h[0], h[1] - 20.0), k);
            if short { (thigh / (thigh + dist(k, n)).max(1.0) / 0.525).clamp(0.12, 1.0) } else { 1.0 }
        });
        let wide = move |u: f32, i: usize| {
            if short {
                let u = u / share[i];
                return q * (104.0 - 26.0 * (1.0 - smooth(0.0, 0.42, u)) + 6.0 * smooth(0.5, 1.0, u));
            }
            if cargo {
                return q
                    * (lerp(106.0, 99.0, smooth(0.1, 0.5, u)) - 26.0 * (1.0 - smooth(0.0, 0.2, u)) + 7.0 * smooth(0.6, 0.82, u)
                        - 34.0 * smooth(0.86, 0.95, u));
            }
            q * (lerp(104.0, 82.0, smooth(0.08, 0.5, u)) - 26.0 * (1.0 - smooth(0.0, 0.2, u))
                + 5.0 * (-((u - 0.52) / 0.07).powi(2)).exp()
                + 4.0 * smooth(0.6, 1.0, u))
        };
        let parts: Vec<(Shape, Shape)> = (0..2)
            .map(|i| {
                let (h, k, n) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
                let c =
                    line(&[p(h[0], h[1] - 20.0), mix2(h, k, 0.5), mix2(k, mix2(h, n, 0.5), 0.06), mix2(k, n, 0.55), mix2(k, n, 0.99)]).part(0.0, if short { 0.46 * share[i] } else { 1.0 });
                let s = limb(&c, |u| wide(u, i), 1.0, 0.14);
                (c, s)
            })
            .collect();
        for i in [1 - near, near] {
            a.lines = 910_220 + i as i32 * 40;
            if !short {
                self.shoe(a, b, i);
            }
            let m = if i == near { &self.legs } else { far_m };
            a.contour(&parts[i].1, m, w * 1.9);
        }
        // the seat joins them
        let hips = oval(p((b.hip[0][0] + b.hip[1][0]) / 2.0, b.hip[0][1] - 6.0), 72.0 * q * lerp(1.0, 0.7, b.yaw.sin().abs()), 40.0);
        for i in [1 - near, near] {
            a.lines = 910_240 + i as i32 * 40;
            let m = &if i == near { self.legs } else { *far_m }.round(34.0).seed(i as i32 + 7);
            let (c, s) = &parts[i];
            let wide = |u: f32| wide(u, i);
            if i == near {
                a.form(&[s, &hips], m, None);
                let sharp = gate!(a, i, pose.legs[i][2] > 1.15) && !short;
                for e in sides(c, wide) {
                    // the inside of a sharp bend is a corner, not a loop
                    let inside = dist(e.at(0.52), mix2(c.at(0.0), c.at(1.0), 0.5)) < dist(c.at(0.52), mix2(c.at(0.0), c.at(1.0), 0.5));
                    if sharp && inside {
                        a.pen(&e.part(0.17, 0.40), w * 0.95, a.side(m));
                        a.pen(&e.part(0.64, 1.0), w * 0.95, a.side(m));
                    } else {
                        a.pen(&e.part(if short { 0.4 } else { 0.17 }, 1.0), w * 0.95, a.side(m));
                    }
                }
            } else {
                a.form(&[s], m, None);
            }
            if let Some(f) = self.print {
                let long: f32 = c.pts.windows(2).map(|v| dist(v[0], v[1])).sum();
                let place = |u: f32, x: f32| on_limb(c, long, u, wide(u.clamp(0.0, 1.0)) / 2.0 * x);
                self.printed(a, f, s, m, Cloth::new(Part::Leg, b.yaw, [long, 92.0 * q, 0.0], &place));
            }
            a.clip(s, |a| {
                // the top throws a shadow on them, and the near leg on the far one
                let y = match self.wear {
                    Wear::Coat => 214.0 * self.tall,
                    _ => 66.0,
                };
                a.soft(&oval(p(hips.center()[0], y), 118.0 * q, 38.0), m.deep, 0.75, 9.0);
                if i != near {
                    a.soft(&parts[near].1.mv(-6.0, 6.0), m.deep, 0.5, 9.0);
                    a.soft(&parts[near].1.mv(6.0, 6.0), m.deep, 0.5, 9.0);
                }

                let across = |u: f32, x: f32| {
                    let (q, e, f) = (c.at(u), c.at((u - 0.02).max(0.0)), c.at((u + 0.02).min(1.0)));
                    let d = dist(e, f).max(1e-3);
                    let r = wide(u) / 2.0 * x;
                    p(q[0] - (f[1] - e[1]) / d * r, q[1] + (f[0] - e[0]) / d * r)
                };
                if self.wear == Wear::Shell && !short {
                    // a ring at the knee and one above the foot
                    for u in [0.485, 0.565, 0.93] {
                        a.pen(&line(&[across(u, -1.0), across(u + 0.014, 0.0), across(u, 1.0)]), w * 0.8, m.deep);
                    }
                    return;
                }
                if cargo {
                    // a pocket with a flap on the outer side, and the band that gathers the leg above the shoe
                    let out = if i == 0 { -1.0 } else { 1.0 } * if b.yaw.cos() >= 0.0 { 1.0 } else { -1.0 };
                    // it goes round with the leg: from the side the near one is seen in full
                    let mid = if i == near { lerp(out * 0.7, -0.05, b.yaw.sin().abs()) } else { out * 0.9 };
                    // a thigh that points at us shows none
                    let s = smooth(120.0, 190.0, dist(flat2(b.hip[i]), flat2(b.knee[i])));
                    let c = |u: f32, x: f32| across(0.36 + (u - 0.36) * s, mid + x * s);
                    let m2 = m.round(7.0).seed(12);
                    if s > 0.01 {
                        a.obj(&cut(&[c(0.27, -0.5), c(0.27, 0.5), c(0.47, 0.5), c(0.47, -0.5)], 0.0, 3), &m2, w * 0.7 * s);
                        a.obj(&cut(&[c(0.255, -0.56), c(0.255, 0.56), c(0.315, 0.56), c(0.33, 0.0), c(0.315, -0.56)], 0.0, 3), &m2, w * 0.7 * s);
                    }
                    a.pen(&line(&[across(0.925, -1.0), across(0.937, 0.0), across(0.925, 1.0)]), w * 0.8, m.deep);
                }
                // the seam, the turned-up hem, what gathers above the shoe
                a.pen(&line(&[across(0.945, -1.0), across(0.957, 0.0), across(0.945, 1.0)]), w * 0.6, m.deep);
                for (u, x) in [(0.87, 1.0f32), (0.905, -1.0), (0.82, -1.0)] {
                    a.brush(
                        &line(&[across(u, x), across(u + 0.02, x * 0.45), across(u + 0.008, x * -0.25)]),
                        &Brush::of(m.deep, 11.0).a(0.6).dry(0.12).taper(0.1, 0.8),
                    );
                }
                if short {
                    return;
                }
                let bend = pose.legs[i][2];
                let (h, k, n) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
                let mid = mix2(h, n, 0.5);
                let inner = if dist(across(0.52, 1.0), mid) < dist(across(0.52, -1.0), mid) { 1.0 } else { -1.0 };
                let _ = k;
                for (u, x, z) in [(0.49, 0.0, 0.42), (0.53, 0.1, 0.6), (0.56, 0.35, 0.69)] {
                    a.brush(
                        &line(&[across(u, inner), across(lerp(u, z, 0.4), inner * lerp(1.0, x, 0.6)), across(z, inner * x)]),
                        &Brush::of(m.deep, 9.0).a(0.85 * smooth(0.2, 1.0, bend) * (1.0 - smooth(1.0, 1.25, bend))).dry(0.12).taper(0.05, 0.75),
                    );
                }
                a.brush(&line(&[across(0.13, 0.9), across(0.16, 0.4), across(0.17, -0.1)]), &Brush::of(m.dark, 9.0).a(0.7).dry(0.2).taper(0.1, 0.7));
            });
        }
    }
    fn on_thigh(&self, a: &mut Art, f: Pattern, s: &Shape, way: &Shape, wide: f32, m: &Mat, yaw: f32) {
        let long: f32 = way.pts.windows(2).map(|v| dist(v[0], v[1])).sum();
        let place = |u: f32, x: f32| on_limb(way, long, u, wide / 2.0 * x);
        self.printed(a, f, s, m, Cloth::new(Part::Leg, yaw, [long, wide, 0.0], &place));
    }
    /// Who sits and looks our way has his knees before his belly: a thigh that points at us comes out from under the hem and lies over it.
    fn lap(&self, a: &mut Art, pose: &Pose, b: &Bones, dim: f32) {
        let w = self.line;
        let q = self.build.sqrt();
        let near = if gate!(a, 0, b.hip[0][2] >= b.hip[1][2]) { 0 } else { 1 };
        let far = |m: &Mat| Mat { light: mixc(m.light, m.base, dim), base: mixc(m.base, m.dark, dim), dark: mixc(m.dark, m.deep, dim), ..*m };
        let short = self.low == Low::Shorts;
        for i in [1 - near, near] {
            let lift = pose.legs[i][0];
            let ahead = (b.knee[i][2] - b.hip[i][2]) / (252.0 * self.tall);
            if !gate!(a, i, lift > 0.95 && lift < 2.2 && ahead > 0.5 * lift.sin()) {
                continue;
            }
            a.lines = 911_000 + i as i32 * 40;
            let (h, k, n) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
            // 0: it points straight at us, and all one sees of it is the knee
            let long = smooth(0.12, 0.62, dist(h, k) / (252.0 * self.tall));
            let m = if i == near { self.legs } else { far(&self.legs) }.round(34.0).seed(i as i32 + 7);
            let from = mix2(h, k, 0.42);
            let knee = mix2(k, mix2(h, n, 0.5), 0.06);
            if short {
                // the leg comes out of the cloth towards us
                let cloth = limb(&line(&[from, mix2(from, k, 0.5), mix2(h, k, 0.94)]), |u| q * lerp(98.0, 106.0, u), lerp(1.0, 0.1, long), lerp(1.0, 0.16, long));
                a.contour(&cloth, &m, w * 1.9);
                a.paint(&cloth, &m);
                if let Some(f) = self.print {
                    let way = line(&[from, mix2(from, k, 0.5), mix2(h, k, 0.94)]);
                    self.on_thigh(a, f, &cloth, &way, 100.0 * q, &m, b.yaw);
                }
                let own = self.hose.unwrap_or(self.skin);
                let skin = if i == near { own } else { far(&own) }.round(26.0).seed(i as i32 + 7);
                let l = line(&[mix2(h, k, 0.97), k, mix2(k, n, 0.5), n]);
                let s = limb(&l, |u| q * (lerp(74.0, 60.0, smooth(0.0, 0.5, u)) - 17.0 * smooth(0.6, 1.0, u)), 1.0, 0.2);
                let above = limb(&l.part(0.0, 0.5), |_| q * 110.0, 1.0, 0.0);
                a.clip(&above, |a| {
                    a.bent(&s, &skin, w);
                    a.clip(&s, |a| a.soft(&oval(p(k[0], k[1] + 24.0 * q), 24.0 * q, 7.0 * q), skin.dark, 0.6, 5.0));
                });
                continue;
            }
            let wide = |u: f32| q * lerp(98.0, 84.0, smooth(0.0, 0.6, u));
            let l = line(&[from, mix2(from, k, 0.5), knee, mix2(k, n, 0.55), mix2(k, n, 0.99)]);
            let bulge = lerp(0.9, 0.1, long);
            let s = limb(&l, wide, bulge, 0.14);
            // below the knee it is the leg that is painted already
            let below = mix2(k, n, if self.wear == Wear::Coat { 0.99 } else { 0.62 });
            let part = limb(&line(&[from, mix2(from, k, 0.5), knee, mix2(k, n, 0.4), below]), |_| q * 130.0, 1.4, 0.0);
            a.clip(&part, |a| {
                a.contour(&s, &m, w * 1.9);
                a.paint(&s, &m);
                if let Some(f) = self.print {
                    self.on_thigh(a, f, &s, &l, 90.0 * q, &m, b.yaw);
                }
                a.clip(&s, |a| {
                    // the hem throws its shadow on the thigh, and under the knee the cloth gathers
                    a.soft(&oval(from, 60.0 * q, 26.0 * q), m.deep, 0.55 * long, 10.0);
                    let (x, y) = (k[0], k[1] + 30.0 * q);
                    for (d, r) in [(0.0, 30.0), (15.0, 21.0)] {
                        a.brush(
                            &line(&[p(x - r * q, y + d * q - 7.0), p(x, y + d * q + 4.0), p(x + r * q * 0.8, y + d * q - 5.0)]),
                            &Brush::of(m.dark, 8.0).a(0.7 * (1.0 - long)).dry(0.15).taper(0.3, 0.6),
                        );
                    }
                });
            });
        }
    }
    /// Legs in skin or tights, with socks and shoes over them.
    fn bare_legs(&self, a: &mut Art, b: &Bones, near: usize, far: &dyn Fn(&Mat) -> Mat, cloth: Option<&Drape>) {
        let w = self.line;
        let (q, g) = (self.build.sqrt(), self.muscle);
        let wide = move |u: f32| {
            q * (lerp(92.0, 58.0, smooth(0.05, 0.46, u))
                + 5.0 * (-((u - 0.5) / 0.05).powi(2)).exp()
                + (9.0 + 12.0 * g) * (-((u - 0.68) / 0.1).powi(2)).exp()
                + 16.0 * g * smooth(0.46, 0.3, u)
                - 19.0 * smooth(0.72, 1.0, u))
        };
        for i in [1 - near, near] {
            a.lines = 903_000 + i as i32 * 100;
            let own = self.hose.unwrap_or(self.skin);
            let m = if i == near { own } else { far(&own) }.round(26.0).seed(i as i32 + 7);
            let (h, k, n) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
            let c = line(&[h, mix2(h, k, 0.5), mix2(k, mix2(h, n, 0.5), 0.05), mix2(k, n, 0.5), n]);
            // the cloth hides where it begins
            let s = limb(&c.part(0.15, 1.0), |u| wide(0.15 + 0.85 * u), 1.0, 0.2);
            a.bent(&s, &m, w);
            a.clip(&s, |a| {
                // the knee, and what is above throws its shadow
                let (e, f) = (c.at(0.5), c.at(0.56));
                let on = smooth(0.1, 0.45, b.yaw.cos());
                if on > 0.0 {
                    let r = 15.0 * q;
                    a.pen(&line(&[p(e[0] - r, e[1] + 9.0), p(f[0], f[1] + 3.0), p(e[0] + r, e[1] + 7.0)]), w * 0.55 * on, m.dark);
                }
                match cloth {
                    Some(d) => self.hem_shadow(a, d, m.deep),
                    None => a.soft(&oval(c.at(0.46), 66.0 * q, 26.0), m.deep, 0.7, 8.0),
                }
                // a sock, unless there are tights
                if self.hose.is_none() {
                    let white = Mat::of(mixc(self.shoes.base, [1.0; 3], 0.55)).round(12.0);
                    let sock = limb(&c.part(0.86, 1.0), |_| 70.0 * q, 0.1, 0.3);
                    a.obj(&sock, &if i == near { white } else { far(&white) }, w * 0.7);
                }
            });
            self.shoe(a, b, i);
        }
    }
    fn shoe(&self, a: &mut Art, b: &Bones, i: usize) {
        let w = self.line;
        let n = flat2(b.ankle[i]);
        let m = self.shoes.round(18.0);
        let white = mixc(m.base, [1.0; 3], 0.6);
        let d = add(b.toe[i], b.ankle[i], -1.0);
        let along = (d[0].hypot(d[1]) / 84.0).min(1.0); // 1: seen from the side
        let flip = if d[0] >= 0.0 { 1.0 } else { -1.0 };
        // the drawing is turned over where the foot points at us: there it is the same on both sides, and not tilted
        let lift = d[1].atan2(d[0].abs().max(40.0)) * lerp(smooth(0.0, 40.0, d[0].abs()), 1.0, smooth(0.25, 0.6, along));
        // from the front it is short and high, from the side long: one drawing goes over into the other
        let side = [
            p(-32.0, -18.0),
            p(0.0, -30.0),
            p(28.0, -22.0),
            p(52.0, 0.0),
            p(86.0, 8.0),
            p(100.0, 24.0),
            p(95.0, 37.0),
            p(30.0, 38.0),
            p(-32.0, 37.0),
            p(-40.0, 14.0),
        ];
        let front = [
            p(-31.0, -18.0),
            p(0.0, -26.0),
            p(31.0, -18.0),
            p(38.0, 1.0),
            p(41.0, 21.0),
            p(39.5, 36.0),
            p(31.0, 48.0),
            p(0.0, 51.0),
            p(-31.0, 48.0),
            p(-41.0, 21.0),
        ];
        let u = smooth(0.15, 0.85, along);
        let pts: Vec<P> = (0..10).map(|k| mix2(front[k], side[k], u)).collect();
        a.with(Aff::at(n, lift * flip, flip, 1.0), |a| {
            let s = blob(&pts);
            a.obj(&s, &m, w);
            a.clip(&s, |a| {
                let y = lerp(37.0, 25.0, u);
                a.tone(&blob(&[p(-60.0, y), p(0.0, y + 3.0), p(120.0, y), p(120.0, y + 60.0), p(-60.0, y + 60.0)]), white, 1.0);
                a.pen(&line(&[p(-44.0, y - 1.0), p(20.0, y + 3.0), p(104.0, y)]), w * 0.55, m.deep);
                for z in 0..3 {
                    let v = z as f32;
                    let (e, f) = (
                        mix2(p(-13.0, 2.0 + v * 9.0), p(22.0 + v * 13.0, -14.0 + v * 9.0), u),
                        mix2(p(13.0, 2.0 + v * 9.0), p(36.0 + v * 13.0, 0.0 + v * 7.0), u),
                    );
                    a.pen(&line(&[e, mix2(e, f, 0.5), f]), w * 0.65, m.deep);
                }
            });
        });
    }

    fn scarf_loop(&self, a: &mut Art, m: &Mat, b: &Bones) {
        let c = p(lerp(b.neck[0], b.head[0], 0.12), b.neck[1] - 6.0);
        for (dy, r, s) in [(12.0, 68.0, 1), (-13.0, 60.0, 2)] {
            let k = b.yaw.sin();
            let l = line(&[
                p(c[0] - r, c[1] + dy - 6.0 + 8.0 * k),
                p(c[0] - r * 0.5 + 6.0 * k, c[1] + dy + 14.0 + 3.0 * k),
                p(c[0] + r * 0.5 + 6.0 * k, c[1] + dy + 14.0 - 3.0 * k),
                p(c[0] + r, c[1] + dy - 6.0 - 8.0 * k),
            ]);
            let t = tube(&l, |u| 36.0 + 8.0 * (u * PI).sin());
            a.obj(&t, &m.round(16.0).seed(s), self.line);
        }
    }
    fn scarf_end(&self, a: &mut Art, m: &Mat, b: &Bones, loose: &Loose, t: f32) {
        let k = b.yaw.sin();
        let root = p(b.neck[0] - 46.0 * k, b.neck[1] + 10.0);
        let sw = loose.scarf;
        let force = (sw[0].hypot(sw[1]) / 120.0).min(1.0);
        for (n, long, off) in [(0, 330.0, 0.0), (1, 260.0, 1.7)] {
            let mut pts = vec![root];
            let dir = {
                let g = p(sw[0] * 1.6 - 14.0 * k, 90.0 + sw[1] * 0.8 - force * 70.0);
                let l = g[0].hypot(g[1]).max(1.0);
                p(g[0] / l, g[1] / l)
            };
            for i in 1..6 {
                let u = i as f32 / 5.0;
                let wave = (t * 11.0 - u * 5.0 + off).sin() * 34.0 * u * force + (t * 2.0 - u * 2.0 + off).sin() * 6.0 * u;
                pts.push(p(
                    root[0] + dir[0] * long * u - dir[1] * wave,
                    root[1] + dir[1] * long * u + dir[0] * wave + u * u * 46.0 * (1.0 - force * 0.6),
                ));
            }
            let c = line(&pts);
            let s = limb(&c, |u| lerp(38.0, 54.0, u), 1.0, 0.1);
            for z in 0..5 {
                let (e, d) = (c.at(1.0), c.at(0.95));
                let l = dist(e, d).max(1e-3);
                let (f, k) = (p((e[0] - d[0]) / l, (e[1] - d[1]) / l), (z as f32 - 2.0) * 10.5);
                let q = p(e[0] - f[1] * k, e[1] + f[0] * k);
                let end = p(q[0] + f[0] * 24.0 - f[1] * (t * 9.0 + z as f32).sin() * 4.0 * force, q[1] + f[1] * 24.0 + 3.0);
                a.bent(
                    &tube(&line(&[p(q[0] - f[0] * 6.0, q[1] - f[1] * 6.0), mix2(q, end, 0.5), end]), |u| 8.5 - 3.0 * u),
                    &m.round(4.0),
                    self.line * 0.7,
                );
            }
            a.obj(&s, &m.round(13.0).seed(n + 4), self.line);
            let (e, d) = (c.at(0.86), c.at(0.8));
            let l = dist(e, d).max(1e-3);
            let q = p(-(e[1] - d[1]) / l * 24.0, (e[0] - d[0]) / l * 24.0);
            a.pen(&line(&[p(e[0] - q[0], e[1] - q[1]), e, p(e[0] + q[0], e[1] + q[1])]), self.line * 1.6, m.light);
        }
    }

    fn backpack(&self, a: &mut Art, m: &Mat, pose: &Pose, b: &Bones, loose: &Loose) {
        a.lines = 910_500;
        let k = b.yaw.sin();
        // from the side flat against the back and round behind, from behind as wide as the back
        let u = smooth(0.25, 0.9, -b.yaw.cos());
        let sgn = if k < 0.0 { -1.0 } else { 1.0 };
        let back = p(b.chest[0] - lerp(84.0, 40.0, u) * k + loose.cloth[0] * 0.1, b.chest[1] + 6.0 + loose.cloth[1] * 0.35);
        let wide = lerp(k.abs().max(0.35), self.build.sqrt(), u);
        let both = |side: &[P], rear: &[P]| -> Vec<P> { side.iter().zip(rear).map(|(p, q)| mix2(*p, *q, u)).collect() };
        a.with(Aff::at(back, pose.lean * k, wide * sgn, 1.0), |a| {
            let w = self.line;
            a.pen(&arc(p(lerp(10.0, 0.0, u), -110.0), 15.0, 15.0, PI, 2.0 * PI), w * 1.6, m.deep);
            // Exactly from the side it begins where the back ends: when it comes before the body, nothing more of it is seen than just before.
            // The farther we go round, the more of the back it covers.
            let near = |x: f32, first: f32| lerp(first, x, smooth(0.2, 0.62, -b.yaw.cos()));
            let s = blob(&both(
                &[
                    p(near(34.0, 24.0), -112.0),
                    p(-20.0, -116.0),
                    p(-62.0, -84.0),
                    p(-74.0, 0.0),
                    p(-66.0, 82.0),
                    p(-20.0, 98.0),
                    p(near(36.0, -2.0), 92.0),
                    p(near(38.0, 8.0), 0.0),
                ],
                &[p(32.0, -112.0), p(-32.0, -112.0), p(-62.0, -84.0), p(-68.0, 0.0), p(-62.0, 86.0), p(0.0, 101.0), p(62.0, 86.0), p(66.0, -20.0)],
            ));
            a.obj(&s, &m.round(34.0), w);
            // the pocket goes round to the side
            let x = -22.0 * k.abs();
            let q = blob(&both(
                &[p(-30.0, 4.0), p(-72.0, 6.0), p(-84.0, 44.0), p(-72.0, 82.0), p(-28.0, 86.0), p(-28.0, 44.0)],
                &[p(x + 38.0, 6.0), p(x - 38.0, 6.0), p(x - 44.0, 44.0), p(x - 36.0, 84.0), p(x + 36.0, 84.0), p(x + 44.0, 44.0)],
            ));
            a.obj(&q, &m.round(20.0).seed(4), w);
            a.pen(
                &line(&both(&[p(-66.0, -58.0), p(-30.0, -66.0), p(20.0, -66.0)], &[p(-60.0, -56.0), p(x, -46.0), p(60.0, -56.0)])),
                w * 0.7,
                m.deep,
            );
            let zip = both(&[p(-74.0, 28.0), p(-52.0, 26.0), p(-32.0, 26.0)], &[p(x - 40.0, 26.0), p(x, 31.0), p(x + 40.0, 26.0)]);
            a.pen(&line(&zip), w * 0.6, m.deep);
        });
    }

    // ---- head ----
    fn lock_shape(&self, k: &Lock, skull: &Skull, loose: &Loose, t: f32, seed: i32) -> (Shape, f32, Shape) {
        let (an, end, wide, out, bend) = *k;
        let long = ((end + 60.0) / 150.0).max(0.15);
        let sway = (t * 2.3 + seed as f32).sin() * 1.6 * long;
        let sk = |u: f32| Skull { yaw: skull.yaw + loose.hair_yaw * u.min(1.0), nod: skull.nod * (1.0 - 0.25 * u.min(1.0)) };
        let pull = |u: f32| p(loose.hair[0] * u * long.min(1.7) * 0.55, loose.hair[1] * u * long.min(1.7) * 0.4);
        let (r, _) = skull.at(an * 0.5 + PI * 0.06, -119.0, 14.0);
        let (q1, _) = skull.at(an, -99.0, 57.0);
        let (q15, _) = skull.at(an, -68.0, 91.0);
        let near = if self.style == Hair::Short { 0.86 } else { 1.0 };
        // a hat presses the hair flat
        let (near, wide) = if self.covered() { (near * 0.95, wide * 0.8) } else { (near, wide) };
        let (q2, z) = skull.at(an, (end - 30.0).min(-30.0), 108.0 * near);
        let mid = lerp(-30.0, end, 0.55).max((end - 30.0).min(-30.0) + 10.0);
        let (mut q3, _) = sk(0.5 * long).at(an + 0.02, mid, 111.0 * near);
        let (mut q4, _) = sk(long).at(an, end, out);
        let (d, e) = (pull(0.45), pull(1.0));
        q3 = p(q3[0] + d[0] + bend * 0.4 + sway * 0.4, q3[1] + d[1]);
        q4 = p(q4[0] + e[0] + bend + sway, q4[1] + e[1]);
        let mut root = 0.35; // a lock is thin where it grows
        let c = if self.style == Hair::Short && end < -30.0 {
            // up from the crown, over the brow, back to the hairline
            let up = |an: f32, y: f32, r: f32| {
                let q = skull.at(an, y, r).0;
                p(q[0] + d[0] * 0.4, q[1] + d[1] * 0.3)
            };
            let (u1, u2) = (up(an * 0.8, -124.0, 50.0), up(an, -126.0, 78.0).add2(bend * 0.4, 0.0));
            let u3 = up(an, lerp(-126.0, end, 0.55), 103.0).add2(bend, 0.0);
            // a lock that comes straight at us has no way from the crown to the brow: there it begins round, above the brow
            let l = dist(u2, u3).max(1.0);
            let k = smooth(20.0, 70.0, dist(r, u2));
            let s = mix2(p(u2[0] + (u2[0] - u3[0]) / l * 6.0, u2[1] + (u2[1] - u3[1]) / l * 6.0), r, k);
            root = lerp(0.85, 0.35, k);
            line(&[s, mix2(mix2(s, u2, 0.5), u1, k), u2, u3, q4])
        } else if self.style == Hair::Long && end > 100.0 {
            // a wave: in at the neck, out over the shoulder, the tip turns in again
            let wave = 0.9 * bend;
            let (a, b) = (mix2(q2, q4, 0.33), mix2(q2, q4, 0.68));
            line(&[
                r,
                q1,
                q15,
                q2,
                p(a[0] - wave + d[0] * 0.5, a[1] + d[1] * 0.4),
                p(b[0] + wave * 0.9 + e[0] * 0.15, b[1] + e[1] * 0.1),
                p(q4[0] - wave * 0.7, q4[1]),
            ])
        } else {
            line(&[r, q1, q15, q2, q3, q4])
        };
        let tip = if self.style == Hair::Bob && end > 40.0 { 0.78 } else { 0.62 };
        (tube(&c, |u| wide * lerp(root, 1.1, smooth(0.0, 0.35, u)) * (1.0 - smooth(tip, 1.04, u) * 0.93)), z, c)
    }
    fn hair_mass(&self, a: &mut Art, front: bool, skull: &Skull, loose: &Loose, t: f32) {
        // a lock on its way from behind to the front is there twice: both have the same line, or it would jump when one of them goes
        a.own(905_000, |a| match self.under_hat(skull) {
            Some(s) => a.clip(&s, |a| self.all_hair(a, front, skull, loose, t)),
            None => self.all_hair(a, front, skull, loose, t),
        })
    }
    fn all_hair(&self, a: &mut Art, front: bool, skull: &Skull, loose: &Loose, t: f32) {
        let first = a.lines;
        let w = self.line / self.head;
        let m = self.hair.round(24.0);
        let edge = |u: f32| oval(p(0.0, 0.0), lerp(120.0, 40.0, u), lerp(120.0, 40.0, u));
        // how much of a thing is painted before the face and how much behind it, when `on` of it has come round to our side
        let part = |on: f32| if front { on } else { 1.0 - smooth(0.7, 1.0, on) };
        let mut all: Vec<(Shape, f32, Shape, i32)> = vec![];
        // the middle of the forehead lies over the sides, and they over the back: the same in every frame
        let mut order: Vec<(usize, Lock)> = locks(self.style).into_iter().enumerate().collect();
        order.sort_by(|a, b| a.1 .0.cos().total_cmp(&b.1 .0.cos()));
        for (i, k) in order {
            let (s, z, c) = self.lock_shape(&k, skull, loose, t, i as i32);
            // one that just comes from behind to the front is there only in part
            let on = part(smooth(-36.0, 36.0, z));
            if on > 0.001 {
                all.push((s, on, c, i as i32));
            }
        }
        let cap = match self.style {
            // the crown, from which the front locks grow
            Hair::Short if front => Some(oval(p(8.0 * skull.yaw.sin(), -112.0 - 60.0 * skull.nod), 80.0, 38.0)),
            _ if front => None,
            Hair::Short => Some(oval(p(-14.0 * skull.yaw.sin(), -44.0), 97.0, 84.0)),
            _ => Some(oval(p(0.0, -24.0), 108.0, 107.0)),
        };
        if self.style == Hair::Curly {
            let mut balls = vec![];
            for ring in 0..4 {
                for i in 0..13 {
                    let an = i as f32 / 13.0 * 2.0 * PI + ring as f32 * 0.24;
                    let y = [-112.0, -84.0, -46.0, -4.0][ring];
                    let r = [44.0, 92.0, 112.0, 112.0][ring] * if self.covered() { 0.9 } else { 1.0 };
                    let (q, z) = skull.at(an, y, r);
                    let on = smooth(-6.0, 26.0, z);
                    if part(on) > 0.001 && (y < -60.0 || an.cos() < 0.3) {
                        let s = loose.hair;
                        let size = if front { lerp(0.35, 1.0, on) } else { 1.0 };
                        let wide = 37.0 + 6.0 * hash(i, ring as i32, 3);
                        balls.push((
                            oval(p(q[0] + s[0] * 0.14, q[1] + s[1] * 0.12), wide * size, 36.0 * size),
                            i + ring as i32 * 13,
                            if front { smooth(0.0, 0.3, on) } else { part(on) },
                        ));
                    }
                }
            }
            let shut = |a: &mut Art, (s, i, _): &(Shape, i32, f32)| {
                a.lines = first + 100 + i;
                a.paint(s, &m.seed(*i));
                let c = s.center();
                a.pen(&arc(c, 17.0, 16.0, 0.4 + *i as f32, 3.6 + *i as f32), w * 0.5, m.deep);
            };
            for b in balls.iter().filter(|b| b.2 < 0.999) {
                a.lines = first + 10 + b.1;
                a.fade_part(a.part_of(b.0.bounds(), w * 3.0), b.2, |a| {
                    a.contour(&b.0, &m, w * 2.0);
                    shut(a, b);
                });
            }
            for b in balls.iter().filter(|b| b.2 >= 0.999) {
                a.lines = first + 10 + b.1;
                a.contour(&b.0, &m, w * 2.0);
            }
            for b in &balls {
                a.fade_part(a.part_of(b.0.bounds(), w * 3.0), b.2, |a| shut(a, b));
            }
            return;
        }
        if self.style == Hair::Bald {
            return;
        }
        // the tail hangs from the back of the head
        if self.style == Hair::Tail {
            let (r, z) = skull.at(PI, if self.covered() { -8.0 } else { -62.0 }, 100.0);
            let on = part(smooth(-20.0, 20.0, z));
            if on > 0.001 {
                let e = p(loose.hair[0], loose.hair[1]);
                let (sgn, k) = (-1.0, skull.yaw.sin());
                let c = line(&[
                    r,
                    p(r[0] + sgn * 44.0 * k + e[0] * 0.3, r[1] - 6.0 + e[1] * 0.2),
                    p(r[0] + sgn * 66.0 * k + e[0] * 0.9, r[1] + 74.0 + e[1] * 0.7),
                    p(r[0] + sgn * 52.0 * k + e[0] * 1.5 + (t * 3.0).sin() * 4.0, r[1] + 176.0 + e[1] * 1.2),
                ]);
                let s = tube(&c, |u| 20.0 + 62.0 * smooth(0.0, 0.3, u) * (1.0 - smooth(0.5, 1.05, u) * 0.96));
                let tail = |a: &mut Art| {
                    a.obj(&s, &m.round(26.0), w);
                    self.strands(a, &c, 40.0, w, 3);
                    a.obj(&oval(r, 17.0, 15.0), &self.top.round(9.0), w * 0.8);
                };
                if front {
                    a.comes_round(on, edge, tail)
                } else {
                    a.fade(on, tail)
                }
            }
        }
        // one that just comes round to our side: before the face it comes out from its edge, behind it nobody sees it go
        let partly = |a: &mut Art, s: &Shape, on: f32, f: &mut dyn FnMut(&mut Art)| {
            if on >= 0.999 {
                f(a)
            } else if front {
                a.comes_round(on, edge, f)
            } else {
                a.fade_part(a.part_of(s.bounds(), w * 3.0), on, f)
            }
        };
        let own = |s: &(Shape, f32, Shape, i32)| first + 20 + s.3 * 5;
        for s in all.iter().filter(|s| s.1 < 0.999) {
            a.lines = own(s);
            partly(a, &s.0, s.1, &mut |a| {
                a.contour(&s.0, &m, w * 2.0);
                a.paint(&s.0, &m.seed(s.3));
            });
        }
        if let Some(c) = &cap {
            a.lines = first + 10;
            a.contour(c, &m, w * 2.0);
        }
        for s in all.iter().filter(|s| s.1 >= 0.999) {
            a.lines = own(s);
            a.contour(&s.0, &m, w * 2.0);
        }
        if let Some(c) = &cap {
            a.paint(c, &m);
        }
        for s in &all {
            partly(a, &s.0, s.1, &mut |a| a.paint(&s.0, &m.seed(s.3)));
        }
        for s in &all {
            a.lines = own(s) + 1;
            if matches!(self.style, Hair::Long | Hair::Bob) && !front {
                // big shapes need few lines
                let c = &s.2;
                let k = if s.3 % 2 == 0 { 0.3 } else { 0.5 };
                a.pen(&c.part(k, k + 0.34), w * 0.55, self.hair.dark);
                continue;
            }
            partly(a, &s.0, s.1, &mut |a| self.strands(a, &s.2, 22.0, w, s.3));
        }
    }
    /// Lines along a lock: a dark one where it lies over the next, a light one where the lamp slides along.
    fn strands(&self, a: &mut Art, c: &Shape, wide: f32, w: f32, seed: i32) {
        let m = &self.hair;
        let (n, at) = (c.pts.len(), crate::geom::along(&c.pts));
        let side = |k: f32| Shape {
            pts: (0..n)
                .map(|i| {
                    let (e, f) = (c.pts[i.saturating_sub(1)], c.pts[(i + 1).min(n - 1)]);
                    let l = dist(e, f).max(1e-3);
                    let r = k * (1.0 - at[i].powi(3));
                    p(c.pts[i][0] - (f[1] - e[1]) / l * r, c.pts[i][1] + (f[0] - e[0]) / l * r)
                })
                .collect(),
            closed: false,
        };
        a.pen(&side(wide * 0.75).part(0.42, 0.96), w * 0.6, m.deep);
        a.brush(
            &side(-wide * 0.2).part(0.3 + 0.1 * hash(seed, 1, 1), 0.72),
            &Brush::of(mixc(m.base, m.light, 0.6), wide * 0.26).a(0.5).dry(0.3).taper(0.35, 0.5).seed(seed),
        );
    }
    /// The bare head from behind, all of it from the front.
    fn face(&self, a: &mut Art, skull: &Skull, pose: &Pose, loose: &Loose, t: f32) {
        a.lines = 906_000;
        let w = self.line / self.head;
        let f = &pose.face;
        let m = self.skin.round(46.0);
        let turn = skull.turn();
        let away = skull.gone(a);
        let sgn = if turn < 0.0 { -1.0 } else { 1.0 };
        // a mouth that opens wide takes the chin along: it never breaks through it
        let floor = 110.0 * (1.0 + 0.13 * self.long);
        let jaw = (f.open * 9.0).max(69.0 + self.gape(f) + if self.lips.is_some() { 21.0 } else { 13.0 } - floor);
        let nod = skull.nod;
        // from behind the outline is the one from the front, and no nose
        let seen = if turn.abs() > PI / 2.0 { (PI - turn.abs()) * sgn } else { turn };
        let out: Vec<P> = head_line(seen)
            .iter()
            .map(|q| {
                let low = smooth(40.0, 110.0, q[1]);
                // the shape of the face is that of the person
                let (x, chin) = (q[0], smooth(16.0, 74.0, q[1]) * (1.0 - 0.45 * smooth(80.0, 112.0, q[1])));
                let q = p(x * (1.0 + 0.2 * self.jaw * chin - 0.05 * self.long), q[1] * (1.0 + 0.13 * self.long * smooth(20.0, 90.0, q[1])));
                p(q[0], q[1] + jaw * low - nod * 16.0 * low - nod * 5.0)
            })
            .collect();
        // ears sit behind the cheek line
        for s in [-1.0f32, 1.0] {
            let (q, _) = skull.at(s * PI / 2.0 + s * 0.12, 12.0, 95.0);
            // turned to the side the head is narrower than the ears stand apart
            let k = turn.cos().abs().powf(0.6);
            let q = p(q[0] * lerp(0.86, 1.0, k), q[1]);
            let ear = blob(&[
                p(q[0] - s * 4.0, q[1] - 26.0),
                p(q[0] + s * 15.0 * k, q[1] - 24.0),
                p(q[0] + s * 17.0 * k, q[1] + 2.0),
                p(q[0] + s * 5.0 * k, q[1] + 24.0),
                p(q[0] - s * 5.0, q[1] + 18.0),
            ]);
            a.obj(&ear, &m.round(9.0), w);
        }
        let face = blob(&out);
        a.obj(&face, &m, w);
        // the ear on the side we see
        let lines = a.lines;
        if matches!(self.style, Hair::Short | Hair::Bald | Hair::Tail) {
            let (q, z) = skull.at(-sgn * (PI / 2.0 + 0.1), 14.0, 92.0);
            let on = smooth(12.0, 34.0, z);
            if on > 0.0 {
                let wide = lerp(9.0, 19.0, smooth(15.0, 80.0, z)) * on;
                let ear = blob(&[
                    p(q[0] - sgn * wide * 0.5, q[1] - 24.0),
                    p(q[0] - sgn * wide * 1.05, q[1] - 14.0),
                    p(q[0] - sgn * wide * 0.8, q[1] + 8.0),
                    p(q[0] - sgn * wide * 0.1, q[1] + 25.0),
                    p(q[0] + sgn * wide * 0.5, q[1] + 16.0),
                    p(q[0] + sgn * wide * 0.45, q[1] - 14.0),
                ]);
                a.fade(smooth(0.0, 0.3, on), |a| a.obj(&ear, &m.round(10.0), w * 0.85));
                a.pen(
                    &line(&[
                        p(q[0] + sgn * wide * 0.1, q[1] - 13.0),
                        p(q[0] - sgn * wide * 0.55, q[1] - 6.0),
                        p(q[0] - sgn * wide * 0.1, q[1] + 8.0),
                    ]),
                    w * 0.55 * on,
                    self.skin.deep,
                );
            }
        }
        a.lines = lines + 3;
        if away {
            return;
        }
        // features: the far ones get narrow, but never as much as on a real ball
        let sf = self.facing(skull);
        // how far the face reaches between two heights, on the side it is turned to
        let edge =
            |y0: f32, y1: f32| face.pts.iter().filter(|q| q[1] > y0 && q[1] < y1 && q[0] * sgn > 20.0).map(|q| q[0] * sgn).fold(200.0, f32::min);
        // the middle of an eye and its width; the far one never touches the edge of the face
        let eye = |s: f32| {
            let an = s * 0.46;
            let (q, _) = sf.at(an, 16.0, 89.0);
            let c = (an + sf.yaw).cos().max(0.42);
            if s != sgn {
                return (q, c * smooth(PI / 2.0, 1.25, (an + sf.yaw).abs()));
            }
            let x = q[0] * sgn;
            let end = (x + 25.0 * c).min(edge(q[1] - 22.0, q[1] + 8.0) - 9.0);
            // and past the profile it is gone: behind the nose there is no second eye
            let half = ((end - x + 25.0 * c) / 2.0).max(8.0) * (1.0 - smooth(1.02, 1.25, turn.abs()));
            (p((end - half) * sgn, q[1]), half / 25.0)
        };
        a.clip(&face, |a| {
            for s in [-1.0f32, 1.0] {
                let (q, c) = eye(s);
                if c > 0.0 {
                    a.soft(&oval(p(q[0] + s * 9.0 * c, q[1] + 36.0), 23.0 * c.max(0.4), 12.0), hex("#e8584c"), 0.5 * f.blush, 8.0);
                }
            }
            // hair throws a shadow on the forehead
            for k in locks(self.style).iter().filter(|k| k.0.abs() < 1.3) {
                let (s, z, _) = self.lock_shape(k, skull, loose, t, 0);
                let on = smooth(-36.0, 36.0, z);
                if on > 0.0 {
                    a.soft(&s.mv(3.0, 11.0), self.skin.dark, 0.55 * on, 3.0);
                }
            }
            a.soft(&blob(&out).mv(-26.0 * sgn * turn.abs().min(1.0) - 6.0, 10.0).aff(Aff::id()), self.skin.base, 0.0, 4.0);
        });
        for s in [-1.0f32, 1.0] {
            let (q, c) = eye(s);
            if c > 0.0 {
                self.years(a, &sf, q, s, c, f, w);
                self.sleepless(a, q, s, c, f, w);
                self.eye(a, q, s, c, turn, f, w, t);
            }
        }
        if self.stubble > 0.0 && !self.beard {
            a.own(906_140, |a| self.unshaven(a, &out, &sf, turn));
        }
        if self.beard {
            a.own(906_160, |a| self.whiskers(a, &out, &sf, f, w, turn));
        } else {
            self.mouth(a, &sf, f, w, turn);
        }
        if self.moustache > 0.0 {
            a.own(906_180, |a| self.moustache(a, &sf, f, w, turn));
        }
        a.own(906_220, |a| self.snout(a, &face, out[4], &sf, w, turn, sgn));
        if self.glasses {
            self.spectacles(a, [eye(-1.0), eye(1.0)], turn, w);
        }
        self.visor(a, &sf, w);
        self.hair_mass(a, true, skull, loose, t);
        // brows show through the fringe, as in every cartoon
        for s in [-1.0f32, 1.0] {
            let (_, c) = eye(s);
            if c < 0.02 {
                continue;
            }
            let y = -23.0 - 15.0 * f.brow;
            let (mut i, _) = sf.at(s * 0.25, y + 9.0 * f.frown, 95.0);
            let (mut o, _) = sf.at(s * 0.72, y + 3.0 - 5.0 * f.frown, 95.0);
            if s == sgn {
                let end = edge(y - 18.0, y + 14.0) - 8.0;
                o[0] = (o[0] * sgn).min(end) * sgn;
                i[0] = (i[0] * sgn).min(end - 16.0) * sgn;
            }
            let top = p((i[0] + o[0]) / 2.0, i[1].min(o[1]) - 6.0 + 3.0 * f.frown.abs());
            a.brush(
                &line(&[i, top, o]),
                &Brush::of(mixc(self.hair.dark, self.hair.deep, 0.5), 9.5 * self.brows).a(smooth(0.02, 0.2, c)).dry(0.05).taper(0.12, 0.6),
            );
        }
    }

    /// The lens of the sports glasses (`shades`) in the frame of `on_head`: clip to it and paint what it mirrors, in `Gap::Head`.
    pub fn lens(&self, pose: &Pose) -> Shape {
        self.lens_on(&self.facing(&self.head_of_pose(pose).0))
    }
    /// Where the features are: they turn a little less than the head, so that a face stays a face in half a turn. Behind a round head of an
    /// animal they go to its edge like everything else.
    fn facing(&self, skull: &Skull) -> Skull {
        let turn = skull.turn();
        let less = match self.kind {
            Kind::Beast(_) => lerp(0.86, 1.0, smooth(1.2, 2.1, turn.abs())),
            Kind::Thing(_) | Kind::Own(_) => 1.0,
            _ => lerp(0.76, 1.0, smooth(1.2, 1.95, turn.abs())),
        };
        Skull { yaw: turn * less, nod: skull.nod }
    }
    fn lens_on(&self, sf: &Skull) -> Shape {
        let y = match self.kind {
            Kind::Human => 6.0,
            _ => -4.0,
        };
        let (mut top, mut low) = (vec![], vec![]);
        let seen = sf.seen(-1.18, 1.18, y, 109.0, -4.0);
        let Some((from, to)) = seen.first() else {
            return oval(p(0.0, 0.0), 0.0, 0.0);
        };
        for i in 0..=16 {
            let an = lerp(*from, *to, i as f32 / 16.0);
            let x = (an / 1.18).abs();
            let nose = (-(an / 0.2).powi(2)).exp();
            let far = 112.0 - 6.0 * x;
            top.push(sf.at(an, y - 32.0 + 6.0 * x * x - 3.0 * nose, far).0);
            low.push(sf.at(an, y + 36.0 - 29.0 * x.powi(3) - 20.0 * nose, far).0);
        }
        let mut pts = vec![top[0], top[0]];
        pts.extend(&top[1..]);
        pts.push(*top.last().unwrap());
        low.reverse();
        pts.push(low[0]);
        pts.extend(&low);
        pts.push(*low.last().unwrap());
        blob(&pts)
    }
    fn visor(&self, a: &mut Art, sf: &Skull, w: f32) {
        a.own(906_260, |a| self.whole_visor(a, sf, w));
    }
    fn whole_visor(&self, a: &mut Art, sf: &Skull, w: f32) {
        let Some(m) = self.shades else { return };
        let y = if matches!(self.kind, Kind::Human) { -12.0 } else { -20.0 };
        // the arms, back to the ears; on an animal a strap goes round the whole head
        let beast = matches!(self.kind, Kind::Beast(_));
        let far = 2.0 * PI - 1.1;
        let runs: Vec<(f32, f32)> = if beast {
            sf.seen(1.1, far, y + 4.0, 105.0, -2.0)
        } else {
            [(1.1, 1.75), (2.0 * PI - 1.75, far)].iter().flat_map(|(from, to)| sf.seen(*from, *to, y + 4.0, 105.0, -8.0)).collect()
        };
        for (from, to) in runs {
            a.lines = 906_265 + (from > PI) as i32;
            let way: Vec<P> = (0..=24).map(|i| sf.at(lerp(from, to, i as f32 / 24.0), y + 4.0, 105.0).0).collect();
            a.pen(&line(&way), w * 2.6, m.deep);
        }
        a.lines = 906_270;
        let s = self.lens_on(sf);
        let thin = s.bounds()[2] - s.bounds()[0];
        if s.pts.len() < 3 || thin < 0.5 {
            return;
        }
        a.soft(&s.mv(0.0, 9.0), self.skin.deep, 0.45 * smooth(0.0, 12.0, thin), 6.0);
        a.fade(smooth(0.5, 9.0, thin), |a| a.obj(&s, &m.round(12.0).gloss(0.9), w * 1.15));
        // light runs over it from the upper edge
        let [x0, y0, x1, y1] = s.bounds();
        a.clip(&s, |a| {
            a.fill(&s, |q| (m.light, 0.75 * (1.0 - smooth(y0 + 4.0, lerp(y0, y1, 0.62), q[1]))));
            for (u, wide) in [(0.2, 0.1), (0.34, 0.035)] {
                let x = lerp(x0, x1, u);
                let d = (x1 - x0) * wide;
                a.tone(
                    &cut(&[p(x + 20.0, y0 - 4.0), p(x + 20.0 + d, y0 - 4.0), p(x - 16.0 + d, y1 + 4.0), p(x - 16.0, y1 + 4.0)], 0.0, 1),
                    [1.0; 3],
                    0.55,
                );
            }
        });
    }
    /// Glasses before both eyes: where each is and how much of it one sees.
    pub(super) fn spectacles(&self, a: &mut Art, [(mut l, cl), (mut r, cr)]: [(P, f32); 2], turn: f32, w: f32) {
        // the frame is stiff: both glasses on one height
        let y = lerp(r[1], l[1], smooth(-0.3, 0.3, turn));
        l[1] = y;
        r[1] = y;
        let lines = a.lines;
        let half = |c: f32| 6.0 * smooth(0.0, 0.3, c) + 29.0 * c;
        for (q, c) in [(l, cl), (r, cr)] {
            a.lines = 906_280 + 4 * (q[0] > l[0]) as i32;
            if c > 0.01 {
                let ring = oval(q, half(c), 33.0);
                a.fade(smooth(0.01, 0.2, c), |a| {
                    a.fill(&ring, |_| ([0.8, 0.92, 1.0], 0.16));
                    // a frame of wire: it is a thing and stays in looks without outlines
                    if a.style.line > 0.0 {
                        a.contour(&ring, &Mat::new("#2c2238"), w * 1.1);
                    } else {
                        a.pen(&ring, w * 0.8, hex("#2c2238"));
                    }
                });
            }
        }
        let on = smooth(0.01, 0.25, cl.min(cr));
        if on > 0.0 {
            let bridge = [p(l[0] + half(cl), l[1] - 4.0), p((l[0] + r[0]) / 2.0, l[1] - 10.0), p(r[0] - half(cr), r[1] - 4.0)];
            a.lines = 906_290;
            a.pen(&line(&bridge), w * on, hex("#2c2238"));
        }
        a.lines = lines;
    }
    /// The nose, over the moustache. From the side it sits on the tip of the outline: `tip`.
    #[allow(clippy::too_many_arguments)]
    fn snout(&self, a: &mut Art, face: &Shape, tip: P, sf: &Skull, w: f32, turn: f32, sgn: f32) {
        let (n, _) = sf.at(0.0, 43.0, 97.0);
        if self.nose > 1.2 {
            let s = self.nose;
            let side = smooth(0.7, 1.3, turn.abs());
            let q = mix2(p(n[0] + 6.0 * s * (turn / 1.2).clamp(-1.0, 1.0), n[1] - 1.0), p(tip[0] - 2.0 * sgn, tip[1] + 3.0), side);
            let ball = oval(q, 10.5 * s, 8.6 * s);
            a.clip(face, |a| a.soft(&ball.mv(-3.0, 7.0), self.skin.dark, 0.55, 3.0));
            // its root fades into the face: above it from the front, behind it from the side
            let root = |k: f32| p(q[0] - sgn * s * lerp(10.0, 3.0, k) * side, q[1] - s * lerp(9.0, 1.0, k) * (1.0 - side));
            a.form(&[&ball], &self.skin.round(9.0 * s), Some((root(0.0), root(1.0))));
            let (from, to) = (lerp(-0.35, -PI / 2.0 - 0.3, side), lerp(PI + 0.35, PI * 0.92, side));
            let rim = if sgn > 0.0 { arc(q, 10.5 * s, 8.6 * s, from, to) } else { arc(q, 10.5 * s, 8.6 * s, PI - to, PI - from) };
            a.pen(&rim, w * lerp(0.8, 0.95, side), mixc(a.ink, self.skin.deep, 0.35 * (1.0 - side)));
        } else {
            let k = (turn.abs() / 1.2).clamp(0.25, 1.0) * sgn;
            let on = 1.0 - smooth(1.05, 1.3, turn.abs());
            if on > 0.0 {
                let bridge = line(&[p(n[0] - 2.0 * k, n[1] - 9.0), p(n[0] + 7.0 * k, n[1] + 1.0), p(n[0] - 4.0 * k, n[1] + 5.0)]);
                a.pen(&bridge, w * 0.62 * on, self.skin.deep);
                a.soft(&oval(p(n[0] - 5.0 * k, n[1] + 6.0), 9.0, 4.0), self.skin.dark, 0.5 * on, 2.5);
            }
        }
    }
    /// Freckles, and what the years have drawn around an eye and beside the mouth.
    #[allow(clippy::too_many_arguments)]
    fn years(&self, a: &mut Art, sf: &Skull, q: P, s: f32, c: f32, f: &Face, w: f32) {
        if self.freckles {
            for i in 0..7 {
                let h = |k: i32| hash(i, k, 61);
                let e = p(q[0] + s * (h(1) - 0.62) * 50.0 * c, q[1] + 30.0 + 15.0 * h(2));
                a.tone(&oval(e, 2.6 * c.max(0.5), 2.3), mixc(self.skin.dark, self.skin.deep, 0.35), 0.75);
            }
        }
        let k = self.age;
        if k <= 0.0 {
            return;
        }
        let z = self.eyes;
        let c0 = mixc(self.skin.dark, self.skin.deep, 0.55);
        let mark =
            |a: &mut Art, l: &[P], wide: f32, on: f32| a.brush(&line(l), &Brush::of(c0, wide).a(on * smooth(0.0, 0.35, k)).dry(0.0).taper(0.3, 0.6));
        // under the eye
        let y = q[1] + (30.0 + 3.0 * k) * z;
        mark(a, &[p(q[0] - s * 17.0 * c, y - 4.0), p(q[0], y + 2.0), p(q[0] + s * 15.0 * c, y - 3.0)], w * 0.8, 0.55 + 0.3 * k);
        // at its outer corner; a smile makes them deep
        let o = p(q[0] + s * 29.0 * c * z, q[1] + 2.0);
        for (dx, dy) in [(12.0, -7.0), (14.0, 2.0), (11.0, 10.0)] {
            let l = 0.7 + 0.5 * f.squint;
            mark(
                a,
                &[o, p(o[0] + s * dx * 0.5 * c * l, o[1] + dy * 0.45), p(o[0] + s * dx * c * l, o[1] + dy)],
                w * 0.6,
                0.35 + 0.6 * f.squint.max(k - 0.4),
            );
        }
        // from the nose to the corner of the mouth
        let half = 0.27 + 0.2 * f.wide;
        let l: Vec<P> =
            [(0.2, 45.0), (half * 0.92, 56.0), (half + 0.05, 70.0 - 9.0 * f.smile)].iter().map(|(an, y)| sf.at(s * an, *y, 92.0).0).collect();
        mark(a, &l, w * 0.95, 0.5 + 0.4 * k);
        // the forehead
        if s > 0.0 && k > 0.5 {
            for (y, r) in [(-46.0, 0.42), (-57.0, 0.34)] {
                let y = y - 9.0 * f.brow;
                let l: Vec<P> = [-1.0, -0.4, 0.3, 1.0].iter().map(|x| sf.at(x * r, y + 2.5 * (x * 3.0f32).sin(), 95.0).0).collect();
                mark(a, &l, w * 0.65, 0.35 + 0.4 * f.brow.max(0.0));
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn eye(&self, a: &mut Art, q: P, s: f32, c: f32, turn: f32, f: &Face, w: f32, t: f32) {
        // nothing is seen through the sports glasses, and lashes must not look out over their edge
        if self.shades.is_some() {
            return;
        }
        // at the edge of the head it gets narrow, then it is gone
        let box_of = [q[0] - 60.0, q[1] - 70.0, q[0] + 60.0, q[1] + 70.0];
        let part = a.part_of(box_of, 0.0);
        a.own(906_100 + 20 * (s > 0.0) as i32, |a| a.fade_part(part, smooth(0.02, 0.12, c), |a| self.whole_eye(a, q, s, c, turn, f, w, t)));
    }
    /// How far a blink has shut the eyes, 0 to 1. Everyone blinks in their own time, never on a beat.
    fn blinking(&self, f: &Face, t: f32) -> f32 {
        let (h, m, k) = (self.hair.base, self.top.base, self.skin.base);
        let own = (h[0] * 91.7 + h[2] * 47.1 + m[1] * 57.3 + m[2] * 33.9 + k[1] * 21.1 + self.head * 13.0).fract();
        let n = (t / 3.1 + own * 7.0).floor();
        let at = (n - own * 7.0) * 3.1 + 0.2 + 2.4 * hash(n as i32, (own * 999.0) as i32, 77);
        let u = t - at;
        // nobody blinks in the moment that counts: astonished or with all their strength. The way between is short, or
        // a face that stays there would look at us with half an eye
        let calm = (1.0 - smooth(1.05, 1.1, f.eyes)) * (1.0 - smooth(0.5, 0.56, f.frown)) * (1.0 - smooth(0.1, 0.2, f.fear));
        // shut in two frames of a film, open again in four
        smooth(0.0, 0.055, u) * (1.0 - smooth(0.085, 0.2, u)) * calm
    }
    #[allow(clippy::too_many_arguments)]
    fn whole_eye(&self, a: &mut Art, q: P, s: f32, c: f32, turn: f32, f: &Face, w: f32, t: f32) {
        let ink = a.ink;
        let lash = if self.beard { 0.0 } else { self.lashes };
        let open = f.eyes * (1.0 - self.blinking(f, t));
        let z = self.eyes;
        let (wx, h) = (25.0 * c * z, 27.0 * z * lerp(0.93, 1.0, lash));
        if self.gaze == Gaze::Dots {
            let q = p(q[0] + 7.0 * f.look[0] * c + 3.0 * turn, q[1] + 2.0 + 6.0 * f.look[1]);
            let far = lerp(1.0, 0.62, f.fear.clamp(0.0, 1.0));
            let (rx, ry) = (11.5 * z * c.max(0.6) * far, 16.0 * z * open.min(1.3) * far);
            // the dot gets flat, and the line of the shut lid grows out of it to both sides
            let on = smooth(0.12, 0.5, open) * (1.0 - smooth(0.46, 0.66, f.squint));
            if on < 0.999 {
                let k = lerp(7.0, -13.0, smooth(0.35, 0.6, f.squint)) * z * (1.0 - on);
                let wide = 15.0 * z * c * (1.0 - on * on);
                let y = q[1] + 4.0 * (1.0 - on);
                a.pen(&line(&[p(q[0] - wide, y), p(q[0], y + k), p(q[0] + wide, y)]), w * 1.25 * (1.0 - on.powi(4)), ink);
            }
            if on > 0.01 {
                let ry = ry * on;
                a.tone(&oval(q, rx, ry), mixc(ink, hex("#180c18"), 0.6), 1.0);
                a.tone(&oval(p(q[0] - rx * 0.3, q[1] - ry * 0.38), rx * 0.34 * on, rx * 0.36 * on), [1.0; 3], 1.0);
            }
            return;
        }
        let slim = self.gaze == Gaze::Slim;
        let (wx, h) = if slim { (wx * 1.1, h * 0.64) } else { (wx, h) };
        // the lids feel with the brows: anger presses the inner half down, grief lets the outer half hang
        let (rage, grief) = (f.frown.clamp(0.0, 1.2), (-f.frown).clamp(0.0, 1.2));
        // corners: inner, outer
        let (i, o) = (p(q[0] - s * wx, q[1] + 3.0 + (3.0 * rage - 3.0 * grief) * z), p(q[0] + s * wx, q[1] - 1.0 + (5.0 * grief - 2.0 * rage) * z));
        let (li, lm, lo) = (1.0 - 0.44 * rage + 0.1 * grief, 1.0 - 0.16 * rage - 0.1 * grief, 1.0 - 0.52 * grief + 0.1 * rage);
        // shut: both lids lie on one line, a smile turns it upwards
        let shut = 1.0 - smooth(0.02, 0.36, open);
        let (sink, arch) = {
            let k = smooth(0.35, 0.65, f.squint);
            (lerp(8.0, 6.0, k), lerp(9.0, -15.0, k) * z)
        };
        let lid_line = |u: f32| {
            let e = mix2(i, o, u);
            p(e[0], e[1] + sink + arch * 4.0 * u * (1.0 - u))
        };
        let meet = |v: P| {
            let u = ((v[0] - i[0]) / (o[0] - i[0] + s * 1e-3)).clamp(0.0, 1.0);
            mix2(v, lid_line(u), shut)
        };
        if shut > 0.999 {
            let l: Vec<P> = (0..=4).map(|k| lid_line(k as f32 / 4.0)).collect();
            a.pen(&line(&l), w * lerp(1.0, 1.25, lash), ink);
            return;
        }
        let up = -h * open.min(1.75);
        let low = h * (0.86 - 0.62 * f.squint) * (open.min(1.0).powf(0.4) + 0.75 * (open.min(1.75) - 1.2).max(0.0));
        // half shut the lid hangs straight across the eye, and one sees the skin of it
        let heavy = 1.0 - smooth(0.4, 0.78, open);
        let bow = |k: f32| lerp(k, 1.0, heavy * 0.8);
        if heavy > 0.0 {
            let full = -h * 0.9;
            let skin = blob(&[
                i,
                p(lerp(i[0], o[0], 0.2), q[1] + full * 0.74),
                p(lerp(i[0], o[0], 0.55), q[1] + full),
                p(lerp(i[0], o[0], 0.88), q[1] + full * 0.66),
                o,
                p(q[0], q[1] + low * 0.4),
            ]);
            let on = heavy * (1.0 - smooth(0.1, 0.9, shut));
            a.tone(&skin, mixc(self.skin.base, self.skin.dark, 0.62), 0.85 * on);
            a.pen(&Shape { pts: skin.pts[..skin.pts.len() * 2 / 3].to_vec(), closed: false }, w * 0.45 * on, mixc(self.skin.deep, ink, 0.3));
        }
        let white = blob(
            &[
                i,
                p(lerp(i[0], o[0], 0.22), q[1] + up * bow(0.82) * li),
                p(lerp(i[0], o[0], 0.55), q[1] + up * lm),
                p(lerp(i[0], o[0], 0.88), q[1] + up * bow(0.7) * lo),
                o,
                p(lerp(i[0], o[0], 0.8), q[1] + low * 0.8),
                p(lerp(i[0], o[0], 0.48), q[1] + low),
                p(lerp(i[0], o[0], 0.15), q[1] + low * 0.72),
            ]
            .map(meet),
        );
        a.tone(&white, hex("#fffaf2"), 1.0);
        let toward = 6.0 * (turn / 1.6).clamp(-1.0, 1.0);
        let e = p(q[0] + f.look[0] * wx * 0.42 + toward, q[1] + 1.0 + f.look[1] * 9.0);
        let iris = self.iris;
        a.clip(&white, |a| {
            let k = z.powf(0.8) * if slim { 0.84 } else { 1.0 } * lerp(1.0, 0.5, f.fear.clamp(0.0, 1.0));
            let (rx, ry) = (15.5 * c.max(0.6) * k, 20.5 * k);
            a.fill(&oval(e, rx, ry), |z| {
                let v = (z[1] - e[1]) / ry;
                let r = ((z[0] - e[0]) / rx).hypot(v);
                (
                    mixc(
                        mixc(mixc(iris, [0.0; 3], 0.45), mixc(iris, hex("#ffd9a0"), 0.35), clamp01(v * 0.7 + 0.45)),
                        hex("#1a0c18"),
                        smooth(0.78, 0.95, r),
                    ),
                    1.0,
                )
            });
            a.tone(&oval(e, rx * 0.5, ry * 0.52), hex("#160a16"), 1.0);
            a.soft(&tube(&line(&[p(i[0], q[1] + up * 0.6), p(q[0], q[1] + up), p(o[0], q[1] + up * 0.6)]), |_| 12.0), hex("#4a2c50"), 0.4, 2.5);
            a.tone(&oval(p(e[0] - rx * 0.34, e[1] - ry * 0.36), 5.6 * c.max(0.7) * k, 6.4 * k), [1.0; 3], 1.0);
            a.tone(&oval(p(e[0] + rx * 0.36, e[1] + ry * 0.42), 2.8 * k, 3.2 * k), [1.0; 3], 0.85);
        });
        // the upper lid is the strongest line of the face, it ends in a lash
        let flick = 7.0 * lash * c;
        let lid = line(
            &[
                p(i[0], i[1] - 3.0),
                p(lerp(i[0], o[0], 0.25), q[1] + up * bow(0.88) * li),
                p(lerp(i[0], o[0], 0.6), q[1] + up * 1.02 * lm),
                p(o[0], q[1] + up * bow(lerp(0.3, 0.42, lash)) * lo + 4.0 * grief * z),
                p(o[0] + s * flick * (1.0 - shut), q[1] + up * bow(lerp(0.14, 0.3, lash)) * lo + 6.0 * grief * z),
            ]
            .map(meet),
        );
        let even = w * lerp(1.0, 1.25, lash);
        let thick = tube(&lid, |u| {
            let own = 2.5 + lerp(3.4, 7.0, lash) * smooth(0.0, 0.7, u) * (1.0 - 0.75 * smooth(0.82, 1.0, u));
            lerp(own, even * (0.7 + 0.3 * (u * PI).sin()), shut)
        });
        a.tone(&thick, ink, 1.0);
        a.pen(
            &line(
                &[p(lerp(i[0], o[0], 0.3), q[1] + low * 0.98), p(lerp(i[0], o[0], 0.6), q[1] + low), p(lerp(i[0], o[0], 0.92), q[1] + low * 0.62)]
                    .map(meet),
            ),
            w * 0.5 * (1.0 - shut),
            self.skin.deep,
        );
        // like plates: the white has a line all the way round, or it runs into a white muzzle
        let plate = smooth(1.2, 1.5, open);
        if plate > 0.0 {
            let under = [(0.0, 0.0), (0.15, 0.72), (0.48, 1.0), (0.8, 0.8), (1.0, 0.0)].map(|(u, k)| {
                let e = mix2(i, o, u);
                p(e[0], lerp(e[1], q[1] + low, k))
            });
            a.pen(&line(&under), w * 0.9 * plate, ink);
        }
    }

    /// Beard and moustache, with the mouth in the middle. The jaw has an ink line, towards the cheek there are only hairs.
    /// Rings under an eye, one that a night leaves and one below it in its shadow.
    fn sleepless(&self, a: &mut Art, q: P, s: f32, c: f32, f: &Face, w: f32) {
        let k = f.tired.clamp(0.0, 1.0);
        if k <= 0.01 {
            return;
        }
        let z = self.eyes;
        let c0 = mixc(mixc(self.skin.dark, self.skin.deep, 0.35), hex("#5a4a86"), 0.4);
        let y = q[1] + 25.0 * z;
        a.soft(&blob(&[p(q[0] - 24.0 * c * z, y - 3.0), p(q[0], y - 1.0), p(q[0] + 24.0 * c * z, y - 3.0), p(q[0] + 15.0 * c * z, y + 13.0), p(q[0] - 15.0 * c * z, y + 13.0)]), c0, 0.62 * k, 4.0);
        let ring = line(&[p(q[0] - s * 20.0 * c * z, y + 5.0), p(q[0] - s * 2.0 * c * z, y + 14.0), p(q[0] + s * 19.0 * c * z, y + 7.0)]);
        a.own(906_120 + s as i32, |a| a.brush(&ring, &Brush::of(mixc(c0, self.skin.deep, 0.4), w * 0.75).a(0.75 * smooth(0.1, 0.8, k)).dry(0.0).taper(0.35, 0.55)));
    }
    /// Short dark hairs on cheeks, chin and lip, first one by one, then the skin under them goes dark too.
    fn unshaven(&self, a: &mut Art, out: &[P], sf: &Skull, turn: f32) {
        let k = self.stubble.clamp(0.0, 1.0);
        let face = blob(out);
        let c = mixc(self.hair.deep, self.skin.deep, 0.25);
        let on = |deg: f32, y: f32| sf.at(deg.to_radians(), y, 94.0);
        // before the ear it ends; on the lip a strip, round the mouth nothing
        let low: Vec<P> = [(-72.0, 24.0), (-62.0, 60.0), (-44.0, 100.0), (0.0, 124.0), (44.0, 100.0), (62.0, 60.0), (72.0, 24.0), (52.0, 46.0), (34.0, 51.0), (0.0, 50.0), (-34.0, 51.0), (-52.0, 46.0)]
            .map(|(d, y)| on(f32::clamp(d + sf.yaw.to_degrees(), -88.0, 88.0) - sf.yaw.to_degrees(), y).0)
            .to_vec();
        a.clip(&face, |a| {
            if turn.abs() < 2.2 {
                a.soft(&blob(&low), mixc(c, self.skin.dark, 0.45), 0.3 * k, 7.0);
            }
            for i in 0..150 {
                let h = |k: i32| hash(i, k, 63);
                let (d, u) = (lerp(-70.0, 70.0, (i as f32 + h(1)) / 150.0), h(2));
                // cheeks: from the line of the jaw up to here
                let top = lerp(52.0, 34.0, smooth(30.0, 66.0, d.abs()));
                let y = lerp(top, 112.0, u.sqrt());
                let mouth = (d / 25.0).powi(2) + ((y - 73.0) / 9.0).powi(2) < 1.0;
                let (q, z) = on(d, y);
                // every hair comes at its own time
                let there = smooth(h(3) * 0.7, h(3) * 0.7 + 0.3, k) * smooth(8.0, 26.0, z);
                if mouth || there <= 0.0 {
                    continue;
                }
                let l = lerp(3.0, 5.5, h(4)) * lerp(0.8, 1.2, k);
                a.tone(&tube(&line(&[q, p(q[0] + (h(5) - 0.5) * 3.0, q[1] + l)]), |_| 2.6), c, 0.8 * there);
            }
        });
    }
    /// Two wings between nose and mouth, each goes round with the head.
    fn moustache(&self, a: &mut Art, sf: &Skull, f: &Face, w: f32, turn: f32) {
        let k = self.moustache;
        let m = self.hair.round(9.0);
        let lift = 5.0 * f.smile.max(0.0) - 9.0 * f.open;
        // the wing on the far side first
        for s in if turn > 0.0 { [1.0f32, -1.0] } else { [-1.0, 1.0] } {
            let on = |x: f32, y: f32| sf.at(s * x * 0.62 * k.sqrt(), 45.0 + y * k, 97.0);
            let seen = smooth(-0.15, 0.1, on(0.55, 0.0).1);
            if seen <= 0.0 {
                continue;
            }
            let at = |x: f32, y: f32| on(x, y - lift * x).0;
            let wing = blob(&[at(-0.06, -8.0), at(0.35, -13.0), at(0.8, -3.0), at(1.15, 17.0), at(1.15, 17.0), at(0.7, 16.0), at(0.3, 12.0), at(-0.06, 9.0)]);
            a.fade(seen, |a| {
                a.obj(&wing, &m.flow(0.25 * s, 30.0, 4.0), w * 0.7);
                for i in 0..5 {
                    let x = 0.1 + 0.18 * i as f32;
                    a.brush(&line(&[at(x, -5.0 + 5.0 * x), at(x + 0.1, 4.0 + 7.0 * x)]), &Brush::of(if i % 2 == 0 { m.deep } else { m.light }, 4.0).a(0.6).taper(0.2, 0.8).seed(i));
                }
            });
        }
    }
    fn whiskers(&self, a: &mut Art, out: &[P], sf: &Skull, f: &Face, w: f32, turn: f32) {
        let m = self.hair.round(20.0);
        let on = |deg: f32, y: f32| {
            let an = (deg.to_radians() + sf.yaw).clamp(-1.45, 1.45) - sf.yaw;
            sf.at(an, y, 93.0).0
        };
        // along the jaw from one ear to the other, a little outside of it
        let mut jaw: Vec<P> = (3..=13)
            .map(|i| {
                let q = out[i];
                let k = smooth(10.0, 90.0, q[1]);
                p(q[0] + q[0].signum() * lerp(1.0, 7.0, k) * (q[0].abs() / 40.0).min(1.0), q[1] + 13.0 * k)
            })
            .collect();
        // on the side we see it ends in front of the ear
        let sgn = if turn < 0.0 { -1.0 } else { 1.0 };
        let ear = 92.0 * (turn.abs() - PI / 2.0 - 0.1).sin() + 13.0 - 40.0 * (1.0 - smooth(0.0, 0.5, turn.abs()));
        let before = |q: P| p((q[0] * sgn).max(ear) * sgn, q[1]);
        let own: Vec<P> = jaw.iter().copied().filter(|q| q[0] * sgn > ear - 2.0).collect();
        jaw = jaw.iter().map(|q| before(*q)).collect();
        if jaw[0][0] < jaw[10][0] {
            jaw.reverse();
        }
        let lift = 6.0 * f.smile.max(0.0);
        let top: Vec<P> = [
            (-78.0, 2.0),
            (-67.0, 34.0),
            (-50.0, 58.0 - lift),
            (-28.0, 62.0 - lift),
            (0.0, 58.0),
            (28.0, 62.0 - lift),
            (50.0, 58.0 - lift),
            (67.0, 34.0),
            (78.0, 2.0),
        ]
        .map(|(d, y)| before(on(d, y)))
        .to_vec();
        let mut all = jaw.clone();
        all.extend(&top);
        let s = blob(&all);
        a.paint(&s, &m);
        a.pen(&line(&own), w, a.ink);
        // hairs over the edge and down to the chin
        for i in 0..34 {
            let h = |k: i32| hash(i, k, 61);
            let d = lerp(-74.0, 74.0, (i as f32 + 0.5) / 34.0);
            let edge = lerp(34.0, 62.0 - lift, smooth(72.0, 40.0, d.abs()));
            let (r, e) = (before(on(d, edge - 5.0 - 5.0 * h(1))), before(on(d * 0.94, edge + 13.0 + 10.0 * h(2))));
            a.brush(&line(&[e, mix2(e, r, 0.5), r]), &Brush::of(mixc(m.base, m.dark, h(3)), 7.0).dry(0.05).taper(0.1, 0.9).seed(i));
        }
        a.clip(&s, |a| {
            for i in 0..16 {
                let h = |k: i32| hash(i, k, 62);
                let d = lerp(-66.0, 66.0, (i as f32 + 0.5) / 16.0);
                let y = 76.0 + 14.0 * h(1);
                let c = if h(3) > 0.5 { m.deep } else { mixc(m.base, m.light, 0.7) };
                a.brush(
                    &line(&[on(d, y), on(d * 0.93, y + 14.0), on(d * 0.8, y + 30.0 + 8.0 * h(2))]),
                    &Brush::of(c, 5.0).a(0.7).dry(0.15).taper(0.3, 0.8).seed(i),
                );
            }
        });
        self.mouth(a, sf, f, w, turn);
        for s in [sgn, -sgn] {
            // the far half goes out of sight
            let on = |deg: f32, y: f32| on(deg * if s == sgn { 1.0 - smooth(1.0, 1.5, turn.abs()) } else { 1.0 }, y);
            if s == sgn && turn.abs() > 1.4 {
                continue;
            }
            let half = 24.0 + 9.0 * f.wide;
            let l =
                line(&[on(s * 1.0, 57.0), on(s * half * 0.5, 57.0 - lift * 0.3), on(s * half, 65.0 - lift), on(s * (half + 9.0), 77.0 - lift * 1.6)]);
            let lock = tube(&l, |u| 16.0 * smooth(-0.35, 0.3, u) * (1.0 - 0.85 * smooth(0.45, 1.0, u)));
            a.contour(&lock, &m, w * 1.3);
            a.paint(&lock, &m.round(7.0).seed(s as i32 + 4));
        }
    }

    /// How far the lower lip hangs below the middle of the mouth.
    fn gape(&self, f: &Face) -> f32 {
        5.0 * f.smile - 2.0 * f.open + 37.0 * (f.open - 0.03).max(0.0).powf(0.9)
    }
    fn mouth(&self, a: &mut Art, sf: &Skull, f: &Face, w: f32, turn: f32) {
        a.own(906_240, |a| self.whole_mouth(a, sf, f, w, turn));
    }
    fn whole_mouth(&self, a: &mut Art, sf: &Skull, f: &Face, w: f32, turn: f32) {
        // round lips draw the corners together
        let round = 1.0 - smooth(0.05, 0.3, f.wide);
        let half = 0.2 + 0.2 * f.wide - 0.07 * round;
        let lift = -13.0 * f.smile;
        let y = 69.0;
        let (mut l, _) = sf.at(-half, y + lift * 0.7, 88.0);
        let (mut r, _) = sf.at(half, y + lift * 0.7, 88.0);
        let (c, _) = sf.at(0.0, y, 91.0);
        // from the side only one half is seen
        if turn > 1.0 {
            r = p(r[0].min(90.0), r[1]);
        }
        if turn < -1.0 {
            l = p(l[0].max(-90.0), l[1]);
        }
        // and none of it from behind the cheek
        let gone = smooth(1.45, 1.8, turn.abs());
        if gone > 0.99 {
            return;
        }
        let w = w * (1.0 - smooth(0.5, 0.99, gone));
        (l, r) = (mix2(l, c, gone), mix2(r, c, gone));
        let shut = f.open < 0.03;
        let d = 37.0 * (f.open - 0.03).max(0.0).powf(0.9);
        let up = p(c[0], c[1] + 5.0 * f.smile - 2.0 * f.open);
        // the edge of the open mouth: over the top from left to right, then back below
        let arch = |e: P| p(lerp(e[0], c[0], 0.5), lerp(e[1], up[1], 0.75));
        let sag = |e: P| p(lerp(e[0], c[0], 0.3), e[1] + d * 0.72 - lift * 0.3);
        let grin = [l, l, arch(l), up, arch(r), r, r, sag(r), p(c[0], up[1] + d), sag(l)];
        // an "oh" is an egg
        let (o, rx, ry) = (p((l[0] + r[0]) / 2.0, up[1] + d * 0.5), (r[0] - l[0]) / 2.0, d * 0.5 + 1.0);
        let egg = [
            (-1.0, 0.25),
            (-0.97, -0.3),
            (-0.6, -0.85),
            (0.0, -1.0),
            (0.6, -0.85),
            (0.97, -0.3),
            (1.0, 0.25),
            (0.62, 0.86),
            (0.0, 1.04),
            (-0.62, 0.86),
        ];
        let rim: Vec<P> = (0..10).map(|i| mix2(grin[i], p(o[0] + rx * egg[i].0, o[1] + ry * egg[i].1), round * smooth(0.03, 0.14, f.open))).collect();
        if let Some(k) = self.lips {
            // two soft forms around the line of the mouth, thicker when they are round
            let m = Mat::of(mixc(k, self.skin.base, 0.12)).round(5.0);
            let (hi, lo) = (5.5 + 1.5 * round, 8.0 + 2.0 * round);
            let e = |v: P, x: f32, y: f32| p(v[0] + x, v[1] + y);
            let out = 3.0 * round;
            let mut upper = vec![e(rim[1], -out, 0.0), e(rim[1], -out, 0.0), e(rim[2], -out * 0.5, -hi)];
            upper.extend([e(rim[3], -4.0, -hi - 1.0), e(rim[3], 0.0, -hi + 1.5), e(rim[3], 4.0, -hi - 1.0)]);
            upper.extend([e(rim[4], out * 0.5, -hi), e(rim[5], out, 0.0), e(rim[5], out, 0.0), rim[4], rim[3], rim[2]]);
            let base = if shut { [e(rim[4], 0.0, 2.0), e(rim[3], 0.0, 2.0), e(rim[2], 0.0, 2.0)] } else { [rim[7], rim[8], rim[9]] };
            let mut lower = vec![e(rim[0], -out, 0.0), e(rim[0], -out, 0.0), base[2], base[1], base[0], e(rim[6], out, 0.0), e(rim[6], out, 0.0)];
            lower.extend([e(base[0], out * 0.5, lo * 0.85), e(base[1], 0.0, lo), e(base[2], -out * 0.5, lo * 0.85)]);
            let (upper, lower) = (blob(&upper), blob(&lower));
            a.soft(&lower.mv(0.0, 5.0), self.skin.dark, 0.5, 3.0);
            a.form(&[&upper], &m, None);
            a.form(&[&lower], &m, None);
        }
        if shut {
            let e = |v: P| p(lerp(v[0], c[0], 0.5), lerp(v[1], up[1], 0.72) + 2.0 * f.smile);
            a.pen(&line(&[l, e(l), up, e(r), r]), w * 0.85, mixc(a.ink, self.skin.deep, 0.35));
            return;
        }
        let s = blob(&rim);
        a.tone(&s, hex("#6a1c30"), 1.0);
        a.clip(&s, |a| {
            let wide = (r[0] - l[0]).abs();
            a.tone(&oval(p(c[0], up[1] + d + 3.0), wide * 0.34, d * 0.46), hex("#e8706a"), smooth(9.0, 16.0, d) * (1.0 - round));
            // teeth: when one smiles, and on an "ee"
            let bite = smooth(0.1, 0.3, f.smile).max(smooth(0.6, 0.85, f.wide)) * (1.0 - round);
            if bite > 0.05 {
                let t = line(&[p(l[0] - 4.0, l[1] - 6.0), rim[2], rim[3], rim[4], p(r[0] + 4.0, r[1] - 6.0)]);
                a.tone(&tube(&t, |_| 15.0 * bite), hex("#fff8ea"), 1.0);
            }
        });
        a.pen(&s, w * 0.75, mixc(a.ink, self.skin.deep, 0.3));
    }
}
impl Default for Person {
    fn default() -> Person {
        Person::new()
    }
}
fn flat2(v: V3) -> P {
    p(v[0], v[1])
}

trait Add2 {
    fn add2(self, x: f32, y: f32) -> P;
}
impl Add2 for P {
    fn add2(self, x: f32, y: f32) -> P {
        p(self[0] + x, self[1] + y)
    }
}
