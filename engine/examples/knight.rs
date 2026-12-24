//! A picture that does what the line under it says. The words change, so do the look and the hero, until the hero has had enough of it.
//! Shows: a place in seven looks, a look that runs over the picture, letters one can run on, a creature of its own (the dragon) next to the
//! people of the engine, somebody who leaves the frame, a loop.
use dedraw::*;
use std::{f32::consts::PI, sync::OnceLock};

const W: f32 = 1920.0;
const H: f32 = 1080.0;
const TEMPO: f32 = 132.0;
const BEAT: f32 = 60.0 / TEMPO;
/// All moments are counted in beats, from the first to the last.
const BEGIN: f32 = 4.0;
const CLOSE: f32 = 68.0;
const LOOP: f32 = (CLOSE - BEGIN) * BEAT;

/// The picture: left, top, right, bottom, and where one stands in it.
const F: [f32; 4] = [170.0, 44.0, 1750.0, 792.0];
const STAGE: P = [760.0, 706.0];
const BIG: f32 = 0.46;
/// The line of words: where it begins, its foot, its size, and where feet are when somebody runs on it.
const LEFT: f32 = 186.0;
const FOOT: f32 = 962.0;
const SIZE: f32 = 76.0;
const ON: f32 = FOOT - SIZE * 0.55;

const LAND: f32 = 5.0;
const WOODS: f32 = 8.0;
const DRAW: f32 = 10.9;
const MARCH: f32 = 15.7;
const LOOK: [(f32, &str); 8] =
    [(0.0, "painted"), (16.0, "papercut"), (18.0, "chalk"), (20.0, "neon"), (22.0, "pixel"), (24.0, "clay"), (26.0, "engraving"), (28.0, "painted")];
const HERO: [(f32, usize); 6] = [(0.0, 0), (28.0, 1), (30.0, 2), (32.0, 3), (34.0, 4), (36.0, 0)];
const NAMES: [&str; 5] = ["knight", "fox", "robot", "penguin", "grandma"];
const HALT: f32 = 36.0;
const RISE: f32 = 40.4;
const GROWS: [f32; 4] = [44.0, 44.5, 45.0, 45.5];
const LEAP: f32 = 47.0;
const RUN: f32 = 48.0;
const PULL: f32 = 56.0;
const CHOP: f32 = 57.0;
const SHRINKS: [f32; 4] = [57.9, 58.4, 58.9, 59.4];
const SNEEZE: f32 = 60.5;
const BACK: f32 = 61.4;
const WIPE: f32 = 61.9;

fn font() -> &'static Font {
    static FONT: OnceLock<Font> = OnceLock::new();
    FONT.get_or_init(|| Font::find("sans bold"))
}
/// A soft start and a soft end: how far one has come who goes from `a` to `b` with speed 1.
fn went(a: f32, b: f32, soft: f32, x: f32) -> f32 {
    let ramp = |s: f32| if s <= 0.0 { 0.0 } else if s < soft { s * s / (2.0 * soft) } else { s - soft / 2.0 };
    ramp(x - a) - ramp(x - b)
}

// ---- the line -------------------------------------------------------------------------------------------------------------------------

/// A letter in the line: who it is, its middle, when it came.
#[derive(Clone, Copy)]
struct Key {
    id: usize,
    sign: char,
    x: f32,
    born: f32,
}
/// What the line says from a moment on. The last number is its right end.
type Line = (f32, Vec<Key>, f32);
struct Words {
    lines: Vec<Line>,
    /// the four letters that are cut down
    huge: Vec<Key>,
}
fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        let mut now: Vec<(usize, char, f32)> = vec![];
        let mut lines: Vec<Line> = vec![];
        let mut next = 100;
        let put = |now: &Vec<(usize, char, f32)>, from: f32, lines: &mut Vec<Line>| {
            let mut text = String::new();
            let mut end = LEFT;
            let keys = now.iter().map(|(id, c, born)| {
                text.push(*c);
                let to = LEFT + font().width(&text, SIZE);
                let k = Key { id: *id, sign: *c, x: (end + to) / 2.0, born: *born };
                end = to;
                k
            });
            let keys: Vec<Key> = keys.collect();
            lines.push((from, keys, end));
        };
        put(&now, -9.0, &mut lines);
        // from, how long each, how many letters go, what comes in their place, how many stay behind it
        let mut edit = |from: f32, each: f32, gone: usize, new: &str, behind: usize, now: &mut Vec<(usize, char, f32)>, lines: &mut Vec<Line>| {
            let mut b = from;
            if behind > 0 || gone > 0 && !new.is_empty() {
                // a word that is replaced goes at once
                let at = now.len() - behind;
                now.drain(at - gone..at);
                for (i, c) in new.chars().enumerate() {
                    now.insert(at - gone + i, (next, c, from + i as f32 * each));
                    next += 1;
                }
                return put(now, from, lines);
            }
            for _ in 0..gone {
                now.pop();
                put(now, b, lines);
                b += each;
            }
            for c in new.chars() {
                now.push((next, c, b));
                next += 1;
                put(now, b, lines);
                b += each;
            }
        };
        edit(BEGIN - 0.1, 0.11, 0, "a knight", 0, &mut now, &mut lines);
        edit(6.2, 0.13, 0, " in the woods", 0, &mut now, &mut lines);
        let mut last = 0;
        for (i, (b, name)) in LOOK[1..7].iter().enumerate() {
            let text = format!(", {name}");
            if i == 0 {
                edit(b - 0.9, 0.09, 0, &text, 0, &mut now, &mut lines);
            } else {
                edit(b - 0.2, 0.03, last - 2, name, 0, &mut now, &mut lines);
            }
            last = text.len();
        }
        edit(27.7, 0.02, last, "", 0, &mut now, &mut lines);
        for i in 1..HERO.len() {
            edit(HERO[i].0 - 0.12, 0.04, NAMES[HERO[i - 1].1].len(), NAMES[HERO[i].1], 13, &mut now, &mut lines);
        }
        edit(38.9, 0.13, 0, ", and a dragon", 0, &mut now, &mut lines);
        edit(43.4, 0.2, 0, ", ", 0, &mut now, &mut lines);
        edit(GROWS[0], 0.5, 0, "huge", 0, &mut now, &mut lines);
        let huge = lines.last().unwrap().1[now.len() - 4..].to_vec();
        edit(CHOP, 0.0, 4, "", 0, &mut now, &mut lines);
        edit(SHRINKS[0], 0.5, 0, "tiny", 0, &mut now, &mut lines);
        let n = now.len();
        edit(WIPE + 0.1, 0.02, n, "", 0, &mut now, &mut lines);
        edit(63.0, 0.1, 0, "your turn", 0, &mut now, &mut lines);
        edit(67.3, 0.05, 9, "", 0, &mut now, &mut lines);
        Words { lines, huge }
    })
}
fn line_at(b: f32) -> usize {
    words().lines.iter().rposition(|l| l.0 <= b).unwrap_or(0)
}
/// The letter on which one stands at `x`: when it goes away at the end.
fn gone(x: f32) -> f32 {
    let i = line_at(WIPE);
    let id = words().lines[i].1.iter().min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs())).unwrap().id;
    words().lines[i..].iter().find(|l| l.1.iter().all(|k| k.id != id)).unwrap().0
}
/// How far a letter gives way under somebody who passes over it.
fn dip(x: f32, b: f32) -> f32 {
    let u = (b - (RUN + (x - RUN_FROM) / RUN_SPEED)) * BEAT;
    let run = if !(RUN_FROM - 20.0..STOP + 60.0).contains(&x) || !(RUN - 1.0..PULL + 3.0).contains(&b) {
        0.0
    } else if u < 0.0 {
        24.0 * smooth(-0.1, 0.0, u)
    } else {
        24.0 * (-6.0 * u).exp() * (15.0 * u).cos()
    };
    let hit = |at: f32, from: f32, much: f32| {
        let u = (b - at) * BEAT;
        if u < 0.0 { 0.0 } else { much * (-(x - from).abs() / 130.0).exp() * (-7.0 * u).exp() * (19.0 * u).sin() }
    };
    run + hit(RUN, RUN_FROM, 46.0) + hit(HOPPED, WRITER, 40.0) + hit(SHRINKS[3] + 0.35, PET, 26.0)
}
fn ink() -> C {
    hex("#33293c")
}
fn hot() -> C {
    hex("#e8482c")
}
fn write_line(a: &mut Art, b: f32) {
    let i = line_at(b);
    let (from, keys, _) = &words().lines[i];
    let before = &words().lines[i.saturating_sub(1)].1;
    let one = |a: &mut Art, k: &Key, at: P, turn: f32, size: f32| {
        if k.sign == ' ' {
            return;
        }
        let fresh = (-(b - k.born - 0.6).max(0.0) * 1.6).exp();
        let m = Mat::of(mixc(ink(), hot(), fresh)).round(9.0).rough(0.1);
        for l in font().letters(&k.sign.to_string(), p(0.0, 0.0), SIZE) {
            a.with(Aff::at(p(at[0], at[1] + l.at[1] * size), turn, size, size), |a| a.steady(300 + k.id as i32, |a| a.glyph(&l, &m, 3.0)));
        }
    };
    for k in keys {
        let u = (b - k.born) * BEAT;
        if u <= 0.0 {
            continue;
        }
        let old = before.iter().find(|o| o.id == k.id).map_or(k.x, |o| o.x);
        let x = lerp(old, k.x, smooth(0.0, 0.35, b - from));
        let size = 1.0 - (-u * 15.0).exp() * (u * 21.0).cos();
        one(a, k, p(x, FOOT + dip(k.x, b)), 0.0, size.max(0.05));
    }
    // what was cut down flies off
    for (i, k) in words().huge.iter().enumerate() {
        let u = (b - CHOP - i as f32 * 0.05) * BEAT;
        if (0.0..1.2).contains(&u) && b > CHOP {
            let (vx, vy) = (240.0 + 190.0 * i as f32, 760.0 - 90.0 * (i as f32 - 1.0).abs());
            one(a, k, p(k.x + vx * u, FOOT - vy * u + 1500.0 * u * u), (3.0 + 2.0 * i as f32) * u, 1.0);
        }
    }
}
/// The sign at the end of the line: its foot, the way it points, how long it is.
fn beam(a: &mut Art, foot: P, turn: f32, long: f32, lit: f32) {
    a.with(Aff::at(foot, turn, 1.0, 1.0), |a| {
        let m = Mat::of(hot()).round(5.0).glow(0.35).gloss(0.6);
        if lit > 0.0 {
            a.glow(p(0.0, -long * 0.5), long * 0.9, [1.0, 0.45, 0.25], 0.5 * lit);
        }
        let (w, e) = (6.5, 23.0);
        let s = [(-e, 0.0), (e, 0.0), (e, -11.0), (w, -13.0), (w, -long + 13.0), (e, -long + 11.0), (e, -long), (-e, -long), (-e, -long + 11.0), (-w, -long + 13.0), (-w, -13.0), (-e, -11.0)];
        a.steady(290, |a| a.obj(&cut(&s.map(|q| p(q.0, q.1)), 0.0, 1), &m, 3.5));
    });
}
/// Where the sign stands when it is in its place.
fn end_of(b: f32) -> P {
    let i = line_at(b);
    let (_, keys, end) = &words().lines[i];
    // it goes with the last letter one can already see
    let x = keys.iter().rev().find(|k| k.born <= b).map_or(LEFT, |k| if k.id == keys.last().unwrap().id { *end } else { k.x + SIZE * 0.3 });
    p(x + 22.0, FOOT + 16.0)
}

