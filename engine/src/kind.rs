//! Who is not a human: animals, robots, and things that have come to life. They have the same bones as people,
//! so they walk, wave, hold things and speak without another line of code.
use super::*;

/// What kind of being it is.
#[derive(Clone, Copy, Default)]
pub enum Kind {
    #[default]
    Human,
    Beast(Beast),
    Robot(Robot),
    Thing(Thing),
    Own(Own),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ears {
    None,
    /// cat, fox, wolf
    Pointed,
    /// bear, mouse
    Round,
    /// rabbit, donkey
    Long,
    /// most dogs, a cow
    Hanging,
    /// feathers of an owl, the ears of a lynx
    Tufts,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tail {
    None,
    /// cat, mouse, monkey
    Thin,
    /// fox, squirrel
    Bushy,
    /// rabbit, bear
    Ball,
    /// dog: short, stands up, wags when it is happy
    Up,
}
/// What grows around the head and down the neck, in the colour of `hair`, its tips in `hair.light`. It bristles when the animal is
/// startled or angry and lies down when it is content.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Coat {
    None,
    /// hedgehog, porcupine; the number is how long, 1 is usual
    Spines(f32),
    /// lion, horse, a shaggy dog
    Mane(f32),
}
impl Coat {
    /// Rows from the top of the head down the neck: height, how far from the nose the row begins, how many in it.
    fn rows(self) -> &'static [(f32, f32, i32)] {
        if matches!(self, Coat::Mane(_)) {
            &[
                (-98.0, 0.0, 9),
                (-80.0, 0.3, 13),
                (-56.0, 0.72, 15),
                (-24.0, 1.16, 15),
                (8.0, 1.26, 15),
                (40.0, 1.24, 15),
                (70.0, 1.06, 15),
                (94.0, 0.2, 15),
                (120.0, 0.5, 11),
            ]
        } else {
            &[
                (-99.0, 0.0, 13),
                (-90.0, 0.35, 21),
                (-74.0, 0.66, 25),
                (-54.0, 0.94, 27),
                (-32.0, 1.18, 27),
                (-8.0, 1.36, 27),
                (16.0, 1.46, 25),
                (42.0, 1.52, 23),
                (68.0, 1.6, 21),
                (94.0, 1.74, 17),
                (120.0, 1.95, 13),
            ]
        }
    }
}
/// The head and the tail of an animal. Its fur is `skin` of the person. Start from one of the ready ones and change what differs.
#[derive(Clone, Copy)]
pub struct Beast {
    pub ears: Ears,
    /// size of the ears, 1 is usual
    pub ear: f32,
    /// how far the muzzle stands out: 0.2 a cat, 0.5 a bear, 1 a fox, 1.5 a horse or a crocodile
    pub muzzle: f32,
    /// how broad it is, 1 is usual
    pub broad: f32,
    /// a beak instead of the muzzle, in this colour; `muzzle` is its length
    pub beak: Option<C>,
    /// the light fur: muzzle, cheeks, inside of the ears, tip of the tail
    pub pale: Mat,
    /// how far it goes up beside the nose: 0 the muzzle alone, 1 around the eyes
    pub mask: f32,
    pub nose: C,
    pub tail: Tail,
    /// fur that stands off at the cheeks
    pub fluff: f32,
    pub whiskers: bool,
    /// stripes on the forehead, the cheeks and the tail
    pub stripes: Option<C>,
    pub coat: Coat,
    /// paws with three thick fingers instead of the hands of a human
    pub paws: bool,
}
impl Beast {
    pub fn cat() -> Beast {
        Beast {
            ears: Ears::Pointed,
            ear: 1.0,
            muzzle: 0.2,
            broad: 1.0,
            beak: None,
            pale: Mat::new("#fff4e2").shade("#d8b8a8", "#9a7488").lit("#ffffff").rough(0.12),
            mask: 0.35,
            nose: hex("#e0787c"),
            tail: Tail::Thin,
            fluff: 0.5,
            whiskers: true,
            stripes: None,
            coat: Coat::None,
            paws: true,
        }
    }
    /// `Person::beast` makes it small: a big head, a short trunk, short legs; the spines have the colour of `hair`.
    pub fn hedgehog() -> Beast {
        Beast { ears: Ears::Round, ear: 0.6, muzzle: 0.85, broad: 0.66, coat: Coat::Spines(1.0), tail: Tail::None, ..Beast::bear() }
    }
    pub fn lion() -> Beast {
        Beast { ears: Ears::Round, ear: 0.7, muzzle: 0.45, broad: 1.15, coat: Coat::Mane(1.0), tail: Tail::Thin, whiskers: true, ..Beast::bear() }
    }
    pub fn fox() -> Beast {
        Beast { ear: 1.2, muzzle: 0.95, broad: 0.8, mask: 0.8, nose: hex("#2c1c28"), tail: Tail::Bushy, fluff: 1.0, whiskers: false, ..Beast::cat() }
    }
    pub fn dog() -> Beast {
        Beast {
            ears: Ears::Hanging,
            muzzle: 0.75,
            broad: 1.05,
            mask: 0.2,
            nose: hex("#2c1c28"),
            tail: Tail::Up,
            fluff: 0.0,
            whiskers: false,
            ..Beast::cat()
        }
    }
    pub fn bear() -> Beast {
        Beast {
            ears: Ears::Round,
            ear: 0.85,
            muzzle: 0.55,
            broad: 1.1,
            mask: 0.0,
            nose: hex("#2c1c28"),
            tail: Tail::Ball,
            fluff: 0.0,
            whiskers: false,
            ..Beast::cat()
        }
    }
    pub fn rabbit() -> Beast {
        Beast { ears: Ears::Long, muzzle: 0.22, broad: 0.85, mask: 0.1, tail: Tail::Ball, fluff: 0.3, ..Beast::cat() }
    }
    pub fn mouse() -> Beast {
        Beast { ears: Ears::Round, ear: 1.6, muzzle: 0.8, broad: 0.62, mask: 0.0, fluff: 0.0, ..Beast::cat() }
    }
    pub fn owl() -> Beast {
        Beast {
            ears: Ears::Tufts,
            beak: Some(hex("#f0a030")),
            muzzle: 0.2,
            broad: 0.8,
            mask: 1.0,
            tail: Tail::None,
            fluff: 0.4,
            whiskers: false,
            ..Beast::cat()
        }
    }
    pub fn duck() -> Beast {
        Beast { ears: Ears::None, beak: Some(hex("#f2982c")), muzzle: 1.0, broad: 1.25, mask: 0.0, fluff: 0.0, ..Beast::owl() }
    }
}
/// A head of metal with a screen for a face. The metal is `skin`.
#[derive(Clone, Copy)]
pub struct Robot {
    /// colour of eyes and mouth: they are light
    pub light: C,
    pub screen: C,
    /// 0 a round head, 1 a box
    pub square: f32,
    /// a rod with a ball that swings
    pub antenna: bool,
}
impl Robot {
    pub fn new(light: &str) -> Robot {
        Robot { light: hex(light), screen: hex("#141a2e"), square: 0.7, antenna: true }
    }
}
/// A thing with a face, arms and legs: a cup, a phone, a planet, the letter of a logo. You paint the thing, the engine does the rest.
/// Arms and legs are thin and have the colour of `top`; hands are `skin`.
#[derive(Clone, Copy)]
pub struct Thing {
    /// Paints it: the hips are at (0, 0), it reaches up to about -430. The number is its turn, for what is on its sides.
    pub paint: fn(&mut Art, f32),
    /// where the face is, and how large: 1 is the face of a person
    pub face: [f32; 3],
    /// flat things get narrow when they turn; on round ones the face goes round
    pub flat: bool,
    /// from the middle to the place where an arm begins, and how high that is
    pub arms: P,
}

/// What an eye looks like.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Gaze {
    /// white, iris, lid
    #[default]
    Full,
    /// a black dot with a spark, as in picture books
    Dots,
    /// long and narrow
    Slim,
}

