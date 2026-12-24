//! What people ask for most often, ready to stand in a scene: `thing("sofa")`. Each is a first pattern: change its colours, its seed, its state,
//! or copy its few lines into the film and draw it anew.
//!
//! Sizes are true: next to a figure of size 1 (about 1100 high) a cup is as small and a house as large as it should be. One centimetre is 6.5.
use crate::art::{hex, mixc, Art, Lamp, Mat, C};
use crate::geom::*;
use crate::solid::{toned, Pane, Side, Solid};
use crate::text::Font;
use std::f32::consts::PI;
use std::sync::OnceLock;

/// A thing by its name, and what is special about this one.
#[derive(Clone, Debug)]
pub struct Prop {
    pub name: String,
    pub color: Option<C>,
    pub second: Option<C>,
    pub seed: i32,
    pub state: f32,
    pub snow: f32,
    pub text: Option<String>,
}
pub(crate) mod nature;
mod goods;
mod street;
use goods::*;
use nature::*;
use street::*;
type Maker = fn(&Prop) -> Solid;
/// All things: their group, their name, how they are made.
pub const THINGS: &[(&str, &str, Maker)] = &[
    ("nature", "tree", tree),
    ("nature", "birch", birch),
    ("nature", "spruce", spruce),
    ("nature", "palm", palm),
    ("nature", "bare tree", bare_tree),
    ("nature", "bush", bush),
    ("nature", "grass", grass),
    ("nature", "flower", flower),
    ("nature", "mushroom", mushroom),
    ("nature", "stone", stone),
    ("nature", "stump", stump),
    ("nature", "cactus", cactus),
    ("nature", "fish", fish),
    ("nature", "cloud", cloud),
    ("nature", "sun", sun),
    ("nature", "moon", moon),
    ("home", "table", table),
    ("home", "chair", chair),
    ("home", "sofa", sofa),
    ("home", "bed", bed),
    ("home", "bookshelf", bookshelf),
    ("home", "lamp", lamp),
    ("home", "tv", tv),
    ("home", "plant", plant),
    ("home", "window", window),
    ("home", "door", door),
    ("home", "picture", picture),
    ("home", "clock", clock),
    ("home", "fridge", fridge),
    ("home", "rug", rug),
    ("work", "laptop", laptop),
    ("work", "monitor", monitor),
    ("work", "phone", phone),
    ("work", "book", book),
    ("work", "paper", paper),
    ("work", "board", board_),
    ("work", "box", carton),
    ("work", "light bulb", light_bulb),
    ("work", "camera", camera),
    ("work", "microphone", microphone),
    ("work", "headphones", headphones),
    ("work", "keyboard", keyboard),
    ("sport", "barbell", barbell),
    ("sport", "dumbbell", dumbbell),
    ("sport", "ball", ball),
    ("sport", "whistle", whistle),
    ("sport", "gamepad", gamepad),
    ("food", "mug", mug),
    ("food", "glass", glass),
    ("food", "bottle", bottle),
    ("food", "coffee", coffee),
    ("food", "bowl", bowl),
    ("food", "apple", apple),
    ("food", "pizza", pizza),
    ("food", "burger", burger),
    ("food", "cake", cake),
    ("food", "ice cream", ice_cream),
    ("food", "donut", donut),
    ("street", "house", house),
    ("street", "tower", tower),
    ("street", "shop", shop),
    ("street", "street lamp", street_lamp),
    ("street", "bench", bench),
    ("street", "fence", fence),
    ("street", "traffic light", traffic_light),
    ("street", "sign", sign),
    ("wheels", "car", car),
    ("wheels", "bus", bus),
    ("wheels", "truck", truck),
    ("wheels", "bicycle", bicycle),
    ("wheels", "plane", plane),
    ("wheels", "boat", boat),
    ("wheels", "rocket", rocket),
    ("wheels", "hot air balloon", hot_air_balloon),
    ("signs", "coin", coin),
    ("signs", "money", money),
    ("signs", "gift", gift),
    ("signs", "heart", heart),
    ("signs", "star", star),
    ("signs", "trophy", trophy),
    ("signs", "key", key),
    ("signs", "lock", lock),
    ("signs", "cart", cart),
    ("signs", "bag", bag),
    ("signs", "magnifier", magnifier),
    ("signs", "gear", gear),
    ("signs", "target", target),
    ("signs", "chart", chart),
    ("signs", "pin", pin),
    ("signs", "letter", letter),
    ("signs", "bell", bell),
    ("signs", "megaphone", megaphone),
    ("signs", "calendar", calendar),
    ("feast", "christmas tree", christmas_tree),
    ("feast", "balloon", balloon),
    ("feast", "candle", candle),
    ("feast", "snowman", snowman),
    ("feast", "pumpkin", pumpkin),
    ("feast", "firework", firework),
];