// ---- who ------------------------------------------------------------------------------------------------------------------------------

fn heroes() -> &'static [Person; 5] {
    static ALL: OnceLock<[Person; 5]> = OnceLock::new();
    ALL.get_or_init(|| {
        let steel = Mat::new("#b4c2d2").shade("#76829e", "#40466a").lit("#f4fbff").rough(0.12).gloss(1.0);
        let helmet = Some((Hat::Helm, steel));
        let gold = Mat::new("#e8b83c").gloss(0.8);
        let knight = Person {
            wear: Wear::Shell,
            top: steel,
            shirt: gold,
            legs: Mat::new("#8a96ae").shade("#565e80", "#2e3052").lit("#d4e0ec").gloss(0.8),
            shoes: Mat::new("#6c7690").gloss(0.8),
            hat: helmet,
            style: Hair::Short,
            hair: Mat::new("#d07a2c").rough(0.3),
            iris: hex("#4a7a9a"),
            head: 1.32,
            build: 1.45,
            tall: 0.5,
            trunk: 0.82,
            nose: 2.0,
            lashes: 0.0,
            brows: 1.6,
            eyes: 0.95,
            jaw: 0.5,
            ..Person::new()
        };
        [
            knight,
            Person { wear: Wear::Hoodie, top: Mat::new("#3f7a72"), shirt: gold, hat: helmet, head: 1.2, tall: 0.75, trunk: 0.85, ..Person::beast(Beast::fox(), "#e07a34") },
            Person { hat: helmet, shirt: gold, build: 1.25, head: 1.25, tall: 0.6, trunk: 0.85, ..Person::robot("#e4b84c", "#7af0e4") },
            Person { hat: helmet, shirt: gold, tall: 0.25, trunk: 0.85, build: 1.4, head: 1.25, scarf: Some(Mat::new("#e8a02c")), ..Person::beast(Beast { ears: Ears::None, muzzle: 0.2, fluff: 0.0, ..Beast::owl() }, "#34405c") },
            Person {
                hat: helmet,
                shirt: gold,
                wear: Wear::Coat,
                top: Mat::new("#a8588c").rough(0.3),
                low: Low::Skirt,
                legs: Mat::new("#5a4a6c"),
                hose: Some(Mat::new("#c8b8a8")),
                hair: Mat::new("#e4e0e8"),
                glasses: true,
                age: 1.0,
                eyes: 0.85,
                lashes: 0.3,
                head: 1.2,
                tall: 0.6,
                trunk: 0.82,
                ..Person::new()
            },
        ]
    })
}
/// The feather on the helmet; `lag` is how far it hangs behind.
fn plume(a: &mut Art, who: &Person, q: &Pose, lag: P, t: f32) {
    a.with(who.on_head(q), |a| {
        let back = who.around_head(q, PI, -112.0, 74.0).0;
        let sway = 7.0 * (t * 5.0).sin();
        let side = 46.0 * (1.0 - (back[0] / 74.0).abs()).max(0.0);
        let tip = p(back[0] * 1.9 + side * 1.5 + lag[0], -206.0 + lag[1] * 0.6 + sway);
        let mid = p(back[0] * 0.9 + side * 0.4 + lag[0] * 0.4, -262.0 + lag[1] * 0.4);
        let red = Mat::new("#d8402e").shade("#96283a", "#541a34").lit("#ff8a5c").round(20.0).rough(0.35).flow(0.5, 60.0, 9.0);
        a.obj(&limb(&line(&[p(0.0, -166.0), p(back[0] * 0.2, -214.0), mid, tip]), |u| lerp(18.0, 60.0, (u * PI * 0.93).sin()), 1.0, 1.0), &red, 5.0);
        a.obj(&card(-15.0, -190.0, 30.0, 26.0, 8.0), &Mat::new("#e8b83c").round(8.0).gloss(1.0), 4.0);
    });
}
/// His moustache goes round the face with it.
fn moustache(a: &mut Art, who: &Person, q: &Pose, t: f32) {
    let on = who.on_head(q);
    let m = on.inv().go(mix2(who.nose_at(q), who.mouth_at(q), 0.42));
    let hair = Mat::new("#d07a2c").shade("#8c4430", "#50243a").lit("#ffb85c").round(12.0).rough(0.3).flow(0.2, 40.0, 6.0);
    let twitch = 5.0 * (t * 3.1).sin();
    a.with(on, |a| {
        for s in [-1.0, 1.0] {
            let (tip, z) = who.around_head(q, s * 0.7, 36.0 + twitch, 126.0);
            a.fade(smooth(-0.8, -0.5, z), |a| {
                let d = p(tip[0] - m[0], tip[1] - m[1]);
                let at = |x: f32, y: f32| p(m[0] + d[0] * x + 0.35 * y.min(0.0) * d[0].signum() * -1.0 * smooth(0.0, 60.0, d[0].abs()), m[1] + d[1] * x + y);
                a.obj(&blob(&[at(-0.06, -9.0), at(0.4, -16.0), at(0.82, -8.0), at(1.02, -42.0), at(1.02, -42.0), at(1.16, 2.0), at(0.7, 25.0), at(0.25, 20.0), at(-0.06, 9.0)]), &hair, 4.0);
            });
        }
    });
}
fn mouth_of(who: &Person, q: &Pose) -> P {
    let (h, (s, c)) = (who.hips(q), q.yaw.sin_cos());
    p(h[0] + (104.0 * c - 12.0 * s) * q.size, h[1] - 52.0 * q.size)
}
/// The sheath at his left side. There is nothing in it.
fn sheath(a: &mut Art, who: &Person, q: &Pose, front: bool) {
    let near = smooth(0.8, 0.66, q.yaw.sin());
    a.fade(if front { near } else { 1.0 }, |a| {
        let (s, c) = q.yaw.sin_cos();
        a.with(Aff::at(mouth_of(who, q), 0.35 * c - 0.62 * s - 0.1, q.size, q.size), |a| {
            a.steady(280, |a| {
                a.obj(&limb(&line(&[p(0.0, 0.0), p(4.0, 90.0), p(0.0, 188.0)]), |u| lerp(44.0, 26.0, u), 0.3, 0.8), &Mat::new("#7a4a34").round(12.0).rough(0.3), 5.0);
                a.obj(&card(-27.0, -12.0, 54.0, 26.0, 9.0), &Mat::new("#e8b83c").round(8.0).gloss(1.0), 4.0);
                a.tone(&oval(p(0.0, -8.0), 17.0, 5.0), hex("#2a1620"), 1.0);
            })
        });
    });
}
/// From his hips to his neck, and how wide he is from where we look.
fn trunk(who: &Person, q: &Pose) -> (P, P, f32) {
    let (h, f) = (who.hips(q), who.face_at(q));
    (h, mix2(h, f, 0.62), who.build * q.size * (q.yaw.cos().powi(2) + 0.55 * q.yaw.sin().powi(2)).sqrt())
}
/// The red cloth over the steel, with a golden sun on it.
fn tabard(a: &mut Art, who: &Person, q: &Pose, lag: P) {
    let (h, n, w) = trunk(who, q);
    let s = q.size;
    let up = p(n[0] - h[0], n[1] - h[1]);
    let at = |u: f32, x: f32| p(h[0] + up[0] * u + x * w, h[1] + up[1] * u);
    let sway = lag[0] * 0.25 * s;
    let knee = |x: f32, y: f32| p(h[0] + x * w + sway, h[1] + y * s);
    let red = Mat::new("#cf3d30").shade("#8a2438", "#4e1630").lit("#ff8064").round(16.0).rough(0.25).flow(1.4, 80.0, 9.0);
    let cloth = blob(&[at(0.99, -46.0), at(0.99, -46.0), at(0.93, 0.0), at(0.99, 46.0), at(0.99, 46.0), at(0.62, 60.0), at(0.12, 56.0), knee(60.0, 60.0), knee(66.0, 118.0), knee(66.0, 118.0), knee(0.0, 128.0), knee(-66.0, 118.0), knee(-66.0, 118.0), knee(-60.0, 60.0), at(0.12, -56.0), at(0.62, -60.0)]);
    a.obj(&cloth, &red, 5.0);
    a.clip(&cloth, |a| a.pen(&line(&[knee(-80.0, 104.0), knee(0.0, 113.0), knee(80.0, 104.0)]), 9.0 * s, hex("#e8b83c")));
    // turned with the chest
    let k = q.yaw.cos().max(0.0);
    let c = at(0.56, 44.0 * q.yaw.sin());
    a.with(Aff([s * k.max(0.05), 0.0, 0.0, s, c[0], c[1]]), |a| {
        a.fade(smooth(0.05, 0.3, k), |a| a.obj(&burst(p(0.0, 0.0), 37.0, 9, 4), &Mat::new("#e8b83c").round(6.0).gloss(0.6), 4.0));
    });
    a.obj(&limb(&line(&[at(0.1, -64.0), at(0.07, 0.0), at(0.1, 64.0)]), |_| 25.0 * s, 0.2, 0.2), &Mat::new("#7a4a34").round(6.0).rough(0.2), 4.0);
    a.obj(&card(c[0] - 15.0 * s, at(0.09, 0.0)[1] - 13.0 * s, 30.0 * s, 28.0 * s, 6.0 * s), &Mat::new("#e8b83c").round(6.0).gloss(1.0), 3.0);
}
/// Steel on a shoulder: 0 his right one, 1 the left.
fn pauldron(a: &mut Art, who: &Person, q: &Pose, i: usize, over: bool) {
    let (_, n, _) = trunk(who, q);
    let s = q.size;
    let side = if i == 0 { -1.0 } else { 1.0 };
    let far = -side * q.yaw.sin();
    // it goes up with the arm, and then lies over it
    let up = smooth(0.9, 1.6, q.arms[i][0].max(q.arms[i][1]));
    let c = p(n[0] + side * 78.0 * who.build * q.yaw.cos() * s, n[1] + (26.0 - 20.0 * up) * s);
    let steel = Mat::new("#b4c2d2").shade("#76829e", "#40466a").lit("#f4fbff").gloss(1.0);
    a.fade(smooth(-0.74, -0.64, far) * if over { up } else { 1.0 }, |a| {
        for (dy, r) in [(26.0, 43.0), (0.0, 52.0)] {
            let o = |x: f32, y: f32| p(c[0] + x * r * s, c[1] + (dy + y * r) * s);
            a.obj(&blob(&[o(-1.0, 0.45), o(-0.92, -0.3), o(-0.4, -0.82), o(0.4, -0.82), o(0.92, -0.3), o(1.0, 0.45), o(0.0, 0.66)]), &steel.round(20.0 * s), 4.5);
        }
    });
}
fn paint_hero(a: &mut Art, i: usize, t: f32, act: &dyn Fn(f32) -> Pose, held: &dyn Fn(&mut Art)) {
    let who = &heroes()[i];
    let q = act(t);
    let top = |t: f32| who.on_head(&act(t)).go(p(0.0, -150.0));
    let (now, late) = (top(t), spring(top, t, 2.6, 0.35));
    let lag = p((late[0] - now[0]) / q.size * 0.7, (late[1] - now[1]) / q.size * 0.7).map(|v| 90.0 * (v / 90.0).tanh());
    a.steady(20 + i as i32, |a| {
        if i == 0 {
            sheath(a, who, &q, false);
        }
        who.draw_between(a, t, act, |a, gap| match gap {
            Gap::Table if i == 0 => {
                tabard(a, who, &q, lag);
                sheath(a, who, &q, true);
            }
            Gap::Neck if i == 0 => (0..2).for_each(|i| pauldron(a, who, &q, i, false)),
            Gap::Head => {
                plume(a, who, &q, lag, t);
                if i == 0 {
                    moustache(a, who, &q, t);
                }
            }
            Gap::Held => {
                if i == 0 {
                    (0..2).for_each(|i| pauldron(a, who, &q, i, true));
                }
                held(a)
            }
            _ => {}
        });
    });
}