impl Person {
    /// An animal with fur of this colour, ready to be dressed.
    pub fn beast(kind: Beast, fur: &str) -> Person {
        let skin = Mat::new(fur).rough(0.4).flow(1.2, 46.0, 5.0);
        // spines are dark with light tips, a mane is a deeper shade of the fur
        let (hair, [head, trunk, tall, build]) = match kind.coat {
            Coat::Spines(_) => (Mat::new("#6a4a3a").shade("#3e2a30", "#22161e").lit("#e8d0a4"), [1.5, 0.62, 0.36, 1.2]),
            _ => (Mat::of(mixc(skin.base, hex("#7a2c10"), 0.6)).rough(0.3).flow(1.3, 80.0, 6.0), [1.3, 1.0, 0.75, 1.0]),
        };
        Person {
            hair,
            head,
            trunk,
            tall,
            build,
            kind: Kind::Beast(kind),
            skin,
            style: Hair::Bald,
            lashes: 0.25,
            iris: hex("#6a5a2c"),
            brows: 0.8,
            ..Person::new()
        }
    }
    /// A robot of metal in this colour; `light` is what its face shines in.
    pub fn robot(metal: &str, light: &str) -> Person {
        let skin = Mat::new(metal).gloss(0.6).rough(0.04);
        Person {
            kind: Kind::Robot(Robot::new(light)),
            skin,
            top: skin,
            wear: Wear::Shell,
            shirt: Mat::new(light),
            legs: skin,
            shoes: Mat::new("#5a6078").gloss(0.4),
            style: Hair::Bald,
            ..Person::new()
        }
    }
    /// A thing that has come to life. Hands are white gloves, arms and legs dark; change `skin`, `top` and `shoes`.
    pub fn thing(it: Thing) -> Person {
        Person {
            kind: Kind::Thing(it),
            skin: Mat::new("#fffaf0").shade("#c8b8c8", "#8a7898"),
            top: Mat::new("#3a2c44").shade("#241a30", "#140e1c"),
            style: Hair::Bald,
            build: it.arms[0] / 71.0,
            tall: 0.6,
            ..Person::new()
        }
    }

    /// Seams, screws and a lamp on a body without cloth. `at` goes from the share of the height and of the width to the picture.
    pub(super) fn plates(&self, a: &mut Art, at: &dyn Fn(f32, f32) -> P, turn: f32, b: &Bones, arms: &[&Arm]) {
        let w = self.line;
        let (deep, k, front) = (self.top.deep, turn.sin(), turn.cos());
        for (u, sag) in [(0.2, 7.0), (0.26, 7.0)] {
            let c = |x: f32| at(u, x).add2(0.0, sag * (1.0 - x * x));
            a.pen(&line(&[c(-1.0), c(-0.5), c(0.0), c(0.5), c(1.0)]), w * 0.8, deep);
        }
        a.soft(&oval(p(b.neck[0], b.neck[1] + 16.0), 66.0, 24.0), deep, 0.5, 9.0);
        for v in arms {
            for s in &v.all()[1..] {
                a.soft(&s.mv(5.0, 9.0), deep, 0.42, 7.0);
            }
        }
        if front > 0.12 {
            // a plate on the chest, a lamp in it
            let c = |u: f32, x: f32| at(u, (x * front + 0.72 * k).clamp(-0.98, 0.98));
            let plate =
                blob(&[c(0.86, -0.4), c(0.86, -0.4), c(0.86, 0.4), c(0.86, 0.4), c(0.56, 0.34), c(0.56, 0.34), c(0.56, -0.34), c(0.56, -0.34)]);
            a.pen(&plate, w * 0.7, deep);
            let q = c(0.71, 0.0);
            let r = 17.0;
            a.obj(&oval(q, r * front.max(0.3), r), &self.shirt.round(8.0).gloss(0.5), w * 0.8);
            for (u, x) in [(0.83, -0.32), (0.83, 0.32), (0.59, -0.27), (0.59, 0.27)] {
                a.tone(&oval(c(u, x), 3.4 * front.max(0.4), 3.4), deep, 0.9);
            }
        } else if front < -0.12 {
            let c = |u: f32, x: f32| at(u, (x * -front - 0.72 * k).clamp(-0.98, 0.98));
            for u in [0.52, 0.6, 0.68] {
                a.pen(&line(&[c(u, -0.34), c(u, 0.34)]), w * 0.9, deep);
            }
        }
    }

    /// The skin of the hands: fur is short there.
    pub(super) fn hide(&self) -> Mat {
        match self.kind {
            Kind::Beast(_) => Mat { rough: self.skin.rough * 0.25, ..self.skin },
            _ => self.skin,
        }
    }
    /// Where the mouth sits, away from where people have it, and how large it is.
    pub(super) fn lips(&self, sf: &Skull) -> (P, f32) {
        match self.kind {
            Kind::Beast(k) => {
                let far = 78.0 + 58.0 * k.muzzle;
                let (m, h) = (sf.at(0.0, 66.0, far).0, sf.at(0.0, 69.0, 91.0).0);
                (p(m[0] - h[0], m[1] - h[1]), lerp(0.95, 0.8, k.muzzle.min(1.0)) * k.broad.sqrt())
            }
            _ => ([0.0, 0.0], 1.0),
        }
    }

    pub(super) fn head_of(&self, a: &mut Art, skull: &Skull, pose: &Pose, loose: &Loose, t: f32) {
        match self.kind {
            Kind::Beast(k) => self.beast_head(a, &k, skull, pose, loose, t),
            Kind::Robot(k) => self.robot_head(a, &k, skull, pose, loose, t),
            _ => self.face(a, skull, pose, loose, t),
        }
    }

    // ---- animals ----

