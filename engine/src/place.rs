//! Whole places to stand in: a sky all round, ground under the feet, trees and houses that stand where they stand. The camera walks through them
//! and goes round the hero. `place("mountains").hour("sunset").season("winter").build(1920.0, 1080.0, scale)`.
use crate::art::{hex, mixc, Art, Brush, Lamp, Mat, C};
use crate::geom::*;
use crate::look::Look;
use crate::solid::{Side, Solid};
use crate::space::{Eye, Hidden, Stamp, V};
use crate::things::nature::cloud_at;
use crate::things::{thing, Prop};
use std::f32::consts::PI;

/// All places there are.
pub const PLACES: [&str; 12] = ["meadow", "forest", "mountains", "beach", "desert", "street", "city", "room", "office", "space", "moon", "underwater"];
pub const HOURS: [&str; 4] = ["morning", "day", "sunset", "night"];
pub const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];
const WEATHERS: [&str; 5] = ["clear", "rain", "snow", "leaves", "bubbles"];

/// A place by its name, and what is special about this one.
#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    pub hour: String,
    pub season: String,
    pub weather: String,
    pub seed: i32,
    pub look: Look,
}
/// A ready place by its name, see [`PLACES`].
pub fn place(name: &str) -> Place {
    assert!(PLACES.contains(&name), "there is no place called {name:?}, only: {}", PLACES.join(", "));
    Place { name: name.into(), hour: "day".into(), season: "summer".into(), weather: "clear".into(), seed: 1, look: crate::look::now() }
}
impl Place {
    /// morning, day, sunset or night.
    pub fn hour(mut self, s: &str) -> Place {
        assert!(HOURS.contains(&s), "there is no hour called {s:?}, only: {}", HOURS.join(", "));
        self.hour = s.into();
        self
    }
    /// spring, summer, autumn or winter.
    pub fn season(mut self, s: &str) -> Place {
        assert!(SEASONS.contains(&s), "there is no season called {s:?}, only: {}", SEASONS.join(", "));
        self.season = s.into();
        self
    }
    /// clear, rain, snow, leaves or bubbles: what falls through the air.
    pub fn weather(mut self, s: &str) -> Place {
        assert!(WEATHERS.contains(&s), "there is no weather called {s:?}, only: {}", WEATHERS.join(", "));
        self.weather = s.into();
        self
    }
    /// Another one of its kind: other trees at other places, other houses.
    pub fn seed(mut self, n: i32) -> Place {
        self.seed = n;
        self
    }
    /// Another look than the film has: for a film that goes from one into the other. Paint on `Art::styled(look, ...)` then.
    pub fn look(mut self, l: Look) -> Place {
        self.look = l;
        self
    }
}

/// The light and the colours of an hour.
#[derive(Clone, Copy)]
struct Hour {
    low: C,
    mid: C,
    high: C,
    cloud: C,
    air: C,
    ambient: C,
    lamp: C,
    power: f32,
    /// where the sun or the moon stands
    sun: V,
    disc: C,
    /// 0 by day, 1 at night
    dark: f32,
}
fn hour(name: &str) -> Hour {
    let c = hex;
    match name {
        "night" => Hour { low: c("#4a63a2"), mid: c("#253671"), high: c("#0f173c"), cloud: c("#4a5a94"), air: c("#3c5292"), ambient: [0.36, 0.41, 0.68], lamp: [0.62, 0.74, 1.0], power: 0.5, sun: [-0.42, 0.42, -0.8], disc: c("#f4eed8"), dark: 1.0 },
        "sunset" => Hour { low: c("#ffd08a"), mid: c("#f2997c"), high: c("#5a5fa8"), cloud: c("#f4b49c"), air: c("#f0b494"), ambient: [0.6, 0.5, 0.6], lamp: [1.0, 0.76, 0.5], power: 0.85, sun: [0.5, 0.13, -0.86], disc: [1.5, 1.38, 1.05], dark: 0.35 },
        "morning" => Hour { low: c("#ffe8c8"), mid: c("#f7cfc8"), high: c("#8cb6dc"), cloud: c("#fff0e4"), air: c("#f4dcd0"), ambient: [0.62, 0.58, 0.62], lamp: [1.0, 0.88, 0.72], power: 0.75, sun: [-0.62, 0.3, -0.7], disc: [1.4, 1.35, 1.15], dark: 0.0 },
        _ => Hour { low: c("#e0f1ec"), mid: c("#a2d6ec"), high: c("#4a9ad4"), cloud: c("#fbf6ee"), air: c("#cde4e8"), ambient: [0.6, 0.6, 0.66], lamp: [1.0, 0.95, 0.84], power: 0.8, sun: [-0.55, 0.75, 0.5], disc: [1.5, 1.45, 1.2], dark: 0.0 },
    }
}

/// How many units of the round picture one radian has, and where its horizon is.
const R: f32 = 1400.0;
const ROUND: f32 = 2.0 * PI * R;
const LINE: f32 = 1000.0;

/// A picture that is read at any size without flickering. It repeats across, and down as well if it is a ground.
struct Smooth {
    all: Vec<(usize, usize, Vec<C>)>,
    /// pixels for one unit
    fine: f32,
    down: bool,
}
impl Smooth {
    fn new(a: Art, down: bool, fine: f32) -> Smooth {
        let mut all = vec![(a.w, a.h, a.px)];
        while all.last().unwrap().0.min(all.last().unwrap().1) > 7 {
            let (w, h, b) = all.last().unwrap();
            let (m, n) = (w / 2, h / 2);
            let half = (0..m * n)
                .map(|i| {
                    let (x, y) = (i % m * 2, i / m * 2);
                    let q = [b[y * w + x], b[y * w + x + 1], b[(y + 1) * w + x], b[(y + 1) * w + x + 1]];
                    std::array::from_fn(|z| (q[0][z] + q[1][z] + q[2][z] + q[3][z]) / 4.0)
                })
                .collect();
            all.push((m, n, half));
        }
        Smooth { all, fine, down }
    }
    /// `foot` is how many units one pixel of the frame covers.
    fn read(&self, x: f32, y: f32, foot: f32) -> C {
        let level = (foot * self.fine).max(1.0).log2().min(self.all.len() as f32 - 1.001);
        let (n, u) = (level as usize, level.fract());
        let c = self.level(n, x, y);
        if u < 0.02 {
            return c;
        }
        mixc(c, self.level(n + 1, x, y), u)
    }
    fn level(&self, n: usize, x: f32, y: f32) -> C {
        let (w, h, b) = &self.all[n];
        let (sx, sy) = (*w as f32 / self.all[0].0 as f32 * self.fine, *h as f32 / self.all[0].1 as f32 * self.fine);
        let (fx, fy) = (x * sx - 0.5, y * sy - 0.5);
        let (i, j) = (fx.floor(), fy.floor());
        let (u, v) = (fx - i, fy - j);
        let (w1, h1) = (*w as i32, *h as i32);
        let row = |j: i32| if self.down { j.rem_euclid(h1) } else { j.clamp(0, h1 - 1) } as usize * w;
        let (r0, r1) = (row(j as i32), row(j as i32 + 1));
        let (c0, c1) = ((i as i32).rem_euclid(w1) as usize, (i as i32 + 1).rem_euclid(w1) as usize);
        let (p, q, r, s) = (b[r0 + c0], b[r0 + c1], b[r1 + c0], b[r1 + c1]);
        std::array::from_fn(|z| (p[z] * (1.0 - u) + q[z] * u) * (1.0 - v) + (r[z] * (1.0 - u) + s[z] * u) * v)
    }
}

/// A strip of another ground that runs along x: a path, a road, a pavement.
struct Band {
    from: f32,
    to: f32,
    tile: usize,
    /// how far its edge wanders
    ragged: f32,
    /// a line along both edges: colour, width
    edge: Option<(C, f32)>,
}
struct Ground {
    tiles: Vec<Smooth>,
    bands: Vec<Band>,
    /// dashes in the middle of the road: z, width
    dashes: Option<f32>,
    /// where the sea begins (towards -z), and its two colours
    sea: Option<(f32, usize)>,
    other: C,
    /// light that plays on the bottom of the sea
    play: f32,
}
enum What {
    Stamp(usize),
    Solid(usize),
}
struct Item {
    at: V,
    size: f32,
    heading: f32,
    what: What,
    flip: f32,
    /// how fast it goes along x
    drive: f32,
    /// it hangs or swims
    bob: f32,
    shade: f32,
    /// how much light it throws on the ground
    pool: f32,
}
struct Picture {
    stamp: Stamp,
    /// its foot on the sheet, and how many units of the sheet one of the room gets
    foot: P,
    unit: f32,
    wide: f32,
    high: f32,
}
/// A place that is built. Keep it in a `OnceLock`: building takes some seconds, showing does not.
pub struct World {
    pub of: Place,
    size: P,
    hour: Hour,
    sky: Smooth,
    ground: Option<Ground>,
    pictures: Vec<Picture>,
    solids: Vec<Solid>,
    items: Vec<Item>,
    walls: Vec<(V, V, Solid)>,
    /// where the floor of a room ends (left, back, right, front), and the colour of the nothing around it: a set on a stage
    stage: Option<([f32; 4], C)>,
    /// how far it goes on along x until it repeats, 0 if it is a room
    pub span: f32,
    fog: f32,
}

