//! One picture: the twelve places, each at its own hour, with its own hero and weather.
//! `cargo run --release --example places -- places.png [scale]`
use dedraw::*;

const W: f32 = 1920.0;
const H: f32 = 1080.0;

struct Scene {
    name: &'static str,
    hour: &'static str,
    season: &'static str,
    weather: &'static str,
    seed: i32,
    /// where the camera stands
    turn: f32,
    who: Person,
    act: fn(&Person, P, f32) -> Pose,
    /// lies in the air or in the water, turned by so much
    lies: f32,
}

fn walks(_: &Person, at: P, k: f32) -> Pose {
    Pose::walk(at, k, 1.1, 640.0)
}
fn strolls(_: &Person, at: P, k: f32) -> Pose {
    Pose::walk(at, k, 0.7, 250.0)
}
fn waves(who: &Person, at: P, k: f32) -> Pose {
    let mut q = Pose::stand(at, k, 0.3);
    q.face = Face::JOY;
    up(who, &mut q, 0, 180.0, -30.0);
    q
}
/// A hand beside the head, so far out and so far down from its middle.
fn up(who: &Person, q: &mut Pose, i: usize, out: f32, down: f32) {
    let f = who.face_at(q);
    let s = if i == 0 { -1.0 } else { 1.0 };
    q.arms[i] = [0.3, 1.3, 1.6, 0.4, 0.0, 0.0];
    q.grip[i] = OPEN;
    who.touch(q, i, p(f[0] + s * out * q.size, f[1] + down * q.size));
}
fn cheers(who: &Person, at: P, k: f32) -> Pose {
    let mut q = Pose::stand(at, k, -0.35);
    q.face = Face::JOY;
    up(who, &mut q, 0, 200.0, -90.0);
    up(who, &mut q, 1, 210.0, -50.0);
    q
}
fn yawns(who: &Person, at: P, k: f32) -> Pose {
    let mut q = Pose::stand(at, k, 0.35);
    q.face = Face::YAWN;
    q.head = [0.0, 0.18, 0.08];
    let m = who.mouth_at(&q);
    q.arms[0] = [0.9, 0.3, 1.8, -0.3, 0.0, 0.0];
    who.touch(&mut q, 0, p(m[0] - 6.0 * k, m[1] + 14.0 * k));
    q
}
fn floats(_: &Person, at: P, k: f32) -> Pose {
    let mut q = Pose::stand(at, k, 0.5);
    q.arms = [[0.5, 1.5, 0.6, 0.0, 0.0, 0.0], [0.3, 1.2, 0.9, 0.0, 0.0, 0.0]];
    q.legs = [[0.5, 0.2, 0.9, 0.3], [-0.2, 0.25, 0.7, 0.4]];
    q.grip = [OPEN; 2];
    q.face = Face::WOW;
    q
}
fn jumps(who: &Person, at: P, k: f32) -> Pose {
    let mut q = cheers(who, p(at[0], at[1] - 330.0 * k), k);
    q.legs = [[0.8, 0.3, 1.3, 0.3], [0.1, 0.3, 0.9, 0.4]];
    q
}