    fn beast_head(&self, a: &mut Art, k: &Beast, skull: &Skull, pose: &Pose, loose: &Loose, t: f32) {
        a.lines = 906_000;
        let w = self.line / self.head;
        let f = &pose.face;
        let turn = skull.turn();
        // the muzzle goes behind the head first, then eyes and glasses come to its edge one by one, each by itself
        let sf = self.facing(skull);
        let back = gate!(a, 0, sf.yaw.abs() > 1.72);
        let away = gate!(a, 0, turn.abs() > 2.3);
        let side = turn.sin();
        let fur = self.skin.round(48.0);
        let nod = skull.nod;
        // a round head, broad at the cheeks; the chin is under the muzzle
        let front = turn.cos().abs();
        let wide = |y: f32| match y {
            y if y < -20.0 => 1.0,
            y => 1.0 + 0.05 * (1.0 - ((y - 26.0) / 46.0).powi(2)).max(0.0) * front,
        };
        let mut out: Vec<P> = vec![];
        for i in 0..24_usize {
            let an = i as f32 / 24.0 * 2.0 * PI - PI / 2.0;
            let y = 101.0 * an.sin();
            let low = smooth(30.0, 100.0, y);
            let mut x = 103.0 * an.cos() * wide(y) * (1.0 - 0.16 * low);
            // tufts of fur at the cheeks, on the side view only at the back
            let tuft = k.fluff * [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, -0.2, 0.8, 0.0, 0.0, 0.0][i.abs_diff(12).min(12)];
            let back = if x * side > 0.0 { 1.0 - side.abs() } else { 1.0 };
            x += x.signum() * 17.0 * tuft * back;
            out.push(p(x, y + 9.0 * tuft.max(0.0) * back - nod * 5.0 + f.open * 5.0 * low));
        }
        let head = blob(&out);
        // the muzzle: a cone from inside the head towards the nose
        let far = 82.0 + 62.0 * k.muzzle;
        let (b, _) = sf.at(0.0, 46.0, 56.0);
        let (e, _) = sf.at(0.0, 50.0 + 4.0 * k.muzzle, far - 16.0);
        let (rb, re) = (52.0 * k.broad, lerp(46.0, 27.0, k.muzzle.min(1.2)) * k.broad);
        let drop = 15.0 * f.open;
        let snout = hull([oval(b, rb, rb * 0.78).pts, oval(p(e[0], e[1] + drop * 0.45), re, re * 0.74 + drop * 0.55).pts].concat());
        let beak = k.beak.is_some();

        // ears stand behind the head; when their side comes round to us they come out from behind it, see below
        for s in [-1.0f32, 1.0] {
            self.ear(a, k, skull, f, loose, s, t, w);
        }
        let pale = k.pale.round(26.0);
        // the nose at the tip of the muzzle
        let n = sf.at(0.0, 34.0, far + 4.0).0;
        let nose = |a: &mut Art| {
            let r = lerp(15.0, 19.0, smooth(0.3, 0.8, k.muzzle)) * k.broad.sqrt();
            let c = turn.cos().abs().max(0.55);
            let nose = blob(&[
                p(n[0] - r * c, n[1] - r * 0.42),
                p(n[0], n[1] - r * 0.68),
                p(n[0] + r * c, n[1] - r * 0.42),
                p(n[0] + r * 0.5 * c, n[1] + r * 0.35),
                p(n[0], n[1] + r * 0.62),
                p(n[0] - r * 0.5 * c, n[1] + r * 0.35),
            ]);
            a.obj(&nose, &Mat::of(k.nose).round(9.0).gloss(0.5), w * 0.75);
            a.tone(&oval(p(n[0] - r * 0.3 * c, n[1] - r * 0.34), r * 0.24, r * 0.13), [1.0; 3], 0.75);
        };
        if back {
            if let Some(c) = k.beak {
                self.beak(a, k, c, &sf, f, w, turn);
            } else {
                nose(a);
                a.contour(&snout, &pale, w * 1.9);
                a.form(&[&snout], &fur, None);
                a.form(&[&snout], &pale, Some((mix2(b, e, 0.5), mix2(b, e, 0.95))));
            }
            a.obj(&head, &fur, w);
        } else {
            a.contour(&head, &fur, w * 1.9);
            if !beak {
                a.contour(&snout, &fur, w * 1.9);
            }
            let all: Vec<&Shape> = if beak { vec![&head] } else { vec![&head, &snout] };
            a.form(&all, &fur, None);
        }
        if !away && !(back && beak) {
            let all: Vec<&Shape> = if beak || back { vec![&head] } else { vec![&head, &snout] };
            // the light fur: from the bridge of the nose up under the eyes, in one sweep out to the cheeks and down to the chin
            let u = k.mask;
            let out = lerp(0.62, 1.32, u);
            let half = [
                (0.0, lerp(30.0, 16.0, u)),
                (0.14, lerp(24.0, 2.0, u)),
                (lerp(0.34, 0.5, u), lerp(20.0, -36.0, u)),
                (lerp(0.5, 0.86, u), lerp(28.0, -20.0, u)),
                (out * 0.92, lerp(46.0, 18.0, u)),
                (out, lerp(68.0, 50.0, u)),
                (out * 0.8, 92.0),
                (0.3, 108.0),
                (0.0, 112.0),
            ];
            let cheeks: Vec<P> = half
                .iter()
                .chain(half[1..8].iter().rev().map(|(an, y)| (-an, *y)).collect::<Vec<_>>().iter())
                .map(|(an, y)| sf.at(an.clamp(-PI / 2.0 - sf.yaw, PI / 2.0 - sf.yaw), *y, 98.0).0)
                .collect();
            let patch = blob(&cheeks);
            for s in &all {
                a.clip(s, |a| {
                    if k.mask > 0.0 {
                        a.form(&[&patch], &pale, None);
                    }
                });
            }
            if !beak && !back {
                a.clip(&snout, |a| a.soft(&snout.mv(0.0, 12.0), self.skin.dark, 0.0, 6.0));
                // from the front its lower edge throws a shadow and its upper one fades into the face, from the side its root does
                let turned = smooth(0.55, 1.0, side.abs());
                a.clip(&head, |a| a.soft(&snout.mv(0.0, 9.0), pale.deep, 0.35 * (1.0 - turned), 6.0));
                let from = mix2(p(b[0], b[1] - rb * 0.8), mix2(b, e, if k.mask > 0.0 { -0.2 } else { -0.1 }), turned);
                let to = mix2(p(b[0], b[1] - rb * 0.35), mix2(b, e, 0.35 + 0.2 * (1.0 - side.abs())), turned);
                // the further it goes behind the head, the more only its tip is light, as it will be when it is behind
                let leaves = smooth(1.2, 1.7, sf.yaw.abs());
                let (from, to) = (mix2(from, mix2(b, e, 0.5), leaves), mix2(to, mix2(b, e, 0.95), leaves));
                // on a short muzzle the two lie close together: there it still fades softly and is not cut off
                let long = dist(from, to).max(1.0);
                let from = mix2(to, from, (0.95 * rb * (1.0 - 0.6 * leaves) / long).max(1.0));
                a.form(&[&snout], &pale, Some((from, to)));
            }
        }
        self.marks(a, k, skull, &head);
        self.under_coat(a, k, skull, &head);
        if away {
            self.visor(a, &sf, w);
        } else {
            let place = |s: f32| {
                let (q, z) = sf.at(s * 0.5, -6.0, 93.0);
                let c = (s * 0.5 + sf.yaw).cos();
                (q, if turn.abs() < 0.5 { c.max(0.4) } else { c.max(0.4) * smooth(8.0, 34.0, z) })
            };
            a.clip(&head, |a| {
                for s in [-1.0f32, 1.0] {
                    let (q, c) = place(s);
                    a.soft(&oval(p(q[0] + s * 12.0 * c, q[1] + 40.0), 23.0 * c, 12.0), hex("#e8584c"), 0.45 * f.blush * c.min(1.0), 8.0);
                }
            });
            for s in [-1.0f32, 1.0] {
                let (q, c) = place(s);
                if c > 0.0 {
                    self.eye(a, q, s, c, turn, f, w, t);
                    self.brow(a, s, q, c, f);
                }
            }
            if let (Some(c), false) = (k.beak, back) {
                self.beak(a, k, c, &sf, f, w, turn);
            } else if !back {
                let (q, z) = self.lips(&sf);
                let c = sf.at(0.0, 69.0, 91.0).0;
                // the line between nose and mouth
                a.pen(&line(&[p(n[0], n[1] + 8.0), p(c[0] + q[0], c[1] + q[1] + 1.0)]), w * 0.6, mixc(a.ink, k.pale.deep, 0.4));
                a.with(Aff::at(p(c[0] + q[0], c[1] + q[1]), 0.0, z, z), |a| {
                    a.with(Aff::at(p(-c[0], -c[1]), 0.0, 1.0, 1.0), |a| self.mouth(a, &sf, f, w, turn * 0.6));
                });
                nose(a);
            }
            if self.glasses {
                self.spectacles(a, [place(-1.0), place(1.0)], turn, w);
            }
            self.visor(a, &sf, w);
            if k.whiskers {
                for s in [-1.0f32, 1.0] {
                    let (r, z) = sf.at(s * 0.4, 56.0, 60.0 + 34.0 * k.muzzle + 26.0);
                    let on = smooth(0.0, 26.0, z);
                    if on <= 0.0 {
                        continue;
                    }
                    for i in -1..=1 {
                        let i = i as f32;
                        let long = 82.0 * (s * 0.8 + sf.yaw).cos().max(0.35);
                        let e = p(r[0] + s * long, r[1] + i * 20.0 - 6.0 * f.smile - 5.0 + 3.0 * (t * 1.7 + i).sin());
                        a.brush(
                            &line(&[p(r[0], r[1] + i * 7.0), p((r[0] + e[0]) / 2.0, (r[1] + i * 7.0 + e[1]) / 2.0 - 5.0), e]),
                            &Brush::of(k.pale.light, 4.2).a(on).dry(0.0).taper(0.1, 0.9),
                        );
                    }
                }
            }
        }
        if !skull.gone(a) {
            self.coat(a, true, skull, f, loose, t);
        }
        for s in [-1.0f32, 1.0] {
            // how much of the ear lies before the head: first only what stands over its edge, at last the root as well
            let on = smooth(8.0, 60.0, skull.at(s * 0.95, -60.0, 78.0).1) * smooth(0.12, 1.05, side.abs());
            if on > 0.0 {
                // one that stands comes out from its tip down, one that hangs from its outer side
                let out = if turn.abs() < PI / 2.0 { s } else { -s };
                let edge = |u: f32| match k.ears {
                    Ears::Hanging => {
                        board(if out > 0.0 { -900.0 } else { lerp(-125.0, 80.0, u) }, -900.0, 900.0 + lerp(125.0, -80.0, u), 1800.0, 0.0, 1)
                    }
                    _ => oval(p(0.0, 80.0), lerp(215.0, 100.0, u), lerp(215.0, 100.0, u)),
                };
                a.comes_round(on, edge, |a| self.ear(a, k, skull, f, loose, s, t, w));
            }
        }
        if !away && self.style != Hair::Bald {
            self.hair_mass(a, true, skull, loose, t);
        }
    }
    /// The head is dark where the coat grows, so that nothing shines through between the roots.
    fn under_coat(&self, a: &mut Art, k: &Beast, skull: &Skull, head: &Shape) {
        if k.coat == Coat::None {
            return;
        }
        let edge = |s: f32| k.coat.rows().iter().filter(|r| r.0 < 100.0).map(move |r| (s * (r.1 + 0.1), r.0));
        let (l, r): (Vec<_>, Vec<_>) = (edge(-1.0).collect(), edge(1.0).collect());
        let open = Shape {
            pts: l
                .into_iter()
                .rev()
                .chain(r)
                .map(|(an, y)| skull.at(an.clamp(-PI / 2.0 - skull.turn(), PI / 2.0 - skull.turn()), y, 104.0).0)
                .collect(),
            closed: true,
        };
        a.clip(head, |a| {
            if gate!(a, 0, skull.turn().abs() > PI / 2.0 + 0.9) {
                a.tone(head, self.hair.dark, 1.0);
            } else {
                a.outside(&open, |a| a.tone(head, self.hair.dark, 1.0));
            }
        });
    }
    /// Spines or tufts stand on the round of the head, so they are right from every side. `near`: those on our side.
    pub(super) fn coat(&self, a: &mut Art, near: bool, skull: &Skull, f: &Face, loose: &Loose, t: f32) {
        let Kind::Beast(k) = self.kind else { return };
        let (long, mane) = match k.coat {
            Coat::None => return,
            Coat::Spines(z) => (80.0 * z, false),
            Coat::Mane(z) => (66.0 * z, true),
        };
        let w = self.line / self.head;
        // up when something happens, down when all is well
        let up = (0.6 * f.brow + 2.0 * (f.eyes - 1.0).max(0.0) + 0.8 * f.frown.max(0.0) - 0.35 * f.smile.max(0.0)).clamp(-0.4, 1.0);
        let long = long * (1.0 + 0.16 * up);
        let lag = p(loose.hair[0] * 0.5, loose.hair[1] * 0.4);
        let rows = k.coat.rows();
        let mut all = vec![];
        for (j, &(y, from, n)) in rows.iter().enumerate() {
            for i in 0..n {
                let id = j as i32 * 40 + i;
                let h = |s: i32| hash(id, s, 71) - 0.5;
                let u = (i as f32 + 0.5 * (j % 2) as f32 + 0.3 * h(1)) / n as f32;
                let an = lerp(from, 2.0 * PI - from, clamp01(u));
                let y = y + 9.0 * h(2);
                let r = (103f32.powi(2) - y.min(96.0) * y.min(96.0)).max(900.0).sqrt() * if y > 60.0 { 1.0 + (y - 60.0) / 160.0 } else { 1.0 };
                let (root, z) = skull.at(an, y * 0.94, r * 0.92);
                // away from the middle of the head, laid back a little and hanging as far as it is heavy
                let l = long * (1.0 + 0.36 * h(3));
                let k = l / 103.0;
                let back = an + (PI - an) * lerp(0.2, 0.06, clamp01(up)) + 0.16 * h(4);
                let hang = l * (if mane { 0.42 } else { 0.24 } - 0.3 * up + 0.2 * h(5));
                let (tip, _) = skull.at(back, y * (1.0 + k) + hang, r * (1.0 + k));
                let shake = 1.6 * (t * 2.1 + id as f32).sin();
                let tip = p(tip[0] + lag[0] + shake, tip[1] + lag[1]);
                // like tiles: what is nearer to the face and higher up covers the roots of the rest
                let order = y / 100.0 + 1.3 * (an - PI).abs().mul_add(-1.0, PI) / PI;
                all.push((z, id, root, tip, h(6), order));
            }
        }
        let line_of = if near { 907_000 } else { 907_500 };
        // what just comes round is there only in part
        for q in &mut all {
            let on = smooth(-8.0, 16.0, q.0);
            q.0 = if near { on } else { f32::from(on < 0.999) };
        }
        all.retain(|q| q.0 > 0.001);
        all.sort_by(|a, b| b.5.total_cmp(&a.5));
        let m = self.hair.round(if mane { 14.0 } else { 5.0 }).rough(self.hair.rough * 0.5);
        // the light belongs to the tips
        let m = Mat { light: if mane { m.light } else { mixc(m.base, m.light, 0.3) }, ..m };
        let lines = a.lines;
        for (on, id, r, e, h, _) in all {
            a.lines = line_of + id;
            let l = dist(r, e).max(12.0);
            let (d, half) = (p((e[0] - r[0]) / l, (e[1] - r[1]) / l), if mane { 17.0 } else { 6.2 } * (1.0 + 0.3 * h));
            // a tuft bends
            let bend = if mane { l * 0.13 * if h > 0.0 { 1.0 } else { -1.0 } } else { l * 0.03 * h };
            let at = |u: f32, x: f32| {
                let b = bend * (u * PI).sin();
                p(r[0] + d[0] * l * u - d[1] * (half * x + b), r[1] + d[1] * l * u + d[0] * (half * x + b))
            };
            let s = if mane {
                blob(&[
                    at(-0.08, 0.0),
                    at(0.06, -0.7),
                    at(0.36, -1.05),
                    at(0.68, -0.68),
                    at(1.0, 0.0),
                    at(1.0, 0.0),
                    at(0.72, 0.66),
                    at(0.36, 1.05),
                    at(0.06, 0.7),
                ])
            } else {
                Shape {
                    pts: vec![at(-0.06, -0.3), at(0.14, -1.0), at(0.55, -0.78), at(1.0, 0.0), at(0.55, 0.78), at(0.14, 1.0), at(-0.06, 0.3)],
                    closed: true,
                }
            };
            // no two are quite alike, or flat looks show one lump
            let own = Mat { base: mixc(m.base, m.dark, 0.45 * hash(id, 8, 71)), ..m };
            a.fade_part(a.part_of(s.bounds(), w * 2.0), on, |a| {
                a.obj(&s, &own.seed(id), w * if mane { 0.85 } else { 0.5 });
                if !mane {
                    let s = Shape { pts: vec![at(0.3, 0.0), at(0.64, -0.4), at(0.97, 0.0), at(0.64, 0.34)], closed: true };
                    a.tone(&s, self.hair.light, 0.9);
                }
            });
        }
        a.lines = lines;
    }
    fn brow(&self, a: &mut Art, s: f32, eye: P, c: f32, f: &Face) {
        let y = eye[1] - 38.0 * self.eyes - 14.0 * f.brow;
        let (i, o) = (p(eye[0] - s * 15.0 * c, y + 9.0 * f.frown), p(eye[0] + s * 19.0 * c, y + 4.0 - 6.0 * f.frown));
        let top = p((i[0] + o[0]) / 2.0, i[1].min(o[1]) - 5.0);
        a.brush(&line(&[i, top, o]), &Brush::of(mixc(self.skin.deep, a.ink, 0.35), 9.0 * self.brows).dry(0.05).taper(0.15, 0.6));
    }
    /// One ear. It pricks up when something happens and hangs when the heart is heavy.
    #[allow(clippy::too_many_arguments)]
    fn ear(&self, a: &mut Art, k: &Beast, skull: &Skull, f: &Face, loose: &Loose, s: f32, t: f32, w: f32) {
        a.own(906_300 + 10 * (s > 0.0) as i32, |a| self.whole_ear(a, k, skull, f, loose, s, t, w));
    }
    #[allow(clippy::too_many_arguments)]
    fn whole_ear(&self, a: &mut Art, k: &Beast, skull: &Skull, f: &Face, loose: &Loose, s: f32, t: f32, w: f32) {
        let mood = (0.5 * f.brow + 1.4 * (f.eyes - 1.0) - 0.5 * f.frown.max(0.0) + 0.45 * f.smile.min(0.0)).clamp(-1.0, 1.0);
        // laid flat with fright
        let flat = f.fear.clamp(0.0, 1.0);
        // now and then one of them twitches
        let n = (t / 2.3 + s * 0.4).floor();
        let u = t - (n - s * 0.4) * 2.3 - 1.6 * hash(n as i32, 5 + s as i32, 31);
        let twitch = if hash(n as i32, 9, 31) > 0.45 { (u * 27.0).sin() * smooth(0.0, 0.1, u) * (-u.max(0.0) * 8.0).exp() } else { 0.0 };
        let lag = p(loose.hair[0] * 0.55, loose.hair[1] * 0.4);
        let z = k.ear;
        let m = self.skin.round(14.0);
        // how much of its inside we see
        let open = (skull.turn() + s * 0.35).cos();
        let c = (open * open + 0.13).sqrt().min(1.0);
        let shown = smooth(0.05, 0.4, open);
        let inside = mixc(k.pale.base, hex("#e88c8c"), 0.55);
        match k.ears {
            Ears::None => {}
            Ears::Pointed | Ears::Tufts => {
                let tuft = k.ears == Ears::Tufts;
                let long = if tuft { 62.0 } else { 88.0 } * z;
                let (r, _) = skull.at(s * lerp(0.98, 1.1, flat), lerp(-66.0, -56.0, flat), 80.0);
                // flat it lies outwards from the front and backwards from the side
                let (sin, cos) = skull.turn().sin_cos();
                let lean = s * (0.26 - 0.18 * mood * (1.0 - flat) + 0.95 * flat * (1.0 - sin.abs()) + 0.1 * twitch) * cos - lerp(0.25, 1.05, flat) * sin;
                let tip = p(r[0] + long * lean.sin() + lag[0], r[1] - long * lean.cos() * (1.0 + 0.12 * mood) + lag[1]);
                let half = if tuft { 21.0 } else { 40.0 } * z * c;
                let (n, d) = (p(lean.cos(), lean.sin()), p(tip[0] - r[0], tip[1] - r[1]));
                let at = |x: f32, y: f32| p(r[0] + n[0] * half * x + d[0] * y, r[1] + n[1] * half * x + d[1] * y);
                let shape = |g: f32| {
                    blob(&[
                        at(-g, 0.1),
                        at(-g * 0.86, 0.42 * g),
                        at(-g * 0.42, 0.8 * g),
                        at(0.0, g),
                        at(0.0, g),
                        at(g * 0.42, 0.8 * g),
                        at(g * 0.86, 0.42 * g),
                        at(g, 0.1),
                        at(0.0, -0.3),
                    ])
                };
                a.obj(&shape(1.0), &m, w);
                if !tuft {
                    a.fade(shown, |a| a.form(&[&shape(0.68)], &Mat::of(inside).round(12.0), None));
                }
            }
            Ears::Round => {
                let (q, _) = skull.at(s * lerp(0.95, 1.25, flat), lerp(-74.0, -58.0, flat), 88.0);
                let r = 38.0 * z * lerp(1.0, 0.86, flat);
                // seen from its edge it is narrow: then it sits closer, or it would hang beside the head
                let edge = q[0].signum() * smooth(25.0, 80.0, q[0].abs()) * r * (1.0 - c.max(0.5)) * 0.95;
                let e = p(q[0] + s * r * 0.35 * skull.turn().cos() - edge + lag[0] * 0.5, q[1] - r * (0.35 + 0.12 * mood + 0.1 * twitch) + lag[1] * 0.5);
                a.obj(&oval(e, r * c.max(0.5), r), &m, w);
                let hollow = oval(p(e[0], e[1] + r * 0.08), r * 0.62 * c.max(0.5), r * 0.64);
                a.fade(shown, |a| a.form(&[&hollow], &Mat::of(inside).round(12.0), None));
            }
            Ears::Long => {
                let (r, _) = skull.at(s * 0.62, -80.0, 62.0);
                let lean = s * (0.1 + 0.08 * (1.0 - mood).max(0.0) + 0.1 * twitch) * skull.turn().cos().abs().max(0.4) - 0.25 * skull.turn().sin();
                let long = 158.0 * z;
                let fall = smooth(-0.1, -0.8, mood).max(flat);
                let q = |u: f32| {
                    let an = lean * (1.0 + u) + s * fall * 1.9 * u * u;
                    p(r[0] + long * u * an.sin() + lag[0] * 1.6 * u * u, r[1] - long * u * an.cos() + lag[1] * 1.6 * u * u)
                };
                let l = line(&[q(0.0), q(0.35), q(0.7), q(1.0)]);
                a.obj(&limb(&l, |u| 54.0 * z * c * (0.72 + 0.42 * (u * PI).sin()), 0.2, 1.0), &m, w);
                let hollow = limb(&l.part(0.12, 0.92), |u| 26.0 * z * c * (0.7 + 0.4 * (u * PI).sin()), 1.0, 1.0);
                a.fade(shown, |a| a.form(&[&hollow], &Mat::of(inside).round(9.0), None));
            }
            Ears::Hanging => {
                let (r, _) = skull.at(s * 1.12, -62.0, 86.0);
                // from the front it hangs beside the head, from the side it lies on it
                let (out, side) = (s * skull.turn().cos(), skull.turn().sin().abs());
                let back = -9.0 * skull.turn().sin();
                let up = mood.max(0.0) * 30.0 * (1.0 - flat) - 10.0 * flat + 8.0 * twitch;
                let l = line(&[
                    r,
                    p(r[0] + 34.0 * z * out + back + lag[0] * 0.4, r[1] - 6.0 * (1.0 - side) + 14.0 * side - up * 0.8 + lag[1] * 0.4),
                    p(r[0] + 46.0 * z * out + back * 1.6 + lag[0], r[1] + 54.0 * z - up * 1.2 + lag[1]),
                    p(r[0] + 36.0 * z * out + back * 0.6 + lag[0] * 1.5, r[1] + 108.0 * z - up + lag[1] * 1.4),
                ]);
                let wide = lerp(34.0, 44.0, side) * z;
                a.obj(&limb(&l, |u| wide * (0.8 + 0.75 * smooth(0.1, 0.75, u)), 0.6, 1.0), &Mat { base: mixc(m.base, m.dark, 0.35), ..m }, w);
            }
        }
    }
    /// Stripes on the forehead, on the back of the head, and from the cheeks backwards.
    fn marks(&self, a: &mut Art, k: &Beast, skull: &Skull, head: &Shape) {
        let Some(c) = k.stripes else { return };
        a.clip(head, |a| {
            for behind in [0.0, PI] {
                for (an, y0, y1, wide) in [(-0.24, -100.0, -58.0, 11.0), (0.0, -104.0, -46.0, 13.0), (0.24, -100.0, -58.0, 11.0)] {
                    let q = |y: f32| skull.at(an + behind, y, (103f32.powi(2) - y * y * 0.98).max(0.0).sqrt() * 0.98);
                    let on = smooth(-4.0, 24.0, q(y1).1);
                    if on > 0.0 {
                        a.brush(&line(&[q(y0).0, q((y0 + y1) / 2.0).0, q(y1).0]), &Brush::of(c, wide).a(on).dry(0.1).taper(0.1, 0.8));
                    }
                }
            }
            for s in [-1.0f32, 1.0] {
                for (i, y) in [2.0, 26.0].into_iter().enumerate() {
                    // long ones: seen from the front only their ends show at the cheeks
                    let from = 0.98 + 0.08 * i as f32;
                    let end = 2.2 - 0.25 * i as f32;
                    for (u, v) in skull.seen(if s > 0.0 { from } else { -end }, if s > 0.0 { end } else { -from }, y, 102.0, -6.0) {
                        let (u, v) = if s > 0.0 { (v, u) } else { (-u, -v) };
                        let way: Vec<P> =
                            (0..=8).map(|j| lerp(u, v, j as f32 / 8.0)).map(|an| skull.at(s * an, y + 5.0 - 16.0 * (an - from), 102.0).0).collect();
                        let on = smooth(0.0, 0.15, u - v);
                        a.brush(&line(&way), &Brush::of(c, 11.0).a(on).dry(0.1).taper(0.25, 0.7));
                    }
                }
            }
        });
    }
    #[allow(clippy::too_many_arguments)]
    fn beak(&self, a: &mut Art, k: &Beast, c: C, sf: &Skull, f: &Face, w: f32, turn: f32) {
        a.own(906_320, |a| self.whole_beak(a, k, c, sf, f, w, turn));
    }
    #[allow(clippy::too_many_arguments)]
    fn whole_beak(&self, a: &mut Art, k: &Beast, c: C, sf: &Skull, f: &Face, w: f32, turn: f32) {
        let m = Mat::of(c).round(14.0).gloss(0.25);
        let long = 112.0 + 64.0 * k.muzzle;
        let gape = 26.0 * f.open;
        let q = |an: f32, y: f32, r: f32| sf.at(an, y, r).0;
        if k.muzzle > 0.5 {
            // a bill: flat and broad, round at its end
            let (b, e) = (q(0.0, 40.0, 78.0), q(0.0, 48.0, long));
            let wide = |r: f32| r * k.broad * turn.cos().abs().max(0.42);
            let half = |down: f32, thick: f32| hull([oval(b, wide(38.0), 17.0).pts, oval(p(e[0], e[1] + down), wide(31.0), thick).pts].concat());
            if gape > 1.0 {
                let on = smooth(1.0, 7.0, gape);
                a.obj(&half(9.0 * on + gape, lerp(4.0, 8.0, on)), &Mat { base: m.dark, ..m }, w);
                a.tone(
                    &hull(
                        [oval(p(b[0], b[1] + 8.0), wide(28.0), 8.0).pts, oval(p(e[0], e[1] + gape * 0.7), wide(22.0), 2.0 + gape * 0.35).pts]
                            .concat(),
                    ),
                    hex("#6a1c30"),
                    1.0,
                );
            }
            let up = half(-3.0 * f.smile, 12.0);
            a.obj(&up, &m, w);
            for s in [-1.0f32, 1.0] {
                if (s * 0.12 + turn).cos() > 0.25 {
                    a.tone(&oval(q(s * 0.1, 33.0, lerp(90.0, long, 0.35)), 2.8, 3.6), m.deep, 0.9);
                }
            }
            if gape < 1.0 {
                let c = |s: f32| p(b[0] + s * wide(36.0), b[1] + 8.0 - 7.0 * f.smile);
                a.pen(
                    &line(&[c(-1.0), p(e[0] - wide(20.0), e[1] + 8.0), p(e[0], e[1] + 11.0), p(e[0] + wide(20.0), e[1] + 8.0), c(1.0)]),
                    w * 0.6,
                    m.deep,
                );
            }
            return;
        }
        // a cone, as thick from the side as from the front
        let side = |r: f32| r * lerp(8.0, 38.0 * k.broad, turn.cos().abs());
        if gape > 1.0 {
            let (r, e) = (q(0.0, 47.0, 88.0), q(0.0, 50.0 + gape, long - 10.0));
            a.obj(&hull([oval(r, side(0.8), 13.0).pts, oval(e, 5.0, 4.0).pts].concat()), &Mat { base: m.dark, ..m }, w);
            let e = mix2(r, e, 0.8);
            a.tone(&hull([oval(p(r[0], r[1] - 3.0), side(0.62), 8.0).pts, oval(p(e[0], e[1] - 4.0), 4.0, 3.0).pts].concat()), hex("#6a1c30"), 1.0);
        }
        let (r, e) = (q(0.0, 36.0, 88.0), q(0.0, 57.0 - gape * 0.15, long));
        a.obj(&hull([oval(r, side(1.0), 19.0).pts, oval(e, 5.0, 5.0).pts].concat()), &m, w);
        for s in [-1.0f32, 1.0] {
            if (s * 0.1 + turn).cos() > 0.3 {
                a.tone(&oval(q(s * 0.09, 34.0, 100.0 + 20.0 * k.muzzle), 2.6, 3.6), m.deep, 0.9);
            }
        }
    }