/// A ready thing by its name; `dedraw things out.png` shows them all. `thing("car").color("#3c7ab8").make()` is what `Art::stand` puts up.
pub fn thing(name: &str) -> Prop {
    if !THINGS.iter().any(|t| t.1 == name) {
        let all: Vec<&str> = THINGS.iter().map(|t| t.1).collect();
        panic!("there is no thing called {name:?}, only: {}", all.join(", "));
    }
    Prop { name: name.into(), color: None, second: None, seed: 1, state: if name == "door" { 0.0 } else { 1.0 }, snow: 0.0, text: None }
}
impl Prop {
    /// The colour of its largest part.
    pub fn color(mut self, c: &str) -> Prop {
        self.color = Some(hex(c));
        self
    }
    /// The colour of what is set against it: a roof, a cushion, a ribbon.
    pub fn second(mut self, c: &str) -> Prop {
        self.second = Some(hex(c));
        self
    }
    /// Another one of its kind: other boughs, other books, other windows.
    pub fn seed(mut self, n: i32) -> Prop {
        self.seed = n;
        self
    }
    /// How far it is open, full or lit, 0 to 1: a laptop, a door, a cup, a lamp.
    pub fn state(mut self, k: f32) -> Prop {
        self.state = k;
        self
    }
    /// How much snow lies on it, 0 to 1: trees, bushes, stones, houses.
    pub fn snow(mut self, k: f32) -> Prop {
        self.snow = k;
        self
    }
    /// What is written on it: a sign, a book, a box, a screen.
    pub fn text(mut self, s: &str) -> Prop {
        self.text = Some(s.into());
        self
    }
    /// Build it.
    pub fn make(&self) -> Solid {
        THINGS.iter().find(|t| t.1 == self.name).unwrap().2(self)
    }
    fn c(&self, usual: &str) -> C {
        self.color.unwrap_or(hex(usual))
    }
    fn d(&self, usual: &str) -> C {
        self.second.unwrap_or(hex(usual))
    }
    fn h(&self, i: i32, k: i32) -> f32 {
        hash(i, k, self.seed * 13 + 5)
    }
}
fn font() -> &'static Font {
    static F: OnceLock<Font> = OnceLock::new();
    F.get_or_init(|| Font::find("sans bold"))
}
fn wood(c: C) -> Mat {
    Mat::of(c).round(7.0).rough(0.55).flow(0.02, 120.0, 7.0)
}
fn upright(m: Mat) -> Mat {
    m.flow(PI / 2.0, 120.0, 7.0)
}
fn cloth(c: C) -> Mat {
    Mat::of(c).round(26.0).rough(0.5).flow(0.5, 40.0, 9.0)
}
fn smoothly(c: C) -> Mat {
    Mat::of(c).round(8.0).rough(0.18).flow(0.1, 140.0, 14.0)
}
fn metal(c: C) -> Mat {
    Mat::of(c).round(8.0).rough(0.2).gloss(0.7).flow(0.0, 120.0, 6.0)
}
/// Lines of the grain on a board.
fn grain(a: &mut Art, f: &Pane, seed: i32) {
    let n = (f.high / 26.0).clamp(1.0, 9.0) as i32;
    for i in 0..n {
        let h = |k: i32| hash(i, k, seed);
        let y = (i as f32 + 0.5 + 0.5 * (h(1) - 0.5)) / n as f32 * f.high;
        let (x, l) = (h(2) * f.wide * 0.7, f.wide * (0.15 + 0.3 * h(3)));
        f.pen(a, &line(&[p(x, y), p(x + l * 0.5, y + 5.0 * (h(4) - 0.5)), p(x + l, y)]), 1.8, "#6b4030");
    }
}

// ---- home ----

