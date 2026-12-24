//! Nothing may jerk or pop while a hero moves slowly: every hero is turned, bent and led through all he can do, frame by frame.
//! A part of the picture that changes at once while everything around it is calm is a mistake in the engine: something appears, vanishes or
//! goes from behind to the front without a way between. `STEADY=folder cargo test --release --test steady` films
//! all heroes and not only every third, and saves the worst places as pictures. Do that after every change of a head, an arm or a body.
use dedraw::*;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const FPS: f32 = 60.0;

/// Films `seconds` of the hero and lists where it is not smooth.
fn film(name: &str, w: usize, h: usize, seconds: f32, draw: impl Fn(&mut Art, f32) + Sync) -> Vec<Jerk> {
    let n = (seconds * FPS) as usize;
    let one = |i: usize| {
        let mut a = Art::new(w, h, 1.0);
        a.ambient = [0.55; 3];
        a.lamps = vec![Lamp { at: [w as f32 * 0.2, -40.0, 260.0], color: [1.0, 0.95, 0.88], power: 0.8, reach: 700.0 }];
        a.fill(&board(0.0, 0.0, w as f32, h as f32, 0.0, 1), |_| ([0.62, 0.74, 0.8], 1.0));
        draw(&mut a, i as f32 / FPS);
        a
    };
    let mut watch = Watch::new(w, h);
    // the frames are drawn at the same time and looked at in their order
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    for from in (0..n).step_by(cores * 3) {
        let part: Vec<Mutex<Option<Art>>> = (from..n.min(from + cores * 3)).map(|_| Mutex::new(None)).collect();
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..cores {
                s.spawn(|| {
                    let mut i = next.fetch_add(1, Ordering::Relaxed);
                    while let Some(place) = part.get(i) {
                        *place.lock().unwrap() = Some(one(from + i));
                        i = next.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
        });
        part.into_iter().for_each(|a| watch.see(&a.into_inner().unwrap().unwrap().px));
    }
    let mut bad = watch.pops(FPS);
    bad.retain(|j| j.much > 4.5);
    bad.sort_by(|a, b| b.much.total_cmp(&a.much));
    if let Ok(dir) = std::env::var("STEADY") {
        std::fs::create_dir_all(&dir).unwrap();
        for (k, j) in bad.iter().take(3).enumerate() {
            let i = (j.from * FPS).round() as usize;
            let (l, r) = (one(i - 1), one(i));
            let mut a = Art::new(w * 3, h, 1.0);
            for y in 0..h {
                for x in 0..w {
                    let (p, q) = (l.px[y * w + x], r.px[y * w + x]);
                    a.px[y * w * 3 + x] = p;
                    a.px[y * w * 3 + w + x] = q;
                    a.px[y * w * 3 + 2 * w + x] = std::array::from_fn(|z| ((p[z] - q[z]).abs() * 3.0).min(1.0));
                }
            }
            save(&a, &format!("{dir}/{name}-{k}.png"));
        }
    }
    bad
}

/// Films them and says what is wrong. Every third one, or all of them when `STEADY` is set: that takes some minutes. `ONLY=player,cat` films
/// those heroes alone, while one works on them.
fn all_calm<T: Sync>(all: &[T], film: impl Fn(&T) -> (String, Vec<Jerk>) + Sync) {
    let few = if std::env::var("STEADY").is_ok() || std::env::var("ONLY").is_ok() { 1 } else { 3 };
    let mut text = vec![];
    for it in all.iter().step_by(few) {
        let (name, bad) = film(it);
        for j in bad {
            text.push(format!("{name}: at {:.2} s, {:.2} {:.2} of the picture, {}, {:.0}\n", j.from, j.at[0], j.at[1], j.what, j.much));
        }
    }
    assert!(text.is_empty(), "something pops:\n{}", text.concat());
}

fn wanted(mut all: Vec<(&'static str, Person)>) -> Vec<(&'static str, Person)> {
    if let Ok(only) = std::env::var("ONLY") {
        all.retain(|w| only.split(',').any(|n| n == w.0));
    }
    all
}
fn heads() -> Vec<(&'static str, Person)> {
    let cloth = Mat::new("#4a6aa0");
    let base = Person { wear: Wear::Tee, ..Person::new() };
    wanted(vec![
        ("bob", base),
        ("short", Person { style: Hair::Short, gaze: Gaze::Dots, glasses: true, ..base }),
        ("long", Person { style: Hair::Long, gaze: Gaze::Slim, age: 0.7, freckles: true, ..base }),
        ("curly", Person { style: Hair::Curly, shades: Some(cloth), ..base }),
        ("tail", Person { style: Hair::Tail, lips: Some(hex("#c04858")), ..base }),
        ("player", Person { style: Hair::Curly, headset: Some(cloth), stubble: 1.0, ..base }),
        ("pilot", Person { style: Hair::Bald, headset: Some(cloth), hat: Some((Hat::Beanie, cloth)), stubble: 0.5, ..base }),
        ("cat on air", Person { headset: Some(cloth), ..Person::beast(Beast::cat(), "#8a8078") }),
        ("bald", Person { style: Hair::Bald, beard: true, nose: 1.6, ..base }),
        ("cat", Person::beast(Beast { stripes: Some(hex("#3a2a2a")), ..Beast::cat() }, "#8a8078")),
        ("shades", Person { shades: Some(Mat::new("#e07020")), ..Person::beast(Beast::cat(), "#8a8078") }),
        ("dog", Person { glasses: true, ..Person::beast(Beast::dog(), "#b88850") }),
        ("fox", Person::beast(Beast::fox(), "#d8703c")),
        ("rabbit", Person::beast(Beast::rabbit(), "#c8c0b8")),
        ("mouse", Person::beast(Beast::mouse(), "#a8a0a8")),
        ("lion", Person::beast(Beast::lion(), "#e8aa4c")),
        ("hedgehog", Person::beast(Beast::hedgehog(), "#e8bc8c")),
        ("owl", Person::beast(Beast::owl(), "#a07850")),
        ("duck", Person::beast(Beast::duck(), "#f4e8c8")),
        ("robot", Person::robot("#a8b4c4", "#6af0e0")),
    ])
}
/// A head as large as the picture, on a body that stands still.
fn portrait(name: &str, who: &Person, seconds: f32, act: impl Fn(&mut Pose, f32) + Sync) -> (String, Vec<Jerk>) {
    let q = Pose::stand(p(150.0, 0.0), 0.95 / who.head.max(1.0), 0.0);
    let f = who.face_at(&q);
    let at = p(150.0, 165.0 - f[1]);
    let bad = film(name, 300, 300, seconds, |a, t| {
        who.draw(a, t, |z| {
            let mut q = Pose { at: p(at[0], q.at[1] + at[1]), ..q };
            act(&mut q, z);
            q
        })
    });
    (name.to_string(), bad)
}

#[test]
fn a_head_goes_round() {
    all_calm(&heads(), |(name, who)| portrait(&format!("round-{name}"), who, 3.0, |q, t| q.head[0] = lerp(-PI, PI, t / 3.0)));
}
#[test]
fn a_head_nods_and_tilts() {
    all_calm(&heads(), |(name, who)| {
        portrait(&format!("nod-{name}"), who, 2.4, |q, t| q.head = [1.3 * (t * 1.4).sin(), 0.42 * (t * 4.0).sin(), 0.3 * (t * 2.3).cos()])
    });
}
#[test]
fn a_face_goes_through_all_moods() {
    let moods = [Face::CALM, Face::JOY, Face::LAUGH, Face::WOW, Face::SAD, Face::SHOCK, Face { eyes: 0.0, ..Face::CALM }, Face::CALM];
    all_calm(&heads(), |(name, who)| {
        portrait(&format!("mood-{name}"), who, 3.5, |q, t| {
            let k = (t * 2.0).clamp(0.0, 6.999);
            q.face = moods[k as usize].to(&moods[k as usize + 1], smooth(0.0, 1.0, k.fract())).look((t * 5.0).sin(), (t * 3.0).cos() * 0.6);
            q.head[0] = 0.9 * (t * 1.9).sin();
        })
    });
}

/// Two eyes from the front, one in profile, none from behind: how many places in the picture have the colour of the iris.
#[test]
fn nobody_has_an_eye_too_many() {
    let eyes = |who: &Person, yaw: f32| {
        let q = Pose::stand(p(150.0, 0.0), 0.95, 0.0);
        let f = who.face_at(&q);
        let mut a = Art::new(300, 300, 1.0);
        a.ambient = [1.0; 3];
        who.draw(&mut a, 0.0, |_| Pose { at: p(150.0, q.at[1] + 165.0 - f[1]), head: [yaw, 0.0, 0.0], ..q });
        let seen = |x: usize| (0..300).any(|y| matches!(a.px[y * 300 + x], [r, g, b] if r - g > 0.25 && b - g > 0.25));
        let mut last = None;
        let mut n = 0;
        for x in (0..300).filter(|x| seen(*x)) {
            n += last.is_none_or(|l| x > l + 3) as i32;
            last = Some(x);
        }
        n
    };
    let odd = |who: Person| Person { iris: [1.0, 0.0, 1.0], ..who };
    for who in [
        odd(Person { style: Hair::Bald, ..Person::new() }),
        odd(Person::beast(Beast::cat(), "#8a8078")),
        odd(Person::beast(Beast::bear(), "#7a4c34")),
    ] {
        for side in [-1.0, 1.0] {
            for (from, to, most) in [(0.0, 0.6, 2), (1.3, 1.9, 1), (2.3, 3.1, 0)] {
                for i in 0..5 {
                    let yaw = side * lerp(from, to, i as f32 / 4.0);
                    let n = eyes(&who, yaw);
                    assert!(n <= most && (most == 0 || n > 0 || yaw.abs() > 1.4), "turned {yaw:.2}: {n} eyes instead of {most}");
                }
            }
        }
    }
}

/// A body drawn from the ground up on the bones: a stem for a trunk, leaves for arms, a bud for a head.
fn sprout(a: &mut Art, b: &Body) {
    let green = b.who.skin.round(24.0);
    let limb = |a: &mut Art, v: [P; 3], wide: f32| a.obj(&tube(&line(&v), |u| lerp(wide, wide * 0.6, u)), &green, 6.0);
    limb(a, b.leg[1 - b.near], 50.0);
    for i in [1 - b.near, b.near] {
        if b.behind[i] {
            limb(a, b.arm[i], 40.0);
            b.hand(a, i);
        }
    }
    a.obj(&tube(&line(&[p(0.0, 20.0), b.trunk.go(p(0.0, -150.0)), b.neck, b.head.go(p(0.0, 0.0))]), |u| lerp(150.0, 90.0, u)), &green, 6.0);
    limb(a, b.leg[b.near], 50.0);
    a.with(b.head, |a| {
        let end = p(20.0 + b.trail[0], -210.0 + b.trail[1]);
        a.obj(&tube(&line(&[p(0.0, -80.0), p(4.0, -150.0), end]), |u| lerp(30.0, 12.0, u)), &green, 6.0);
        a.obj(&oval(p(0.0, 0.0), 104.0, 100.0), &green.round(50.0), 6.0);
    });
    b.face(a);
    for i in [1 - b.near, b.near] {
        if !b.behind[i] {
            limb(a, b.arm[i], 40.0);
            b.hand(a, i);
        }
    }
}
fn bodies() -> Vec<(&'static str, Person)> {
    fn cup(a: &mut Art, _: f32) {
        a.obj(&card(-100.0, -400.0, 200.0, 400.0, 30.0), &Mat::new("#e8604a"), 5.0);
    }
    let (red, blue, grey) = (Mat::new("#d8483c"), Mat::new("#4a6aa0"), Mat::new("#8a90a0"));
    let base = Person::new();
    wanted(vec![
        ("sweater", Person { scarf: Some(red), bag: Some(blue), ..base }),
        ("coat", Person { wear: Wear::Coat, style: Hair::Short, hat: Some((Hat::Brim, blue)), scarf: Some(red), ..base }),
        ("hoodie", Person { wear: Wear::Hoodie, style: Hair::Tail, bag: Some(red), hat: Some((Hat::Cap, blue)), ..base }),
        ("tee", Person { wear: Wear::Tee, low: Low::Shorts, style: Hair::Curly, hat: Some((Hat::Cone, red)), ..base }),
        ("dress", Person { wear: Wear::Dress, style: Hair::Long, hat: Some((Hat::Floppy, blue)), ..base }),
        ("robe", Person { wear: Wear::Robe, style: Hair::Bald, beard: true, hat: Some((Hat::Crown, red)), trunk: 0.8, ..base }),
        ("skirt", Person { low: Low::Skirt, hose: Some(grey), hat: Some((Hat::Beanie, red)), ..base }),
        ("shell", Person { wear: Wear::Shell, hat: Some((Hat::Helm, grey)), ..base }),
        ("jacket", Person { wear: Wear::Jacket, low: Low::Cargo, bag: Some(grey), hat: Some((Hat::Toque, red)), ..base }),
        ("cat", Person { wear: Wear::Jacket, low: Low::Cargo, bag: Some(blue), ..Person::beast(Beast::cat(), "#8a8078") }),
        ("fox", Person { wear: Wear::Sweater, scarf: Some(red), ..Person::beast(Beast::fox(), "#d8703c") }),
        ("lion", Person { wear: Wear::Tee, ..Person::beast(Beast::lion(), "#e8aa4c") }),
        ("strong", Person { wear: Wear::Tank, low: Low::Shorts, muscle: 1.0, style: Hair::Short, ..base }),
        ("athlete", Person { wear: Wear::Tank, low: Low::Shorts, muscle: 0.5, ..Person::beast(Beast::cat(), "#6f86ab") }),
        ("hamster", Person { wear: Wear::Tee, low: Low::Shorts, arm: 1.8, trunk: 0.65, ..Person::beast(Beast::mouse(), "#e0a860") }),
        ("robot", Person::robot("#a8b4c4", "#6af0e0")),
        ("cup", Person::thing(Thing { paint: cup, face: [0.0, -250.0, 1.0], flat: false, arms: p(100.0, -180.0) })),
        ("own", Person { skin: Mat::new("#8cc0a0"), ..Person::own(sprout) }),
    ])
}
/// All of a hero, who stands on the ground, and his joints.
fn figure(name: &str, who: &Person, seconds: f32, act: impl Fn(f32) -> Pose + Sync) -> (String, Vec<Jerk>) {
    let mut bad = film(name, 260, 300, seconds, |a, t| who.draw(a, t, &act));
    let joints: Vec<Vec<Joints>> = (0..(seconds * FPS) as usize).map(|i| vec![who.joints(&act(i as f32 / FPS))]).collect();
    bad.extend(jerks(&joints, FPS).into_iter().filter(|j| j.much > 2.0));
    (name.to_string(), bad)
}
const GROUND: P = [130.0, 285.0];

#[test]
fn a_body_goes_round() {
    all_calm(&bodies(), |(name, who)| {
        figure(&format!("turn-{name}"), who, 3.0, |t| {
            let mut q = Pose::stand(GROUND, 0.24, lerp(-PI, PI, t / 3.0));
            q.arms[0][2] = 0.9;
            q
        })
    });
}
#[test]
fn walking_and_turning_is_smooth() {
    all_calm(&bodies(), |(name, who)| figure(&format!("walk-{name}"), who, 2.4, |t| Pose::walk(GROUND, 0.24, 1.7 * (t * 1.6).sin(), 330.0 * t)));
}
fn on_four_legs() -> Vec<(&'static str, Person)> {
    wanted(vec![
        ("dog on four", Person { scarf: Some(Mat::new("#d8402c")), ..Person::beast(Beast::dog(), "#b88850") }),
        ("cat on four", Person::beast(Beast { stripes: Some(hex("#5a4038")), ..Beast::cat() }, "#c89058")),
        ("fox on four", Person::beast(Beast::fox(), "#d8703c")),
        ("bear on four", Person { build: 1.4, head: 1.1, ..Person::beast(Beast::bear(), "#7a4c34") }),
        ("dachshund", Person { tall: 0.45, trunk: 1.5, build: 0.75, ..Person::beast(Beast::dog(), "#7a4a30") }),
    ])
}
fn pet(name: String, who: &Person, seconds: f32, act: impl Fn(f32) -> Paws + Sync) -> (String, Vec<Jerk>) {
    let bad = film(&name, 260, 200, seconds, |a, t| who.draw_four(a, t, &act));
    (name, bad)
}
#[test]
fn an_animal_on_four_legs_goes_round() {
    all_calm(&on_four_legs(), |(name, who)| pet(format!("{name} round"), who, 6.0, |t| Paws::stand(p(130.0, 170.0), 0.25, lerp(-PI, PI, t / 6.0)).alive(t, 1.0)));
}
#[test]
fn an_animal_on_four_legs_walks_and_sits_down() {
    // it comes to a stop, sits down, looks round, lies down, gets up and trots off the other way
    all_calm(&on_four_legs(), |(name, who)| {
        pet(format!("{name} pet"), who, 9.0, |t| {
            let (size, at) = (0.3, p(130.0, 180.0));
            let way = |v: f32, t: f32| v * t / (size * who.tall);
            let (sit, lie) = (Paws::sit(at, size, 1.3), Paws::lie(at, size, 1.3));
            let mut q = Paws::walk(at, size, 1.3, way(50.0, t.min(2.0)));
            q = q.to(&Paws::stand(at, size, 1.3), smooth(1.6, 2.2, t)).to(&sit, smooth(2.3, 3.1, t)).to(&lie, smooth(4.2, 5.2, t)).to(&Paws::stand(at, size, 1.3), smooth(5.8, 6.8, t));
            q.head[0] = -0.9 * smooth(3.0, 3.6, t) * smooth(4.4, 3.8, t);
            q.yaw = lerp(1.3, -1.3, smooth(6.6, 7.6, t));
            q.to(&Paws { yaw: q.yaw, ..Paws::trot(at, size, q.yaw, way(90.0, t)) }, smooth(7.4, 8.0, t)).alive(t, 2.0)
        })
    });
}
#[test]
fn hands_go_everywhere() {
    let ways: Vec<_> = bodies().into_iter().zip([0.0, 0.8, -0.8, 1.4, -1.4, 2.4, 0.3].into_iter().cycle()).collect();
    all_calm(&ways, |((name, who), yaw)| {
        figure(&format!("hand-{name}"), who, 3.0, |t| {
            let mut q = Pose::stand(GROUND, 0.24, *yaw);
            let f = who.face_at(&q);
            // one hand goes round the face, the other over the belly from side to side
            let (s, c) = (t * 2.1).sin_cos();
            who.touch(&mut q, 0, p(f[0] + 34.0 * s, f[1] + 24.0 + 46.0 * c));
            who.touch(&mut q, 1, p(f[0] + 50.0 * c, f[1] + 92.0 + 14.0 * s));
            q
        })
    });
}
/// A paw at the strap of the backpack, a hand on the belly, at the chin: it stays there while a camera goes round.
#[test]
fn a_hand_stays_on_the_body_while_it_turns() {
    let who = Person { wear: Wear::Jacket, bag: Some(Mat::new("#a0a4b0")), ..Person::new() };
    let mut all = vec![];
    for (name, f, y, s) in [("strap", 84.0, 170.0, 66.0), ("belly", 96.0, 60.0, 20.0), ("chin", 90.0, 300.0, 20.0), ("side", 20.0, 40.0, 110.0)] {
        for i in 0..2 {
            all.push((format!("{name}-{i}"), i, f, y, if i == 0 { -s } else { s }));
        }
    }
    all_calm(&all, |(name, i, f, y, s)| {
        figure(name, &who, 6.0, |t| {
            let mut q = Pose::stand(GROUND, 0.24, t * PI / 3.0);
            let hips = who.hips(&q);
            let to = p(hips[0] + q.size * (f * q.yaw.sin() + s * q.yaw.cos()), hips[1] - q.size * y);
            who.touch(&mut q, *i, to);
            q
        })
    });
}
fn stick(a: &mut Art, m: P, along: f32, half: f32) {
    let l = line(&[p(m[0] - along.cos() * half, m[1] - along.sin() * half), m, p(m[0] + along.cos() * half, m[1] + along.sin() * half)]);
    a.obj(&tube(&l, |_| 6.0), &Mat::new("#e86a4a").round(3.0), 1.5);
}
/// A stick swings in one hand while its owner turns: the fingers stay closed round it.
#[test]
fn a_stick_stays_in_the_hand() {
    all_calm(&bodies(), |(name, who)| {
        let act = |t: f32| {
            let mut q = Pose::stand(GROUND, 0.24, 1.1 * (t * 1.1).sin());
            let (hips, along) = (who.hips(&q), PI / 2.0 + 0.8 * (t * 1.7).sin());
            let at = p(hips[0] + 62.0, hips[1] - 45.0 - 14.0 * (t * 1.3).cos());
            who.grab(&mut q, 1, at, along, 6.0);
            (q, at, along)
        };
        let bad = film(&format!("stick-{name}"), 260, 300, 3.2, |a, t| {
            who.draw_between(a, t, |t| act(t).0, |a, g| if let Gap::Held = g { stick(a, act(t).1, act(t).2, 60.0) })
        });
        (format!("stick-{name}"), bad)
    });
}
/// Two hands lift a bar from the belly over the head.
#[test]
fn a_bar_goes_up_in_two_hands() {
    all_calm(&bodies(), |(name, who)| {
        let act = |t: f32| {
            let mut q = Pose::stand(p(130.0, 290.0), 0.2, 0.5 * (t * 1.3).sin());
            let (hips, up) = (who.hips(&q), smooth(0.4, 2.6, t));
            let at = p(hips[0], hips[1] - lerp(20.0, 0.2 * 560.0 * who.trunk, up));
            for (i, x) in [(0, -46.0), (1, 46.0)] {
                who.grab(&mut q, i, p(at[0] + x, at[1]), 0.0, 6.0);
            }
            (q, at)
        };
        let bad = film(&format!("bar-{name}"), 260, 300, 3.0, |a, t| {
            who.draw_between(a, t, |t| act(t).0, |a, g| if let Gap::Held = g { stick(a, act(t).1, 0.0, 90.0) })
        });
        (format!("bar-{name}"), bad)
    });
}
/// A hand that types or waves trembles just where the arm goes from before the body to behind it. The picture must not go to and fro with it.
#[test]
fn what_lies_in_front_does_not_flicker() {
    let who = Person { wear: Wear::Jacket, ..Person::new() };
    for middle in [-0.55, -0.53] {
        let paint = |t: f32| {
            let act = |t: f32| {
                let mut q = Pose::stand(p(300.0, 700.0), 1.0, 0.0);
                q.arms[0] = [middle + 0.02 * (t * 8.0 * PI).sin(), 0.05, 0.3, 0.0, 0.0, 0.0];
                q
            };
            let mut a = Art::styled(look("flat"), 600, 1300, 0.5);
            a.ambient = [0.8; 3];
            who.draw(&mut a, t, act);
            a
        };
        let (up, down) = (paint(1.0625), paint(1.1875));
        let other = up.px.iter().zip(&down.px).filter(|(a, b)| (0..3).map(|z| (a[z] - b[z]).abs()).sum::<f32>() > 0.5).count();
        assert!(other < 500, "{other} points of the picture change with a hand that trembles around {middle}");
    }
}

/// The camera walks along with somebody through every place, then goes half round him: no tree, house or cloud may appear or vanish at once.
#[test]
fn places_are_calm() {
    all_calm(&PLACES, |name| {
        let (w, h) = (480.0, 270.0);
        let i = PLACES.iter().position(|n| n == name).unwrap();
        let world = place(name).hour(HOURS[(i + 1) % 4]).season(SEASONS[(i + 1) % 4]).seed(i as i32).build(w, h, 0.5);
        let who = Person::new();
        let bad = film(&format!("place-{name}"), w as usize, h as usize, 5.0, |a, t| {
            a.time = t;
            let x = 420.0 * t;
            let eye = world.eye(x, 1.5 * smooth(1.5, 5.0, t) - 0.3);
            let (q, k) = eye.see([x, 0.0, 0.0]).unwrap();
            world.show(a, &eye, &mut [([x, 0.0, 0.0], &mut |a: &mut Art| who.draw(a, t, |s| Pose::walk(q, k, eye.yaw(PI / 2.0), 420.0 * s)))]);
        });
        (name.to_string(), bad)
    });
}

/// Fire, smoke and the signs at a head run for ever: a flame, a puff or a star may not appear or go at once.
#[test]
fn effects_are_calm() {
    type Paint = fn(&mut Art, f32);
    let all: [(&str, Paint); 9] = [
        ("fire", |a, t| a.fire(p(150.0, 260.0), 170.0, t, 1)),
        ("smoke", |a, t| a.smoke(p(140.0, 290.0), 110.0, t, "#5a5566", 1)),
        ("dust", |a, t| a.dust(p(150.0, 230.0), 130.0, t / 3.0, "#e8dcc8", 1)),
        ("sweat", |a, t| a.with(Aff::at(p(150.0, 180.0), 0.0, 0.7, 0.7), |a| a.sweat(t, 1.0))),
        ("dizzy", |a, t| a.with(Aff::at(p(150.0, 180.0), 0.0, 0.8, 0.8), |a| [true, false].iter().for_each(|b| a.dizzy(t, 1.0, *b)))),
        ("anger", |a, t| a.with(Aff::at(p(150.0, 180.0), 0.0, 0.7, 0.7), |a| a.anger(t, 1.0))),
        ("love", |a, t| a.with(Aff::at(p(150.0, 270.0), 0.0, 0.7, 0.7), |a| a.love(t, 1.0))),
        ("sleep", |a, t| a.with(Aff::at(p(100.0, 230.0), 0.0, 0.7, 0.7), |a| a.sleep(t, 1.0))),
        ("bang", |a, t| a.bang(p(150.0, 150.0), 130.0, t / 3.0, "#ffd84c", 1)),
    ];
    for (name, paint) in all {
        all_calm(&[()], |_| (name.to_string(), film(name, 300, 300, 3.0, paint)));
    }
}