    /// Behind the body when we see the front, before it when we see the back.
    pub(super) fn tail(&self, a: &mut Art, b: &Bones, pose: &Pose, loose: &Loose, t: f32) {
        let Kind::Beast(k) = self.kind else { return };
        let w = self.line;
        a.lines = 908_000;
        let hy = b.yaw - pose.twist * 0.35;
        // back, down, to the side -> the picture
        let at = |f: f32, y: f32, s: f32| p(-f * hy.sin() + s * hy.cos(), y);
        let happy = clamp01(pose.face.smile);
        let m = self.skin.round(18.0);
        // from behind it comes out of a hole in the cloth
        let start = smooth(0.2, 0.5, -hy.cos());
        let lag = p(loose.cloth[0] * 1.3, loose.cloth[1] * 0.9);
        let chain = |pts: &[(f32, f32, f32)]| {
            let n = pts.len() as f32 - 1.0;
            line(
                &pts.iter()
                    .enumerate()
                    .map(|(i, (f, y, s))| {
                        let u = i as f32 / n;
                        // exactly from the side its root lies at the edge of the body, so nothing more of it is there when it comes before it
                        let q = at(if i == 0 { f + 26.0 * (1.0 - start) } else { *f }, *y, *s);
                        p(q[0] + lag[0] * u * u, q[1] + lag[1] * u * u)
                    })
                    .collect::<Vec<_>>(),
            )
        };
        let sway = |u: f32, hz: f32, much: f32| (t * hz - u * 2.2).sin() * much * u;
        match k.tail {
            Tail::None => {}
            Tail::Ball => {
                let c = at(74.0, -4.0, 0.0);
                a.obj(&oval(c, 34.0, 32.0), &k.pale.round(20.0), w);
            }
            Tail::Thin => {
                let pts: Vec<(f32, f32, f32)> = [
                    (44.0, 6.0, 0.0),
                    (112.0, 50.0, 46.0),
                    (166.0, 16.0, 104.0),
                    (178.0, -70.0, 142.0),
                    (206.0, -140.0, 150.0),
                    (250.0, -156.0, 122.0),
                ]
                .iter()
                .enumerate()
                .map(|(i, q)| {
                    (q.0 + sway(i as f32 / 5.0, 2.3, 26.0), q.1 + sway(i as f32 / 5.0 + 0.8, 2.3, 14.0), q.2 + sway(i as f32 / 5.0, 2.3, 30.0))
                })
                .collect();
                let l = chain(&pts);
                let s = limb(&l, |u| 30.0 - 6.0 * u, start, 1.0);
                a.obj(&s, &m, w);
                if let Some(c) = k.stripes {
                    a.clip(&s, |a| {
                        for i in 1..6 {
                            let u = i as f32 / 6.3;
                            let (q, d) = (l.at(u), l.at(u + 0.03));
                            let z = dist(q, d).max(1e-3);
                            let n = p(-(d[1] - q[1]) / z * 19.0, (d[0] - q[0]) / z * 19.0);
                            a.pen(&line(&[p(q[0] - n[0], q[1] - n[1]), q, p(q[0] + n[0], q[1] + n[1])]), 13.0, c);
                        }
                    });
                }
            }
            Tail::Up => {
                // it wags from one side to the other
                let wag = (t * 17.0).sin() * 60.0 * smooth(0.3, 0.8, happy) + (t * 2.0).sin() * 8.0;
                let l =
                    chain(&[(44.0, 0.0, 0.0), (92.0, -34.0, 14.0 + wag * 0.3), (112.0, -96.0, 26.0 + wag * 0.75), (96.0, -146.0, 30.0 + wag * 1.1)]);
                a.obj(&limb(&l, |u| 38.0 * (1.0 - 0.55 * u), start, 1.0), &m, w);
            }
            Tail::Bushy => {
                let pts: Vec<(f32, f32, f32)> =
                    [(40.0, 6.0, 0.0), (112.0, 52.0, 60.0), (180.0, 34.0, 128.0), (222.0, -40.0, 170.0), (232.0, -126.0, 176.0)]
                        .iter()
                        .enumerate()
                        .map(|(i, q)| (q.0 + sway(i as f32 / 4.0, 2.0, 22.0), q.1, q.2 + sway(i as f32 / 4.0, 2.0, 26.0)))
                        .collect();
                let l = chain(&pts);
                let thick = |u: f32| 26.0 + 78.0 * smooth(0.0, 0.5, u) * (1.0 - smooth(0.66, 1.02, u).powf(1.3));
                let s = limb(&l, thick, start, 0.3);
                a.obj(&s, &m.round(30.0), w);
                // the tip is dipped in the light colour, with a ragged edge
                let mut dip: Vec<P> = (0..=8)
                    .map(|i| {
                        let x = i as f32 / 8.0 * 2.0 - 1.0;
                        let u = 0.7 + if i % 2 == 0 { 0.07 } else { -0.03 };
                        let (q, d) = (l.at(u), l.at(u + 0.03));
                        let z = dist(q, d).max(1e-3);
                        p(q[0] - (d[1] - q[1]) / z * 60.0 * x, q[1] + (d[0] - q[0]) / z * 60.0 * x)
                    })
                    .collect();
                let (e, d) = (l.at(1.0), l.at(0.9));
                let z = dist(e, d).max(1e-3);
                let v = p((e[0] - d[0]) / z * 90.0, (e[1] - d[1]) / z * 90.0);
                dip.extend([p(dip[8][0] + v[0] * 1.6, dip[8][1] + v[1] * 1.6), p(dip[0][0] + v[0] * 1.6, dip[0][1] + v[1] * 1.6)]);
                let dip = Shape { pts: dip, closed: true };
                a.clip(&dip, |a| a.form(&[&s], &k.pale.round(26.0), None));
                a.pen(&s, w, a.ink);
            }
        }
    }