fn table(t: &Prop) -> Solid {
    let m = wood(t.c("#b9794a"));
    let leg = upright(wood(mixc(m.base, m.dark, 0.25)));
    let (w, d) = (450.0, 250.0);
    let mut s = Solid::new();
    for (x, z) in [(-w + 50.0, -d + 45.0), (w - 50.0, -d + 45.0), (-w + 50.0, d - 45.0), (w - 50.0, d - 45.0)] {
        s = s.block([x - 22.0, 0.0, z - 22.0], [x + 22.0, 452.0, z + 22.0], &leg);
    }
    let seed = t.seed;
    s.block([-w + 70.0, 400.0, -d + 60.0], [w - 70.0, 452.0, d - 60.0], &leg)
        .block([-w, 452.0, -d], [w, 486.0, d], &m)
        .on(Side::Top, move |a, f| grain(a, f, seed))
}
fn chair(t: &Prop) -> Solid {
    let m = upright(wood(t.c("#c98a52")));
    let mut s = Solid::new();
    let (w, d) = (135.0, 130.0);
    for x in [-w, w - 26.0] {
        s = s.block([x, 0.0, d - 26.0], [x + 26.0, 268.0, d], &m).block([x, 0.0, -d], [x + 26.0, 268.0, -d + 26.0], &m);
        s = s.block([x, 296.0, -d], [x + 26.0, 600.0, -d + 26.0], &m);
    }
    let flat = wood(m.base);
    s = s.block([-w, 268.0, -d], [w, 296.0, d], &flat);
    for y in [400.0, 520.0] {
        s = s.block([-w + 26.0, y, -d + 4.0], [w - 26.0, y + 62.0, -d + 22.0], &flat);
    }
    s.pillow([-w + 8.0, 296.0, -d + 30.0], [w - 8.0, 328.0, d - 6.0], 16.0, &cloth(t.d("#d9604a")))
}
fn sofa(t: &Prop) -> Solid {
    let m = cloth(t.c("#3f8f8a"));
    let seat = cloth(mixc(m.base, m.light, 0.18));
    let foot = wood(hex("#6b4636"));
    let mut s = Solid::new();
    for (x, z) in [(-590.0, -220.0), (590.0, -220.0), (-590.0, 220.0), (590.0, 220.0)] {
        s = s.turned([x, 0.0, z], &[(0.0, 14.0), (72.0, 24.0)], &foot);
    }
    s = s.pillow([-640.0, 70.0, -270.0], [640.0, 215.0, 262.0], 26.0, &m);
    s = s.pillow([-640.0, 215.0, -270.0], [640.0, 545.0, -120.0], 60.0, &m);
    for x in [-660.0, 530.0] {
        s = s.pillow([x, 70.0, -262.0], [x + 130.0, 385.0, 275.0], 55.0, &m);
    }
    for i in 0..2 {
        let x = -526.0 + i as f32 * 528.0;
        s = s.pillow([x, 212.0, -122.0], [x + 522.0, 300.0, 262.0], 38.0, &seat);
        s = s.pillow([x + 6.0, 300.0, -122.0], [x + 516.0, 520.0, -20.0], 48.0, &seat);
    }
    let c = cloth(t.d("#f0b445"));
    s.slat([-440.0, 480.0, 60.0], [165.0, 40.0, 0.0], [45.0, -170.0, 40.0], [0.0, 10.0, -60.0], &c.round(40.0))
}
fn bed(t: &Prop) -> Solid {
    let m = wood(t.c("#a9714a"));
    let linen = cloth(hex("#f3ecdf"));
    let blanket = cloth(t.d("#5b7fc0"));
    // it stands with its side to us: the head on the left
    Solid::new()
        .block([-690.0, 0.0, -480.0], [-640.0, 640.0, 480.0], &upright(m))
        .block([640.0, 0.0, -480.0], [685.0, 330.0, 480.0], &upright(m))
        .block([-640.0, 90.0, -470.0], [640.0, 200.0, 470.0], &m)
        .on(Side::Front, |a, f| grain(a, f, 3))
        .pillow([-640.0, 200.0, -465.0], [-270.0, 350.0, 465.0], 40.0, &linen)
        .pillow([-630.0, 340.0, -420.0], [-340.0, 440.0, -30.0], 48.0, &linen)
        .pillow([-630.0, 340.0, 30.0], [-340.0, 440.0, 420.0], 48.0, &linen)
        .pillow([-270.0, 190.0, -485.0], [645.0, 395.0, 485.0], 45.0, &blanket)
        .on(Side::Front, |a, f| {
            for i in 0..5 {
                let x = f.wide * (0.12 + 0.19 * i as f32);
                f.pen(a, &line(&[p(x, 60.0), p(x + 14.0, 110.0), p(x + 4.0, 175.0)]), 3.0, "#31487c");
            }
        })
        .pillow([-322.0, 300.0, -486.0], [-270.0, 406.0, 486.0], 26.0, &linen)
}
fn bookshelf(t: &Prop) -> Solid {
    let m = wood(t.c("#a8744c"));
    let inner = wood(mixc(m.base, m.dark, 0.75));
    let (w, h, d) = (300.0, 1180.0, 95.0);
    let mut s = Solid::new()
        .block([-w, 0.0, -d], [w, h, -d + 12.0], &inner)
        .block([-w, 0.0, -d + 12.0], [-w + 26.0, h, d], &upright(m))
        .block([w - 26.0, 0.0, -d + 12.0], [w, h, d], &upright(m));
    let n = 4;
    for i in 0..=n {
        let y = 30.0 + i as f32 * (h - 56.0) / n as f32;
        s = s.block([-w + 26.0, y, -d + 12.0], [w - 26.0, y + 24.0, d - 4.0], &m);
        if i == n {
            break;
        }
        let mut x = -w + 32.0;
        let mut k = 0;
        while x < w - 70.0 {
            k += 1;
            let book = i * 40 + k;
            let v = |z: i32| t.h(book, z);
            if v(1) < 0.09 {
                x += 40.0 + 60.0 * v(2);
                continue;
            }
            let (wide, high) = (20.0 + 26.0 * v(3), 150.0 + 75.0 * v(4));
            let c = ["#c8503c", "#3f6f9c", "#e3a83c", "#5f8f5a", "#8a5a8c", "#d98f6a", "#2f4a5f", "#e8d8b0"][(v(5) * 7.99) as usize];
            s = s
                .block([x, y + 24.0, -40.0], [x + wide, y + 24.0 + high, d - 26.0], &Mat::new(c).round(9.0).rough(0.3))
                .on(Side::Front, move |a, f| {
                    f.tone(a, &board(3.0, high * 0.14, f.wide - 6.0, 7.0, 0.0, 1), "#f4dc9a", 0.8);
                    f.tone(a, &board(3.0, high * 0.8, f.wide - 6.0, 5.0, 0.0, 1), "#f4dc9a", 0.8);
                })
                .line(3.2);
            x += wide + 1.0;
        }
    }
    s
}
fn lamp(t: &Prop) -> Solid {
    let on = t.state;
    let m = metal(hex("#4f4a5c"));
    let shade = Mat::of(mixc(t.c("#f0c878"), hex("#fff0c0"), 0.4 * on)).glow(0.5 * on).round(40.0).rough(0.25).flow(PI / 2.0, 80.0, 6.0);
    Solid::new()
        .turned([0.0; 3], &[(0.0, 120.0), (14.0, 118.0), (26.0, 30.0)], &m)
        .pole([0.0, 26.0, 0.0], [0.0, 830.0, 0.0], 10.0, &m)
        .turned([0.0, 800.0, 0.0], &[(0.0, 175.0), (240.0, 105.0)], &shade)
        .on(Side::Skin, move |a, f| {
            if on > 0.01 {
                a.glow(f.go(p(0.0, f.high * 0.75)), 330.0 * f.k, [1.0, 0.75, 0.4], 0.5 * on);
            }
        })
}
fn tv(t: &Prop) -> Solid {
    let on = t.state;
    let m = smoothly(hex("#2c2a36"));
    let text = t.text.clone();
    Solid::new()
        .block([-190.0, 0.0, -70.0], [190.0, 16.0, 70.0], &m)
        .block([-28.0, 16.0, -14.0], [28.0, 80.0, 6.0], &m)
        .block([-460.0, 78.0, -22.0], [460.0, 610.0, 14.0], &m)
        .on(Side::Front, move |a, f| {
            let s = f.shape(&card(18.0, 16.0, f.wide - 36.0, f.high - 42.0, 6.0));
            screen(a, f, &s, on);
            if let Some(t) = &text {
                f.words(a, font(), t, p(f.wide / 2.0, f.high * 0.55), 110.0, "#ffffff");
            }
        })
}
/// A lit screen: a gradient, the light of a window across it.
fn screen(a: &mut Art, f: &Pane, s: &Shape, on: f32) {
    let [x0, y0, x1, y1] = s.bounds();
    a.fill(s, |q| {
        let u = clamp01((q[1] - y0) / (y1 - y0).max(1.0));
        let v = clamp01((q[0] - x0) / (x1 - x0).max(1.0));
        let c = mixc(mixc(hex("#5fc3e4"), hex("#7a6be0"), u), hex("#f29ac0"), 0.6 * u * v);
        (mixc(hex("#1c1c2a"), c, on), 1.0)
    });
    a.clip(s, |a| {
        let (w, h) = (f.wide, f.high);
        a.tone(&f.shape(&cut(&[p(w * 0.62, 0.0), p(w * 0.78, 0.0), p(w * 0.55, h), p(w * 0.39, h)], 0.0, 1)), [1.0, 1.0, 1.0], 0.1);
        a.tone(&f.shape(&cut(&[p(w * 0.81, 0.0), p(w * 0.85, 0.0), p(w * 0.62, h), p(w * 0.58, h)], 0.0, 1)), [1.0, 1.0, 1.0], 0.1);
    });
}
fn plant(t: &Prop) -> Solid {
    let pot = Mat::of(t.d("#d07a54")).round(30.0).rough(0.4);
    let green = t.c("#4f9a5c");
    let seed = t.seed;
    Solid::new()
        .turned([0.0; 3], &[(0.0, 70.0), (130.0, 98.0), (131.0, 108.0), (165.0, 110.0)], &pot)
        .open(&Mat::new("#8a5444"), 140.0, Some(&Mat::new("#5a3c34")))
        .card([0.0, 470.0, 0.0], 620.0, 680.0)
        .on(Side::Front, move |a, f| {
            let foot = p(310.0, 660.0);
            for i in 0..13 {
                let h = |k: i32| hash(i, k, seed * 7 + 2);
                // from the back to the front, the outer leaves hang lower
                let u = (i as f32 * 0.618).fract() * 2.0 - 1.0;
                let long = 470.0 - 150.0 * u.abs() - 110.0 * h(2);
                let end = p(foot[0] + u * long * 0.72, foot[1] - long * (1.0 - 0.5 * u * u));
                let way = line(&[foot, p(foot[0] + u * long * 0.22, foot[1] - long * 0.6), end]);
                let m = Mat::of(mixc(green, if i % 3 == 0 { hex("#a9cf62") } else { hex("#2f6f58") }, 0.35 * h(3))).round(16.0).rough(0.4);
                f.obj(a, &tube(&way, |v| 5.0 + 78.0 * (smooth(0.25, 0.62, v) * smooth(1.02, 0.7, v))), &m, 5.0);
                f.pen(a, &way.part(0.2, 0.95), 3.0, "#2c5c48");
            }
        })
}