// ---- what he does ---------------------------------------------------------------------------------------------------------------------

const RUN_FROM: f32 = 800.0;
const RUN_SPEED: f32 = 132.0;
const STOP: f32 = 1590.0;
const WRITER: f32 = 1385.0;
const HOPPED: f32 = 56.75;
const SMALL: f32 = 0.42;
/// The place of the tiny dragon.
const PET: f32 = 1130.0;

fn march(b: f32) -> f32 {
    265.0 * went(MARCH, HALT + 0.2, 0.6, b)
}
/// How he sees the picture in which he is.
fn eye(b: f32) -> Eye {
    Eye::round([march(b), 560.0, 0.0], 3000.0, 0.0, 300.0, 3000.0 * BIG, p(STAGE[0], STAGE[1] - 560.0 * BIG))
}
fn on_hips(q: &mut Pose) {
    for i in 0..2 {
        q.arms[i] = [-0.35, 0.85, 1.2, -0.75, -0.6, 0.0];
        q.grip[i] = FIST;
    }
}
fn bent(who: &Person, mut q: Pose, k: f32) -> Pose {
    let ground = q.at[1] + who.reach(&q) * q.size;
    q.legs = [[0.75 * k, 0.12, 1.4 * k, 0.0], [0.6 * k, 0.12, 1.2 * k, 0.0]];
    q.lean += 0.25 * k;
    q.at[1] = ground - who.reach(&q) * q.size;
    q
}
/// From the fall to the first step.
fn wakes(b: f32) -> Pose {
    let who = &heroes()[0];
    let base = |yaw: f32| Pose::stand(STAGE, BIG, yaw);
    let mut air = base(0.4);
    air.arms = [[0.4, 2.3, 0.5, 0.0, 0.0, 0.0], [0.2, 2.5, 0.4, 0.0, 0.0, 0.0]];
    air.legs = [[0.5, 0.2, 0.7, 0.3], [-0.2, 0.2, 0.6, 0.3]];
    air.grip = [OPEN, OPEN];
    air.face = Face::WOW;
    let mut land = bent(who, base(0.4), 1.0);
    land.arms = [[0.3, 1.1, 0.6, 0.0, 0.0, 0.0], [0.3, 1.1, 0.6, 0.0, 0.0, 0.0]];
    land.face = Face::EFFORT;
    let mut proud = base(0.4);
    on_hips(&mut proud);
    proud.face = Face { smile: 0.8, brow: 0.3, ..Face::CALM };
    proud.head = [0.1, 0.12, 0.0];
    let mut reads = proud;
    reads.head = [0.1, -0.3, 0.06];
    reads.face = Face { brow: 0.6, ..Face::CALM }.look(0.2, 1.0);
    let mut left = proud;
    left.head = [-0.9, 0.1, 0.0];
    left.face = Face::WOW.look(-0.7, -0.3);
    let mut right = left;
    right.head = [0.75, 0.16, 0.05];
    right.face = Face::JOY.look(0.7, -0.3);
    let mut grabs = base(0.55);
    grabs.lean = 0.16;
    grabs.twist = 0.25;
    grabs.face = Face { brow: -0.4, frown: 0.7, smile: 0.4, ..Face::CALM }.look(0.6, 0.0);
    grabs.arms = [[0.7, 0.1, 1.3, -1.0, 0.0, 0.0], [0.1, 0.5, 0.9, 0.2, 0.0, 0.0]];
    let h = who.hips(&grabs);
    who.touch(&mut grabs, 0, p(h[0] + 52.0 * BIG, h[1] - 96.0 * BIG));
    grabs.grip = [FIST, FIST];
    let mut up = base(0.3);
    up.lean = -0.1;
    up.head = [0.15, 0.14, 0.0];
    up.arms = [[1.2, 1.9, 0.4, 0.0, 0.0, 0.0], [-0.35, 0.85, 1.2, -0.75, -0.6, 0.0]];
    up.grip = [FIST, FIST];
    up.face = Face { smile: 1.0, brow: 0.2, open: 0.5, ..Face::CALM };
    let f = who.face_at(&up);
    who.touch(&mut up, 0, p(f[0] - 232.0 * BIG, f[1] - 96.0 * BIG));
    let mut sees = up;
    sees.face = Face { smile: 0.1, brow: 0.8, ..Face::CALM }.look(-0.8, -0.9);
    let mut empty = up;
    empty.head = [-0.35, 0.3, -0.06];
    empty.face = Face::WOW.look(-0.7, -0.8);
    let mut oh = base(0.25);
    oh.arms = [[0.3, 0.45, 1.5, 0.85, 0.5, -1.4], [0.3, 0.45, 1.5, 0.85, 0.5, -1.4]];
    oh.grip = [OPEN, OPEN];
    oh.head = [0.0, -0.05, 0.16];
    oh.face = Face { smile: -0.3, brow: 0.9, ..Face::CALM };
    let k = |b: f32, q: Pose| (b * BEAT, q);
    let mut q = play(
        &[
            k(4.8, air), k(5.12, land), k(5.35, land), k(5.9, proud), k(6.3, proud), k(6.7, reads), k(7.9, reads), k(8.4, left), k(8.8, left), k(9.2, right), k(9.6, right),
            k(10.1, grabs), k(DRAW - 0.18, grabs), k(DRAW + 0.12, up), k(12.1, up), k(12.45, sees), k(12.8, sees), k(13.2, empty), k(14.2, empty), k(14.6, oh), k(15.6, oh),
        ],
        b * BEAT,
    );
    let u = ((LAND - b) * BEAT).max(0.0);
    q.at[1] -= 3300.0 * u * u;
    q
}
/// He turns to the line, and then to what comes in from the left.
fn meets(b: f32) -> Pose {
    let who = &heroes()[0];
    let base = |yaw: f32| Pose::stand(STAGE, BIG, yaw);
    let mut reads = base(0.35);
    on_hips(&mut reads);
    reads.head = [0.0, -0.32, 0.0];
    reads.face = Face { brow: -0.3, frown: 0.8, smile: -0.4, ..Face::CALM }.look(0.1, 1.0);
    let mut fist = reads;
    fist.lean = 0.16;
    fist.arms[0] = [1.3, 0.9, 1.4, 0.0, 0.0, 0.0];
    let f = who.face_at(&fist);
    who.touch(&mut fist, 0, p(f[0] - 205.0 * BIG, f[1] + 24.0 * BIG));
    fist.face = Face { open: 0.7, ..Face::EFFORT }.look(0.1, 0.9);
    let mut sulks = base(0.5);
    sulks.arms = [[0.45, 0.25, 1.5, -1.15, 0.0, 0.0], [0.55, 0.25, 1.6, -1.15, 0.0, 0.0]];
    sulks.grip = [REST, FIST];
    sulks.head = [0.45, 0.16, 0.0];
    sulks.face = Face { eyes: 0.0, squint: 0.0, frown: 0.5, smile: -0.4, ..Face::CALM };
    let mut hears = sulks;
    hears.face = Face { brow: 0.7, ..Face::CALM }.look(-0.9, -0.2);
    let mut turned = base(-0.75);
    turned.arms = [[0.2, 0.5, 0.8, 0.2, 0.0, 0.0], [0.2, 0.5, 0.8, 0.2, 0.0, 0.0]];
    turned.grip = [OPEN, OPEN];
    turned.head = [-0.2, 0.2, 0.0];
    turned.lean = -0.08;
    turned.face = Face::WOW.look(-0.6, -0.6);
    let mut horror = turned;
    horror.head = [-0.1, 0.42, 0.0];
    horror.lean = -0.2;
    horror.arms = [[1.0, 0.5, 2.0, 0.0, 0.0, 0.0]; 2];
    for (i, x) in [(0, -118.0), (1, 118.0)] {
        let q = who.on_head(&horror).go(p(x, 66.0));
        who.touch(&mut horror, i, q);
    }
    let mut ready = bent(who, base(1.1), 0.9);
    ready.arms = [[-0.7, 0.4, 0.5, 0.0, 0.0, 0.0]; 2];
    ready.face = Face::EFFORT;
    let mut whirls = bent(who, base(0.2), 0.4);
    whirls.arms = [[0.5, 0.9, 0.9, 0.2, 0.0, 0.0]; 2];
    whirls.grip = [OPEN, OPEN];
    whirls.face = Face { eyes: 1.2, ..Face::EFFORT };
    let k = |b: f32, q: Pose| (b * BEAT, q);
    let mut q = play(
        &[k(HALT + 0.7, reads), k(37.0, reads), k(37.3, fist), k(38.7, fist), k(39.2, sulks), k(40.6, sulks), k(40.9, hears), k(41.4, hears), k(41.9, turned), k(43.9, turned), k(44.4, horror), k(45.95, horror), k(46.3, whirls), k(46.7, ready), k(LEAP - 0.05, ready)],
        b * BEAT,
    );
    let shake = smooth(37.2, 37.5, b) * smooth(38.8, 38.5, b);
    q.arms[0][2] += 0.3 * shake * (b * BEAT * 23.0).sin();
    q.arms[0][0] += 0.24 * shake * (b * BEAT * 23.0 + 0.6).sin();
    q.lean += 0.05 * shake * (b * BEAT * 23.0).sin();
    // the bigger it gets, the smaller he
    let knees = smooth(44.0, 45.6, b) * smooth(46.1, 45.8, b);
    q.at[0] += 2.2 * knees * (b * BEAT * 62.0).sin();
    q
}
/// Out of the frame, along the line, and what he finds at its end.
fn runs(b: f32) -> Pose {
    let who = &heroes()[0];
    let x = RUN_FROM + RUN_SPEED * went(RUN - 0.15, RUN - 0.15 + (STOP - RUN_FROM) / RUN_SPEED, 0.3, b);
    let mut run = Pose::run(p(x, ON), SMALL, 1.15, (x - RUN_FROM) / (SMALL * 1.15f32.sin() * who.tall));
    run.face = Face { open: 0.6, ..Face::WOW }.look(-0.5, -0.2);
    let base = |x: f32, yaw: f32| Pose::stand(p(x, ON), SMALL, yaw);
    let sign = end_of(PULL - 0.5);
    let mut grips = bent(who, base(STOP + 10.0, 1.0), 0.6);
    grips.lean = 0.1;
    grips.arms = [[1.0, 0.1, 0.4, -0.2, 0.0, 0.0]; 2];
    grips.face = Face::EFFORT;
    let mut pulls = grips;
    pulls.lean = -0.32;
    for (q, dx) in [(&mut grips, 0.0), (&mut pulls, -4.0)] {
        who.touch(q, 0, p(sign[0] + dx, sign[1] - 66.0));
        who.touch(q, 1, p(sign[0] + dx, sign[1] - 40.0));
        q.grip = [FIST, FIST];
    }
    let mut won = base(STOP - 20.0, 0.2);
    won.arms = [[1.2, 1.9, 0.4, 0.0, 0.0, 0.0], [-0.35, 0.85, 1.2, -0.75, -0.6, 0.0]];
    won.grip = [FIST, FIST];
    won.head = [-0.2, 0.12, 0.0];
    won.face = Face { smile: 1.0, open: 0.7, ..Face::WOW }.look(-0.3, -0.7);
    let f = who.face_at(&won);
    who.touch(&mut won, 0, p(f[0] - 225.0 * SMALL, f[1] - 96.0 * SMALL));
    // he hops back over the word that he is going to cut
    let mut over = base(WRITER, 0.9);
    over.arms = [[1.6, 1.7, 0.9, 0.0, 0.0, 0.0], [0.3, 0.7, 0.8, 0.0, 0.0, 0.0]];
    over.grip = [FIST, FIST];
    over.lean = -0.12;
    over.face = Face { frown: 0.8, brow: -0.3, smile: 0.5, ..Face::CALM }.look(0.6, 0.5);
    let mut cuts = bent(who, base(WRITER, 1.0), 0.5);
    cuts.arms = [[0.9, 0.1, 0.15, 0.0, 0.0, 0.0], [-0.6, 0.6, 0.5, 0.0, 0.0, 0.0]];
    cuts.grip = [FIST, FIST];
    cuts.lean = 0.35;
    cuts.face = Face::EFFORT;
    let mut writes = base(WRITER, 0.85);
    writes.arms = [[1.1, 0.2, 0.4, 0.0, 0.0, 0.0], [-0.35, 0.85, 1.2, -0.75, -0.6, 0.0]];
    writes.grip = [FIST, FIST];
    writes.lean = 0.12;
    writes.head = [0.1, -0.2, 0.05];
    writes.face = Face { smile: 0.7, squint: 0.4, ..Face::CALM }.look(0.6, 0.7);
    let mut looks = base(WRITER, -0.6);
    looks.arms = [[0.3, 0.4, 0.7, 0.0, 0.0, 0.0], [-0.35, 0.85, 1.2, -0.75, -0.6, 0.0]];
    looks.grip = [FIST, FIST];
    looks.lean = 0.1;
    looks.head = [-0.25, -0.18, 0.0];
    looks.face = Face { smile: 0.6, ..Face::CALM }.look(-0.7, 0.6);
    let mut laughs = looks;
    laughs.lean = -0.1;
    laughs.head = [-0.1, 0.16, 0.1];
    laughs.face = Face::LAUGH;
    let mut puts = base(WRITER, 0.62);
    puts.arms = [[0.9, 0.2, 0.4, 0.0, 0.0, 0.0], [0.1, 0.4, 0.6, 0.0, 0.0, 0.0]];
    puts.grip = [FIST, REST];
    puts.lean = 0.2;
    puts.face = Face { smile: 0.4, ..Face::CALM }.look(0.6, 0.6);
    let mut bows = base(WRITER, 0.25);
    bows.arms = [[0.3, 0.45, 1.5, 0.85, 0.5, -1.4], [0.3, 0.45, 1.5, 0.85, 0.5, -1.4]];
    bows.grip = [OPEN, OPEN];
    bows.head = [0.0, 0.0, 0.12];
    bows.face = Face::JOY;
    let mut falls = base(WRITER, 0.25);
    falls.arms = [[0.4, 2.5, 0.4, 0.0, 0.0, 0.0]; 2];
    falls.legs = [[0.6, 0.2, 0.8, 0.3], [-0.2, 0.2, 0.7, 0.3]];
    falls.grip = [OPEN, OPEN];
    falls.face = Face::WOW.look(0.0, 0.6);
    let k = |b: f32, q: Pose| (b * BEAT, q);
    let drop = gone(WRITER);
    let after = play(
        &[
            k(54.9, grips), k(55.3, grips), k(55.7, pulls), k(PULL - 0.1, pulls), k(PULL + 0.12, won), k(56.4, won), k(HOPPED, over), k(CHOP - 0.12, over), k(CHOP + 0.1, cuts), k(57.4, cuts),
            k(57.75, writes), k(59.5, writes), k(59.9, looks), k(SNEEZE, looks), k(SNEEZE + 0.3, laughs), k(BACK - 0.45, laughs), k(BACK, puts), k(BACK + 0.1, puts), k(BACK + 0.45, bows), k(drop - 0.02, bows),
            k(drop + 0.25, falls), k(CLOSE, falls),
        ],
        b * BEAT,
    );
    let mut q = run.to(&after, smooth(53.9, 54.5, b));
    // the point follows what is being written
    let w = smooth(57.6, 57.85, b) * smooth(59.75, 59.5, b);
    if w > 0.0 {
        let mut at = q;
        let u = b - SHRINKS[0];
        who.touch(&mut at, 0, p(WRITER + 74.0 + 9.0 * u, ON - 118.0 + 13.0 * (u * 2.0 * PI * 2.0).cos()));
        q = q.to(&at, w);
    }
    // jump, hop, and the ground that is gone
    let u = clamp01((b - LEAP) / (RUN - LEAP));
    if b < RUN {
        let from = p(STAGE[0], STAGE[1]);
        q.at[0] += lerp(from[0], RUN_FROM, u) - RUN_FROM;
        q.at[1] += lerp(from[1] - ON, 0.0, u) - 4.0 * u * (1.0 - u) * 210.0;
        q.size = lerp(BIG, SMALL, u);
    }
    // in the air the arms fly up, on the letters they run
    let air = smooth(RUN + 0.35, RUN - 0.25, b);
    for (arm, up) in q.arms.iter_mut().zip([[-0.4, 1.7, 0.5, 0.0, 0.0, 0.0], [0.6, 1.9, 0.4, 0.0, 0.0, 0.0]]) {
        *arm = std::array::from_fn(|z| lerp(arm[z], up[z], air));
    }
    let hop = clamp01((b - 56.4) / (HOPPED - 56.4));
    q.at[1] -= 4.0 * hop * (1.0 - hop) * 92.0;
    let u = (b - drop).max(0.0) * BEAT;
    q.at[1] += 2400.0 * u * u;
    q
}
fn act(b: f32) -> Pose {
    let t = b * BEAT;
    if b < 14.0 {
        return wakes(b).alive(t, 0.0);
    }
    if b < MARCH + 1.0 || b < 40.0 {
        let mut walk = Pose::walk(STAGE, BIG, 1.05, march(b) / heroes()[hero(b)].tall);
        walk.face = Face { smile: 0.7, ..Face::CALM }.look(0.3, -0.1);
        let q = if b < 30.0 { wakes(b).to(&walk, smooth(MARCH - 0.1, MARCH + 0.5, b)) } else { walk.to(&meets(b), smooth(HALT - 0.1, HALT + 0.6, b)) };
        return q.alive(t, 0.0);
    }
    if b < LEAP {
        return meets(b).alive(t, 0.0);
    }
    meets(b).to(&runs(b), smooth(LEAP - 0.02, LEAP + 0.16, b)).alive(t, 0.0)
}
fn hero(b: f32) -> usize {
    HERO.iter().rev().find(|h| h.0 <= b).unwrap().1
}
/// Where the sign is when he has it: foot, turn, length.
fn sword(b: f32) -> (P, f32, f32) {
    let who = &heroes()[0];
    let rest = end_of(b);
    let h = who.hand(&act(b), 0);
    let long = lerp(92.0, 158.0, smooth(PULL - 0.1, PULL + 0.2, b) * smooth(BACK, BACK - 0.3, b));
    // -PI/2..PI/2 is up; the ways it points at the moments that count
    let turns = [(PULL - 0.1, 0.0), (PULL + 0.2, -0.25), (56.5, -0.3), (CHOP - 0.12, -0.7), (CHOP + 0.08, 1.75), (57.45, 1.75), (57.8, 2.3), (59.5, 2.15), (59.9, 0.5), (SNEEZE + 0.4, 0.3), (BACK - 0.35, 0.2), (BACK, 0.0)];
    let i = turns.iter().rposition(|k| k.0 <= b).unwrap_or(0);
    let turn = if i + 1 < turns.len() { lerp(turns[i].1, turns[i + 1].1, smooth(turns[i].0, turns[i + 1].0, b)) } else { 0.0 };
    let (s, c) = turn.sin_cos();
    let own = p(h[0] - s * 30.0, h[1] + c * 30.0);
    let u = smooth(PULL - 0.25, PULL, b) * smooth(BACK + 0.02, BACK - 0.2, b);
    (mix2(rest, own, u), turn, long)
}