    // ---- robots ----

    fn robot_head(&self, a: &mut Art, k: &Robot, skull: &Skull, pose: &Pose, loose: &Loose, t: f32) {
        a.lines = 906_000;
        let w = self.line / self.head;
        let f = &pose.face;
        let turn = skull.turn();
        let m = self.skin.round(26.0);
        // a box with round edges: its front and its side share the picture
        let (hw, hd, hh) = (100.0, 84.0, 92.0);
        let half = hw * turn.cos().abs() + hd * turn.sin().abs() * 0.92;
        let n = lerp(2.2, 5.0, k.square);
        let rounded = |c: P, rx: f32, ry: f32, n: f32| Shape {
            pts: (0..48)
                .map(|i| {
                    let (s, c0) = (i as f32 / 48.0 * 2.0 * PI).sin_cos();
                    p(c[0] + rx * c0.signum() * c0.abs().powf(2.0 / n), c[1] + ry * s.signum() * s.abs().powf(2.0 / n))
                })
                .collect(),
            closed: true,
        };
        let up = p(0.0, -4.0 - 8.0 * skull.nod);
        if k.antenna {
            let r = p(up[0] - 10.0 * turn.sin(), up[1] - hh + 4.0);
            let e = p(r[0] + loose.hair[0] * 0.9 + 3.0 * (t * 3.0).sin(), r[1] - 62.0 + loose.hair[1] * 0.4);
            a.pen(&line(&[r, p(r[0] + (e[0] - r[0]) * 0.3, lerp(r[1], e[1], 0.55)), e]), 9.0, a.ink);
            a.pen(&line(&[r, p(r[0] + (e[0] - r[0]) * 0.3, lerp(r[1], e[1], 0.55)), e]), 4.0, m.light);
            let on = 0.6 + 0.4 * (t * 4.0).sin().max(f.open);
            a.glow(e, 60.0, k.light, 0.5 * on);
            a.obj(&oval(e, 14.0, 14.0), &Mat::of(k.light).glow(0.9 * on).round(10.0), w * 0.8);
        }
        // the ears are round lids; the far one hides behind the box
        let lid = |a: &mut Art, s: f32| {
            a.lines = 906_340 + 10 * (s > 0.0) as i32;
            let (q, z) = skull.at(s * PI / 2.0, 6.0, hw + 4.0);
            let c = turn.sin().abs().max(0.3);
            a.obj(&oval(p(q[0], q[1] + up[1]), 30.0 * c + 4.0, 34.0), &Mat { base: m.dark, ..m }.round(10.0), w);
            let on = smooth(2.0, 34.0, z);
            a.fade(on, |a| a.obj(&oval(p(q[0], q[1] + up[1]), (15.0 * c + 2.0) * on, 18.0 * on), &m.round(8.0), w * 0.7 * on));
        };
        let near = [-1.0, 1.0].map(|s| gate!(a, s, skull.at(s * PI / 2.0, 0.0, 100.0).1 > 25.0));
        let near = |s: f32| near[(s > 0.0) as usize];
        for s in [-1.0, 1.0] {
            if !near(s) {
                lid(a, s);
            }
        }
        a.lines = 906_010;
        let head = rounded(up, half, hh, n);
        a.obj(&head, &m, w);
        a.clip(&head, |a| {
            for s in [-1.0f32, 1.0] {
                let q = p(up[0] + s * half * 0.84, up[1] + hh * 0.8);
                a.obj(&oval(q, 5.0, 5.0), &Mat { base: m.dark, ..m }.round(3.0), w * 0.5);
            }
        });
        // the screen gets as narrow as it is from the side, then it is gone
        let rim = 1.0 - smooth(1.35, 1.75, turn.abs());
        if rim > 0.0 {
            let c = turn.cos().max(0.12 * rim);
            let mid = p(up[0] + hd * turn.sin() * 0.8, up[1] + 2.0 - 12.0 * skull.nod);
            let screen = rounded(mid, 80.0 * c, 66.0, lerp(2.4, 4.2, k.square));
            a.clip(&head, |a| {
                a.obj(&rounded(mid, 80.0 * c + 7.0 * rim, 73.0, lerp(2.4, 4.2, k.square)), &Mat { base: m.dark, ..m }.round(6.0), w * 0.7 * rim);
                a.obj(&screen, &Mat::of(k.screen).round(12.0).rough(0.0).gloss(0.5), w * 0.6 * rim);
                a.tone(&screen, k.screen, 0.6);
            });
            a.clip(&screen, |a| {
                let light = Mat::of(k.light).glow(1.0).round(4.0);
                let shine = |a: &mut Art, s: &Shape| {
                    a.soft(s, k.light, 0.55, 9.0);
                    a.paint(s, &light);
                };
                let blink = {
                    // short, now and then
                    let u = t.rem_euclid(3.7) - 1.9 - 0.6 * hash((t / 3.7).floor() as i32, 3, 8);
                    smooth(0.0, 0.05, u) * (1.0 - smooth(0.09, 0.17, u))
                };
                // Joy: the eye shuts to a bar, and the bar bends up to an arch. Two faces laid over each other would look like a broken screen
                let joy = smooth(0.3, 0.7, f.squint) * smooth(0.05, 0.35, f.smile);
                for s in [-1.0f32, 1.0] {
                    let q = p(mid[0] + (s * 34.0 + 10.0 * f.look[0]) * c, mid[1] - 14.0 + 8.0 * f.look[1]);
                    let r = 17.0 * self.eyes;
                    let open = (f.eyes * (1.0 - blink)).min(1.4);
                    if joy > 0.5 {
                        let k = 2.0 * joy - 1.0;
                        shine(a, &tube(&line(&[p(q[0] - r * c, q[1] + 7.0 * k), p(q[0], q[1] - 12.0 * k), p(q[0] + r * c, q[1] + 7.0 * k)]), |_| 9.0));
                    } else {
                        let eye = rounded(q, (r + 9.0 * joy) * c, (r * 1.25 * open * (1.0 - 2.0 * joy)).max(4.5), 3.0);
                        // worry and anger cut a corner off
                        let cut = f.frown;
                        let y = q[1] - r * 1.25 * open.max(0.6) - 14.0 + 14.0 * smooth(0.0, 0.4, cut.abs());
                        let (i, o) = (y + 24.0 * cut.max(0.0), y + 24.0 * (-cut).max(0.0));
                        let (l, h) = (p(q[0] - s * r * 2.0 * c, lerp(i, o, -0.2)), p(q[0] + s * r * 2.0 * c, lerp(i, o, 1.2)));
                        let below = Shape { pts: vec![l, h, p(h[0], h[1] + 120.0), p(l[0], l[1] + 120.0)], closed: true };
                        a.clip(&below, |a| shine(a, &eye));
                    }
                }
                // the mouth is a line that swings with the voice
                let (y, wide) = (mid[1] + 30.0, (16.0 + 18.0 * f.wide) * c);
                // and opens out of that line
                let lips = |wide: f32, h: f32| {
                    let bend = f.smile * lerp(1.0, 0.35, smooth(0.0, 0.3, f.open));
                    let half = |up: f32| {
                        (0..=16).map(move |i| -(i as f32 / 16.0 * PI).cos()).map(move |x| {
                            let high = h * (1.0 - x.abs().powf(2.6)).max(0.0).powf(1.0 / 2.6);
                            p(mid[0] + x * wide, y + bend * (5.0 - 10.0 * x * x) + up * high)
                        })
                    };
                    Shape { pts: half(-1.0).chain(half(1.0).rev()).collect(), closed: true }
                };
                let h = 3.6 + 22.0 * f.open;
                shine(a, &lips(wide + 3.5 * c, h));
                if h > 7.5 {
                    a.tone(&lips((wide - 3.5).max(2.0), h - 7.0), k.screen, 1.0);
                }
                a.tone(
                    &Shape {
                        pts: vec![
                            p(mid[0] - 60.0 * c, mid[1] - 70.0),
                            p(mid[0] - 20.0 * c, mid[1] - 70.0),
                            p(mid[0] - 58.0 * c, mid[1] + 70.0),
                            p(mid[0] - 98.0 * c, mid[1] + 70.0),
                        ],
                        closed: true,
                    },
                    [1.0; 3],
                    0.05,
                );
            });
        }
        for s in [-1.0, 1.0] {
            if near(s) {
                lid(a, s);
            }
        }
    }