// ---- work ----

fn laptop(t: &Prop) -> Solid {
    let m = metal(t.c("#b8bcc8"));
    let open = t.state;
    let (w, d) = (105.0, 73.0);
    // shut it lies flat, open it leans a little back
    let an = lerp(0.03, 1.9, open);
    let (s, c) = an.sin_cos();
    let up = [0.0, s * 2.0 * d, c * 2.0 * d];
    let (hx, back) = ([2.0 * w, 0.0, 0.0], [0.0, -c * 3.0, -s * 3.0 - 0.01]);
    let hinge = [-w, 10.0, -d];
    let text = t.text.clone();
    let lit = smooth(0.15, 0.4, open);
    Solid::new()
        .block([-w, 0.0, -d], [w, 9.0, d], &m)
        .on(Side::Top, |a, f| {
            f.tone(a, &card(12.0, 14.0, f.wide - 24.0, 66.0, 4.0), "#4c4c5c", 1.0);
            for j in 0..5 {
                for i in 0..13 {
                    f.tone(a, &card(15.0 + i as f32 * 14.0, 17.0 + j as f32 * 12.4, 12.0, 10.2, 2.0), "#23232e", 1.0);
                }
            }
            f.obj(a, &card(f.wide / 2.0 - 34.0, 90.0, 68.0, 44.0, 4.0), &Mat::new("#a6aab8").round(2.0), 2.0);
        })
        .slat([hinge[0], hinge[1] + up[1], hinge[2] + up[2]], hx, [0.0, -up[1], -up[2]], back, &m)
        .on(Side::Front, move |a, f| {
            f.tone(a, &card(3.0, 3.0, f.wide - 6.0, f.high - 6.0, 5.0), "#1c1c26", 1.0);
            screen(a, f, &f.shape(&board(9.0, 9.0, f.wide - 18.0, f.high - 24.0, 0.0, 1)), lit);
            if let Some(t) = &text {
                f.words(a, font(), t, p(f.wide / 2.0, f.high * 0.52), 26.0, "#ffffff");
            }
        })
}
fn carton(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#c99a62")).round(5.0).rough(0.5).flow(0.0, 90.0, 9.0);
    let text = t.text.clone();
    Solid::new()
        .block([-160.0, 0.0, -125.0], [160.0, 230.0, 125.0], &m)
        .on(Side::Top, move |a, f| {
            f.pen(a, &line(&[p(0.0, f.high / 2.0), p(f.wide, f.high / 2.0)]), 3.0, "#7c5638");
            f.tone(a, &board(0.0, f.high / 2.0 - 22.0, f.wide, 44.0, 1.0, 2), "#ecd2a0", 0.75);
        })
        .on(Side::Front, move |a, f| match &text {
            Some(t) => f.words(a, font(), t, p(f.wide / 2.0, 140.0), 54.0, "#5c3a28"),
            None => {
                for x in [206.0, 256.0] {
                    f.pen(a, &line(&[p(x, 196.0), p(x, 150.0)]), 5.0, "#6b4630");
                    f.pen(a, &line(&[p(x - 14.0, 166.0), p(x, 148.0), p(x, 148.0), p(x + 14.0, 166.0)]), 5.0, "#6b4630");
                }
            }
        })
        .on(Side::Right, move |a, f| {
            f.tone(a, &board(f.wide / 2.0 - 22.0, 0.0, 44.0, 70.0, 1.0, 2), "#ecd2a0", 0.75)
        })
}