fn all() -> Vec<Scene> {
    let m = Mat::new;
    let base = Person::new();
    let one = |name, hour, season, seed, turn, who, act| Scene { name, hour, season, weather: "clear", seed, turn, who, act, lies: 0.0 };
    vec![
        one("meadow", "day", "spring", 3, 0.5, Person { style: Hair::Long, hair: m("#e8b45c").rough(0.3).flow(1.3, 80.0, 6.0), wear: Wear::Dress, top: m("#f0607c"), shirt: m("#fff0dc"), hat: Some((Hat::Brim, m("#f4d890"))), ..base }, cheers),
        Scene { weather: "leaves", ..one("forest", "day", "autumn", 3, 0.6, Person { wear: Wear::Sweater, top: m("#2f7a70"), scarf: Some(m("#f0d060")), tall: 0.8, ..Person::beast(Beast::fox(), "#d8703c") }, walks) },
        Scene { weather: "snow", ..one("mountains", "sunset", "winter", 4, 0.0, Person { wear: Wear::Jacket, top: m("#e0483c").gloss(0.4), shirt: m("#3c4668"), bag: Some(m("#4a7ab0")), hat: Some((Hat::Beanie, m("#f0c040"))), build: 1.4, tall: 0.7, ..Person::beast(Beast::bear(), "#94623f") }, walks) },
        one("beach", "sunset", "summer", 3, 0.45, Person { wear: Wear::Tank, top: m("#38b0b0"), low: Low::Shorts, legs: m("#f08a4c"), shades: Some(m("#2c2438")), ..Person::beast(Beast::cat(), "#8a8fa8") }, waves),
        one("desert", "day", "summer", 2, -0.5, Person { build: 1.2, tall: 0.7, ..Person::robot("#c8b48c", "#6af0e0") }, strolls),
        Scene { weather: "rain", ..one("street", "night", "autumn", 5, 0.0, Person { style: Hair::Short, wear: Wear::Coat, top: m("#8a6a4c"), shirt: m("#e8e0d0"), hat: Some((Hat::Brim, m("#4a3a38"))), lashes: 0.0, brows: 1.5, nose: 1.5, head: 0.92, jaw: 0.6, ..base }, walks) },
        one("city", "sunset", "summer", 6, 0.55, Person { style: Hair::Curly, hair: m("#2c2028"), skin: m("#9a6444").shade("#7a4634", "#4a2830"), wear: Wear::Hoodie, top: m("#f0c040"), legs: m("#3c4a78"), ..base }, strolls),
        one("room", "night", "winter", 4, 0.0, Person { style: Hair::Bob, hair: m("#d8d4dc"), age: 1.0, eyes: 0.86, lashes: 0.3, glasses: true, wear: Wear::Sweater, top: m("#a05878"), low: Low::Skirt, legs: m("#5c4a68"), hose: Some(m("#c8a898")), tall: 0.8, head: 1.05, ..base }, waves),
        one("office", "morning", "spring", 3, 0.0, Person { style: Hair::Short, hair: m("#3a2c30"), wear: Wear::Tee, top: m("#6a90c8"), lashes: 0.0, glasses: true, ..base }, yawns),
        Scene { lies: -0.5, ..one("space", "night", "summer", 3, 0.3, Person { wear: Wear::Shell, top: m("#f0ece8"), shirt: m("#ff7050"), legs: m("#e4dfe0"), style: Hair::Bob, ..base }, floats) },
        one("moon", "night", "summer", 2, 0.25, Person { wear: Wear::Shell, top: m("#f4a83c"), shirt: m("#6af0e0"), legs: m("#e89830"), tall: 0.6, head: 1.2, ..Person::beast(Beast::rabbit(), "#e8e0dc") }, jumps),
        Scene { lies: 1.15, weather: "bubbles", ..one("underwater", "day", "summer", 4, 0.2, Person { wear: Wear::Tee, top: m("#ff8a5c"), low: Low::Shorts, legs: m("#3c4a78"), tall: 0.6, head: 1.2, ..Person::beast(Beast::duck(), "#f4e8c8") }, floats) },
    ]
}

/// A helmet of glass round the head: (0, 0) is its middle.
fn glass(a: &mut Art) {
    let r = 150.0;
    a.tone(&oval(p(0.0, 0.0), r, r), hex("#a8e8ff"), 0.14);
    a.pen(&oval(p(0.0, 0.0), r, r), 9.0, hex("#dff6ff"));
    a.pen(&line(&[p(-112.0, -40.0), p(-84.0, -84.0), p(-40.0, -112.0)]), 12.0, [1.0; 3]);
    a.obj(&board(-78.0, 112.0, 156.0, 36.0, 16.0, 3), &Mat::new("#c8ccd8"), 7.0);
}

fn paint(s: &Scene, scale: f32) -> Art {
    let world = place(s.name).hour(s.hour).season(s.season).weather(s.weather).seed(s.seed).build(W, H, scale);
    let mut a = Art::new(W as usize, H as usize, scale);
    a.time = 2.0;
    let eye = world.eye(0.0, s.turn);
    let (feet, k) = eye.see([0.0; 3]).unwrap();
    world.show(&mut a, &eye, &mut [([0.0; 3], &mut |a: &mut Art| {
        // who lies in the air or in the water is somebody who stands, in a turned frame
        let mid = p(feet[0], feet[1] - 560.0 * k);
        let frame = if s.lies == 0.0 { Aff::at(p(0.0, 0.0), 0.0, 1.0, 1.0) } else { Aff::at(mid, s.lies, 1.0, 1.0) };
        let at = if s.lies == 0.0 { feet } else { p(0.0, 500.0 * k) };
        a.with(frame, |a| {
            s.who.draw(a, 2.0, |_| (s.act)(&s.who, at, k));
            if matches!(s.name, "space" | "moon") {
                a.with(s.who.on_head(&(s.act)(&s.who, at, k)), glass);
            }
        });
    })]);
    a.finish(0.3, 0.03, 0.3, 24);
    a
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let file = words.first().cloned().unwrap_or("places.png".into());
    let scale = words.get(1).and_then(|w| w.parse().ok()).unwrap_or(0.35);
    let all = all();
    let mut out = Art::new(W as usize * 3, H as usize * 4, scale);
    for (n, some) in all.chunks(4).enumerate() {
        let part: Vec<Art> = std::thread::scope(|s| some.iter().map(|v| s.spawn(|| paint(v, scale))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
        for (i, a) in part.iter().enumerate() {
            let i = n * 4 + i;
            for y in 0..a.h.min(out.h - i / 3 * a.h) {
                let from = (i / 3 * a.h + y) * out.w + i % 3 * a.w;
                out.px[from..from + a.w].copy_from_slice(&a.px[y * a.w..(y + 1) * a.w]);
            }
        }
    }
    save(&out, &file);
}