    // ---- things ----

    /// All of a living thing: thin limbs, what the user paints, and the face on it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn whole_thing(&self, a: &mut Art, k: &Thing, t: f32, pose: &Pose, b: &Bones, more: &mut dyn FnMut(&mut Art, Gap) -> bool) {
        let w = self.line;
        let turn = Skull { yaw: b.yaw, nod: 0.0 }.turn();
        let limbs = self.top.round(9.0);
        let thin = |a: &mut Art, l: &[P], r: f32| {
            let s = limb(&line(l), |_| r, 1.0, 1.0);
            a.obj(&s, &limbs, w * 0.9);
        };
        let hang = |i: usize| p(b.shoulder[i][0], b.shoulder[i][1] - (b.neck[1] + 62.0) + k.arms[1]);
        let near = if gate!(a, 0, b.shoulder[0][2] >= b.shoulder[1][2]) { 0 } else { 1 };
        let front = [0, 1].map(|i| gate!(a, i, b.wrist[i][2] > -40.0 && (i == near || turn.abs() < 0.7 || b.wrist[i][2] > 40.0)));
        let front = |i: usize| front[i];
        let arm = |a: &mut Art, i: usize| {
            a.lines = 902_000 + i as i32 * 500;
            let (s, e, h) = (hang(i), flat2(b.elbow[i]), flat2(b.wrist[i]));
            // no elbow: it bends like a rope
            thin(a, &[s, mix2(s, e, 0.6), mix2(mix2(s, h, 0.5), e, 0.72), mix2(h, e, 0.4), h], 21.0);
            self.palm(a, pose, b, i, &self.skin, Seen::All);
        };
        for i in 0..2 {
            if !front(i) {
                arm(a, i);
            }
        }
        for i in [1 - near, near] {
            a.lines = 903_000 + i as i32 * 500;
            let (h, k, f) = (flat2(b.hip[i]), flat2(b.knee[i]), flat2(b.ankle[i]));
            thin(a, &[p(h[0], h[1] - 30.0), mix2(h, k, 0.6), mix2(mix2(h, f, 0.5), k, 0.8), mix2(f, k, 0.4), f], 23.0);
            self.shoe(a, b, i);
        }
        a.with(self.thing_frame(k, b), |a| {
            a.lines = 904_900;
            (k.paint)(a, turn);
            if gate!(a, 0, turn.abs() < 1.5) {
                let [x, y, z] = k.face;
                a.with(Aff::at(p(x, y), pose.head[2] * 0.6, z, z), |a| self.features(a, &self.thing_look(k, pose, b), &pose.face, w / z, t, 0.25));
            }
        });
        let late: Vec<usize> = (0..2).filter(|i| front(*i)).collect();
        // it has no neck: what goes on the head lies on the whole of it
        for gap in [Gap::Body, Gap::Table, Gap::Neck, Gap::Head] {
            more(a, gap);
        }
        for &i in &late {
            arm(a, i);
        }
        if more(a, Gap::Held) {
            for &i in &late {
                self.palm(a, pose, b, i, &self.skin, Seen::Again);
            }
        }
    }
    /// From the measures in which a thing is painted to the figure.
    pub(super) fn thing_frame(&self, k: &Thing, b: &Bones) -> Aff {
        let turn = Skull { yaw: b.yaw, nod: 0.0 }.turn();
        // it leans with the hips below and the neck above
        let up = p(b.neck[0], b.neck[1]);
        // it is soft: long when it jumps up, broad when it lands
        let long = (up[0].hypot(up[1]) / (292.0 * self.trunk)).clamp(0.85, 1.12);
        let c = if k.flat { turn.cos().abs().max(0.16) } else { 1.0 };
        Aff::at(p(0.0, 4.0), up[0].atan2(-up[1]), c / long.sqrt(), long)
    }
    /// The head of the pose moves the face on the thing.
    pub(super) fn thing_look(&self, k: &Thing, pose: &Pose, b: &Bones) -> Skull {
        let turn = Skull { yaw: b.yaw, nod: 0.0 }.turn();
        Skull { yaw: if k.flat { pose.head[0] * 0.6 } else { turn + pose.head[0] * 0.6 }, nod: pose.head[1] }
    }
    /// Eyes, brows, cheeks and mouth alone, around (0, 0), as large as those of a person.
    pub(super) fn features(&self, a: &mut Art, sf: &Skull, f: &Face, w: f32, t: f32, blush: f32) {
        let turn = sf.turn();
        let place = |s: f32| {
            let (q, z) = sf.at(s * 0.46, 0.0, 95.0);
            (q, (s * 0.46 + sf.yaw).cos().max(0.4) * smooth(4.0, 40.0, z))
        };
        // pink cheeks at rest belong to people; a body of its own gets red only when it feels something
        let warm = if matches!(self.kind, Kind::Own(_)) { ((f.blush - 0.35) / 0.65).max(0.0) } else { f.blush.max(blush) };
        for s in [-1.0f32, 1.0] {
            let (q, c) = place(s);
            if c > 0.0 {
                a.soft(&oval(p(q[0] + s * 18.0 * c, q[1] + 40.0), 22.0 * c, 11.0), hex("#e8584c"), 0.5 * warm, 7.0);
                self.eye(a, q, s, c, turn, f, w, t);
                self.brow(a, s, q, c, f);
            }
        }
        if self.glasses {
            self.spectacles(a, [place(-1.0), place(1.0)], turn, w);
        }
        self.visor(a, sf, w);
        a.with(Aff::at(p(0.0, -18.0), 0.0, 1.0, 1.0), |a| self.mouth(a, sf, f, w, turn));
    }
}