// ---- food ----

fn mug(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e4584a")).round(30.0).rough(0.15).gloss(0.9);
    let rim: Vec<P> = (0..=10).map(|i| i as f32 / 10.0 * PI).map(|a| p(26.0 + a.sin() * 24.0, -36.0 + a.cos() * -19.0)).collect();
    let coffee = Mat::new("#5c3424").lit("#a8683c");
    let level = 8.0 + 50.0 * t.state;
    Solid::new()
        .cut(&tube(&line(&rim), |_| 9.0), -4.0, 4.0, &m)
        .turned([0.0; 3], &[(0.0, 24.0), (5.0, 28.0), (66.0, 29.5)], &m)
        .open(&Mat::new("#f4e6d4"), level, (t.state > 0.02).then_some(&coffee))
}

// ---- street ----

fn house(t: &Prop) -> Solid {
    let wall = Mat::of(t.c("#ecc690")).round(9.0).rough(0.5).flow(0.0, 90.0, 12.0);
    let roof = Mat::of(t.d("#c0563e")).round(10.0).rough(0.55);
    let white = smoothly(hex("#f6ecd8"));
    let (w, d, h) = (1500.0, 1150.0, 2300.0);
    let rise = 1250.0;
    let over = 170.0;
    let k = t.seed;
    let window = move |a: &mut Art, f: &Pane, x: f32, y: f32, i: i32| {
        let (w, h) = (460.0, 620.0);
        f.obj(a, &board(x - 34.0, y - 34.0, w + 68.0, h + 68.0, 0.0, 1), &Mat::new("#f6ecd8").round(14.0), 5.0);
        let lit = hash(i, 4, k) < 0.3;
        let s = f.shape(&board(x, y, w, h, 0.0, 1));
        let [_, y0, _, y1] = s.bounds();
        a.fill(&s, |q| (mixc(hex(if lit { "#ffe9a8" } else { "#9fd0dc" }), hex(if lit { "#f0a850" } else { "#4c7a9c" }), clamp01((q[1] - y0) / (y1 - y0))), 1.0));
        a.clip(&s, |a| {
            f.tone(a, &cut(&[p(x + w * 0.5, y), p(x + w * 0.8, y), p(x + w * 0.35, y + h), p(x + w * 0.05, y + h)], 0.0, 1), "#ffffff", 0.22);
            let c = ["#f4d9c0", "#e8b4a0", "#d8e0c8"][(hash(i, 5, k) * 2.99) as usize];
            f.tone(a, &blob(&[p(x, y), p(x, y), p(x + 170.0, y), p(x + 170.0, y), p(x + 60.0, y + 330.0), p(x, y + 470.0), p(x, y + 470.0)]), c, 0.9);
        });
        f.obj(a, &board(x + w / 2.0 - 13.0, y, 26.0, h, 0.0, 1), &Mat::new("#f6ecd8").round(8.0), 2.5);
        f.obj(a, &board(x, y + h * 0.4, w, 24.0, 0.0, 1), &Mat::new("#f6ecd8").round(8.0), 2.5);
        f.obj(a, &board(x - 70.0, y + h + 30.0, w + 140.0, 46.0, 0.0, 1), &Mat::new("#e0cfae").round(12.0), 4.0);
    };
    let tiles = move |a: &mut Art, f: &Pane| {
        let n = 9;
        for j in 0..n {
            let y = f.high * j as f32 / n as f32;
            let row = f.high / n as f32;
            for i in 0..=26 {
                let x = f.wide * (i as f32 + if j % 2 == 0 { 0.0 } else { 0.5 }) / 26.0;
                let v = hash(i, j, k + 3);
                let r = f.wide / 52.0;
                let s = blob(&[p(x - r, y - 6.0), p(x - r, y - 6.0), p(x - r * 0.96, y + row * 0.7), p(x, y + row * 1.12), p(x + r * 0.96, y + row * 0.7), p(x + r, y - 6.0), p(x + r, y - 6.0)]);
                if v < 0.3 {
                    f.tone(a, &s, if v < 0.15 { "#ffd8a0" } else { "#3a1830" }, 0.16);
                }
                f.pen(a, &s.part(0.12, 0.88), 9.0, "#5c2434");
            }
        }
    };
    let up = 1.0;
    let gable = cut(&[p(-d, -h), p(d, -h), p(0.0, -h - rise)], 0.0, 1);
    let slope = |z: f32| -> ([f32; 3], [f32; 3]) {
        // from the ridge down over the wall
        let k = 1.0 + over / d;
        ([0.0, -rise * k, z * d * k], [0.0, 50.0 * up, z * 26.0])
    };
    let (df, tf) = slope(1.0);
    let (db, _) = slope(-1.0);
    let top = h + rise + 60.0;
    let long = 2.0 * (w + over);
    Solid::new()
        .block([-w, 0.0, -d], [w, h, d], &wall)
        .on(Side::Front, move |a, f| {
            // plaster that has come off, and the plinth
            for i in 0..7 {
                let q = p(hash(i, 1, k) * f.wide, hash(i, 2, k) * f.high);
                f.pen(a, &line(&[q, p(q[0] + 90.0, q[1] + 6.0)]), 9.0, "#a87c50");
            }
            f.obj(a, &board(0.0, f.high - 190.0, f.wide, 190.0, 0.0, 1), &Mat::new("#a98f86").round(12.0).rough(0.6), 4.0);
            for (i, (x, y)) in [(330.0, 330.0), (1270.0, 330.0), (2210.0, 330.0), (330.0, 1290.0), (2210.0, 1290.0)].into_iter().enumerate() {
                window(a, f, x, y, i as i32);
            }
        })
        .on(Side::Right, move |a, f| {
            f.obj(a, &board(0.0, f.high - 190.0, f.wide, 190.0, 0.0, 1), &Mat::new("#a98f86").round(12.0).rough(0.6), 4.0);
            window(a, f, 300.0, 330.0, 7);
            window(a, f, 1500.0, 330.0, 8);
            window(a, f, 900.0, 1290.0, 9);
        })
        .on(Side::Left, move |a, f| {
            f.obj(a, &board(0.0, f.high - 190.0, f.wide, 190.0, 0.0, 1), &Mat::new("#a98f86").round(12.0).rough(0.6), 4.0);
            window(a, f, 300.0, 330.0, 17);
            window(a, f, 1500.0, 330.0, 18);
        })
        .block([-420.0, 0.0, d], [420.0, 110.0, d + 380.0], &smoothly(hex("#c9b8a8")))
        .block([-300.0, 110.0, d], [300.0, 1480.0, d + 40.0], &white)
        .on(Side::Front, |a, f| {
            let door = Mat::new("#3f7a72").round(12.0).rough(0.5);
            f.obj(a, &board(54.0, 54.0, f.wide - 108.0, f.high - 54.0, 0.0, 1), &door, 5.0);
            for (x, y, h) in [(110.0, 120.0, 420.0), (320.0, 120.0, 420.0), (110.0, 640.0, 560.0), (320.0, 640.0, 560.0)] {
                f.obj(a, &board(x, y, 160.0, h, 0.0, 1), &door.round(24.0), 3.0);
            }
            f.obj(a, &oval(p(500.0, 720.0), 26.0, 26.0), &Mat::new("#f0c050").round(20.0), 3.0);
        })
        .cut_across(&gable, -w, w, &wall)
        .on(Side::Front, |a, f| {
            f.obj(a, &oval(p(f.wide / 2.0, f.high * 0.6), 190.0, 190.0), &Mat::new("#f6ecd8").round(14.0), 5.0);
            f.obj(a, &oval(p(f.wide / 2.0, f.high * 0.6), 150.0, 150.0), &Mat::new("#5c8aa4").round(6.0).gloss(0.6), 3.0);
        })
        .block([w * 0.45, h + 300.0, -420.0], [w * 0.45 + 300.0, h + rise + 480.0, -120.0], &Mat::new("#b5664e").round(8.0).rough(0.7))
        .block([w * 0.45 - 40.0, h + rise + 480.0, -460.0], [w * 0.45 + 340.0, h + rise + 560.0, -80.0], &smoothly(hex("#8a6a68")))
        .slat([-w - over, top, 0.0], [long, 0.0, 0.0], db, [0.0, -70.0, 26.0], &roof)
        .on(Side::Back, move |a, f| tiles(a, f))
        .slat([-w - over, top, 0.0], [long, 0.0, 0.0], df, [0.0, -70.0, -tf[2]], &roof)
        .on(Side::Front, tiles)
}
fn car(t: &Prop) -> Solid {
    let m = Mat::of(t.c("#e0503e")).round(26.0).rough(0.12).gloss(1.0).flow(0.0, 200.0, 20.0);
    let glass = Mat::new("#8fc4d4").lit("#e4f6f4").shade("#4c7c98", "#2c4a68").round(10.0).rough(0.1).gloss(1.0);
    let dark = Mat::new("#2e2c38").round(10.0).rough(0.3);
    let (l, w) = (1380.0, 540.0);
    // the lower body with room for the wheels, seen from its side; it drives to the right
    let arch = |x: f32| (0..=8).map(move |i| PI - i as f32 / 8.0 * PI).map(move |a| p(x + a.cos() * 238.0, -190.0 - a.sin() * 238.0));
    let mut low: Vec<P> = vec![p(-l + 20.0, -200.0)];
    low.extend(arch(-840.0));
    low.push(p(-560.0, -170.0));
    low.push(p(560.0, -170.0));
    low.extend(arch(860.0));
    low.extend([p(l - 10.0, -200.0), p(l, -330.0), p(l - 40.0, -470.0), p(l - 330.0, -590.0), p(520.0, -640.0), p(-l + 190.0, -650.0), p(-l + 40.0, -610.0), p(-l, -480.0)]);
    let cabin = blob(&[p(-1010.0, -640.0), p(-1010.0, -640.0), p(-840.0, -900.0), p(-560.0, -985.0), p(20.0, -985.0), p(270.0, -900.0), p(560.0, -630.0), p(560.0, -630.0)]);
    let mut s = Solid::new();
    // what one sees through the arches
    s = s.block([-1100.0, 150.0, -w + 70.0], [1120.0, 460.0, w - 70.0], &dark);
    for x in [-840.0, 860.0] {
        s = street::wheel(s, x, 192.0, w, 1.0, 0.22);
        s = street::wheel(s, x, 192.0, -w, -1.0, 0.22);
    }
    let side = move |a: &mut Art, f: &Pane, front: f32| {
        // front is 1 if it drives to the right on this side
        let x = |v: f32| f.wide / 2.0 + v * front;
        let y = |v: f32| f.high + v + 170.0;
        for v in [-560.0, 40.0, 590.0] {
            f.pen(a, &line(&[p(x(v), y(-625.0)), p(x(v + 10.0), y(-420.0)), p(x(v), y(-200.0))]), 7.0, "#5c1c28");
        }
        f.pen(a, &line(&[p(x(-1330.0), y(-470.0)), p(x(0.0), y(-500.0)), p(x(1300.0), y(-450.0))]), 7.0, "#ffffff");
        for v in [-120.0, 440.0] {
            f.obj(a, &card(x(v) - 55.0, y(-560.0), 110.0, 26.0, 13.0), &Mat::new("#e8eaf0").round(8.0), 3.0);
        }
        f.obj(a, &blob(&[p(x(1290.0), y(-500.0)), p(x(1370.0), y(-430.0)), p(x(1360.0), y(-350.0)), p(x(1240.0), y(-390.0))]), &Mat::new("#fff0b8").round(20.0).gloss(1.0), 4.0);
        f.obj(a, &blob(&[p(x(-1375.0), y(-540.0)), p(x(-1290.0), y(-540.0)), p(x(-1300.0), y(-440.0)), p(x(-1375.0), y(-420.0))]), &Mat::new("#ff7a4a").round(14.0).gloss(1.0), 4.0);
    };
    let panes = move |a: &mut Art, f: &Pane, front: f32| {
        let x = |v: f32| if front > 0.0 { v + 1010.0 } else { f.wide - (v + 1010.0) };
        let y = |v: f32| v + 985.0;
        for q in [
            vec![p(-900.0, -655.0), p(-900.0, -655.0), p(-790.0, -855.0), p(-540.0, -925.0), p(-330.0, -930.0), p(-330.0, -930.0), p(-330.0, -655.0), p(-330.0, -655.0)],
            vec![p(-270.0, -930.0), p(-270.0, -930.0), p(0.0, -930.0), p(210.0, -855.0), p(400.0, -655.0), p(400.0, -655.0), p(-270.0, -655.0), p(-270.0, -655.0)],
        ] {
            f.obj(a, &blob(&q.iter().map(|q| p(x(q[0]), y(q[1]))).collect::<Vec<_>>()), &glass, 5.0);
        }
    };
    s.cut(&cut(&low, 0.0, 1), -w, w, &m)
        .on(Side::Front, move |a, f| side(a, f, 1.0))
        .on(Side::Back, move |a, f| side(a, f, -1.0))
        .cut(&cabin, -w + 75.0, w - 75.0, &m)
        .on(Side::Front, move |a, f| panes(a, f, 1.0))
        .on(Side::Back, move |a, f| panes(a, f, -1.0))
}