// ---- the dragon -----------------------------------------------------------------------------------------------------------------------

/// The point of the segment `a`–`b` nearest to `q`.
fn close_to(q: P, a: P, b: P) -> P {
    let v = p(b[0] - a[0], b[1] - a[1]);
    let u = ((q[0] - a[0]) * v[0] + (q[1] - a[1]) * v[1]) / (v[0] * v[0] + v[1] * v[1]).max(1e-6);
    mix2(a, b, clamp01(u))
}

struct Dragon {
    base: P,
    size: f32,
    head: P,
    turn: f32,
    open: f32,
    wide: f32,
    look: P,
}
fn keyed<const N: usize>(keys: &[(f32, [f32; N])], b: f32) -> [f32; N] {
    let i = keys.iter().rposition(|k| k.0 <= b).unwrap_or(0);
    let (f, g) = (keys[i], keys[(i + 1).min(keys.len() - 1)]);
    let u = if g.0 > f.0 { smooth(f.0, g.0, b) } else { 1.0 };
    std::array::from_fn(|z| lerp(f.1[z], g.1[z], u))
}
fn dragon(b: f32) -> Dragon {
    let step = |all: [f32; 4], to: [f32; 5]| -> f32 {
        // every letter pushes, a little too far and back
        all.iter().enumerate().fold(to[0], |v, (i, at)| {
            let u = (b - at) * BEAT;
            v + (to[i + 1] - to[i]) * if u < 0.0 { 0.0 } else { 1.0 - (-u * 11.0).exp() * (u * 17.0).cos() }
        })
    };
    let size = step(GROWS, [0.5, 0.68, 0.88, 1.1, 1.36]) * step(SHRINKS, [1.0, 0.72, 0.46, 0.28, 0.17]) / 1.0;
    let he = act(b).at[0];
    let mut head = keyed(&[(RISE, [-90.0, 470.0]), (42.0, [430.0, 372.0]), (43.9, [440.0, 364.0]), (45.8, [520.0, 270.0]), (LEAP, [560.0, 262.0]), (RUN, [600.0, 470.0])], b);
    let chase = smooth(RUN - 0.6, RUN + 0.8, b);
    let snap = |at: f32| smooth(at - 0.45, at - 0.02, b) * smooth(at + 0.7, at + 0.1, b);
    let snaps = snap(50.0) + snap(52.0) + snap(54.0) + 1.25 * snap(PULL) - 1.1 * smooth(54.9, 55.35, b) * smooth(55.75, 55.5, b);
    head = mix2(head, p(he - 300.0 + 95.0 * snaps, 590.0 + 60.0 * snaps), chase);
    let away = keyed(&[(PULL + 0.06, [0.0, 0.0]), (PULL + 0.4, [-190.0, -170.0]), (57.6, [-210.0, -190.0])], b);
    head = p(head[0] + away[0], head[1] + away[1]);
    // as it gets small it comes down to the line
    let down = smooth(SHRINKS[0], SHRINKS[3] + 0.25, b);
    let fall = clamp01((b - SHRINKS[3] - 0.05) / 0.3);
    let mut base = keyed(&[(RISE, [-330.0, 716.0]), (41.7, [250.0, 716.0]), (43.8, [250.0, 716.0]), (45.6, [130.0, 724.0]), (SHRINKS[0], [130.0, 724.0]), (SHRINKS[3], [PET, ON - 150.0])], b);
    base[1] = lerp(base[1], ON, fall * fall);
    let own = p(base[0] + 215.0 * size, base[1] - 480.0 * size);
    head = mix2(head, own, down);
    let achoo = keyed(&[(SNEEZE - 0.7, [0.0]), (SNEEZE - 0.15, [-1.0]), (SNEEZE, [1.0]), (SNEEZE + 0.6, [0.0])], b)[0];
    head = p(head[0] + 60.0 * size * achoo, head[1] - 30.0 * size * achoo.min(0.0).abs() + 70.0 * size * achoo.max(0.0));
    let u = (b - gone(PET)).max(0.0) * BEAT;
    let drop = 2400.0 * u * u;
    let bob = p(9.0 * (b * BEAT * 2.3).sin() * size, 12.0 * (b * BEAT * 1.7).sin() * size);
    let roar = keyed(&[(45.5, [0.1]), (45.9, [1.0]), (46.9, [1.0]), (47.4, [0.3])], b)[0] * smooth(56.0, 55.0, b);
    let hunt = chase * smooth(PULL + 0.3, PULL + 0.12, b);
    let bite = if hunt > 0.0 { 0.75 - 0.75 * [50.0, 52.0, 54.0, PULL].iter().map(|at| smooth(at - 0.07, *at, b) * smooth(at + 0.45, at + 0.1, b)).sum::<f32>() } else { 0.0 };
    let gasp = smooth(PULL, PULL + 0.2, b) * smooth(60.0, 59.7, b) * 0.35;
    Dragon {
        base: p(base[0], base[1] + drop),
        size,
        head: p(head[0] + bob[0], head[1] + bob[1] + drop),
        turn: 0.12 + 0.2 * chase * (1.0 - down) - 0.25 * smooth(PULL, PULL + 0.3, b) * (1.0 - down) + 0.3 * achoo * size.min(1.0).max(0.6) - 0.2 * roar * (1.0 - chase),
        open: lerp(roar, bite, hunt).max(gasp).max(0.6 * achoo.max(0.0)),
        wide: smooth(PULL, PULL + 0.15, b) * smooth(SNEEZE + 1.0, SNEEZE, b),
        look: if b < PULL { p(0.6, 0.5) } else { p(0.7, -0.1) },
    }
}
fn paint_dragon(a: &mut Art, d: &Dragon, t: f32) {
    let s = d.size;
    let skin = Mat::new("#7a5cc4").shade("#4c3490", "#281a58").lit("#b49cf0").rough(0.25);
    let pale = Mat::new("#f4c88c").shade("#c4826c", "#7a4458").lit("#fff0c4").rough(0.2);
    let gold = Mat::new("#f0a83c").shade("#b4602c", "#6a2c34").lit("#ffe08c").rough(0.1);
    let inside = Mat::new("#e8785c").shade("#a83c50", "#5c1c3c").rough(0.2);
    // everything is drawn as large as it is at size 1
    let b = |x: f32, y: f32| p(d.base[0] + x * s, d.base[1] + y * s);
    let round = |v: f32| v * s;
    let ow = (6.5 * s).clamp(2.2, 7.0);
    let flap = 0.5 + 0.5 * (t * if d.wide > 0.0 { 9.0 } else { 4.0 }).sin();
    a.soft(&oval(b(-20.0, 0.0), 260.0 * s, 26.0 * s), hex("#1c1838"), 0.35, 10.0 * s + 1.0);
    // tail, wing, body
    a.obj(&tube(&line(&[b(-120.0, -90.0), b(-250.0, -40.0), b(-340.0, -70.0), b(-390.0, -150.0 - 30.0 * flap)]), |u| lerp(110.0, 12.0, u) * s), &skin.round(round(34.0)), ow);
    a.obj(&cut(&[b(-390.0, -140.0 - 30.0 * flap), b(-440.0, -190.0 - 30.0 * flap), b(-380.0, -230.0 - 30.0 * flap), b(-340.0, -170.0 - 30.0 * flap)], 0.0, 1), &gold.round(round(16.0)), ow);
    let wing = |x: f32, k: f32| {
        let up = lerp(300.0, 420.0, flap) * k;
        vec![b(x, -240.0), b(x - 90.0, -260.0 - up), b(x - 90.0, -260.0 - up), b(x - 190.0, -210.0 - up * 0.62), b(x - 290.0, -240.0 - up * 0.52), b(x - 290.0, -240.0 - up * 0.52), b(x - 260.0, -200.0 - up * 0.2), b(x - 300.0, -170.0 - up * 0.06), b(x - 300.0, -170.0 - up * 0.06), b(x - 160.0, -150.0)]
    };
    a.obj(&blob(&wing(10.0, 0.85)), &inside.round(round(10.0)), ow);
    a.obj(&blob(&[b(-170.0, -60.0), b(-190.0, -190.0), b(-110.0, -300.0), b(30.0, -320.0), b(130.0, -240.0), b(150.0, -110.0), b(90.0, -14.0), b(-90.0, -10.0)]), &skin.round(round(90.0)), ow);
    a.clip(&blob(&[b(-170.0, -60.0), b(-190.0, -190.0), b(-110.0, -300.0), b(30.0, -320.0), b(130.0, -240.0), b(150.0, -110.0), b(90.0, -14.0), b(-90.0, -10.0)]), |a| {
        a.paint(&blob(&[b(60.0, -300.0), b(170.0, -260.0), b(190.0, -60.0), b(80.0, 10.0), b(20.0, -40.0), b(40.0, -180.0)]), &pale.round(round(40.0)));
    });
    a.obj(&blob(&wing(-50.0, 1.0)), &inside.round(round(14.0)), ow);
    for x in [-110.0, 50.0] {
        a.obj(&blob(&[b(x - 50.0, -70.0), b(x, -100.0), b(x + 50.0, -66.0), b(x + 78.0, -8.0), b(x + 70.0, 4.0), b(x - 40.0, 4.0)]), &skin.round(round(26.0)), ow);
        for i in 0..3 {
            let c = x + 14.0 + 28.0 * i as f32;
            a.obj(&cut(&[b(c - 11.0, -14.0), b(c + 11.0, -14.0), b(c + 9.0, 6.0)], 0.0, 1), &pale.round(round(6.0)), ow * 0.6);
        }
    }
    // the neck goes from the chest to the back of the head
    let (n, c) = d.turn.sin_cos();
    let h = |x: f32, y: f32| p(d.head[0] + (x * c - y * n) * s, d.head[1] + (x * n + y * c) * s);
    let (from, to) = (b(60.0, -250.0), h(-66.0, 6.0));
    let far = dist(from, to);
    let bow = (0.42 * far).min(420.0 * s.max(0.5));
    let (e, f) = (p(from[0] + 40.0 * s, from[1] - bow * 1.25), p(to[0] - 0.3 * (to[0] - from[0]) - 90.0 * s, to[1] - 40.0 * s - bow * 0.45));
    let spine = Shape { pts: (0..=30).map(|i| i as f32 / 30.0).map(|u| mix2(mix2(mix2(from, e, u), mix2(e, f, u), u), mix2(mix2(e, f, u), mix2(f, to, u), u), u)).collect(), closed: false };
    let thick = |u: f32| lerp(168.0, 104.0, smooth(0.0, 0.8, u)) * s;
    let side = |u: f32, k: f32| {
        let (q, r) = (spine.at((u - 0.01).max(0.0)), spine.at((u + 0.01).min(1.0)));
        let l = dist(q, r).max(1e-3);
        let m = spine.at(u);
        p(m[0] + (r[1] - q[1]) / l * k, m[1] - (r[0] - q[0]) / l * k)
    };
    for i in 0..7 {
        let u = 0.1 + 0.125 * i as f32;
        let (l, m, r) = (side(u - 0.035, thick(u) * 0.4), side(u - 0.02, thick(u) * 0.5 + 50.0 * s), side(u + 0.05, thick(u) * 0.4));
        a.obj(&cut(&[l, m, r], 0.0, 1), &gold.round(round(10.0)), ow * 0.8);
    }
    a.obj(&limb(&spine, thick, 1.0, 1.0), &skin.round(round(56.0)), ow);
    a.clip(&limb(&spine, thick, 1.0, 1.0), |a| {
        // where it bends sharply the two sides of the bend meet: what lies beyond is not drawn
        let deep = |u: f32, k: f32| lerp(0.1, 0.62, k) * thick(u);
        let ring = |u: f32, k: f32| side(u, -deep(u, k));
        let real = |u: f32, k: f32| {
            let q = ring(u, k);
            spine.pts.windows(2).map(|e| dist(q, close_to(q, e[0], e[1]))).fold(f32::MAX, f32::min) > deep(u, k) * 0.96
        };
        let mut belly: Vec<P> = (0..=40).map(|i| ring(i as f32 / 40.0, 0.0)).collect();
        belly.extend((0..=60).rev().map(|i| i as f32 / 60.0).filter(|u| real(*u, 1.0)).map(|u| ring(u, 1.0)));
        a.paint(&Shape { pts: belly, closed: true }, &pale.round(round(16.0)));
        for i in 1..16 {
            let u = i as f32 / 16.0;
            let end = (1..=16).map(|i| i as f32 / 16.0).take_while(|k| real(u, *k)).last().unwrap_or(0.0) * 0.96;
            if end > 0.3 {
                a.pen(&line(&[ring(u, 0.04), ring(u, end)]), 4.0 * s, hex("#b4705c"));
            }
        }
    });
    // horns, jaw, mouth, skull
    for (x, y) in [(-34.0, 8.0), (-64.0, 0.0)] {
        a.obj(&limb(&line(&[h(x, -62.0 + y), h(x - 46.0, -120.0 + y), h(x - 112.0, -146.0 + y)]), |u| lerp(38.0, 7.0, u) * s, 0.5, 1.0), &gold.round(round(12.0)), ow * 0.9);
    }
    let (jn, jc) = (0.62 * d.open).sin_cos();
    let j = |x: f32, y: f32| h(-52.0 + (x + 52.0) * jc - (y - 20.0) * jn, 20.0 + (x + 52.0) * jn + (y - 20.0) * jc);
    if d.open > 0.02 {
        a.obj(&blob(&[h(-50.0, 14.0), h(40.0, 24.0), h(142.0, 14.0), j(134.0, 30.0), j(40.0, 40.0), j(-46.0, 34.0)]), &Mat::new("#7a2438").round(4.0), ow * 0.5);
        a.obj(&blob(&[j(0.0, 34.0), j(60.0, 12.0), j(112.0, 22.0), j(110.0, 38.0), j(20.0, 44.0)]), &Mat::new("#f07a78").round(round(12.0)), 0.0);
        for x in [70.0, 112.0] {
            a.obj(&cut(&[j(x - 10.0, 34.0), j(x + 2.0, 8.0), j(x + 12.0, 34.0)], 0.0, 1), &Mat::new("#fff6e4").round(round(5.0)), ow * 0.5);
        }
    }
    a.obj(&blob(&[j(-74.0, 10.0), j(-20.0, 30.0), j(60.0, 32.0), j(134.0, 28.0), j(146.0, 44.0), j(110.0, 64.0), j(10.0, 72.0), j(-64.0, 58.0)]), &skin.round(round(24.0)), ow);
    for x in [60.0, 96.0, 130.0] {
        a.obj(&cut(&[h(x - 12.0, 18.0), h(x + 12.0, 18.0), h(x + 1.0, 46.0)], 0.0, 1), &Mat::new("#fff6e4").round(round(5.0)), ow * 0.5);
    }
    a.obj(&blob(&[h(-98.0, 0.0), h(-88.0, -56.0), h(-30.0, -92.0), h(28.0, -80.0), h(66.0, -44.0), h(120.0, -44.0), h(164.0, -18.0), h(160.0, 18.0), h(90.0, 26.0), h(0.0, 30.0), h(-70.0, 34.0)]), &skin.round(round(40.0)), ow);
    a.tone(&oval(h(136.0, -16.0), 9.0 * s, 6.0 * s), hex("#28184c"), 1.0);
    let e = h(14.0, -48.0);
    let r = lerp(24.0, 33.0, d.wide) * s;
    a.obj(&oval(e, r, r * 1.08), &Mat::new("#fff8dc").round(round(8.0)), ow * 0.7);
    let q = p(e[0] + d.look[0] * r * 0.42, e[1] + d.look[1] * r * 0.42);
    let k = lerp(0.52, 0.34, d.wide);
    a.tone(&oval(q, r * k, r * k * 1.15), hex("#28183c"), 1.0);
    a.tone(&oval(p(q[0] + r * 0.16, q[1] - r * 0.2), r * 0.15, r * 0.15), [1.0; 3], 1.0);
    // an angry brow, until it is no longer angry
    let up = lerp(0.0, -30.0, d.wide);
    a.obj(&limb(&line(&[h(-22.0, -84.0 + up), h(20.0, -76.0 + up * 0.8), h(50.0, lerp(-50.0, -66.0, d.wide) + up * 0.5)]), |_| 17.0 * s, 1.0, 1.0), &skin.round(round(8.0)), ow * 0.7);
}