fn sky_sheet(look: Look, scale: f32, high: f32) -> (Art, f32) {
    let fine = (0.72 * scale).max(0.12);
    (Art::styled(look, ROUND.ceil() as usize, high as usize, fine), fine)
}
/// Noise that comes back to itself after one turn.
fn ring(x: f32, cells: f32, seed: i32) -> f32 {
    let (s, c) = (x / R).sin_cos();
    let r = cells / (2.0 * PI);
    noise(c * r + 40.0, s * r + 40.0, seed)
}
fn crest(x: f32, cells: f32, seed: i32) -> f32 {
    let peak = |v: f32| 1.0 - (2.0 * v - 1.0).abs();
    0.6 * peak(ring(x, cells, seed)) + 0.27 * peak(ring(x, cells * 2.7, seed + 1)) + 0.1 * peak(ring(x, cells * 7.0, seed + 2)) + 0.035 * ring(x, cells * 26.0, seed + 3)
}
fn az(v: V) -> f32 {
    v[0].atan2(v[2]).rem_euclid(2.0 * PI) * R
}
/// Everything between `top(x)` and the horizon.
fn below(a: &mut Art, step: f32, top: &dyn Fn(f32) -> f32, f: impl Fn(P, f32) -> C) {
    let n = (ROUND / step) as i32;
    let mut pts: Vec<P> = (0..=n).map(|i| i as f32 * ROUND / n as f32).map(|x| p(x, top(x))).collect();
    pts.extend([p(ROUND + 4.0, LINE + 80.0), p(-4.0, LINE + 80.0)]);
    a.fill(&cut(&pts, 0.0, 1), |q| (f(q, q[1] - top(q[0])), 1.0));
}
/// Mountains: foot, height, how many, colours of the rock in light and shade, snow, how far down it lies.
#[allow(clippy::too_many_arguments)]
fn range(a: &mut Art, foot: f32, high: &dyn Fn(f32) -> f32, cells: f32, seed: i32, rock: [C; 3], snow: [C; 2], line_: f32, sun: f32) {
    let top = |x: f32| foot - high(x) * crest(x, cells, seed);
    below(a, 8.0, &top, |q, down| {
        let v = down / 150.0;
        let s = cells / 20.0;
        let bend = 60.0 * (noise(q[0] / 210.0, q[1] / 160.0, seed + 7) - 0.5);
        let u = (q[0] + bend) / 74.0 * s.max(0.7);
        let n = |du: f32| noise(u + du + 0.45 * v, v * 0.8, seed + 9) * 0.62 + noise((u + du) * 2.7 - v, v * 2.1, seed + 10) * 0.38;
        let to = if (sun - q[0]).rem_euclid(ROUND) < ROUND / 2.0 { 1.0 } else { -1.0 };
        let lean = (n(-0.16) - n(0.16)) * to + 0.04 * (noise(q[0] / 6.0, q[1] / 5.0, 3) - 0.5);
        let lit = smooth(-0.02, 0.012, lean);
        let deep = smooth(0.05, 0.11, -lean);
        let c = mixc(mixc(rock[1], rock[2], deep), rock[0], lit);
        let edge = line_ + 0.75 * (n(0.5) - 0.5) * 2.0 + 0.5 * lean * 8.0;
        mixc(mixc(snow[1], snow[0], lit), c, smooth(edge - 0.06, edge + 0.06, v))
    });
    for i in 0..1100 {
        let x = i as f32 * 8.0;
        a.pen(&line(&[p(x, top(x) + 1.5), p(x + 4.0, top(x + 4.0) + 1.5), p(x + 8.0, top(x + 8.0) + 1.5)]), 1.6, mixc(snow[0], rock[2], 0.4));
    }
}
/// A wood far away: tops of trees along a hill.
fn wood(a: &mut Art, foot: f32, high: f32, hill: f32, step: f32, c: C, lit: C, sharp: bool, seed: i32) {
    let base = |x: f32| foot - high * 0.4 - hill * ring(x, 7.0, seed);
    let n = (ROUND / step) as i32;
    let step = ROUND / n as f32;
    let top = |x: f32| {
        let i = (x / step).floor();
        let u = x / step - i;
        let h = high * (0.35 + 0.65 * hash((i as i32).rem_euclid(n), 1, seed));
        let form = if sharp { 1.0 - (2.0 * u - 1.0).abs() } else { (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt() };
        base(x) - h * form
    };
    below(a, step / if sharp { 4.0 } else { 7.0 }, &top, |q, down| {
        let n = noise(q[0] / step * 2.0, q[1] / step * 1.6, seed + 1);
        mixc(c, lit, 0.85 * smooth(high * 0.9, 0.0, down) * smooth(0.3, 0.75, n) + 0.25 * smooth(0.0, 120.0, down))
    });
}
fn hills(a: &mut Art, foot: f32, high: f32, cells: f32, c: C, lit: C, seed: i32) {
    let top = |x: f32| foot - high * (0.25 + 0.75 * ring(x, cells, seed)) - high * 0.12 * ring(x, cells * 4.0, seed + 1);
    below(a, 10.0, &top, |q, down| {
        let v = fbm(q[0] / 130.0, q[1] / 30.0, seed + 2);
        mixc(lit, c, clamp01(smooth(-6.0, high * 0.7, down) + 0.7 * (v - 0.5)))
    });
    for i in 0..880 {
        let x = i as f32 * 10.0;
        a.pen(&line(&[p(x, top(x) + 1.0), p(x + 5.0, top(x + 5.0) + 1.0), p(x + 10.0, top(x + 10.0) + 1.0)]), 2.2, mixc(c, hex("#2a1c48"), 0.35));
    }
}
fn skyline(a: &mut Art, foot: f32, high: f32, wide: f32, c: C, lit: C, dark: f32, seed: i32) {
    let mut x = 0.0;
    let mut i = 0;
    while x < ROUND {
        let h = |k: i32| hash(i, k, seed);
        let w = wide * (0.6 + 0.9 * h(1));
        let y = high * (0.3 + 0.7 * h(2) * (0.4 + 0.6 * ring(x, 5.0, seed)));
        let col = mixc(c, lit, 0.5 * h(3));
        let body = board(x, foot - y, w.min(ROUND - x), y + 90.0, 0.0, 1);
        a.fill(&body, |q| (mixc(mixc(col, lit, 0.35), col, smooth(x, x + w, q[0])), 1.0));
        if h(4) < 0.3 {
            a.tone(&board(x + w * 0.44, foot - y - high * 0.16, w * 0.06, high * 0.17, 0.0, 1), col, 1.0);
        }
        let step = wide * 0.17;
        let (m, n) = ((w / step) as i32, (y / step / 1.3) as i32);
        for k in 0..m * n {
            let v = hash(k, i, seed + 5);
            let q = p(x + step * ((k % m) as f32 + 0.35), foot - y + step * 1.3 * ((k / m) as f32 + 0.5));
            let on = v < 0.12 + 0.4 * dark;
            if on || v > 0.5 {
                a.tone(&board(q[0], q[1], step * 0.45, step * 0.6, 0.0, 1), if on { hex("#ffdf90") } else { mixc(col, hex("#24305c"), 0.3) }, if on { 0.25 + 0.7 * dark } else { 0.7 });
            }
        }
        a.pen(&board(x, foot - y, w.min(ROUND - x), y + 90.0, 0.0, 1), wide * 0.03, mixc(col, hex("#1c1838"), 0.45));
        x += w + wide * 0.1 * h(6);
        i += 1;
    }
}
fn stars(a: &mut Art, n: i32, low: f32, k: f32) {
    for i in 0..n {
        let h = |z: i32| hash(i, z, 31);
        let r = 0.9 + 2.6 * h(3).powi(3);
        let q = p(h(1) * ROUND, low * h(2));
        a.tone(&oval(q, r, r), mixc([1.0, 0.97, 0.9], [0.75, 0.85, 1.0], h(5)), k * (0.35 + 0.65 * h(4)));
    }
}
fn planet(a: &mut Art, q: P, r: f32, c: &str, d: &str, kind: i32) {
    a.glow(q, r * 2.2, hex(c), 0.22);
    let back = |a: &mut Art, s: f32| {
        if kind == 1 {
            let pts: Vec<P> = (0..=30).map(|i| i as f32 / 30.0 * PI).map(|an| p(q[0] + an.cos() * r * 1.9 + s * an.sin() * r * 0.12, q[1] + s * an.sin() * r * 0.42 - an.cos() * r * 0.3)).collect();
            a.pen(&line(&pts), r * 0.13, hex("#f0dcb0"));
            let pts: Vec<P> = pts.iter().map(|e| p(q[0] + (e[0] - q[0]) * 0.84, q[1] + (e[1] - q[1]) * 0.84)).collect();
            a.pen(&line(&pts), r * 0.07, hex("#c8a078"));
        }
    };
    back(a, -1.0);
    let s = oval(q, r, r);
    a.obj(&s, &Mat::new(c).round(r).rough(0.3), 0.0);
    a.clip(&s, |a| {
        for i in 0..9 {
            let h = |k: i32| hash(i, k, kind * 7 + 3);
            if kind == 2 {
                // land and clouds
                let e = p(q[0] + (h(1) - 0.5) * 1.7 * r, q[1] + (h(2) - 0.5) * 1.7 * r);
                let b: Vec<P> = (0..9).map(|k| k as f32 / 9.0 * 2.0 * PI).enumerate().map(|(k, an)| (an, r * (0.16 + 0.2 * hash(k as i32, i, 9)))).map(|(an, l)| p(e[0] + an.cos() * l * 1.3, e[1] + an.sin() * l)).collect();
                a.tone(&blob(&b), if i % 3 == 2 { hex("#ffffff") } else { hex(d) }, 0.8);
            } else {
                let y = q[1] + (i as f32 / 8.0 * 2.0 - 1.0) * r;
                a.tone(&tube(&line(&[p(q[0] - r, y + r * 0.1), p(q[0], y - r * 0.06), p(q[0] + r, y + r * 0.08)]), |_| r * (0.05 + 0.12 * h(1))), hex(d), 0.55);
            }
        }
        a.soft(&oval(p(q[0] + r * 0.55, q[1] + r * 0.4), r * 1.02, r * 1.08).map(|e| e), hex("#0a0820"), 0.42, r * 0.3);
    });
    back(a, 1.0);
}

fn paint_sky(of: &Place, h: &Hour, scale: f32) -> Smooth {
    let name = of.name.as_str();
    let out = matches!(name, "space" | "underwater");
    let (mut a, fine) = sky_sheet(of.look, scale, if out { 2.0 * LINE } else { LINE + 70.0 });
    let st = a.style;
    let sun = p(az(h.sun), LINE - R * h.sun[1] / h.sun[0].hypot(h.sun[2]));
    a.ambient = [0.62, 0.6, 0.66];
    a.lamps = vec![Lamp { at: [sun[0], sun[1] - 3000.0, 4000.0], color: h.lamp, power: 0.7, reach: 40000.0 }];
    let whole = board(-4.0, -4.0, ROUND + 8.0, 2.0 * LINE + 8.0, 0.0, 1);
    let off = |x: f32| ((x - sun[0] + ROUND / 2.0).rem_euclid(ROUND) - ROUND / 2.0).abs() / (ROUND / 2.0);
    // what lies over the seam is painted on both sides of it
    let twice = |a: &mut Art, x: f32, w: f32, f: &dyn Fn(&mut Art, f32)| {
        for x in [x, x - ROUND, x + ROUND] {
            if x > -w && x < ROUND + w {
                f(a, x);
            }
        }
    };
    if matches!(name, "space" | "moon") {
        a.fill(&whole, |q| {
            let s = |c: f32, z: i32| 0.6 * ring(q[0] + 200.0 * noise(q[1] / 300.0, 1.0, z), c, z) + 0.4 * ring(q[0] + q[1], c * 3.0, z + 1);
            let v = noise(q[1] / 380.0, 3.0, 5);
            let c = mixc(hex("#0b0c26"), hex("#182052"), v);
            let c = mixc(c, hex("#6a3a9c"), 0.5 * smooth(0.52, 0.85, s(6.0, 21) * 0.7 + 0.4 * v));
            (mixc(c, hex("#2c8ca8"), 0.42 * smooth(0.55, 0.9, s(5.0, 33) * 0.75 + 0.35 * (1.0 - v))), 1.0)
        });
        stars(&mut a, 1700, 2.0 * LINE, 1.0);
        let mid = PI * R;
        if name == "moon" {
            planet(&mut a, p(mid - 420.0, LINE - 520.0), 150.0, "#3f86d0", "#5aa860", 2);
        } else {
            planet(&mut a, p(mid - 560.0, LINE - 190.0), 210.0, "#e08a58", "#f4c48a", 0);
            planet(&mut a, p(mid + 640.0, LINE - 420.0), 96.0, "#7a8ce0", "#b8c4f8", 1);
            planet(&mut a, p(mid + 420.0, LINE + 260.0), 58.0, "#58b8a8", "#a4e8d0", 0);
            planet(&mut a, p(mid - 2600.0, LINE - 100.0), 260.0, "#3f86d0", "#5aa860", 2);
            planet(&mut a, p(mid + 2700.0, LINE - 260.0), 150.0, "#c8608c", "#f0a8b8", 1);
            let s = p(mid + 3900.0, LINE - 200.0);
            a.glow(s, 900.0, [1.0, 0.8, 0.5], 0.6);
            a.tone(&oval(s, 90.0, 90.0), [1.6, 1.5, 1.2], 1.0);
        }
        return Smooth::new(a, false, fine);
    }
    if name == "underwater" {
        a.fill(&whole, |q| {
            let u = q[1] / LINE;
            let c = mixc(hex("#b8f4e8"), hex("#3fb4c4"), smooth(0.0, 0.45, u));
            let c = mixc(c, hex("#1c6c98"), smooth(0.4, 1.0, u));
            let ray = ring(q[0] + 260.0 * u, 60.0, 5) * 0.6 + ring(q[0] + 260.0 * u, 23.0, 6) * 0.4;
            (mixc(c, hex("#d8fff0"), 0.55 * smooth(0.5, 0.8, ray) * (1.0 - u * 0.9).max(0.0)), 1.0)
        });
        let c = |k: f32| mixc(hex("#1c6c98"), hex("#0f3c6a"), k);
        hills(&mut a, LINE + 20.0, 190.0, 14.0, c(0.1), c(-0.12), 3);
        hills(&mut a, LINE + 40.0, 110.0, 24.0, c(0.45), c(0.2), 5);
        return Smooth::new(a, false, fine);
    }
    a.fill(&whole, |q| {
        let up = ((LINE - q[1]) / LINE).clamp(-0.1, 1.0) + 0.05 * (ring(q[0], 40.0, 5) * noise(q[1] / 50.0, 1.0, 6) - 0.25);
        let near = (1.0 - off(q[0]) * 1.4).max(0.0).powi(2) * smooth(0.0, 0.3, h.dark) * (1.0 - smooth(0.5, 1.0, h.dark));
        let low = mixc(h.low, h.disc, 0.25 * near);
        let mid = mixc(h.mid, h.low, 0.6 * near);
        (mixc(mixc(low, mid, smooth(0.02, 0.36, up)), mixc(h.high, h.mid, 0.4 * near), smooth(0.26, 0.9, up)), 1.0)
    });
    // the brush of the one who painted it
    for i in 0..420 {
        let v = |k: i32| hash(i, k, 91);
        let (x, y) = (v(1) * ROUND, v(2) * LINE);
        let up = (LINE - y) / LINE;
        let c = mixc(mixc(h.low, h.mid, smooth(0.02, 0.36, up)), h.high, smooth(0.26, 0.9, up));
        a.brush(&line(&[p(x, y), p(x + 150.0, y - 12.0 * v(3)), p(x + 260.0 + 160.0 * v(4), y + 10.0 * v(5))]), &Brush::of(mixc(c, h.cloud, 0.3 * v(6)), 26.0 + 40.0 * v(7)).a(0.2).dry(0.35).seed(i));
    }
    if h.dark > 0.9 {
        stars(&mut a, 900, 860.0, 0.9);
    }
    let sheltered = matches!(name, "room" | "office");
    a.glow(sun, if h.dark > 0.9 { 460.0 } else { 900.0 }, [h.lamp[0], h.lamp[1], h.lamp[2]], 0.35);
    a.glow(sun, 200.0, [1.0, 0.92, 0.7], 0.5);
    a.tone(&oval(sun, 50.0, 50.0), h.disc, 1.0);
    if h.dark > 0.9 {
        for (x, y, r) in [(-14.0, -12.0, 10.0), (16.0, 6.0, 7.0), (-6.0, 20.0, 12.0)] {
            a.tone(&oval(p(sun[0] + x, sun[1] + y), r, r), hex("#c9c0b0"), 0.5);
        }
    }
    if h.dark > 0.2 && h.dark < 0.9 {
        // long thin clouds, lit from below
        for i in 0..64 {
            let v = |k: i32| hash(i, k, 77 + of.seed);
            let (x, y) = (v(1) * ROUND, LINE - 150.0 - 640.0 * v(2).powf(1.2));
            let long = 160.0 + 480.0 * v(3);
            let c = mixc(hex("#ffe0a8"), h.cloud, smooth(0.0, 0.55, off(x)));
            for j in 0..5 {
                let d = |k: i32| hash(i * 9 + j, k, 78) - 0.5;
                let (dx, dy) = (d(1) * long * 0.6, d(2) * 34.0);
                twice(&mut a, x, 700.0, &|a, x| a.brush(&line(&[p(x + dx - long / 2.0, y + dy + 7.0), p(x + dx - long / 6.0, y + dy - 3.0), p(x + dx + long / 5.0, y + dy + 2.0), p(x + dx + long / 2.0, y + dy - 8.0)]), &Brush::of(c, 12.0 + 22.0 * v(5)).a(0.42).dry(0.55).taper(0.4, 0.5).seed(i * 9 + j)));
            }
        }
    }
    let many = if of.weather == "rain" { 60 } else if h.dark > 0.2 && h.dark < 0.9 { 9 } else if h.dark > 0.9 { 8 } else { 22 };
    let grey = if of.weather == "rain" { mixc(h.cloud, hex("#7c88a0"), 0.6) } else { h.cloud };
    let mut heaps: Vec<i32> = (0..many).collect();
    let up = |i: i32| hash(i, 2, 55 + of.seed);
    heaps.sort_by(|i, j| up(*i).total_cmp(&up(*j)));
    for i in heaps {
        let v = |k: i32| hash(i, k, 55 + of.seed);
        // near the horizon they are small and pale
        let u = v(2);
        let y = LINE - 110.0 - 660.0 * u;
        let s = lerp(0.34, 1.05, u) * (0.7 + 0.6 * v(3)) * if of.weather == "rain" { 1.7 } else { 1.0 };
        let c = mixc(grey, h.air, 0.5 * (1.0 - u));
        let x = (i as f32 + 0.8 * v(1)) / many as f32 * ROUND;
        twice(&mut a, x, 700.0, &|a, x| cloud_at(a, p(x, y), s, c, i + of.seed * 100));
    }
    let far = |c: &str, k: f32| mixc(mixc(hex(c), h.air, k), hex("#141c44"), 0.45 * h.dark.powi(2) * (1.0 - k * 0.6));
    let snowy = of.season == "winter";
    let green = |k: f32| -> (C, C) {
        match of.season.as_str() {
            "winter" => (far("#a9bcd8", k), far("#f2f6fc", k)),
            "autumn" => (far("#b8743c", k), far("#ecb45c", k)),
            "spring" => (far("#74b06a", k), far("#c4e08c", k)),
            _ => (far("#5a9a5c", k), far("#b0cf74", k)),
        }
    };
    let rocks = |k: f32| [far("#c9a898", k), far("#8478a0", k), far("#5a5488", k)];
    let ice = |k: f32| [far("#fff8ee", k), far("#b0b4dc", k)];
    a.style = st;
    match name {
        "mountains" => {
            range(&mut a, LINE + 20.0, &|x| 170.0 + 110.0 * ring(x, 7.0, 3), 46.0, 11 + of.seed, rocks(0.62), ice(0.5), 0.6, sun[0]);
            a.fill(&whole, |q| (h.air, 0.5 * smooth(LINE - 150.0, LINE + 10.0, q[1])));
            range(&mut a, LINE + 50.0, &|x| 290.0 + 260.0 * ring(x, 6.0, 5), 24.0, 25 + of.seed, rocks(0.25), ice(0.18), if snowy { 1.7 } else { 0.95 }, sun[0]);
            a.fill(&whole, |q| (h.air, 0.6 * smooth(LINE - 200.0, LINE + 30.0, q[1])));
            let (c, d) = green(0.45);
            wood(&mut a, LINE + 10.0, 34.0, 120.0, 13.0, mixc(c, far("#3f6a64", 0.4), 0.6), d, true, 41);
            let (c, d) = green(0.18);
            wood(&mut a, LINE + 30.0, 56.0, 60.0, 21.0, mixc(c, far("#2f5a50", 0.15), 0.6), d, true, 43);
        }
        "desert" => {
            range(&mut a, LINE + 10.0, &|x| 90.0 + 120.0 * smooth(0.5, 0.7, ring(x, 9.0, 3)), 30.0, 61, [far("#e8a878", 0.4), far("#b87868", 0.4), far("#8c5a6a", 0.4)], [far("#e8a878", 0.4), far("#b87868", 0.4)], 0.0, sun[0]);
            hills(&mut a, LINE + 20.0, 120.0, 9.0, far("#d09a58", 0.3), far("#ffdc98", 0.2), 9);
            hills(&mut a, LINE + 40.0, 80.0, 17.0, far("#c88a4c", 0.1), far("#ffd488", 0.05), 12);
        }
        "beach" => {
            hills(&mut a, LINE + 90.0, 150.0, 5.0, far("#5a9c98", 0.55), far("#a8d0b0", 0.5), 15);
        }
        "city" | "street" => {
            let c = |k: f32| (far("#8c8cb4", k), far("#d8c0b8", k));
            let (x, y) = c(0.62);
            skyline(&mut a, LINE + 20.0, 420.0, 96.0, x, y, h.dark, 3 + of.seed);
            a.fill(&whole, |q| (h.air, 0.4 * smooth(LINE - 260.0, LINE, q[1])));
            let (x, y) = c(0.32);
            skyline(&mut a, LINE + 30.0, if name == "city" { 330.0 } else { 150.0 }, 74.0, x, y, h.dark, 9 + of.seed);
        }
        _ if sheltered => {}
        _ => {
            let (c, d) = green(0.6);
            hills(&mut a, LINE + 10.0, 210.0, 8.0, c, d, 3 + of.seed);
            a.fill(&whole, |q| (h.air, 0.35 * smooth(LINE - 150.0, LINE, q[1])));
            let (c, d) = green(0.35);
            hills(&mut a, LINE + 30.0, 150.0, 13.0, c, d, 6 + of.seed);
            wood(&mut a, LINE + 26.0, 44.0, 44.0, 24.0, mixc(c, far("#33604c", 0.3), 0.5), d, false, 45);
            if name == "forest" {
                for (i, k) in [0.4, 0.2].into_iter().enumerate() {
                    let (c, d) = green(k);
                    wood(&mut a, LINE + 20.0, 170.0 + 60.0 * i as f32, 40.0, 60.0 + 20.0 * i as f32, mixc(c, far("#24483c", k), 0.6), mixc(d, c, 0.4), i == 0, 47 + i as i32);
                }
            }
        }
    }
    Smooth::new(a, false, fine)
}

/// One tile of ground covers so many units of the room.
const TILE: f32 = 3600.0;
const CLOTH: f32 = 1500.0;
/// The two edges of the road of the street and the city, and the size of what drives there.
const CURB: f32 = -450.0;
const FAR_CURB: f32 = -1800.0;
const RIDE: f32 = 0.6;
/// A piece of ground seen from above. It repeats, so everything near an edge is painted on the other side as well.
fn tile(kind: &str, h: &Hour, of: &Place, scale: f32) -> Smooth {
    let fine = (1.0 * scale).clamp(0.3, 1.0);
    let mut a = Art::styled(of.look, CLOTH as usize, CLOTH as usize, fine);
    a.ambient = [1.0; 3];
    let light = |c: C| -> C { std::array::from_fn(|i| c[i] * (h.ambient[i] + h.lamp[i] * h.power * 0.62).min(1.12)) };
    let col = |s: &str| light(hex(s));
    let (base, tones): (&str, [&str; 4]) = match kind {
        "grass" => match of.season.as_str() {
            "autumn" => ("#b49a4c", ["#c8ac54", "#9a8440", "#d08a40", "#a8a050"]),
            "winter" => ("#e6edf7", ["#f8fbff", "#c4d0ea", "#d4def0", "#ffffff"]),
            "spring" => ("#86bc58", ["#a0d068", "#6ca84c", "#b8dc7c", "#78b250"]),
            _ => ("#6cab50", ["#84c25c", "#559644", "#9cce68", "#4c8c48"]),
        },
        "snow" => ("#e6edf7", ["#f8fbff", "#c4d0ea", "#d4def0", "#ffffff"]),
        "sand" => ("#ecca90", ["#f8dea8", "#dcb478", "#e4be84", "#fce8b8"]),
        "seabed" => ("#8cc0b0", ["#a8d8c0", "#78a8a4", "#94c8b4", "#c0e8cc"]),
        "path" => ("#c89c6c", ["#dcb484", "#ac8058", "#d0a474", "#b88c60"]),
        "asphalt" => ("#7a7688", ["#86828e", "#6c687c", "#807c8c", "#747084"]),
        "slabs" => ("#c4b8b0", ["#d0c4ba", "#b4a8a4", "#ccc0b4", "#bcb0ac"]),
        "planks" => ("#c08a58", ["#d09c68", "#a87448", "#c89260", "#b47e50"]),
        "moon" => ("#a8a6b4", ["#bcbac6", "#8e8c9e", "#b0aebc", "#9a98a8"]),
        _ => ("#3f9cb8", ["#5cb8cc", "#2f84a8", "#4caac0", "#80d0d8"]), // water
    };
    let whole = board(-2.0, -2.0, CLOTH + 4.0, CLOTH + 4.0, 0.0, 1);
    let st = a.style;
    let base = st.mix(col(base));
    let tones = tones.map(col);
    a.fill(&whole, |_| (base, 1.0));
    let many = |a: &mut Art, q: P, r: f32, f: &dyn Fn(&mut Art, P)| {
        for dx in [0.0, -CLOTH, CLOTH] {
            for dy in [0.0, -CLOTH, CLOTH] {
                let e = p(q[0] + dx, q[1] + dy);
                if e[0] > -r && e[0] < CLOTH + r && e[1] > -r && e[1] < CLOTH + r {
                    f(a, e);
                }
            }
        }
    };
    let (n, long, wide, turn) = match kind {
        "grass" => (3400, 30.0, 13.0, 1.3),
        "water" => (900, 130.0, 13.0, 0.12),
        "sand" | "seabed" => (800, 150.0, 15.0, 0.25),
        "snow" => (420, 150.0, 26.0, 0.5),
        "asphalt" => (700, 60.0, 12.0, 3.0),
        "planks" => (900, 150.0, 5.0, 0.03),
        "slabs" => (700, 50.0, 12.0, 3.0),
        _ => (1100, 60.0, 14.0, 0.8),
    };
    let snow = kind == "grass" && of.season == "winter";
    let (n, long, wide) = if snow { (420, 150.0, 26.0) } else { (n, long, wide) };
    for i in 0..n {
        let v = |k: i32| hash(i, k, 300);
        let (an, l) = ((v(3) - 0.5) * 2.0 * turn, long * (0.6 + 0.8 * v(4)));
        let (dx, dy) = (an.cos() * l, an.sin() * l);
        let b = Brush::of(tones[(v(5) * 3.99) as usize], wide * (0.7 + 0.6 * v(6))).a(if snow || kind == "snow" { 0.4 } else { 0.62 }).dry(0.4).taper(0.25, 0.45).seed(i);
        many(&mut a, p(v(1) * CLOTH, v(2) * CLOTH), l + 40.0, &|a, q| a.brush(&line(&[q, p(q[0] + dx * 0.5, q[1] + dy * 0.5 + l * 0.05), p(q[0] + dx, q[1] + dy)]), &b));
    }
    let ink = mixc(base, hex("#241838"), 0.5);
    match kind {
        "grass" if !snow => {
            for i in 0..210 {
                let v = |k: i32| hash(i, k, 320);
                let c = match of.season.as_str() {
                    "autumn" => ["#d8602c", "#f0a83c", "#b84a34"][(v(3) * 2.99) as usize],
                    _ => ["#fff8e0", "#ffdc5c", "#f29ab8"][(v(3) * 2.99) as usize],
                };
                many(&mut a, p(v(1) * CLOTH, v(2) * CLOTH), 20.0, &|a, q| a.tone(&oval(q, 3.2, 2.6), col(c), 0.85));
            }
        }
        "slabs" => {
            for i in 0..12 {
                let y = i as f32 * CLOTH / 12.0;
                a.pen(&line(&[p(-4.0, y), p(CLOTH / 2.0, y), p(CLOTH + 4.0, y)]), 3.4, ink);
                for j in 0..8 {
                    let x = (j as f32 + if i % 2 == 0 { 0.0 } else { 0.5 }) * CLOTH / 8.0;
                    a.pen(&line(&[p(x, y), p(x, y + CLOTH / 12.0)]), 3.4, ink);
                }
            }
        }
        "planks" => {
            let rows = 24;
            for i in 0..rows {
                let y = i as f32 * CLOTH / rows as f32;
                let c = tones[(hash(i, 1, 5) * 3.99) as usize];
                a.tone(&board(-2.0, y, CLOTH + 4.0, CLOTH / rows as f32, 0.0, 1), c, 0.34);
                a.pen(&line(&[p(-4.0, y), p(CLOTH / 2.0, y), p(CLOTH + 4.0, y)]), 3.0, ink);
                for j in 0..2 {
                    let x = (j as f32 * 0.5 + 0.45 * hash(i, 2, 5)) * CLOTH;
                    a.pen(&line(&[p(x, y), p(x, y + CLOTH / rows as f32)]), 3.0, ink);
                }
            }
        }
        "path" | "asphalt" | "moon" | "sand" | "seabed" => {
            for i in 0..if kind == "path" { 260 } else { 90 } {
                let v = |k: i32| hash(i, k, 330);
                let r = 2.0 + 5.0 * v(3) * v(4);
                many(&mut a, p(v(1) * CLOTH, v(2) * CLOTH), 20.0, &|a, q| {
                    a.tone(&oval(p(q[0] + 1.0, q[1] + 1.6), r * 1.2, r), ink, 0.45);
                    a.tone(&oval(q, r * 1.15, r * 0.9), tones[3], 0.9);
                });
            }
            if kind == "moon" {
                for i in 0..26 {
                    let v = |k: i32| hash(i, k, 340);
                    let r = 16.0 + 90.0 * v(3).powi(3);
                    many(&mut a, p(v(1) * CLOTH, v(2) * CLOTH), 160.0, &|a, q| {
                        a.soft(&oval(q, r, r), mixc(base, ink, 0.5), 0.6, r * 0.12);
                        a.soft(&oval(p(q[0] + r * 0.14, q[1] + r * 0.16), r * 0.8, r * 0.8), tones[0], 0.7, r * 0.14);
                        a.pen(&arc(q, r * 1.04, r * 1.04, 0.2, 2.6), 4.0, tones[3]);
                    });
                }
            }
        }
        _ => {}
    }
    Smooth::new(a, true, fine * CLOTH / TILE)
}

/// Places for things, not too near to each other.
fn scatter(n: i32, x: [f32; 2], z: [f32; 2], gap: f32, seed: i32) -> Vec<(f32, f32, i32)> {
    let mut all: Vec<(f32, f32, i32)> = vec![];
    for i in 0..n {
        let (a, b) = (lerp(x[0], x[1], hash(i, 1, seed)), lerp(z[0], z[1], hash(i, 2, seed)));
        if gap < 1.0 || !all.iter().any(|q| (q.0 - a).hypot(q.1 - b) < gap) {
            all.push((a, b, i));
        }
    }
    all
}

impl Place {
    /// Build it for a frame of this size. This takes some seconds, so do it once: `WORLD.get_or_init(|| place("beach").build(W, H, scale))`.
    pub fn build(&self, wide: f32, high: f32, scale: f32) -> World {
        let name = self.name.as_str();
        let mut h = hour(&self.hour);
        match name {
            "space" | "moon" => h = Hour { ambient: [0.5, 0.5, 0.62], air: hex("#232a5c"), dark: 1.0, power: 0.85, lamp: [1.0, 0.95, 0.86], sun: [-0.6, 0.6, 0.5], ..h },
            "underwater" => h = Hour { ambient: [0.5, 0.68, 0.74], air: hex("#1a6188"), lamp: [0.8, 1.0, 0.95], power: 0.7, sun: [-0.3, 1.0, 0.3], dark: 0.0, ..h },
            "room" | "office" => h = Hour { ambient: mixc(h.ambient, [0.6, 0.55, 0.55], 0.6), lamp: mixc(h.lamp, [1.0, 0.9, 0.74], 0.6), power: h.power.max(0.62), sun: [-0.5, 0.8, 0.6], ..h },
            _ => {}
        }
        if self.weather == "rain" {
            h.power *= 0.6;
            for c in [&mut h.low, &mut h.mid, &mut h.high, &mut h.air] {
                *c = mixc(*c, hex("#8c98ac"), 0.55);
            }
        }
        // the sky and every ground is painted by a hand of its own
        let kinds: Vec<&str> = match name {
            "meadow" | "forest" => vec!["grass", "path"],
            "mountains" => vec!["grass", "path"],
            "beach" => vec!["sand", "water"],
            "desert" => vec!["sand"],
            "street" => vec!["grass", "slabs", "asphalt"],
            "city" => vec!["slabs", "asphalt"],
            "room" => vec!["planks"],
            "office" => vec!["planks"],
            "moon" => vec!["moon"],
            "underwater" => vec!["seabed"],
            _ => vec![],
        };
        let (sky, tiles) = std::thread::scope(|s| {
            let sky = s.spawn(|| paint_sky(self, &h, scale));
            let tiles: Vec<_> = kinds.iter().map(|k| s.spawn(|| tile(k, &h, self, scale))).collect();
            (sky.join().unwrap(), tiles.into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>())
        });
        let band = |from: f32, to: f32, tile: usize, ragged: f32, edge: Option<(C, f32)>| Band { from, to, tile, ragged, edge };
        let curb = Some((mixc(hex("#e4dcd0"), h.air, 0.2), 26.0));
        let bands = match name {
            "meadow" | "forest" | "mountains" => vec![band(-190.0, 190.0, 1, 70.0, None)],
            "street" => vec![band(CURB, 900.0, 1, 0.0, curb), band(FAR_CURB - 600.0, FAR_CURB, 1, 0.0, curb), band(FAR_CURB, CURB, 2, 0.0, None)],
            "city" => vec![band(FAR_CURB, CURB, 1, 0.0, curb)],
            _ => vec![],
        };
        let ground = (!tiles.is_empty()).then(|| Ground {
            tiles,
            bands,
            dashes: matches!(name, "street" | "city").then_some((CURB + FAR_CURB) / 2.0),
            sea: (name == "beach").then_some((-620.0, 1)),
            other: mixc(h.air, hex(if name == "desert" { "#d08848" } else { "#2c4c5c" }), 0.6),
            play: if name == "underwater" { 1.0 } else { 0.0 },
        });
        let mut w = World {
            of: self.clone(),
            size: p(wide, high),
            hour: h,
            sky,
            ground,
            pictures: vec![],
            solids: vec![],
            items: vec![],
            walls: vec![],
            stage: None,
            span: if matches!(name, "room" | "office") { 0.0 } else { 14400.0 },
            fog: match name {
                "underwater" => 3200.0,
                "forest" => 5200.0,
                "moon" => 60000.0,
                _ => 9000.0,
            },
        };
        w.furnish(scale);
        w.part();
        w
    }
}
impl World {
    /// Two drawings at nearly the same depth go over into each other, see [`Art::far_to_near`]. That is for a moment while the camera turns and
    /// not for a tree that stands in a bush: one of them steps back.
    fn part(&mut self) {
        let mut order: Vec<usize> = (0..self.items.len()).filter(|i| matches!(self.items[*i].what, What::Stamp(_))).collect();
        order.sort_by(|i, j| self.items[*j].at[2].total_cmp(&self.items[*i].at[2]));
        let wide = |w: &World, i: usize| if let What::Stamp(n) = w.items[i].what { w.pictures[n].wide * w.items[i].size * 0.5 } else { 0.0 };
        for n in 0..order.len() {
            let i = order[n];
            let first = self.items[i].at[2];
            for _ in 0..4 {
                let (at, w) = (self.items[i].at, wide(self, i));
                let near = order[..n].iter().filter(|j| {
                    let o = self.items[**j].at;
                    let dx = (o[0] - at[0] + self.span / 2.0).rem_euclid(self.span.max(1.0)) - self.span / 2.0;
                    dx.abs() < w + wide(self, **j) && (o[2] - at[2]).abs() < 60.0
                });
                let Some(z) = near.map(|j| self.items[*j].at[2]).min_by(f32::total_cmp) else { break };
                self.items[i].at[2] = z - 60.0;
            }
            // not out of its place
            self.items[i].at[2] = self.items[i].at[2].max(first - 260.0);
        }
    }
    /// A drawing that is painted once and stands at many places.
    fn picture(&mut self, props: &[Prop], tall: f32, scale: f32) -> Vec<usize> {
        let (h, look) = (self.hour, self.of.look);
        let made: Vec<Picture> = std::thread::scope(|s| {
            let all: Vec<_> = props
                .iter()
                .map(|q| {
                    s.spawn(move || {
                        let solid = q.make().shadow(0.0);
                        let (lo, hi) = solid.bounds();
                        let (w, t) = (hi[0] - lo[0], hi[1] - lo[1]);
                        let unit = tall / t.max(w * 0.7);
                        let (sw, sh) = (w * unit * 1.16 + 24.0, t * unit * 1.08 + 24.0);
                        let mut like = Art::styled(look, 8, 8, 1.0);
                        like.ambient = h.ambient;
                        like.lamps = vec![Lamp { at: [sw / 2.0 + h.sun[0] * 3000.0, sh / 2.0 - h.sun[1] * 3000.0, 1500.0 + 1200.0 * h.sun[2].max(-0.6)], color: h.lamp, power: h.power, reach: 12000.0 }];
                        let foot = p(sw / 2.0, sh - 14.0);
                        let stamp = Stamp::new(&like, sw, sh, scale, |a| a.stand(&solid, foot, unit, 0.0, 0.0));
                        Picture { stamp, foot, unit, wide: w, high: t }
                    })
                })
                .collect();
            all.into_iter().map(|t| t.join().unwrap()).collect()
        });
        let from = self.pictures.len();
        self.pictures.extend(made);
        (from..self.pictures.len()).collect()
    }
    fn put(&mut self, i: usize, at: V, size: f32, flip: bool) {
        self.items.push(Item { at, size, heading: 0.0, what: What::Stamp(i), flip: if flip { -1.0 } else { 1.0 }, drive: 0.0, bob: 0.0, shade: 0.34, pool: 0.0 });
    }
    /// Put a thing of your own into the place: where it stands, how large it is, which way its front looks (0 towards +z).
    pub fn add(&mut self, s: Solid, at: V, size: f32, heading: f32) {
        self.solids.push(s.shadow(if at[1] > 1.0 { 0.0 } else { 0.4 }));
        self.items.push(Item { at, size, heading, what: What::Solid(self.solids.len() - 1), flip: 1.0, drive: 0.0, bob: 0.0, shade: 0.0, pool: 0.0 });
    }
    /// The last thing that was added is a lamp: how much light it throws on the ground.
    pub fn lit(&mut self, k: f32) {
        if let Some(i) = self.items.last_mut() {
            i.pool = k;
        }
    }
    /// The last thing that was added goes along x with this speed, over and over: a car, a cloud, a fish.
    pub fn drive(&mut self, speed: f32) {
        if let Some(i) = self.items.last_mut() {
            i.drive = speed;
        }
    }
    fn furnish(&mut self, scale: f32) {
        let of = self.of.clone();
        let k = of.seed * 1000;
        let half = self.span / 2.0;
        let x = [-half, half];
        let dark = self.hour.dark;
        let winter = of.season == "winter";
        let snow = if winter { 0.85 } else { 0.0 };
        let leaves: &[&str] = match of.season.as_str() {
            "spring" => &["#8cc45c", "#f4b4c8", "#a4cc60"],
            "autumn" => &["#e08a30", "#cc5530", "#e8b83c"],
            _ => &["#4f9a4c", "#63a648", "#3f8a54"],
        };
        let trees = |n: i32| -> Vec<Prop> { (0..n).map(|i| if winter { thing("bare tree").seed(i + k).snow(snow) } else { thing("tree").color(leaves[i as usize % leaves.len()]).seed(i + k) }).collect() };
        let firs = |n: i32| -> Vec<Prop> { (0..n).map(|i| thing("spruce").seed(i + k + 20).snow(snow).color(["#4a7a56", "#3f6f58", "#5a8450"][i as usize % 3])).collect() };
        let hedge = if winter { "#8c9c8c" } else { leaves[0] };
        let tufts: Vec<Prop> = (0..5).map(|i| thing("grass").seed(i + k).color(match of.season.as_str() { "autumn" => ["#c8a04c", "#b8803c"][i as usize % 2], "winter" => "#a8a890", _ => ["#62a848", "#4f9648", "#7cb850"][i as usize % 3] })).collect();
        let blooms: Vec<Prop> = (0..5).map(|i| thing("flower").seed(i).color(["#f2677c", "#ffd24a", "#f4f0fa", "#a884e8", "#f08a4c"][i as usize])).collect();
        let stones: Vec<Prop> = (0..4).map(|i| thing("stone").seed(i + k).snow(snow)).collect();
        // things of one kind, spread over a field; nothing stands on the path
        let spread = |w: &mut World, set: &[usize], n: i32, z: [f32; 2], gap: f32, size: [f32; 2], seed: i32, clear: f32| {
            for (x, z, i) in scatter(n, x, z, gap, seed + k) {
                if z.abs() < clear {
                    continue;
                }
                let v = |q: i32| hash(i, q, seed + k + 1);
                // before the hero only small things stand
                let most = if z > 0.0 { lerp(size[1], size[0], 0.6) } else { size[1] };
                w.put(set[(v(1) * set.len() as f32 * 0.999) as usize], [x, 0.0, z], lerp(size[0], most, v(2)), v(3) < 0.5);
            }
        };
        match of.name.as_str() {
            "meadow" => {
                let (t, b, g, f, s) = (self.picture(&trees(4), 900.0, scale), self.picture(&(0..3).map(|i| thing("bush").seed(i + k).color(hedge).snow(snow)).collect::<Vec<_>>(), 420.0, scale), self.picture(&tufts, 200.0, scale), self.picture(&blooms, 260.0, scale), self.picture(&stones, 260.0, scale));
                // low and few: a meadow is mostly sky
                spread(self, &t, 34, [-6500.0, -2200.0], 1700.0, [0.34, 0.62], 1, 0.0);
                spread(self, &b, 44, [-4200.0, -900.0], 900.0, [0.45, 0.9], 2, 0.0);
                spread(self, &g, 900, [-2600.0, 1500.0], 0.0, [0.5, 1.0], 3, 300.0);
                if !winter {
                    spread(self, &f, 520, [-2200.0, 1500.0], 0.0, [0.5, 0.85], 4, 330.0);
                }
                spread(self, &s, 50, [-3000.0, 1500.0], 600.0, [0.3, 0.9], 5, 340.0);
            }
            "forest" => {
                let mut wood = trees(4);
                wood.extend(firs(2));
                if !winter {
                    wood.extend((0..2).map(|i| thing("birch").seed(i + k).color(if of.season == "autumn" { "#ecc040" } else { "#8cbc50" })));
                }
                let t = self.picture(&wood, 1000.0, scale);
                let g = self.picture(&tufts, 200.0, scale);
                let mut low: Vec<Prop> = (0..3).map(|i| thing("bush").seed(i + k).color(if winter { hedge } else { leaves[2 - i as usize % 2] }).snow(snow)).collect();
                low.extend([thing("stump"), thing("stone").seed(3).second("#7ca04c").snow(snow)]);
                let b = self.picture(&low, 420.0, scale);
                let m = self.picture(&[thing("mushroom"), thing("mushroom").color("#b8804c").second("#d8a878")], 200.0, scale);
                spread(self, &t, 560, [-6500.0, -650.0], 700.0, [0.42, 0.78], 1, 620.0);
                spread(self, &b, 120, [-3600.0, -420.0], 620.0, [0.5, 1.0], 2, 420.0);
                spread(self, &g, 800, [-2400.0, 1500.0], 0.0, [0.55, 1.1], 3, 290.0);
                if !winter {
                    spread(self, &m, 70, [-1500.0, 1200.0], 200.0, [0.9, 1.7], 4, 330.0);
                }
            }
            "mountains" => {
                let (t, g, s, f) = (self.picture(&firs(5), 1000.0, scale), self.picture(&tufts, 200.0, scale), self.picture(&stones, 300.0, scale), self.picture(&blooms, 260.0, scale));
                // the firs stand in groups with wide glades between them, low before the peaks, or one would see a wood and no mountains
                for (x0, z, i) in scatter(320, x, [-7000.0, -1500.0], 420.0, 1 + k) {
                    let v = |q: i32| hash(i, q, 2 + k);
                    if ring(x0 / self.span * ROUND, 11.0, 8 + k) > 0.6 {
                        self.put(t[(v(1) * t.len() as f32 * 0.999) as usize], [x0, 0.0, z], lerp(0.2, 0.42, v(2)), v(3) < 0.5);
                    }
                }
                for (x0, z, i) in scatter(5, x, [-1300.0, -850.0], 2200.0, 5 + k) {
                    self.put(t[i as usize % t.len()], [x0, 0.0, z], lerp(0.26, 0.4, hash(i, 1, k)), i % 2 == 0);
                }
                spread(self, &s, 160, [-4200.0, 1600.0], 420.0, [0.4, 2.2], 2, 480.0);
                spread(self, &g, 700, [-2400.0, 1500.0], 0.0, [0.45, 0.95], 3, 290.0);
                if !winter {
                    spread(self, &f, 200, [-1800.0, 1500.0], 0.0, [0.4, 0.6], 4, 330.0);
                }
            }
            "beach" => {
                let t = self.picture(&(0..4).map(|i| thing("palm").seed(i + k)).collect::<Vec<_>>(), 1000.0, scale);
                let s = self.picture(&stones, 260.0, scale);
                let g = self.picture(&tufts, 200.0, scale);
                for (i, x) in [-5200.0, -2300.0, 1500.0, 4600.0].into_iter().enumerate() {
                    self.put(t[i], [x, 0.0, -330.0 - 60.0 * hash(i as i32, 3, k)], 0.27 + 0.07 * hash(i as i32, 4, k), i % 2 == 0);
                }
                spread(self, &s, 26, [-420.0, 1500.0], 800.0, [0.25, 0.7], 2, 260.0);
                spread(self, &g, 90, [280.0, 1500.0], 200.0, [0.5, 0.9], 3, 0.0);
                self.add(thing("boat").make(), [900.0, -60.0, -4600.0], 1.0, 0.25);
                self.add(thing("boat").color("#4f7fa8").second("#ffd8a0").make(), [-4300.0, -60.0, -6400.0], 1.0, -0.4);
            }
            "desert" => {
                let c = self.picture(&(0..4).map(|i| thing("cactus").seed(i + k)).collect::<Vec<_>>(), 700.0, scale);
                let s = self.picture(&(0..4).map(|i| thing("stone").seed(i + k).color("#c08868")).collect::<Vec<_>>(), 300.0, scale);
                let g = self.picture(&(0..3).map(|i| thing("grass").seed(i).color("#c8a458")).collect::<Vec<_>>(), 200.0, scale);
                spread(self, &c, 50, [-5200.0, -700.0], 1300.0, [0.7, 1.2], 1, 480.0);
                spread(self, &s, 90, [-4600.0, 1500.0], 600.0, [0.4, 2.0], 2, 360.0);
                spread(self, &g, 140, [-3000.0, 1500.0], 300.0, [0.4, 0.9], 3, 260.0);
            }
            "street" | "city" => self.town(&of, dark, snow, leaves, scale),
            "room" => self.room(&of, dark),
            "office" => self.office(&of, dark),
            "moon" => {
                let s = self.picture(&(0..4).map(|i| thing("stone").seed(i + k).color("#a09eb0")).collect::<Vec<_>>(), 300.0, scale);
                spread(self, &s, 130, [-6000.0, 1500.0], 500.0, [0.3, 2.0], 1, 380.0);
                self.add(thing("rocket").make(), [2100.0, 0.0, -2300.0], 1.7, 0.5);
            }
            "underwater" => {
                let weed = self.picture(&(0..5).map(|i| thing("grass").seed(i + k).color(["#3f9c78", "#58b070", "#2f8a88"][i as usize % 3])).collect::<Vec<_>>(), 420.0, scale);
                let coral = self.picture(&(0..5).map(|i| thing("bare tree").seed(i + k + 3).color(["#f07a84", "#f4a45c", "#c878d8"][i as usize % 3])).collect::<Vec<_>>(), 460.0, scale);
                let s = self.picture(&(0..4).map(|i| thing("stone").seed(i + k).color("#6c8c9c").second("#4f9c80")).collect::<Vec<_>>(), 300.0, scale);
                let fish = self.picture(&["#ff9a3c", "#ffd84c", "#5cc4f0", "#f0708c"].map(|c| thing("fish").color(c)), 200.0, scale);
                spread(self, &weed, 340, [-4600.0, 1400.0], 0.0, [1.6, 4.2], 1, 300.0);
                spread(self, &coral, 120, [-4000.0, 1400.0], 500.0, [0.1, 0.24], 2, 380.0);
                spread(self, &s, 70, [-4200.0, 1400.0], 700.0, [0.5, 2.2], 3, 420.0);
                for i in 0..26 {
                    let v = |q: i32| hash(i, q, k + 9);
                    let to = if v(1) < 0.5 { 1.0 } else { -1.0 };
                    self.items.push(Item { at: [lerp(-half, half, v(2)), 300.0 + 1500.0 * v(3), -3400.0 + 3000.0 * v(4)], size: 0.7 + 1.2 * v(5), heading: 0.0, what: What::Stamp(fish[i as usize % 4]), flip: to, drive: to * (110.0 + 150.0 * v(6)), bob: 1.0, shade: 0.0, pool: 0.0 });
                }
            }
            _ => {}
        }
    }
    fn town(&mut self, of: &Place, dark: f32, snow: f32, leaves: &[&str], scale: f32) {
        let k = of.seed;
        let half = self.span / 2.0;
        let lit = if dark > 0.3 { 1.0 } else { 0.0 };
        let walls = ["#ecc690", "#e8a48a", "#b9c8a8", "#a8c4d4", "#f0dcb8", "#d8a8b0"];
        let roofs = ["#c0563e", "#7c5566", "#a8503f", "#5f7088"];
        let pick = |i: i32, q: i32, n: usize| (hash(i, q, k * 7) * n as f32 * 0.999) as usize;
        let state = 1.0 - dark;
        if of.name == "street" {
            for i in 0..4 {
                let x = -half + (i as f32 + 0.5) * self.span / 4.0;
                self.add(thing("house").color(walls[(i as usize * 2 + k as usize) % 6]).second(roofs[(i as usize + k as usize) % 4]).seed(i + k * 9).state(state).snow(snow).make(), [x, 0.0, -3700.0], 0.86, 0.0);
                for j in 0..3 {
                    self.add(thing("fence").seed(i * 3 + j).make(), [x + [-1420.0, 900.0, 1500.0][j as usize] , 0.0, -2500.0], 0.86, 0.0);
                }
            }
        } else {
            for i in 0..6 {
                let x = -half + (i as f32 + 0.5) * self.span / 6.0;
                self.add(
                    thing("shop").color(walls[(i as usize + k as usize) % 6]).second(["#d8503e", "#3f7a72", "#4f6ea8", "#e0a030", "#8a4f7c", "#c86a3c"][(i as usize * 5 + k as usize) % 6]).text(["CAFE", "BOOKS", "FLOWERS", "BAKERY", "MUSIC", "TOYS"][(i as usize + k as usize) % 6]).seed(i + k).make(),
                    [x, 0.0, -2860.0],
                    1.0,
                    0.0,
                );
            }
            for i in 0..5 {
                let x = -half + (i as f32 + 0.2 + 0.4 * hash(i, 1, k)) * self.span / 5.0;
                self.add(thing("tower").color(["#c8b6a8", "#a8b4c8", "#d0a890", "#b8a8c0"][pick(i, 2, 4)]).seed(i + k * 5).state(state).make(), [x, 0.0, -5600.0 - 900.0 * hash(i, 3, k)], 0.8, 0.0);
            }
        }
        for i in 0..6 {
            let x = -half + (i as f32 + 0.5) * self.span / 6.0 - 420.0;
            self.add(thing("street lamp").state(lit).make(), [x, 0.0, FAR_CURB - 120.0], 1.0, 0.0);
            self.lit(dark);
            if i % 2 == 0 {
                self.add(thing("street lamp").state(lit).make(), [x + 900.0, 0.0, CURB + 130.0], 1.0, 0.0);
                self.lit(dark);
                self.add(thing("bench").make(), [x - 700.0, 0.0, CURB + 210.0], 1.0, 0.0);
            }
        }
        let trees: Vec<Prop> = (0..4).map(|i| if snow > 0.0 { thing("bare tree").seed(i + k).snow(snow) } else { thing("tree").color(leaves[i as usize % leaves.len()]).seed(i + k) }).collect();
        let t = self.picture(&trees, 900.0, scale);
        for i in 0..6 {
            let street = of.name == "street";
            if street && i > 3 {
                break;
            }
            let x = -half + i as f32 * self.span / if street { 4.0 } else { 6.0 };
            self.put(t[i % 4], [x, 0.0, if street { -2700.0 } else { -2060.0 }], if street { 0.5 } else { 0.34 } + 0.08 * hash(i as i32, 5, k), i % 2 == 0);
        }
        for i in 0..4 {
            let to = if i % 2 == 0 { 1.0 } else { -1.0 };
            let c = ["#e0503e", "#4f8fc8", "#f0b030", "#f0ece4"][i];
            let s = match i {
                2 if of.name == "city" => thing("bus").color(c).make(),
                3 if of.name == "city" => thing("truck").make(),
                _ => thing("car").color(c).make(),
            };
            // each keeps to the middle of its lane, all wheels on the road
            let lane = if to > 0.0 { lerp(CURB, FAR_CURB, 0.27) } else { lerp(CURB, FAR_CURB, 0.74) };
            self.add(s, [-half + (i as f32 + 0.3) * self.span / 4.0, 0.0, lane], RIDE, if to > 0.0 { 0.0 } else { PI });
            self.drive(to * 760.0);
        }
    }
    /// Three walls: each is seen only from inside, so the camera may go round.
    fn shell(&mut self, w: f32, back: f32, front: f32, high: f32, wall: &str, second: &str, stripes: bool) {
        self.stage = Some(([-w, back, w, front], mixc(hex(wall), self.hour.air, 0.35).map(|v| v * 0.62)));
        let (wall, second) = (wall.to_string(), second.to_string());
        for (o, u, n) in [
            ([-w, high, back], [2.0 * w, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([-w, high, front], [0.0, 0.0, back - front], [1.0, 0.0, 0.0]),
            ([w, high, back], [0.0, 0.0, front - back], [-1.0, 0.0, 0.0]),
        ] {
            let (c, d) = (wall.clone(), second.clone());
            let s = Solid::new().shadow(0.0).sheet(o, u, [0.0, -high, 0.0]).hand(900.0).on(Side::Front, move |a, f| {
                let all = f.shape(&board(0.0, 0.0, f.wide, f.high, 0.0, 1));
                a.paint(&all, &f.mat(&Mat::new(&c).round(0.0).rough(0.3).flow(PI / 2.0, 220.0, 30.0)));
                if stripes {
                    let n = (f.wide / 130.0) as i32;
                    for i in 0..n {
                        f.tone(a, &board((i as f32 + 0.25) * f.wide / n as f32, 0.0, f.wide / n as f32 * 0.5, f.high, 0.0, 1), &d, 0.3);
                    }
                } else {
                    f.tone(a, &board(0.0, f.high - 700.0, f.wide, 700.0, 0.0, 1), &d, 0.8);
                    f.obj(a, &board(-20.0, f.high - 712.0, f.wide + 40.0, 26.0, 0.0, 1), &Mat::new("#f4ecdc").round(8.0), 3.0);
                }
                f.obj(a, &board(-20.0, f.high - 84.0, f.wide + 40.0, 90.0, 0.0, 1), &Mat::new("#f4ecdc").round(10.0), 4.0);
                f.obj(a, &board(-20.0, -10.0, f.wide + 40.0, 46.0, 0.0, 1), &Mat::new("#f4ecdc").round(10.0), 3.0);
            });
            self.walls.push((o, n, s));
        }
    }
    fn room(&mut self, of: &Place, dark: f32) {
        let k = of.seed as usize;
        let (wall, second) = [("#e8c8a0", "#f4dcb8"), ("#a8c8c0", "#c4dcd0"), ("#d8b0b0", "#e8c8c4"), ("#b0b8d8", "#c8d0e8")][k % 4];
        self.shell(2400.0, -1500.0, 1400.0, 2950.0, wall, second, true);
        let (day, sky) = (if dark > 0.9 { 0.0 } else { 1.0 }, self.hour.mid);
        let on = if dark > 0.3 { 1.0 } else { 0.25 };
        self.add(Prop { second: Some(sky), ..thing("window").state(day) }.make(), [-1250.0, 60.0, -1480.0], 1.15, 0.0);
        self.add(Prop { second: Some(sky), ..thing("window").state(day) }.make(), [1300.0, 60.0, -1480.0], 1.15, 0.0);
        self.add(thing("picture").second(["#f0a860", "#7cb46c", "#c878a0"][k % 3]).make(), [-190.0, 1010.0, -1470.0], 0.95, 0.0);
        self.add(thing("picture").color("#4a4458").second("#5c8cc0").make(), [330.0, 1120.0, -1470.0], 0.6, 0.0);
        self.add(thing("sofa").color(["#3f8f8a", "#c8684c", "#5a6ea8", "#8a9c5a"][k % 4]).make(), [60.0, 0.0, -1080.0], 1.0, 0.0);
        self.add(thing("lamp").state(on).make(), [930.0, 0.0, -1180.0], 1.15, 0.0);
        self.add(thing("bookshelf").seed(k as i32 + 3).make(), [2060.0, 0.0, -1270.0], 1.05, 0.0);
        self.add(thing("plant").seed(k as i32).make(), [-900.0, 0.0, -1230.0], 1.0, 0.0);
        self.add(thing("rug").color(["#c8584a", "#4f7fa8", "#d09a40", "#7a5a94"][k % 4]).make(), [0.0, 0.0, 0.0], 1.5, 0.0);
        let table = thing("table").make().with(&thing("mug").make(), [-160.0, 486.0, 40.0], 1.3).with(&thing("book").state(0.0).make(), [170.0, 486.0, 20.0], 1.0);
        self.add(table, [-1650.0, 0.0, -560.0], 0.86, 0.2);
        self.add(thing("chair").make(), [-1500.0, 0.0, -30.0], 1.0, PI + 0.3);
    }
    fn office(&mut self, of: &Place, dark: f32) {
        let k = of.seed as usize;
        let (wall, second) = [("#d4dce4", "#8fa8bc"), ("#e4dccc", "#b8a888"), ("#dce4d8", "#94ac90")][k % 3];
        self.shell(3200.0, -1700.0, 1400.0, 2950.0, wall, second, false);
        let (day, sky) = (if dark > 0.9 { 0.0 } else { 1.0 }, self.hour.mid);
        for x in [-2300.0, -1250.0, 2400.0] {
            self.add(Prop { second: Some(sky), ..thing("window").state(day).color("#e8ecf0") }.make(), [x, 120.0, -1680.0], 1.2, 0.0);
        }
        self.add(thing("clock").color("#3a4458").state(0.83).make(), [420.0, 1290.0, -1660.0], 1.2, 0.0);
        self.add(thing("board").color("#f4f6f8").text("PLAN").make(), [1150.0, 0.0, -1420.0], 1.1, -0.1);
        let desk = |c: &str, s: &str, i: i32| {
            thing("table").color("#d8b48c").seed(i).make().with(&thing("monitor").text(s).make(), [-60.0, 486.0, -60.0], 1.15).with(&thing("mug").color(c).make(), [290.0, 486.0, 90.0], 1.2).with(&thing("paper").make(), [270.0, 487.0, -130.0], 0.7)
        };
        self.add(desk("#e0503e", "", 1), [-1750.0, 0.0, -820.0], 1.0, 0.0);
        self.add(desk("#4f8fc8", "", 2), [-450.0, 0.0, -1120.0], 1.0, 0.0);
        self.add(desk("#7cb46c", "", 3), [2250.0, 0.0, -820.0], 1.0, 0.0);
        for (x, z) in [(-1700.0, -420.0), (-420.0, -720.0), (2220.0, -420.0)] {
            self.add(thing("chair").color("#4a4a5c").second("#5c7ca8").make(), [x, 0.0, z], 1.0, PI + 0.2);
        }
        self.add(thing("plant").seed(k as i32).make(), [560.0, 0.0, -1500.0], 1.25, 0.0);
        self.add(thing("plant").seed(k as i32 + 4).make(), [-2950.0, 0.0, -1450.0], 1.35, 0.0);
        self.add(thing("bookshelf").color("#c8ccd4").seed(5).make(), [2950.0, 0.0, -1500.0], 0.95, 0.0);
    }

    /// A camera that fits the place: it looks at somebody who stands at (x, 0, 0), from the angle `turn`; he is about half as high as the frame.
    pub fn eye(&self, x: f32, turn: f32) -> Eye {
        let k = self.size[1] / 1080.0;
        Eye::round([x, 560.0, 0.0], 2800.0, turn, 330.0, 1430.0 * k, p(self.size[0] / 2.0, self.size[1] * 0.56))
    }
    /// The light of the place, for the sheet and for those who stand in it. [`World::show`] does it itself.
    pub fn light(&self, a: &mut Art, eye: &Eye) {
        let (s, c) = eye.turn.sin_cos();
        let v = self.hour.sun;
        let (x, back) = (v[0] * c - v[2] * s, v[0] * s + v[2] * c);
        a.ambient = self.hour.ambient;
        a.lamps = vec![Lamp { at: [self.size[0] / 2.0 + x * 3400.0, self.size[1] * 0.5 - v[1] * 3400.0, 1700.0 + 1300.0 * back.max(-0.6)], color: self.hour.lamp, power: self.hour.power, reach: 14000.0 }];
    }
    /// Paint the place and those who stand in it: for each where he stands and how he is drawn. What is behind him is painted before him, what
    /// is nearer comes after.
    pub fn show(&self, a: &mut Art, eye: &Eye, who: &mut [(V, &mut dyn FnMut(&mut Art))]) {
        self.light(a, eye);
        let (w, h) = (self.size[0], self.size[1]);
        // the camera of the sheet may look at a part of the frame
        let whole = {
            let i = a.view.inv();
            let c = [p(0.0, 0.0), p(a.w as f32, 0.0), p(a.w as f32, a.h as f32), p(0.0, a.h as f32)].map(|q| i.go(q));
            Shape { pts: c.to_vec(), closed: true }
        };
        let per = 1.0 / a.view.scale();
        let t = a.time;
        let sky = &self.sky;
        let bend = R / eye.zoom;
        // who stands where, from far to near
        let mut order: Vec<usize> = (0..who.len()).collect();
        order.sort_by(|i, j| eye.depth(who[*j].0).total_cmp(&eye.depth(who[*i].0)));
        let mid = who.iter().map(|w| eye.depth(w.0)).fold(f32::MAX, f32::min).min(4000.0);
        let mut all: Vec<(f32, [f32; 4], (usize, V, f32, u32))> = vec![];
        for (i, it) in self.items.iter().enumerate() {
            let mut at = it.at;
            at[0] += it.drive * t;
            at[1] += it.bob * 40.0 * (t * 1.3 + i as f32).sin();
            let mut there = 1.0;
            if self.span > 0.0 {
                // it goes on for ever: what is left behind comes again in front
                let s = self.span;
                let off = (at[0] - eye.at[0] + s / 2.0).rem_euclid(s) - s / 2.0;
                at[0] = eye.at[0] + off;
                there = smooth(s / 2.0, s / 2.0 - 900.0, off.abs());
            }
            let d = eye.depth(at);
            let reach = match &it.what {
                What::Stamp(n) => self.pictures[*n].wide * 0.6,
                What::Solid(n) => {
                    let (lo, hi) = self.solids[*n].bounds();
                    (hi[0] - lo[0]).max(hi[2] - lo[2]) * 0.6
                }
            } * it.size;
            let tall = match &it.what {
                What::Stamp(n) => self.pictures[*n].high,
                What::Solid(n) => self.solids[*n].bounds().1[1],
            } * it.size;
            if tall > 520.0 && self.span > 0.0 {
                // a tree right before the lens would hide everything
                there *= smooth(mid * 0.5, mid * 0.62, d);
            }
            if d < 240.0 + if matches!(it.what, What::Solid(_)) { reach } else { 0.0 } || there <= 0.0 {
                continue;
            }
            let Some((q, k)) = eye.see(at) else { continue };
            if q[0] < -reach * k - 40.0 || q[0] > w + reach * k + 40.0 || q[1] < -200.0 || reach * k < 0.8 {
                continue;
            }
            let b = match &it.what {
                What::Stamp(n) => {
                    let s = &self.pictures[*n];
                    s.stamp.bounds(self.hang(s, it, q, k, t))
                }
                What::Solid(n) => {
                    let (lo, hi) = self.solids[*n].bounds();
                    let (sn, cs) = it.heading.sin_cos();
                    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
                    for c in 0..8 {
                        let [x, y, z] = std::array::from_fn(|i| if c >> i & 1 == 0 { lo[i] } else { hi[i] } * it.size);
                        if let Some((q, _)) = eye.see([at[0] + x * cs + z * sn, at[1] + y, at[2] - x * sn + z * cs]) {
                            b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])];
                        }
                    }
                    let more = 12.0 + 0.03 * (b[2] - b[0]);
                    b = [b[0] - more, b[1] - more, b[2] + more, b[3] + more];
                    if b[2] < 0.0 || b[0] > w || b[3] < 0.0 || b[1] > h {
                        continue;
                    }
                    b
                }
            };
            // of neighbours in one row the one in the middle covers the side of the outer one
            let aside = ((at[0] - eye.at[0]) * eye.turn.cos() - (at[2] - eye.at[2]) * eye.turn.sin()).abs();
            all.push((d + 0.025 * aside, b, (i, at, there, 0)));
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let blur = |d: f32| (2.6 * (1.0 - d / (mid * 0.8))).clamp(0.0, 2.2);
        let mut hidden = Hidden::new(a);
        for (n, (d, _, thing)) in all.iter_mut().enumerate() {
            thing.3 = n as u32 + 1;
            let it = &self.items[thing.0];
            if let (What::Stamp(m), true, true, Some((q, k))) = (&it.what, thing.2 > 0.999, blur(*d) == 0.0, eye.see(thing.1)) {
                let s = &self.pictures[*m];
                hidden.stamp(a, &s.stamp, self.hang(s, it, q, k, t), n as u32 + 1);
            }
        }
        let hidden = &hidden;
        let view = a.view;
        let bare = |q: P| {
            let q = view.go(q);
            hidden.at(0, q)
        };
        a.fill(&whole, |q| {
            if !bare(q) {
                return ([0.0; 3], 0.0);
            }
            let r = eye.ray(q);
            if let Some((_, c)) = self.stage {
                return (c, 1.0);
            }
            if self.ground.is_some() && r[1] < -0.045 {
                return ([0.0; 3], 0.0);
            }
            (sky.read(r[0].atan2(r[2]).rem_euclid(2.0 * PI) * R, LINE - R * r[1] / r[0].hypot(r[2]), per * bend), 1.0)
        });
        if let Some(g) = &self.ground {
            a.fill(&whole, |q| {
                let r = eye.ray(q);
                if r[1] > -1e-4 || !bare(q) {
                    return ([0.0; 3], 0.0);
                }
                let d = -eye.at[1] / r[1];
                let (x, z) = (eye.at[0] + r[0] * d, eye.at[2] + r[2] * d);
                let on = self.stage.map_or(1.0, |(b, _)| smooth(0.0, 12.0, (x - b[0]).min(z - b[1]).min(b[2] - x).min(b[3] - z)));
                if on <= 0.0 {
                    return ([0.0; 3], 0.0);
                }
                (self.earth(g, eye, x, z, d, per, t), smooth(-1e-4, -6e-4, r[1]) * on)
            });
        }
        for (o, n, s) in &self.walls {
            let see = (0..3).map(|i| (eye.at[i] - o[i]) * n[i]).sum::<f32>();
            a.fade(smooth(0.0, 500.0, see), |a| a.stand_in(s, eye, [0.0; 3], 1.0, 0.0));
        }
        // the shadows lie on the ground, under everything
        for (d, _, (i, at, there, _)) in &all {
            let it = &self.items[*i];
            if let (What::Stamp(n), true, Some((q, k))) = (&it.what, it.shade > 0.0 && *d < 5200.0, eye.see(*at)) {
                let r = self.pictures[*n].wide * it.size * k * 0.3;
                let air = (self.air(eye, *at), self.thick(*d));
                a.soft(&oval(p(q[0] - self.hour.sun[0] * r * 0.5, q[1]), r, r * (eye.at[1] / d).clamp(0.05, 0.5) * 0.9), mixc(hex("#1c1838"), air.0, air.1), it.shade * (1.0 - air.1) * there, (r * 0.12).clamp(1.0, 9.0));
            }
        }
        let show = |a: &mut Art, (i, at, there, n): &(usize, V, f32, u32), b: &[f32; 4]| {
            let it = &self.items[*i];
            let d = eye.depth(*at);
            let Some((q, k)) = eye.see(*at) else { return };
            let air = (self.air(eye, *at), self.thick(d));
            // a second time, half over its neighbour, it is painted whole
            let again = a.only.is_some();
            let part = a.part_of(*b, 2.0);
            if !again && !hidden.any(*n, part) {
                return;
            }
            match &it.what {
                What::Stamp(m) => {
                    let s = &self.pictures[*m];
                    a.fade_part(part, *there, |a| a.stamp_seen(&s.stamp, self.hang(s, it, q, k, t), air, blur(d), |i, j| again || hidden.seen(*n, i, j)));
                }
                What::Solid(n) => {
                    a.air = air;
                    a.fade_part(part, *there, |a| {
                        a.steady(9000 + *i as i32, |a| a.stand_in(&self.solids[*n], eye, *at, it.size, it.heading));
                    });
                    a.air.1 = 0.0;
                    if it.pool > 0.0 {
                        // a lamp lights the ground around it
                        a.glow(p(q[0], q[1]), 1150.0 * k, [1.0, 0.72, 0.36], 0.3 * it.pool * *there);
                    }
                }
            }
        };
        for i in order.iter().map(|i| Some(*i)).chain([None]) {
            let d = i.map_or(f32::MIN, |i| eye.depth(who[i].0));
            let (now, later): (Vec<_>, Vec<_>) = all.into_iter().partition(|q| q.0 >= d);
            all = later;
            a.far_to_near(now.into_iter().map(|q| (q.0, q.1, (q.2, q.1))).collect(), 45.0, |a, q| show(a, &q.0, &q.1));
            if let Some(i) = i {
                self.fall(a, eye, d, true);
                let (at, draw) = &mut who[i];
                if let (Some((q, k)), true, true) = (eye.see(*at), self.ground.is_some(), at[1].abs() < 1.0) {
                    let r = 190.0 * k;
                    a.soft(&oval(p(q[0] - self.hour.sun[0] * r * 0.3, q[1]), r, r * (eye.at[1] / d).clamp(0.08, 0.6)), hex("#1c1838"), 0.4, (r * 0.14).max(1.0));
                }
                draw(a);
            }
        }
        self.fall(a, eye, mid, who.is_empty());
        if !who.is_empty() {
            self.fall(a, eye, mid, false);
        }
        let _ = h;
    }
    /// How a stamp hangs in the frame: its foot at `q`; grass and trees sway a little.
    fn hang(&self, s: &Picture, it: &Item, q: P, k: f32, t: f32) -> Aff {
        let n = k * it.size / s.unit;
        let sway = if it.bob > 0.0 || self.span == 0.0 { 0.0 } else { 0.012 * (t * 1.1 + it.at[0] * 0.003).sin() + 0.006 * (t * 2.3 + it.at[2] * 0.01).sin() };
        let lean = Aff([n * it.flip, 0.0, -sway * n, n, q[0], q[1]]);
        lean.mul(Aff::at(p(-s.foot[0], -s.foot[1]), 0.0, 1.0, 1.0))
    }
    fn thick(&self, d: f32) -> f32 {
        if self.span == 0.0 {
            return 0.0;
        }
        0.9 * (1.0 - (-(d - 1800.0).max(0.0) / self.fog).exp())
    }
    /// The colour of the distance: warmer towards a low sun.
    fn air(&self, eye: &Eye, at: V) -> C {
        let h = &self.hour;
        let (x, z) = (at[0] - eye.at[0], at[2] - eye.at[2]);
        let u = (x * h.sun[0] + z * h.sun[2]) / x.hypot(z).max(1e-3) / h.sun[0].hypot(h.sun[2]).max(1e-3);
        mixc(h.air, h.low, 0.6 * smooth(0.0, 1.0, u) * smooth(0.1, 0.35, h.dark) * (1.0 - smooth(0.4, 1.0, h.dark)))
    }
    #[allow(clippy::too_many_arguments)]
    fn earth(&self, g: &Ground, eye: &Eye, x: f32, z: f32, d: f32, per: f32, t: f32) -> C {
        // units of the room under one pixel, longer away from us than across
        let across = d / eye.zoom * per;
        let foot = across * (d / eye.at[1].max(60.0)).sqrt().clamp(1.0, 5.0);
        let read = |n: usize, x: f32, z: f32| g.tiles[n].read(x, z, foot);
        let near = smooth(9000.0, 2500.0, d);
        let mut c = read(0, x, z);
        if self.span > 0.0 {
            // patches of light and dark, so that one does not see the ground repeat
            let v = fbm(x / 1500.0, z / 900.0, 71);
            c = mixc(c, g.other, 0.3 * smooth(0.5, 0.75, v) * near);
            c = mixc(c, self.hour.low, 0.12 * smooth(0.5, 0.25, v));
        }
        for b in &g.bands {
            let bow = if b.ragged > 0.0 { 40.0 * (x / 900.0).sin() } else { 0.0 };
            let wild = |s: i32| b.ragged * (0.7 * noise(x / 160.0, 1.0, s) + 0.3 * noise(x / 37.0, 1.0, s + 1) - 0.5);
            let soft = across.max(if b.ragged > 0.0 { 14.0 } else { 2.0 });
            let (e0, e1) = (z - (b.from + bow + wild(3)), (b.to + bow + wild(5)) - z);
            let inside = e0.min(e1);
            let u = smooth(-soft, soft, inside);
            if u > 0.0 {
                c = mixc(c, read(b.tile, x, z), u);
            }
            if let Some((col, w)) = b.edge {
                let u = smooth(-soft, soft, w / 2.0 - (inside - w / 2.0).abs());
                c = mixc(c, col, u * 0.9);
                c = mixc(c, hex("#2a2038"), 0.5 * smooth(soft + 3.0, 0.0, (inside).abs()));
            }
        }
        if let Some(z0) = g.dashes {
            let u = smooth(-across, across, 11.0 - (z - z0).abs()) * smooth(-across, across, 130.0 - ((x).rem_euclid(520.0) - 260.0).abs());
            c = mixc(c, mixc(hex("#f4ecd8"), self.hour.air, 0.2 + 0.3 * self.hour.dark), 0.9 * u);
        }
        if let Some((shore, n)) = g.sea {
            let wave = |s: f32| 60.0 * (t * 0.8 + s).sin() + 90.0 * (noise(x / 800.0, s, 5) - 0.5) + 30.0 * noise(x / 150.0, t * 0.25 + s, 6);
            let line = shore + wave(0.0);
            let wet = smooth(line + 230.0, line + 40.0, z);
            c = mixc(c, mixc(c, hex("#7c5a4c"), 0.45), wet);
            if z < line + 20.0 {
                let a = read(n, x + 30.0 * t, z + 55.0 * t);
                let b = read(n, x * 0.7 - 24.0 * t, z * 0.8 + 31.0 * t + 900.0);
                let mut s = mixc(a, b, 0.5);
                // shallow water is light, the far sea takes the colour of the sky
                s = mixc(mixc(hex("#9ce0d0"), s, 0.35), s, smooth(line, line - 900.0, z));
                s = mixc(s, self.hour.low, 0.4 * smooth(2500.0, 12000.0, d));
                let glint = noise(x / 46.0 + t * 0.9, z / 15.0 - t * 0.6, 8) * noise(x / 90.0 - t * 0.5, z / 34.0, 9);
                s = mixc(s, hex("#fffaf0"), 0.75 * smooth(0.5, 0.62, glint) * smooth(200.0, 1200.0, d) * (1.0 - 0.6 * self.hour.dark));
                for (i, back) in [0.0, 330.0, 760.0].into_iter().enumerate() {
                    let l = line - back - 60.0 * (t * 0.8 + i as f32 * 1.7).sin();
                    let w = 34.0 + 26.0 * noise(x / 60.0, t * 0.5 + i as f32, 12);
                    let lace = smooth(0.3, 0.55, noise(x / 24.0, z / 16.0 + t, 13) + 0.25);
                    s = mixc(s, hex("#ffffff"), smooth(w, w * 0.4, (z - l).abs()) * lace * [0.95, 0.6, 0.4][i]);
                }
                c = mixc(c, s, smooth(line + 14.0, line - 10.0, z));
            }
        }
        if g.play > 0.0 {
            let v = (noise(x / 130.0 + t * 0.35, z / 100.0, 21) - noise(x / 120.0 - t * 0.3, z / 110.0 + t * 0.2, 22)).abs();
            c = mixc(c, hex("#e8fff0"), 0.45 * smooth(0.09, 0.0, v) * smooth(4200.0, 900.0, d));
        }
        if self.span == 0.0 {
            return c;
        }
        let air = self.air(eye, [x, 0.0, z]);
        if g.play > 0.0 || g.sea.is_some() && z < -900.0 {
            return mixc(c, air, (self.thick(d) * 1.1).min(1.0) * if g.play > 0.0 { 1.0 } else { 0.55 });
        }
        // land keeps some of its colour up to the horizon
        mixc(c, mixc(air, g.other, 0.35), 0.62 * (1.0 - (-(d - 1800.0).max(0.0) / (self.fog * 1.6)).exp()))
    }
    /// What falls or drifts through the air, farther than `mid` or nearer.
    fn fall(&self, a: &mut Art, eye: &Eye, mid: f32, behind: bool) {
        let kind = match (self.of.weather.as_str(), self.of.name.as_str()) {
            (_, "underwater") => "bubbles",
            (_, "space" | "moon") => return,
            (w, _) => w,
        };
        let (n, speed, side) = match kind {
            "rain" => (520, 2600.0, 260.0),
            "snow" => (520, 260.0, 60.0),
            "leaves" => (120, 170.0, 260.0),
            "bubbles" => (90, -220.0, 0.0),
            _ => return,
        };
        if self.span == 0.0 {
            return;
        }
        let t = a.time;
        let size = [5200.0, 2300.0, 5200.0];
        let (w, h) = (self.size[0], self.size[1]);
        for i in 0..n {
            let v = |k: i32| hash(i, k, 71);
            let turn = t * (1.2 + 2.0 * v(4)) + v(5) * 9.0;
            let own = [v(1) * size[0] - t * side * (0.7 + 0.6 * v(6)) + 60.0 * turn.sin() * (kind != "rain") as i32 as f32, v(2) * size[1] - t * speed * (0.75 + 0.5 * v(7)), v(3) * size[2] + 50.0 * turn.cos()];
            let from = [eye.at[0] - size[0] / 2.0, 0.0, eye.at[2] - size[2] / 2.0];
            let q: V = std::array::from_fn(|z| from[z] + (own[z] - from[z]).rem_euclid(size[z]));
            let d = eye.depth(q);
            if d < 240.0 || (d >= mid) != behind {
                continue;
            }
            let Some((c, k)) = eye.see(q) else { continue };
            if !(-60.0..w + 60.0).contains(&c[0]) || !(-60.0..h + 60.0).contains(&c[1]) {
                continue;
            }
            let out = smooth(mid * 0.7, 300.0, d);
            // it comes into being at the top of its box and goes at its foot
            let there = smooth(0.0, 90.0, q[1]) * smooth(size[1], size[1] - 200.0, q[1]);
            match kind {
                "rain" => {
                    let l = 150.0 * k;
                    a.pen(&line(&[c, p(c[0] - l * 0.05, c[1] + l * 0.5), p(c[0] - l * 0.1, c[1] + l)]), (3.6 * k).max(0.9), mixc(hex("#dceaf4"), self.hour.air, 0.3));
                }
                "snow" => {
                    let r = (8.0 * k * (0.6 + 0.8 * v(8))).max(1.1);
                    a.soft(&oval(c, r, r), [0.97, 0.98, 1.0], lerp(0.95, 0.55, out) * there, 0.6 + 8.0 * out);
                }
                "leaves" => {
                    let r = 17.0 * k * (0.7 + 0.6 * v(8));
                    let s = blob(&[p(-r, 0.0), p(-r, 0.0), p(-r * 0.2, -r * 0.5), p(r, 0.0), p(r, 0.0), p(-r * 0.2, r * 0.5)]).aff(Aff::at(c, turn, 1.0, 0.35 + 0.65 * turn.cos().abs()));
                    a.soft(&s, hex(["#e08a30", "#cc5530", "#f0c04c", "#b8443a"][(v(9) * 3.99) as usize]), 0.95 * there, 0.5 + 6.0 * out);
                }
                _ => {
                    let r = (15.0 * k * (0.3 + v(8) * v(8))).max(1.4);
                    a.soft(&oval(c, r, r), hex("#d8fff8"), 0.22 * there, 0.6 + 5.0 * out);
                    a.fade(there * (1.0 - 0.6 * out), |a| a.pen(&oval(c, r, r), (r * 0.16).max(0.8), hex("#eafffb")));
                    a.tone(&oval(p(c[0] - r * 0.35, c[1] - r * 0.4), r * 0.2, r * 0.16), [1.0; 3], 0.9 * there);
                }
            }
        }
    }
}

/// A sheet with places and somebody who stands in each.
pub fn places(which: &[String], hour: &str, season: &str, weather: &str, turn: f32, seed: i32) -> Art {
    use crate::person::{Person, Pose};
    let which: Vec<&str> = which.iter().flat_map(|w| w.split(',')).map(str::trim).filter(|w| !w.is_empty()).collect();
    let asked = which.iter().map(|w| ("place", *w, &PLACES[..]));
    for (what, name, all) in asked.chain([("hour", hour, &HOURS[..]), ("season", season, &SEASONS[..]), ("weather", weather, &WEATHERS[..])]) {
        if !all.contains(&name) {
            crate::film::stop(&format!("there is no {what} called \"{name}\", only: {}", all.join(", ")));
        }
    }
    let all: Vec<&str> = PLACES.into_iter().filter(|n| which.is_empty() || which.contains(n)).collect();
    let across = if all.len() < 3 { all.len().max(1) } else { 3 };
    let scale = if all.len() == 1 { 0.7 } else { 0.42 };
    let (w, h) = (1920.0, 1080.0);
    let rows = all.len().div_ceil(across);
    let mut out = Art::new((w * across as f32) as usize, (h * rows as f32) as usize, scale);
    let one = |n: &str| -> Art {
        let world = place(n).hour(hour).season(season).weather(weather).seed(seed).build(w, h, scale);
        let mut a = Art::new(w as usize, h as usize, scale);
        a.time = 2.0;
        let eye = world.eye(0.0, turn);
        let (q, k) = eye.see([0.0; 3]).unwrap();
        let who = Person::default();
        world.show(&mut a, &eye, &mut [([0.0; 3], &mut |a: &mut Art| who.draw(a, 2.0, |s| Pose::walk(q, k, eye.yaw(PI / 2.0), 300.0 + 260.0 * (s - 2.0))))]);
        a.finish(0.3, 0.03, 0.3, 24);
        a
    };
    let mut painted = vec![];
    for some in all.chunks(4) {
        painted.extend(std::thread::scope(|s| some.iter().map(|n| s.spawn(|| one(n))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()));
    }
    for (i, a) in painted.iter().enumerate() {
        let (dx, dy) = ((i % across) * a.w, (i / across) * a.h);
        for y in 0..a.h.min(out.h - dy) {
            let n = a.w.min(out.w - dx);
            let from = (dy + y) * out.w + dx;
            out.px[from..from + n].copy_from_slice(&a.px[y * a.w..y * a.w + n]);
        }
    }
    out
}