/// A sheet with all things of a group, or with those that are named, and their names below them.
pub fn catalog(which: &[String], look: crate::look::Look, turn: f32, above: f32) -> Art {
    // `sport,food` is as good as `sport food`, and a name that does not exist gets an answer
    let which: Vec<&str> = which.iter().flat_map(|w| w.split(',')).map(str::trim).filter(|w| !w.is_empty()).collect();
    if let Some(w) = which.iter().find(|w| !THINGS.iter().any(|t| **w == t.0 || **w == t.1)) {
        let mut groups: Vec<&str> = THINGS.iter().map(|t| t.0).collect();
        groups.dedup();
        crate::film::stop(&format!("there is no thing and no group called \"{w}\". Groups: {}. Things: {}", groups.join(", "), THINGS.iter().map(|t| t.1).collect::<Vec<_>>().join(", ")));
    }
    let all: Vec<_> = THINGS.iter().filter(|t| which.is_empty() || which.iter().any(|w| *w == t.0 || *w == t.1)).collect();
    let across = if all.len() < 5 { all.len().max(1) } else { ((all.len() as f32 * 1.4).sqrt().ceil() as usize).min(9) };
    let (w, h) = (460.0, 400.0);
    let rows = all.len().div_ceil(across);
    let fine = if all.len() < 5 { 1.6 } else { 1.0 };
    let (wide, high) = (across as f32 * w, rows as f32 * h);
    let mut a = Art::styled(look, wide as usize, high as usize, fine);
    a.ambient = [0.5, 0.48, 0.55];
    a.lamps = vec![Lamp { at: [-wide * 0.6, -high * 1.2, wide * 1.4], color: [1.0, 0.92, 0.8], power: 0.72, reach: wide * 9.0 }];
    a.fill(&board(0.0, 0.0, wide, high, 0.0, 1), |_| (hex("#e9dcc4"), 1.0));
    for (i, t) in all.iter().enumerate() {
        let (x, y) = ((i % across) as f32 * w + w / 2.0, (i / across) as f32 * h + h - 70.0);
        let s = thing(t.1).make();
        let (lo, hi) = s.bounds();
        let (sn, cs) = turn.sin_cos();
        let wide = (hi[0] - lo[0]) * cs.abs() + (hi[2] - lo[2]) * sn.abs();
        let (lo, hi) = ([lo[0], lo[1].max(0.0), lo[2]], hi);
        let deep = ((hi[0] - lo[0]) * sn.abs() + (hi[2] - lo[2]) * cs.abs()) * above;
        let size = (390.0 / wide).min(300.0 / (hi[1] - lo[1] + deep));
        a.stand(&s, p(x, y - deep * size * 0.5 + lo[1] * size), size, turn, above);
        a.words(font(), t.1, p(x, y + 52.0), 26.0, hex("#4a3440"));
    }
    a.finish(0.3, 0.03, 0.0, 1);
    a
}