// ---- the picture ----------------------------------------------------------------------------------------------------------------------

/// A moth that has lived in the sheath for years.
fn moth(a: &mut Art, b: f32) {
    let t = (b - DRAW) * BEAT;
    if !(0.0..2.6).contains(&t) {
        return;
    }
    let from = mouth_of(&heroes()[0], &act(DRAW));
    // dust first
    for i in 0..7 {
        let u = t / 0.7 - 0.05 * i as f32;
        if (0.0..1.0).contains(&u) {
            let w = -1.9 + 1.3 * hash(i, 1, 5);
            let far = 90.0 * u.sqrt() * (0.5 + hash(i, 2, 5));
            a.soft(&oval(p(from[0] + w.cos() * far, from[1] + w.sin() * far), 9.0 + 16.0 * u, 9.0 + 16.0 * u), hex("#e8dcc0"), 0.75 * (1.0 - u), 5.0);
        }
    }
    let at = p(from[0] + 150.0 * t * (1.0 - 0.13 * t) + 30.0 * (t * 5.0).sin(), from[1] - 215.0 * t - 22.0 * (t * 7.3).sin());
    let k = (smooth(0.0, 0.3, t) * 0.5).max(0.05);
    let flap = 0.35 + 0.65 * (t * 38.0).sin().abs();
    a.with(Aff::at(at, 0.3 * (t * 5.0).cos(), k, k), |a| {
        a.steady(270, |a| {
            for s in [-1.0, 1.0] {
                let v = |x: f32, y: f32| p(s * x * flap, y);
                a.obj(&blob(&[v(4.0, -8.0), v(40.0, -52.0), v(82.0, -40.0), v(70.0, -4.0), v(52.0, 34.0), v(16.0, 26.0)]), &Mat::new("#d8c4a0").round(14.0).rough(0.4), 5.0);
                a.tone(&oval(v(54.0, -22.0), 11.0 * flap, 11.0), hex("#8a5a4c"), 0.9);
                a.pen(&line(&[p(s * 4.0, -24.0), p(s * 14.0, -46.0), p(s * 28.0, -54.0)]), 4.0, hex("#5a4038"));
            }
            a.obj(&oval(p(0.0, 0.0), 11.0, 30.0), &Mat::new("#a88868").round(9.0).rough(0.5), 4.5);
        });
    });
}
fn world(i: usize, scale: f32) -> &'static World {
    static ALL: [OnceLock<World>; 7] = [const { OnceLock::new() }; 7];
    ALL[i].get_or_init(|| place("forest").season("summer").seed(5).look(look(LOOK[i].1)).build(W, H, scale))
}
/// What is in the frame, in look number `i`, or on a paper that is still white.
fn scene(b: f32, i: usize, white: bool, scale: f32) -> Art {
    let t = b * BEAT;
    let mut a = Art::styled(look(LOOK[i % 7].1), W as usize, H as usize, scale);
    a.time = t;
    a.around = LOOP;
    // closer when the joke is in his face
    let near = smooth(9.7, 10.3, b) * smooth(15.4, 14.7, b);
    let along = smooth(15.5, 16.6, b) * smooth(36.6, 35.8, b);
    let mid = p(W / 2.0, H / 2.0);
    a.camera(mix2(mix2(mid, p(STAGE[0] + 60.0, 500.0), near), p(STAGE[0] + 170.0, 512.0), along), 1.0 + 0.55 * near + 0.34 * along);
    let inside = b < LEAP;
    let mut him = |a: &mut Art| {
        if !inside {
            return;
        }
        let ground = a.style.ground;
        if matches!(a.style.print, Print::Chalk | Print::Hatch) && !white {
            a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |q| (ground, 0.75 * smooth(520.0, 150.0, dist(q, p(STAGE[0], 480.0)))));
        }
        if a.style.shade == Shade::Neon {
            a.fill(&board(0.0, 0.0, W, H, 0.0, 1), |q| (ground, 0.7 * smooth(420.0, 120.0, dist(q, p(STAGE[0], 480.0)))));
            a.glow(p(STAGE[0], 470.0), 430.0, [0.25, 0.75, 1.0], 0.75);
        }
        let now = hero(b);
        let since = HERO.iter().rev().find(|h| h.0 <= b).unwrap().0;
        paint_hero(a, now, t, &|t| act(t / BEAT), &|_| {});
        let u = (b - since) * BEAT;
        if since > 0.0 && u < 0.3 {
            // a cloud in which one goes and another comes
            let k = u / 0.3;
            let puffs: Vec<Shape> = (0..11)
                .map(|i| {
                    let w = i as f32 / 11.0 * 2.0 * PI + 0.4;
                    let far = 70.0 + 150.0 * k.sqrt() + 30.0 * hash(i, 7, now as i32);
                    let r = (74.0 + 40.0 * hash(i, 8, now as i32)) * (1.0 - 0.75 * k * k);
                    oval(p(STAGE[0] + w.cos() * far * 0.66, STAGE[1] - 190.0 + w.sin() * far), r, r)
                })
                .chain((k < 0.35).then(|| oval(p(STAGE[0], STAGE[1] - 190.0), 130.0, 210.0)))
                .collect();
            let white = Mat::new("#fff8ea").shade("#d8cbd0", "#a898b0").round(34.0);
            a.fade(smooth(1.0, 0.6, k), |a| a.form(&puffs.iter().collect::<Vec<_>>(), &white, None));
        }
        moth(a, b);
    };
    if white {
        a.ambient = [0.55, 0.53, 0.58];
        a.lamps = vec![Lamp { at: [-900.0, -1500.0, 2600.0], color: [1.0, 0.95, 0.86], power: 0.62, reach: 9000.0 }];
        a.fill(&board(-400.0, -400.0, W + 800.0, H + 800.0, 0.0, 1), |q| (mixc(hex("#fffcf4"), hex("#f4ecdc"), smooth(500.0, 900.0, q[1])), 1.0));
        if inside {
            let high = clamp01((LAND - b) * BEAT / 0.4);
            a.soft(&oval(STAGE, 120.0 * (1.0 - 0.5 * high), 15.0), hex("#3a3048"), 0.45 * (1.0 - high), 9.0);
            him(&mut a);
        }
    } else {
        let eye = eye(b);
        let at = [march(b), 0.0, 0.0];
        let mut beast = |a: &mut Art| paint_dragon(a, &dragon(b), t);
        let mut who: Vec<(V, &mut dyn FnMut(&mut Art))> = vec![];
        if (RISE..LEAP).contains(&b) {
            who.push(([at[0] - 700.0, 0.5, -340.0], &mut beast));
        }
        if inside {
            who.push((at, &mut him));
        }
        world(i % 7, scale).show(&mut a, &eye, &mut who);
    }
    a.camera(mid, 1.0);
    if a.style.print != Print::None || a.style.shade != Shade::Paint {
        a.finish(0.4, 0.04, 0.0, (t * 12.0) as i32);
    }
    a
}
/// Lay `new` over `old` as far as a wide brush has come: `u` 0 to 1.
fn brushed(old: &mut Art, new: &Art, u: f32, rows: f32, scale: f32) {
    let high = (F[3] - F[1]) / rows;
    for y in 0..old.h {
        let q = (y as f32 / scale - F[1]).clamp(0.0, F[3] - F[1] - 1.0);
        let row = (q / high).floor();
        let v = u * rows - row;
        let to = if row as i32 % 2 == 0 { v } else { 1.0 - v };
        let hair = 130.0 * (noise(q / 7.0, row, 41) - 0.5) + 60.0 * (noise(q / 2.6, row, 43) - 0.5);
        for x in 0..old.w {
            let s = x as f32 / scale;
            let edge = lerp(F[0] - 160.0, F[2] + 160.0, to) + hair;
            let k = if v <= 0.0 { 0.0 } else if v >= 1.0 { 1.0 } else if row as i32 % 2 == 0 { smooth(edge + 5.0, edge - 5.0, s) } else { smooth(edge - 5.0, edge + 5.0, s) };
            let i = y * old.w + x;
            old.px[i] = mixc(old.px[i], new.px[i], k);
        }
    }
}
fn picture(b: f32, scale: f32) -> Art {
    if b < WOODS {
        return scene(b, 0, true, scale);
    }
    let i = LOOK.iter().rposition(|l| l.0 <= b).unwrap();
    let u = (b - WOODS) / 1.5;
    if u < 1.0 {
        let mut a = scene(b, 0, true, scale);
        brushed(&mut a, &scene(b, 0, false, scale), u, 4.0, scale);
        return a;
    }
    let u = (b - LOOK[i].0) / 0.42;
    if i > 0 && u < 1.0 {
        let mut a = scene(b, i - 1, false, scale);
        brushed(&mut a, &scene(b, i, false, scale), u, 1.0, scale);
        return a;
    }
    let u = (b - WIPE) / 0.9;
    if u >= 1.0 {
        return scene(b, 0, true, scale);
    }
    let mut a = scene(b, i, false, scale);
    if u > 0.0 {
        brushed(&mut a, &scene(b, 0, true, scale), u, 4.0, scale);
    }
    a
}
/// What shakes the paper: a landing, a step, a letter that makes a dragon grow, a bite.
fn quake(b: f32) -> P {
    let hits = [(LAND, 13.0), (RISE + 0.2, 7.0), (41.2, 8.0), (42.0, 9.0), (GROWS[0], 8.0), (GROWS[1], 10.0), (GROWS[2], 12.0), (GROWS[3], 16.0), (RUN, 7.0), (50.0, 9.0), (52.0, 9.0), (54.0, 9.0), (PULL, 9.0), (CHOP, 12.0)];
    let k: f32 = hits.iter().map(|(at, k)| if b < *at { 0.0 } else { k * (-(b - at) * BEAT * 9.0).exp() }).sum();
    let roar = 7.0 * smooth(45.7, 46.0, b) * smooth(47.0, 46.7, b);
    let t = b * BEAT;
    p((t * 71.0).sin() * (k + roar), (t * 83.0 + 1.0).sin() * (k + roar))
}

fn film(t: f32, scale: f32) -> Art {
    let b = BEGIN + t / BEAT;
    let t = b * BEAT;
    let mut a = Art::new(W as usize, H as usize, scale);
    a.time = t;
    a.around = LOOP;
    a.ambient = [0.55, 0.53, 0.58];
    a.lamps = vec![Lamp { at: [-900.0, -1500.0, 2600.0], color: [1.0, 0.95, 0.86], power: 0.62, reach: 9000.0 }];
    let frame = board(F[0], F[1], F[2] - F[0], F[3] - F[1], 3.0, 7);
    static DESK: OnceLock<Art> = OnceLock::new();
    let desk = DESK.get_or_init(|| {
        let mut s = Art::new(W as usize + 80, H as usize + 80, scale);
        s.fill(&board(0.0, 0.0, W + 80.0, H + 80.0, 0.0, 1), |q| (mixc(hex("#f3e4c6"), hex("#ead3ae"), fbm(q[0] / 420.0, q[1] / 300.0, 3)), 1.0));
        s.soft(&frame.mv(50.0, 56.0), hex("#6a4a40"), 0.45, 14.0);
        s
    });
    let d = quake(b);
    a.camera(p(W / 2.0 + d[0], H / 2.0 + d[1]), 1.0);
    a.lay_at(desk, |q| p(q[0] + 40.0, q[1] + 40.0));
    let inside = picture(b, scale);
    a.clip(&frame, |a| a.lay_at(&inside, |q| q));
    a.contour(&frame, &Mat::of(ink()), 9.0);
    write_line(&mut a, b);
    // the sign blinks while nobody types
    let typed = words().lines.iter().any(|l| (l.0..l.0 + 0.8).contains(&b));
    let held = b > PULL - 0.25 && b < BACK + 0.02;
    let on = typed || held || (54.0..BACK + 1.0).contains(&b) || b.rem_euclid(2.0) < 1.2;
    if !held && on {
        beam(&mut a, end_of(b), 0.0, 92.0, 0.0);
    }
    if b >= LEAP {
        // both have left the frame, and with it the light of the wood
        let (desk, u) = ((a.ambient, a.lamps[0]), smooth(LEAP, LEAP + 1.6, b));
        world(0, scale).light(&mut a, &eye(b));
        let l = a.lamps[0];
        a.ambient = mixc(a.ambient, desk.0, u);
        a.lamps[0] = Lamp { at: std::array::from_fn(|i| lerp(l.at[i], desk.1.at[i], u)), color: mixc(l.color, desk.1.color, u), power: lerp(l.power, desk.1.power, u), reach: lerp(l.reach, desk.1.reach, u) };
        a.clip(&board(F[0] + 4.0, -200.0, 3000.0, 2000.0, 0.0, 1), |a| paint_dragon(a, &dragon(b), t));
        let pet = dragon(b);
        let u = (b - SNEEZE) * BEAT;
        if (0.0..0.6).contains(&u) {
            let q = p(pet.head[0] + 26.0 + 150.0 * u, pet.head[1] + 12.0 - 40.0 * u);
            a.glow(q, 90.0, [1.0, 0.6, 0.2], 0.9 * smooth(0.5, 0.0, u));
            for (k, c) in [(1.0, "#ff7a30"), (0.6, "#ffd04c")] {
                let r = 21.0 * k * smooth(0.0, 0.08, u) * smooth(0.6, 0.15, u);
                a.obj(&blob(&[p(q[0] - 2.0 * r, q[1]), p(q[0] - r * 0.2, q[1] - r), p(q[0] + r, q[1] - r * 0.4), p(q[0] + r * 1.1, q[1] + r * 0.4), p(q[0] - r * 0.1, q[1] + r)]), &Mat::new(c).round(8.0).glow(0.6), if k == 1.0 { 3.0 } else { 0.0 });
            }
        }
        let own = sword(b);
        paint_hero(&mut a, 0, t, &|t| act(t / BEAT), &|a| {
            if held {
                beam(a, own.0, own.1, own.2, smooth(PULL - 0.2, PULL, b) * smooth(57.5, 56.5, b));
            }
        });
        let u = (b - PULL) * BEAT;
        if (0.0..0.35).contains(&u) {
            let q = p(own.0[0], own.0[1] - 90.0);
            for i in 0..12 {
                let w = i as f32 / 12.0 * 2.0 * PI;
                let (r0, r1) = (90.0 + 420.0 * u, 120.0 + 620.0 * u);
                a.pen(&line(&[p(q[0] + w.cos() * r0, q[1] + w.sin() * r0), p(q[0] + w.cos() * r1, q[1] + w.sin() * r1)]), 9.0 * (1.0 - u / 0.35), hot());
            }
        }
    }
    a.finish(0.35, 0.035, 0.22, (t * 12.0) as i32);
    a
}

fn main() {
    let h = heroes();
    cast(&[("knight", h[0], BIG), ("fox", h[1], BIG), ("robot", h[2], BIG), ("penguin", h[3], BIG), ("grandma", h[4], BIG)]);
    Film { width: W as usize, height: H as usize, fps: 60, seconds: LOOP, look: look("painted") }.run(film, || Some(sound()));
}
fn sound() -> Sound {
    let at = |b: f32| (b - BEGIN) * BEAT;
    let long = |b: f32| b * BEAT;
    let mut s = Sound::around(LOOP);
    // the joke with the empty sheath has no music, and neither has the end
    s.band(Feel::Chase, at(4.0), TEMPO, "Dm C -:4 Dm Bb F Gm C Dm Bb:2 A7:2 A7:3 -:1 Dm+C Bb+A7 D G+A7 D:1", 0.8);
    s.tune(Voice::Flute, at(5.0), TEMPO, "D5:.5 F5:.5 A5:1 G5:.5 F5:.5 | E5:1 C5:.5 E5:.5 G5:1 F5:.5 E5:.5", 0.75);
    // one tune, and with every look another instrument
    let bits = ["D5:.5 F5:.5 A5:.5 F5:.5", "G5:.5 F5:.5 E5:.5 C5:.5", "D5:.5 F5:.5 Bb5:.5 F5:.5", "A5:.5 G5:.5 F5:.5 D5:.5", "C5:.5 F5:.5 A5:.5 C6:.5", "A5:.5 G5:.5 F5:1"];
    for (i, (v, bit)) in [Voice::Pizz, Voice::Guitar, Voice::Rhodes, Voice::MusicBox, Voice::Clarinet, Voice::Strings].into_iter().zip(bits).enumerate() {
        s.tune(v, at(16.0 + 2.0 * i as f32), TEMPO, bit, 0.95);
    }
    s.tune(Voice::Flute, at(28.0), TEMPO, "D5:.5 G5:.5 Bb5:1 | A5:.5 G5:.5 D5:1 | E5:.5 G5:.5 C6:1 | Bb5:.5 G5:.5 E5:1", 0.75);
    s.tune(Voice::Clarinet, at(36.5), TEMPO, "D4:.5 -:.5 D4:.5 -:.5 F4:.5 E4:.5 D4:1", 0.8);
    s.swell(at(40.2), long(3.6), "D3 A3 F4", 0.6);
    // the letters are keys
    for (i, n) in ["D5", "F5", "G5", "A5", "C6", "D6", "C6", "A5", "G5", "A5", "C6", "D6", "F6", "D6"].iter().enumerate() {
        s.play(Voice::MusicBox, at(RUN + 0.45 * i as f32), n, 0.5, 0.8, -0.2 + 0.05 * i as f32);
    }
    s.tune(Voice::Flute, at(PULL), TEMPO, "D6:1 -:.9 A5:.5 F#5:.5 D5:.5 A4:.6", 0.8);
    s.tune(Voice::MusicBox, at(63.0), TEMPO, "A4:.5 D5:.5 F#5:.5 A5:2.5", 0.7);
    // typing
    let mut seen = std::collections::BTreeSet::new();
    for k in words().lines.iter().flat_map(|l| &l.1).filter(|k| k.born > BEGIN && k.sign != ' ') {
        if seen.insert(k.id) {
            let t = at(k.born);
            s.knock(t, 1500.0 + 500.0 * hash(k.id as i32, 1, 1), 0.13);
        }
    }
    for i in 0..9 {
        s.knock(at(67.3 + 0.05 * i as f32), 900.0, 0.07);
    }
    // what falls, tears, grows
    s.drop(at(LAND) - 0.3, 900.0, 260.0, 0.3, 0.25);
    s.drop(at(LAND), 180.0, 70.0, 0.22, 0.65);
    s.knock(at(LAND) + 0.02, 620.0, 0.35);
    for i in 0..4 {
        let side = if i % 2 == 0 { [-0.6, 0.6] } else { [0.6, -0.6] };
        s.whoosh(at(WOODS + 0.375 * i as f32), long(0.375), 500.0, 1500.0, 0.42, side);
        s.whoosh(at(WIPE + 0.225 * i as f32), long(0.22), 1500.0, 500.0, 0.3, side);
    }
    s.whoosh(at(DRAW) - 0.12, 0.26, 1800.0, 5200.0, 0.4, [0.1, -0.2]);
    for i in 0..22 {
        s.rustle(at(DRAW) + 0.1 + 0.082 * i as f32, 0.05, 0.13 * (1.0 - i as f32 / 26.0), 0.1);
    }
    for l in &LOOK[1..] {
        s.whoosh(at(l.0), long(0.42), 900.0, 2600.0, 0.3, [-0.6, 0.6]);
    }
    for h in &HERO[1..] {
        s.drop(at(h.0), 300.0, 700.0, 0.1, 0.5);
    }
    for i in 0..4 {
        s.drop(at(37.35 + 0.33 * i as f32), 240.0, 180.0, 0.08, 0.3);
    }
    for b in [RISE + 0.2, 41.2, 42.0] {
        s.drop(at(b), 110.0, 45.0, 0.35, 0.65);
    }
    for (i, b) in GROWS.iter().enumerate() {
        s.drop(at(*b), 90.0 + 40.0 * i as f32, 190.0 + 80.0 * i as f32, 0.2, 0.5);
        s.drop(at(*b), 120.0, 50.0, 0.3, 0.5);
    }
    let mut low = 0.0;
    s.make(at(45.8), long(1.2), -0.3, 0.4, move |t, i| {
        let k = smooth(0.0, 0.12, t) * smooth(long(1.2), long(0.7), t);
        low += ((hash(i as i32, 3, 9) - 0.5) - low) * 0.11;
        let throat = (2.0 * PI * (74.0 * t - 9.0 * t * t)).sin() + 0.6 * (2.0 * PI * (111.0 * t - 13.0 * t * t)).sin();
        0.62 * k * (low * 2.6 + 0.3 * throat * (0.6 + 0.4 * (2.0 * PI * 27.0 * t).sin()))
    });
    s.whoosh(at(LEAP), long(0.9), 400.0, 1400.0, 0.4, [-0.2, 0.0]);
    for b in [50.0, 52.0, 54.0, PULL] {
        s.slap(at(b), 0.7, 0.0);
        s.knock(at(b), 420.0, 0.5);
    }
    s.drop(at(55.35), 160.0, 420.0, long(0.55), 0.35);
    s.drop(at(PULL), 420.0, 1300.0, 0.12, 0.7);
    s.whoosh(at(CHOP) - 0.1, 0.24, 800.0, 3800.0, 0.6, [-0.1, 0.5]);
    s.slap(at(CHOP), 0.8, 0.3);
    for i in 0..4 {
        s.knock(at(CHOP) + 0.03 + 0.05 * i as f32, 700.0 + 190.0 * i as f32, 0.3);
        s.drop(at(SHRINKS[i]), 520.0 + 260.0 * i as f32, 300.0 + 200.0 * i as f32, 0.14, 0.6);
    }
    s.drop(at(SHRINKS[3] + 0.35), 900.0, 600.0, 0.08, 0.35);
    s.drop(at(SNEEZE) - 0.3, 1400.0, 2100.0, 0.2, 0.2);
    s.hiss(at(SNEEZE), 0.16, 0.8, 0.35, 5);
    s.drop(at(gone(WRITER)) + 0.05, 900.0, 160.0, 0.45, 0.4);
    s.drop(at(gone(PET)) + 0.05, 1700.0, 500.0, 0.4, 0.2);
    s
}
