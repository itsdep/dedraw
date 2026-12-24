//! Any hero you ask for: a wizard, a toddler, a cup, a fox, a robot, a pencil and a bear march to a group photo, and a duck comes late.
//! Look here for animals, robots and things that have come to life, for figures of every build and leg length, for a push that runs through a row,
//! and for a film that ends as a photograph.
use dedraw::*;
use std::{f32::consts::PI, sync::OnceLock};

const W: f32 = 1920.0;
const H: f32 = 1080.0;
const BEAT: f32 = 0.5;
const YAW: f32 = 1.2;
/// How far everybody gets on one beat. Those with short legs take two steps for it.
const PACE: f32 = 122.0;
/// The moments of the film, in beats.
/// They turn to the camera with a little jump and land on these beats. The bear comes last, and one feels it.
const LAND: [f32; 7] = [11.9, 11.5, 12.0, 12.1, 12.4, 11.8, 13.0];
/// Seconds: the cup stands.
const HALTED: f32 = 5.5;
const BUMP: f32 = 15.0;
const NEXT: f32 = 0.5;
const UP: f32 = 18.45;
const LANDS: f32 = 21.0;
const PUSH: f32 = 22.3;
const FLASH: f32 = 24.0;
const END: f32 = 28.0;

const WIZARD: usize = 0;
const GIRL: usize = 1;
const CUP_: usize = 2;
const FOX: usize = 3;
const ROBOT: usize = 4;
const PENCIL: usize = 5;
const BEAR: usize = 6;
const DUCK: usize = 7;

struct Hero {
    who: Person,
    size: f32,
    /// steps on a beat
    steps: f32,
    /// where they stand in the photo
    at: P,
    /// the beat on which the last step begins
    halt: f32,
}
fn cloth(c: &str) -> Mat {
    Mat::new(c).rough(0.2).flow(1.3, 70.0, 6.0)
}
fn heroes() -> &'static [Hero] {
    static ALL: OnceLock<Vec<Hero>> = OnceLock::new();
    ALL.get_or_init(|| {
        // legs as long as it takes to keep in step
        let hero = |who: Person, size: f32, steps: f32, at: P, halt: f32| Hero {
            who: Person { tall: PACE / (265.0 * YAW.sin() * steps * size), ..who },
            size,
            steps,
            at,
            halt,
        };
        let base = Person::new();
        vec![
            hero(
                Person {
                    wear: Wear::Robe,
                    top: cloth("#5b4a9c"),
                    shirt: cloth("#e8b84a"),
                    hat: Some((Hat::Cone, cloth("#5b4a9c"))),
                    style: Hair::Long,
                    hair: Mat::new("#dcd8e4").shade("#968ea8", "#4c4664").lit("#ffffff").rough(0.25).flow(1.3, 80.0, 6.0),
                    beard: true,
                    age: 0.8,
                    long: 0.8,
                    jaw: -0.6,
                    nose: 1.9,
                    eyes: 0.86,
                    lashes: 0.0,
                    brows: 1.5,
                    head: 0.96,
                    build: 0.92,
                    ..base
                },
                0.46,
                1.0,
                p(1640.0, 902.0),
                10.0,
            ),
            hero(
                Person {
                    gaze: Gaze::Dots,
                    head: 1.5,
                    long: -0.6,
                    style: Hair::Tail,
                    hair: Mat::new("#4a2c2a").lit("#a8684a").rough(0.3).flow(1.3, 80.0, 6.0),
                    wear: Wear::Dress,
                    top: cloth("#e85c6c"),
                    shirt: cloth("#ffe0c8"),
                    shoes: Mat::new("#ffd23c").rough(0.1),
                    hose: Some(cloth("#fff0e0")),
                    ..base
                },
                0.45,
                2.0,
                p(1462.0, 926.0),
                10.0,
            ),
            hero(
                Person {
                    shoes: Mat::new("#e8483c").rough(0.1),
                    ..Person::thing(Thing { paint: cup, face: [0.0, -206.0, 1.05], flat: false, arms: p(112.0, -176.0) })
                },
                0.54,
                2.0,
                p(1292.0, 916.0),
                10.5,
            ),
            hero(
                Person {
                    wear: Wear::Coat,
                    top: cloth("#2f7a68"),
                    shirt: cloth("#f4e8d0"),
                    legs: cloth("#3c4460"),
                    shoes: Mat::new("#5a3a30").rough(0.1),
                    scarf: Some(cloth("#f0b838")),
                    head: 1.12,
                    build: 0.9,
                    ..Person::beast(Beast::fox(), "#e0682c")
                },
                0.56,
                1.0,
                p(1098.0, 898.0),
                10.0,
            ),
            hero(Person { build: 1.2, head: 1.05, ..Person::robot("#a9bccb", "#7af4dc") }, 0.58, 1.0, p(886.0, 906.0), 10.0),
            hero(
                Person {
                    shoes: Mat::new("#4a78d8").rough(0.1),
                    ..Person::thing(Thing { paint: pencil, face: [0.0, -200.0, 0.86], flat: false, arms: p(74.0, -150.0) })
                },
                0.6,
                2.0,
                p(706.0, 924.0),
                10.5,
            ),
            hero(
                Person {
                    wear: Wear::Hoodie,
                    top: cloth("#d8703c"),
                    shirt: cloth("#fff0d8"),
                    legs: cloth("#4c5878"),
                    head: 1.12,
                    build: 1.55,
                    gaze: Gaze::Dots,
                    ..Person::beast(Beast::bear(), "#94623f")
                },
                0.78,
                1.0,
                p(486.0, 896.0),
                11.0,
            ),
            Hero {
                who: Person {
                    top: cloth("#3f8fc4"),
                    legs: Mat::new("#f2982c").rough(0.1),
                    shoes: Mat::new("#f2982c").rough(0.1),
                    low: Low::Pants,
                    head: 1.5,
                    tall: 0.5,
                    build: 1.3,
                    ..Person::beast(Beast::duck(), "#ffdc5c")
                },
                size: 0.42,
                steps: 0.0,
                at: p(206.0, 930.0),
                halt: 0.0,
            },
        ]
    })
}

// ---- the things ----

fn cup(a: &mut Art, turn: f32) {
    let m = Mat::new("#4fa8b8").rough(0.12).gloss(0.5);
    // the ear goes round with the cup, behind it or in front of it
    let (s, c) = (turn + 1.25).sin_cos();
    let ear = limb(&line(&[p(s * 92.0, -296.0), p(s * 196.0, -292.0), p(s * 206.0, -180.0), p(s * 92.0, -118.0)]), |_| 34.0, 0.0, 0.0);
    let body = blob(&[
        p(-122.0, -372.0),
        p(-122.0, -372.0),
        p(-122.0, -190.0),
        p(-94.0, -22.0),
        p(0.0, 6.0),
        p(94.0, -22.0),
        p(122.0, -190.0),
        p(122.0, -372.0),
        p(122.0, -372.0),
        p(0.0, -350.0),
    ]);
    if c < 0.0 || s.abs() > 0.5 {
        a.obj(&ear, &m.round(12.0), 5.0);
    }
    a.obj(&body, &m.round(64.0), 5.0);
    a.clip(&body, |a| {
        a.brush(&line(&[p(-130.0, -78.0), p(0.0, -54.0), p(130.0, -78.0)]), &Brush::new("#fff4dc", 20.0).a(0.9).dry(0.12).taper(0.0, 1.0));
    });
    a.obj(&oval(p(0.0, -372.0), 122.0, 27.0), &m.round(8.0), 5.0);
    a.obj(&oval(p(0.0, -368.0), 105.0, 19.0), &Mat::new("#6a3f28").round(6.0), 3.0);
    if !(c < 0.0 || s.abs() > 0.5) {
        a.obj(&ear, &m.round(12.0), 5.0);
    }
}
fn pencil(a: &mut Art, _: f32) {
    let (x, top) = (82.0, -330.0);
    let wood = blob(&[p(-x, top), p(-x, top), p(0.0, -520.0), p(0.0, -520.0), p(x, top), p(x, top), p(0.0, top + 20.0)]);
    a.obj(&wood, &Mat::new("#f0cc98").round(34.0).rough(0.3), 5.0);
    a.clip(&wood, |a| a.obj(&oval(p(0.0, -530.0), 40.0, 64.0), &Mat::new("#e8483c").round(20.0), 3.0));
    let body = board(-x, top - 6.0, x * 2.0, 300.0, 0.0, 1);
    a.obj(&body, &Mat::new("#f8c038").round(40.0).rough(0.15).flow(PI / 2.0, 90.0, 6.0), 5.0);
    a.clip(&body, |a| {
        for s in [-1.0f32, 1.0] {
            a.pen(&line(&[p(s * 46.0, top), p(s * 46.0, -40.0)]), 3.0, hex("#c88420"));
        }
    });
    // the edge where it was sharpened
    let edge = line(&[
        p(-x, top),
        p(-x * 0.6, top + 17.0),
        p(-x * 0.3, top - 3.0),
        p(0.0, top + 20.0),
        p(x * 0.3, top - 3.0),
        p(x * 0.6, top + 17.0),
        p(x, top),
    ]);
    a.pen(&edge, 4.0, hex("#8a5420"));
    a.obj(&card(-x - 4.0, -44.0, x * 2.0 + 8.0, 26.0, 8.0), &Mat::new("#b8c4cc").round(10.0).gloss(0.6), 4.0);
    a.obj(&card(-x + 2.0, -22.0, x * 2.0 - 4.0, 34.0, 15.0), &Mat::new("#f08a94").round(14.0), 4.5);
}
fn balloon(a: &mut Art, hand: P, t: f32) {
    // it hangs on its string behind the hand
    let at = |t: f32| {
        let h = heroes()[GIRL].who.hand(&act(GIRL, t), 1);
        [h[0], h[1]]
    };
    let late = spring(at, t, 0.9, 0.25);
    let c = p(late[0] - 104.0 + 9.0 * (t * 1.7).sin(), late[1] - 340.0 + 5.0 * (t * 2.3).sin());
    let lean = clampf((c[0] - hand[0] + 80.0) * 0.004 - 0.12, 0.5);
    let foot = p(c[0] - lean * 66.0, c[1] + 70.0);
    a.pen(
        &line(&[foot, p(lerp(foot[0], hand[0], 0.4) - 9.0, lerp(foot[1], hand[1], 0.45)), p(hand[0] + 5.0, lerp(foot[1], hand[1], 0.8)), hand]),
        2.4,
        hex("#4a3450"),
    );
    a.with(Aff::at(c, lean, 1.0, 1.0), |a| {
        a.obj(&blob(&[p(-8.0, 76.0), p(0.0, 64.0), p(8.0, 76.0)]), &Mat::new("#f0b030"), 3.0);
        a.obj(
            &blob(&[p(0.0, -74.0), p(46.0, -52.0), p(59.0, -6.0), p(38.0, 42.0), p(0.0, 68.0), p(-38.0, 42.0), p(-59.0, -6.0), p(-46.0, -52.0)]),
            &Mat::new("#ffc23c").round(56.0).gloss(0.9).rough(0.05),
            4.0,
        );
    });
}
fn clampf(v: f32, m: f32) -> f32 {
    v.clamp(-m, m)
}

// ---- how they walk ----

/// Steps that are left until they stand. The last one is slower and ends with the feet side by side.
fn left(h: &Hero, b: f32) -> f32 {
    let z = (b - h.halt) / (1.2 / h.steps);
    if z < 0.0 {
        (h.halt - b) * h.steps + 0.6
    } else {
        0.6 * (1.0 - z.min(1.0)).powi(2)
    }
}
fn walking(i: usize, t: f32) -> Pose {
    let (h, b) = (&heroes()[i], t / BEAT);
    let r = left(h, b);
    let q = p(h.at[0] - r * PACE / h.steps, h.at[1]);
    let mut q = Pose::walk(q, h.size, YAW, (40.6 + i as f32 - r) * 265.0);
    // each in their own manner
    let step = (b * PI).sin();
    match i {
        WIZARD => {
            q.lean += 0.06;
            q.head[1] += 0.06;
            q.face = Face { smile: 0.7, ..Face::CALM };
        }
        GIRL => {
            q.arms[1] = [1.35, 0.1, 0.55 + 0.1 * step, 0.0, 0.0, 0.0];
            q.grip[1] = FIST;
            q.head[1] += 0.2;
            q.head[2] += 0.08 * step;
            q.face = Face::JOY.look(0.3, -0.7);
        }
        CUP_ => {
            q.side += 0.09 * step;
            q.face = Face { open: 0.35, ..Face::JOY };
        }
        FOX => {
            // he has seen us
            let on = seg(b, 4.5, 5.3) * (1.0 - seg(b, 7.5, 9.1));
            q.head[0] = lerp(q.head[0], -0.8, seg(b, 4.3, 5.0) * (1.0 - seg(b, 8.0, 8.8)));
            q.face = Face::CALM.to(&Face::JOY, on);
            // up and down at his side, never before the face
            let hi = q.arms[0];
            let wag = (t * 14.0).sin();
            let aside = smooth(0.0, 0.3, on) * (1.0 - smooth(0.72, 1.0, on));
            q.arms[0] = [
                lerp(hi[0], 3.25, smooth(0.3, 0.8, on)),
                lerp(hi[1], 0.3, on) + 1.15 * aside,
                lerp(hi[2], 0.45, on) * (1.0 - 0.9 * aside),
                hi[3] + on * 0.32 * wag,
                hi[4] + on * 0.2 * (t * 14.0 - 0.9).sin(),
                0.0,
            ];
            q.grip[0] = REST.to(&OPEN, on);
        }
        ROBOT => {
            // stiff arms, like a soldier made of tin
            for k in 0..2 {
                q.arms[k][2] = 0.12;
                q.arms[k][0] = q.arms[k][0] * 1.15 - 0.12;
                q.arms[k][4] = 0.0;
            }
            q.head[0] += 0.35 * (b * PI / 2.0).sin();
            q.face = Face { smile: 0.8, ..Face::CALM };
        }
        PENCIL => {
            q.side -= 0.07 * step;
            q.arms[0][0] *= 0.9;
            q.arms[1][0] *= 0.9;
            q.face = Face { open: 0.2 + 0.2 * step.abs(), ..Face::JOY };
        }
        _ => {
            q.side += 0.06 * (b * PI + 0.4).cos();
            q.head[2] += 0.07 * (b * PI + 0.4).cos();
            q.face = Face { smile: 0.9, squint: 0.4, ..Face::CALM };
        }
    }
    q
}
/// Where the duck is before it hits the bear: it falls behind, and later it comes running.
fn duck(t: f32) -> Pose {
    let (h, b) = (&heroes()[DUCK], t / BEAT);
    let k = h.size * h.who.tall * YAW.sin();
    if b < 11.0 {
        let bear = heroes()[BEAR].at[0] - left(&heroes()[BEAR], 0.0) * PACE;
        let x = 0.7 * PACE * b;
        let mut q = Pose::walk(p(bear - 178.0 + x, h.at[1]), h.size, YAW, x / k);
        q.lean += 0.16;
        for i in 0..2 {
            q.arms[i][2] = 1.5;
            q.arms[i][0] *= 1.5;
        }
        q.face = Face { brow: 0.7, frown: -0.6, open: 0.25, smile: 0.1, ..Face::CALM };
        return q;
    }
    let speed = 3.0 * 575.0 * k;
    let x = heroes()[BEAR].at[0] - 142.0 + speed * (b - BUMP).min(0.0);
    let mut q = Pose::run(p(x, h.at[1]), h.size, YAW, (b - BUMP) * 3.0 * 575.0);
    // wings up, and it sees what is coming
    let brake = seg(b, BUMP - 0.8, BUMP - 0.3);
    q.lean -= 0.5 * brake;
    for i in 0..2 {
        q.arms[i] = std::array::from_fn(|n| {
            lerp(q.arms[i][n], [2.0 + 0.4 * (t * 30.0 + i as f32 * 2.0).sin(), 0.7, 0.5, 0.0, 0.0, 0.0][n], 0.4 + 0.6 * brake)
        });
    }
    q.grip = [OPEN; 2];
    q.face = Face::JOY.to(&Face::WOW, brake);
    q
}

// ---- how they stand ----

/// The pose for the photo.
fn posed(i: usize) -> Pose {
    let h = &heroes()[i];
    let mut q = Pose::stand(h.at, h.size, [-0.34, -0.12, 0.1, 0.32, 0.18, -0.2, 0.34, 0.42][i]);
    q.face = Face { open: 0.0, ..Face::JOY };
    match i {
        WIZARD => {
            // one hand on the beard, the other behind his back
            q.arms[1] = [-0.2, 0.3, 0.9, -0.9, 0.0, 0.0];
            let f = h.who.face_at(&q);
            q.arms[0] = [0.7, 0.2, 1.8, -0.4, 0.0, 0.0];
            h.who.touch(&mut q, 0, p(f[0] - 6.0, f[1] + 74.0));
            q.head[1] = 0.05;
            q.face = Face { smile: 0.8, ..Face::CALM };
        }
        GIRL => {
            q.arms[1] = [1.1, 1.0, 1.1, 0.5, 0.0, 0.0];
            q.grip[1] = FIST;
            q.arms[0] = [0.1, 0.42, 0.25, 0.1, 0.0, 0.0];
            q.head[2] = -0.12;
            q.face = Face::JOY;
        }
        CUP_ => {
            // here I am
            q.arms = [[0.4, 1.05, 0.5, 0.35, 0.0, 0.0], [0.05, 0.16, 0.2, 0.0, 0.0, 0.0]];
            q.grip[0] = OPEN;
            q.side = 0.06;
        }
        FOX => {
            q.arms[0] = [2.0, 0.75, 1.3, 0.2, 0.0, 0.0];
            q.grip[0] = OPEN;
            q.arms[1] = [-0.2, 0.7, 1.3, -1.1, 0.0, 0.0];
            q.head[2] = 0.1;
            q.face = Face::JOY;
        }
        ROBOT => {
            // a salute
            q.arms[0] = [1.2, 1.0, 2.0, -0.3, 0.0, 0.0];
            let f = h.who.face_at(&q);
            h.who.touch(&mut q, 0, p(f[0] - 74.0, f[1] - 34.0));
            q.grip[0] = HOLD;
            q.face = Face { smile: 1.0, ..Face::CALM };
        }
        PENCIL => {
            // straight up beside the point: there is not much room
            q.grip = [OPEN; 2];
            let y = h.who.face_at(&q)[1];
            for s in 0..2 {
                q.arms[s] = [2.7, 0.3, 0.3, 0.0, 0.0, 0.0];
                h.who.touch(&mut q, s, p(h.at[0] + [-74.0, 74.0][s], y - 40.0));
            }
            q.face = Face::JOY;
        }
        BEAR => {
            // both hands on the belly
            for s in 0..2 {
                q.arms[s] = [0.5, 0.35, 1.3, -0.7, 0.0, 0.0];
                h.who.touch(&mut q, s, p(h.at[0] + [-46.0, 62.0][s], h.at[1] - 352.0));
            }
            q.head[2] = -0.06;
            q.face = Face { smile: 1.0, squint: 0.5, ..Face::CALM };
        }
        _ => {
            q.arms = [[2.5, 0.75, 0.3, 0.0, 0.0, 0.0]; 2];
            q.grip = [OPEN; 2];
            q.face = Face::JOY;
        }
    }
    q
}
/// When the push arrives.
fn hit(i: usize) -> f32 {
    BUMP + NEXT * (BEAR as f32 - i as f32)
}
/// A push: he falls against the next one, leans on him while that one goes over too, then swings back and settles.
fn jolt(u: f32) -> f32 {
    const FALL: f32 = NEXT * BEAT - 0.02;
    if u < 0.0 {
        0.0
    } else if u < FALL {
        (u / FALL).powf(1.7)
    } else if u < FALL + 0.2 {
        1.0 + 0.1 * smooth(0.0, 0.2, u - FALL)
    } else {
        let v = u - FALL - 0.2;
        1.1 * (-v * 2.6).exp() * (v * 6.4).cos()
    }
}
/// Something falls on something: quick down, springs back.
fn squash(u: f32) -> f32 {
    if u < 0.0 {
        0.0
    } else if u < 0.1 {
        smooth(0.0, 0.1, u)
    } else {
        (-(u - 0.1) * 3.4).exp() * ((u - 0.1) * 8.5).cos()
    }
}
/// What everybody looks at after the push: the hat, then the duck.
fn gaze(i: usize, q: &mut Pose, b: f32) {
    let h = &heroes()[i];
    let on = seg(b, UP + 0.15 + 0.06 * i as f32, UP + 0.7 + 0.06 * i as f32) * (1.0 - seg(b, FLASH - 1.35, FLASH - 0.75));
    if on <= 0.0 {
        return;
    }
    let me = h.who.face_at(q);
    let to = hat_at(b).0;
    let d = p(clampf((to[0] - me[0]) / 420.0, 1.0), clampf((to[1] - me[1]) / 420.0, 1.0));
    q.head[0] = lerp(q.head[0], d[0] * 0.95 - q.yaw * 0.7, on);
    q.head[1] = lerp(q.head[1], -0.42 * d[1], on);
    let wow = Face { open: 0.42, smile: 0.35, brow: 0.9, ..Face::WOW };
    let sees = Face { open: 0.3, brow: 0.6, ..Face::JOY };
    q.face = q.face.to(&wow.to(&sees, seg(b, LANDS, LANDS + 0.4)).look(d[0], d[1]), on);
}
/// From the halt to the photo.
fn keys() -> &'static [Vec<(f32, Pose)>] {
    static KEYS: OnceLock<Vec<Vec<(f32, Pose)>>> = OnceLock::new();
    KEYS.get_or_init(|| (0..DUCK).map(keys_of).collect())
}
fn keys_of(i: usize) -> Vec<(f32, Pose)> {
    let h = &heroes()[i];
    let rest = |f: Face| {
        let mut q = Pose::stand(h.at, h.size, posed(i).yaw * 0.6);
        q.arms = [[0.25, 0.4, 0.75, 0.1, 0.0, 0.0]; 2];
        if i == GIRL {
            q.arms[1] = [1.1, 0.8, 1.0, 0.4, 0.0, 0.0];
            q.grip[1] = FIST;
        }
        q.face = f;
        q
    };
    let mut ready = Pose::stand(h.at, h.size, YAW);
    ready.face = walking(i, h.halt * BEAT).face;
    if i == GIRL {
        ready.arms[1] = [1.3, 0.5, 0.7, 0.2, 0.0, 0.0];
        ready.grip[1] = FIST;
    }
    let mut end = posed(i);
    end.face = match i {
        WIZARD => Face { open: 0.5, ..Face::JOY },
        ROBOT => Face { smile: 1.0, squint: 0.6, ..Face::CALM },
        _ => Face::JOY,
    };
    if i == WIZARD {
        // never mind the hat: he waves, over the head of the girl
        let f = h.who.face_at(&end);
        end.arms[0] = [2.2, 0.7, 1.0, 0.0, 0.0, 0.0];
        end.grip[0] = OPEN;
        h.who.touch(&mut end, 0, p(f[0] - 96.0, f[1] - 22.0));
    }
    let late = 0.07 * i as f32;
    [
        (h.halt + 1.2 / h.steps - 0.1, ready),
        (LAND[i] - 0.85, ready),
        (LAND[i], posed(i)),
        (hit(i) - 0.02, posed(i)),
        (hit(i) + 1.9, rest(Face { open: 0.3, ..Face::WOW })),
        (FLASH - 1.5 + late, rest(Face::CALM)),
        (FLASH - 0.7 + late, end),
    ]
    .map(|(b, q)| (b * BEAT, q))
    .to_vec()
}
fn act(i: usize, t: f32) -> Pose {
    let (h, b) = (&heroes()[i], t / BEAT);
    if i == DUCK {
        return late(t);
    }
    let stop = h.halt + 1.2 / h.steps;
    let mut q = if b < h.halt + 0.5 / h.steps {
        walking(i, t)
    } else {
        let stand = play(&keys()[i], t).alive(t, i as f32);
        walking(i, t).to(&stand, seg(b, h.halt + 0.5 / h.steps, stop + 0.5))
    };
    // down, up, turned in the air, down again
    let z = (b - LAND[i] + 0.8) / 0.75;
    let bend = seg(b, LAND[i] - 1.25, LAND[i] - 0.95) * (1.0 - seg(b, LAND[i] - 0.95, LAND[i] - 0.75))
        + (seg(b, LAND[i] - 0.1, LAND[i] + 0.1) * (1.0 - seg(b, LAND[i] + 0.15, LAND[i] + 0.8)));
    if bend > 0.0 {
        let k = bend * if i == BEAR { 0.62 } else { 0.4 };
        for s in 0..2 {
            q.legs[s][0] += 0.9 * k;
            q.legs[s][2] += 1.8 * k;
            q.legs[s][3] += 0.9 * k;
            q.arms[s][1] += 0.4 * k;
        }
        q.lean += 0.2 * k;
        // his soles on the ground; not from one frame to the next, or he twitches when the knees are straight again
        q.at[1] = lerp(q.at[1], h.at[1] - h.who.reach(&q) * h.size, smooth(0.0, 0.2, bend));
    }
    if (0.0..1.0).contains(&z) {
        q.at[1] -= if i == BEAR { 44.0 } else { 34.0 } * 4.0 * z * (1.0 - z);
    }
    // the ground trembles under the others
    let quake = (b - LAND[BEAR]) * BEAT;
    if i != BEAR && quake > 0.0 {
        q.at[1] -= 9.0 * (-quake * 9.0).exp() * (quake * 40.0 - (BEAR - i) as f32 * 0.5).sin().max(0.0);
    }
    let j = jolt((b - hit(i)) * BEAT) * [0.9, 1.0, 1.0, 1.1, 0.95, 1.1, 0.8][i];
    if j != 0.0 {
        let up = j.max(0.0);
        q.side += 0.4 * j;
        q.at[0] += 20.0 * j;
        q.head[2] -= 0.3 * j;
        q.twist += 0.2 * j;
        for s in 0..2 {
            q.arms[s][1] += 0.8 * up;
            q.arms[s][0] += 0.4 * up;
        }
        // the leg on that side leaves the ground
        q.legs[0][1] += 0.4 * up;
        q.legs[0][2] += 0.7 * up;
        q.legs[0][0] += 0.3 * up;
        q.face = q.face.to(&Face::WOW, smooth(0.0, 0.5, up));
    }
    gaze(i, &mut q, b);
    q
}
/// The duck from the push on.
fn late(t: f32) -> Pose {
    let (h, b) = (&heroes()[DUCK], t / BEAT);
    if b < BUMP {
        return duck(t);
    }
    let from = duck(BUMP * BEAT - 0.001);
    let mut dizzy = Pose::stand(h.at, h.size, 0.5);
    let w = (b - BUMP) * BEAT;
    let sway = (w * 5.2).sin() * (1.0 - seg(b, UP, UP + 1.0));
    dizzy.side = 0.16 * sway;
    dizzy.head[2] = -0.2 * (w * 5.2 - 0.6).sin() * (1.0 - seg(b, UP, UP + 1.0));
    dizzy.arms = [[0.3, 0.7 + 0.2 * sway, 0.5, 0.0, 0.0, 0.0], [0.3, 0.7 - 0.2 * sway, 0.5, 0.0, 0.0, 0.0]];
    dizzy.grip = [OPEN; 2];
    dizzy.face = Face { eyes: 0.45, brow: 0.5, frown: -0.5, open: 0.3, smile: 0.0, ..Face::CALM }.look(0.7 * (w * 7.0).cos(), 0.5 * (w * 7.0).sin());
    // thrown back, off its feet for a moment
    let u = seg(b, BUMP, BUMP + 0.9);
    let mut q = from.to(&dizzy, u);
    q.at[1] -= 60.0 * (clamp01((b - BUMP) / 0.8) * PI).sin();
    q.lean -= 0.5 * (clamp01((b - BUMP) / 1.0) * PI).sin();
    // something comes from above
    let up = seg(b, UP + 0.6, UP + 1.2);
    let d = p(clampf((hat_way(b)[0] - q.at[0]) / 420.0, 1.0), -1.0);
    q.head[0] = lerp(q.head[0], 0.4 * d[0], up);
    q.head[1] = lerp(q.head[1], 0.34 * (1.0 - seg(b, LANDS - 0.1, LANDS + 0.2)), up);
    q.face = q.face.to(&Face::WOW.look(0.8 * d[0], -1.0), up);
    // plop
    let hit = squash((b - LANDS) * BEAT);
    q.lean += 0.12 * hit;
    let low = 0.5 * hit.max(0.0);
    for i in 0..2 {
        q.legs[i][0] += low * 0.9;
        q.legs[i][2] += low * 1.8;
        q.legs[i][3] += low * 0.9;
        q.arms[i][1] += 0.5 * hit;
    }
    q.at[1] = lerp(q.at[1], h.at[1] - h.who.reach(&q) * h.size, smooth(BUMP + 0.9, BUMP + 1.0, b));
    if b > LANDS {
        q.face = Face { open: 0.35, smile: -0.1, ..Face::WOW };
    }
    // a wing pushes it up, and there it is
    let push = seg(b, PUSH - 0.8, PUSH - 0.2);
    if push > 0.0 {
        let mut e = q;
        e.arms[1] = [2.0, 0.6, 1.6, 0.0, 0.0, 0.0];
        e.grip[1] = REST;
        let f = h.who.face_at(&q);
        h.who.touch(&mut e, 1, p(f[0] + 44.0, f[1] - 4.0 - 26.0 * seg(b, PUSH - 0.1, PUSH + 0.25)));
        q = q.to(&e, push);
        q.face = q.face.to(&Face::JOY, seg(b, PUSH, PUSH + 0.35));
        q = q.to(&posed(DUCK), seg(b, FLASH - 1.1, FLASH - 0.45));
        q.face = q.face.to(&Face::JOY, seg(b, PUSH, PUSH + 0.35));
    }
    q
}

// ---- the hat ----

fn hat_way(b: f32) -> P {
    let u = clamp01((b - UP) / (LANDS - UP));
    let (from, to) = (p(heroes()[WIZARD].at[0] + 10.0, 440.0), p(heroes()[DUCK].at[0] + 6.0, 700.0));
    // up at once, floating over all of them, down like a stone
    let rise = 1.0 - (1.0 - (u / 0.4).min(1.0)).powi(2);
    let fall = ((u - 0.62) / 0.38).max(0.0).powi(2);
    p(lerp(from[0], to[0], smooth(0.0, 0.86, u)), lerp(from[1], 158.0, rise) + (to[1] - 158.0) * fall)
}
/// Where the hat is, and how it is turned.
fn hat_at(b: f32) -> (P, [f32; 3]) {
    if b < UP {
        let q = heroes()[WIZARD].at;
        return (p(q[0], q[1] - 480.0), [0.0; 3]);
    }
    let seat = |i: usize, b: f32, y: f32| {
        let h = &heroes()[i];
        let q = act_body(i, b * BEAT);
        let f = h.who.face_at(&q);
        let k = h.size * h.who.head;
        let tilt = q.side * 0.5 + q.head[2];
        (p(f[0] - tilt.sin() * y * k, f[1] + y * k), [q.yaw + q.head[0], q.head[1], tilt])
    };
    if b >= LANDS {
        let deep = lerp(-14.0, -66.0, seg(b, PUSH - 0.1, PUSH + 0.25)) + 10.0 * squash((b - LANDS) * BEAT);
        return seat(DUCK, b, deep);
    }
    let (a, z) = (seat(WIZARD, UP, -71.0), seat(DUCK, LANDS, -14.0));
    let u = (b - UP) / (LANDS - UP);
    let (s, e) = (hat_way(UP), hat_way(LANDS));
    let q = hat_way(b);
    let off = p(lerp(a.0[0] - s[0], z.0[0] - e[0], u), lerp(a.0[1] - s[1], z.0[1] - e[1], u));
    let turn = [
        lerp(a.1[0], z.1[0] + 2.0 * PI, u),
        lerp(a.1[1], z.1[1], u) + 0.5 * (u * PI * 3.0).sin() * (1.0 - u),
        a.1[2] * (1.0 - u) - 0.5 * (u * PI * 2.0).sin(),
    ];
    (p(q[0] + off[0], q[1] + off[1]), turn)
}
/// The pose without the look at the hat, or the two would ask each other for ever.
fn act_body(i: usize, t: f32) -> Pose {
    if i == DUCK {
        late(t)
    } else {
        act(i, t.min(UP * BEAT))
    }
}

// ---- the place ----

struct Set {
    sky: Art,
    far: Art,
    near: Art,
    ground: Art,
    front: Art,
}
/// The world begins so far to the left of the last picture.
const WEST: f32 = 1700.0;
fn set(a: &Art, scale: f32) -> &'static Set {
    static SET: OnceLock<Set> = OnceLock::new();
    SET.get_or_init(|| {
        let sheet = |w: usize, clear: bool, f: fn(&mut Art)| {
            let mut s = Art::new(w, 1080, scale);
            (s.ambient, s.lamps) = (a.ambient, a.lamps.clone());
            if clear {
                s.track();
            }
            f(&mut s);
            s
        };
        Set {
            sky: sheet(2300, false, sky),
            far: sheet(2700, true, far),
            near: sheet(3200, true, near),
            ground: sheet(3900, true, ground),
            front: sheet(4600, true, front),
        }
    })
}
fn sky(a: &mut Art) {
    let c = |y: f32| mixc(hex("#58b0dc"), hex("#fdf0cc"), smooth(-60.0, 720.0, y));
    a.fill(&board(-10.0, -10.0, 2320.0, 1100.0, 0.0, 1), |q| (c(q[1]), 1.0));
    let mut r = Rng::new(3);
    for i in 0..220 {
        let (x, y) = (r.r(-100.0, 2300.0), r.r(-20.0, 640.0));
        let way = line(&[p(x, y), p(x + 130.0, y - r.r(2.0, 14.0)), p(x + r.r(220.0, 380.0), y + r.r(-8.0, 10.0))]);
        a.brush(&way, &Brush::of(mixc(c(y), [1.0; 3], r.r(0.0, 0.3)), r.r(24.0, 60.0)).a(0.2).dry(0.35).seed(i));
    }
    a.style.line = 0.0;
    for (n, (x, y, s)) in [(300.0f32, 300.0f32, 1.0f32), (900.0, 170.0, 0.66), (1420.0, 330.0, 1.2), (2010.0, 190.0, 0.8)].into_iter().enumerate() {
        let mut heap = vec![];
        for i in 0..11 {
            let u = i as f32 / 10.0 - 0.5;
            let rr = (40.0 + 78.0 * (1.0 - (u * 2.0).powi(2)).max(0.0).sqrt() * r.r(0.65, 1.0)) * s;
            heap.push(oval(p(x + u * 500.0 * s, y - rr * 0.55), rr * 1.2, rr));
        }
        heap.push(oval(p(x, y - 12.0 * s), 280.0 * s, 26.0 * s));
        let m = Mat::new("#f6f0ea").shade("#c2cce0", "#9fb0d0").lit("#ffffff").round(56.0 * s).rough(0.35).flow(0.1, 70.0, 12.0).seed(n as i32);
        a.form(&heap.iter().collect::<Vec<_>>(), &m, None);
    }
}
fn ridge(a: &mut Art, wide: f32, y: f32, high: f32, c: &str, lit: &str, seed: i32) -> Shape {
    let mut top = vec![p(-300.0, 1300.0)];
    for i in 0..=((wide + 600.0) / 220.0) as i32 {
        top.push(p(-300.0 + i as f32 * 220.0, y + high * ((i * seed) as f32 * 1.1 + seed as f32).sin()));
    }
    top.push(p(wide + 300.0, 1300.0));
    let hill = blob(&top);
    a.obj(&hill, &Mat::new(c).lit(lit).round(90.0).rough(0.5).flow(0.15, 100.0, 12.0).seed(seed), 2.5);
    hill
}
fn far(a: &mut Art) {
    a.style.ink = mixc(a.style.ink, hex("#8fb0b8"), 0.7);
    ridge(a, 2700.0, 600.0, 46.0, "#9cc4c4", "#cfe4d4", 1);
    ridge(a, 2700.0, 668.0, 34.0, "#86b89c", "#c4dcA0", 2);
    // a mill, so that one sees the way go by
    for (x, y) in [(640.0, 640.0), (1900.0, 634.0)] {
        a.obj(
            &cut(&[p(x - 24.0, y + 40.0), p(x - 16.0, y - 70.0), p(x + 16.0, y - 70.0), p(x + 24.0, y + 40.0)], 1.0, 3),
            &Mat::new("#f4ecdc").round(14.0),
            2.4,
        );
        a.obj(&cut(&[p(x - 22.0, y - 68.0), p(x, y - 104.0), p(x + 22.0, y - 68.0)], 1.0, 3), &Mat::new("#c87a64").round(12.0), 2.4);
        for k in 0..4 {
            let n = 0.4 + k as f32 * PI / 2.0;
            let tip = p(x + n.cos() * 84.0, y - 78.0 + n.sin() * 84.0);
            a.pen(&line(&[p(x, y - 78.0), tip]), 3.0, hex("#8a7460"));
            let (dx, dy) = (-n.sin() * 15.0, n.cos() * 15.0);
            let s = mix2(p(x, y - 78.0), tip, 0.25);
            a.obj(&cut(&[s, p(s[0] + dx, s[1] + dy), p(tip[0] + dx, tip[1] + dy), tip], 0.5, k), &Mat::new("#fbf4e4").round(3.0), 1.8);
        }
    }
}
fn tree(a: &mut Art, x: f32, y: f32, s: f32, seed: i32) {
    let mut r = Rng::new(seed as u32 + 40);
    a.obj(
        &limb(&line(&[p(x, y + 20.0), p(x + 4.0 * s, y - 70.0 * s), p(x - 2.0, y - 150.0 * s)]), |u| (30.0 - 12.0 * u) * s, 0.0, 0.3),
        &Mat::new("#8a6450").round(12.0).rough(0.3),
        3.0,
    );
    let heap: Vec<Shape> = (0..9)
        .map(|i| {
            let n = i as f32 / 9.0 * 2.0 * PI;
            let k = r.r(0.7, 1.0);
            oval(p(x + n.cos() * 74.0 * s * k, y - 216.0 * s + n.sin() * 62.0 * s * k), 60.0 * s, 54.0 * s)
        })
        .collect();
    let m = Mat::new(["#5fa86a", "#74b45c", "#4f9c7c"][seed as usize % 3]).round(60.0 * s).rough(0.45).flow(0.6, 40.0, 11.0).seed(seed);
    let all: Vec<&Shape> = heap.iter().collect();
    for h in &heap {
        a.contour(h, &m, 7.0);
    }
    a.form(&all, &m, None);
    for i in 0..26 {
        let (n, k) = (r.r(0.0, 2.0 * PI), r.f().sqrt());
        let q = p(x + n.cos() * 88.0 * s * k, y - 214.0 * s + n.sin() * 74.0 * s * k);
        a.brush(
            &arc(q, 20.0 * s, 15.0 * s, 3.3, 5.6),
            &Brush::of(if q[1] < y - 220.0 * s { m.light } else { m.dark }, 10.0 * s).a(0.55).dry(0.3).seed(i),
        );
    }
}
fn near(a: &mut Art) {
    a.style.ink = mixc(a.style.ink, hex("#5a8878"), 0.5);
    ridge(a, 3200.0, 742.0, 24.0, "#7cbc74", "#c8e08c", 3);
    for (i, (x, s)) in
        [(180.0, 1.0), (420.0, 0.7), (1120.0, 1.15), (1330.0, 0.78), (2020.0, 0.9), (2230.0, 1.2), (2900.0, 0.95)].into_iter().enumerate()
    {
        tree(a, x, 752.0, s, i as i32);
    }
}
fn ground(a: &mut Art) {
    let grass = ridge(a, 3900.0, 806.0, 7.0, "#66b05e", "#b4dc74", 5);
    let mut r = Rng::new(9);
    a.clip(&grass, |a| {
        for i in 0..900 {
            let (x, y) = (r.r(-50.0, 3950.0), 800.0 + r.f() * 280.0);
            let k = 0.6 + (y - 800.0) / 280.0;
            let c = hex(["#4c9854", "#8ccc64", "#5aa65a", "#a4d86c"][i % 4]);
            a.brush(
                &line(&[p(x, y), p(x + 3.0 * k, y - 11.0 * k), p(x + 10.0 * k, y - 20.0 * k)]),
                &Brush::of(c, 6.0 * k).a(0.6).taper(0.1, 0.8).seed(i as i32),
            );
        }
    });
    let edge = |y: f32, k: f32| -> Vec<P> { (0..=40).map(|i| p(-60.0 + i as f32 * 101.0, y + 7.0 * (i as f32 * k).sin())).collect() };
    let mut road = edge(866.0, 1.3);
    road.extend(edge(968.0, 1.7).into_iter().rev());
    let road = blob(&road);
    a.obj(&road, &Mat::new("#e8cf9c").shade("#c8a074", "#8c6a5c").lit("#fff0c4").round(16.0).rough(0.4).flow(0.05, 120.0, 10.0), 3.0);
    a.clip(&road, |a| {
        for i in 0..240 {
            let (x, y) = (r.r(0.0, 3900.0), r.r(874.0, 962.0));
            a.brush(
                &line(&[p(x, y), p(x + 50.0, y - 2.0), p(x + r.r(70.0, 160.0), y + 1.0)]),
                &Brush::of(hex(["#f8e4b4", "#d0ac7c"][i % 2]), 8.0).a(0.5).dry(0.4).seed(i as i32),
            );
        }
        for i in 0..70 {
            let q = p(r.r(0.0, 3900.0), r.r(880.0, 958.0));
            a.obj(&oval(q, r.r(4.0, 10.0), r.r(3.0, 6.0)), &Mat::new("#c4b098").round(4.0).seed(i), 1.6);
        }
    });
    for i in 0..110 {
        let (x, y) = (r.r(0.0, 3900.0), if i % 3 == 0 { r.r(820.0, 856.0) } else { r.r(985.0, 1070.0) });
        flower(a, p(x, y), 0.5 + (y - 800.0) / 400.0, i);
    }
}
fn flower(a: &mut Art, q: P, k: f32, i: i32) {
    a.pen(&line(&[q, p(q[0] + 2.0, q[1] + 12.0 * k), p(q[0], q[1] + 24.0 * k)]), 2.6 * k, hex("#3c8450"));
    let c = hex(["#ffffff", "#ffd84c", "#f47c9c", "#8c8cf0"][i as usize % 4]);
    for n in 0..5 {
        let z = n as f32 * 1.257 + i as f32;
        a.tone(&oval(p(q[0] + z.cos() * 6.4 * k, q[1] + z.sin() * 5.6 * k), 4.8 * k, 4.4 * k), c, 1.0);
    }
    a.tone(&oval(q, 3.4 * k, 3.2 * k), hex(if i % 4 == 1 { "#c86c2c" } else { "#ffc83c" }), 1.0);
}
/// Grass and flowers right before the lens.
fn front(a: &mut Art) {
    let mut r = Rng::new(21);
    for i in 0..330 {
        let x = i as f32 * 14.0 + r.r(-9.0, 9.0);
        let high = 40.0 + 76.0 * fbm(x * 0.006, 2.0, 4).powf(1.5) * r.r(0.6, 1.3);
        let c = hex(["#3c8a4c", "#4c9c50", "#68b454", "#357c4a"][i % 4]);
        let blade = line(&[p(x, 1094.0), p(x + 4.0, 1090.0 - high * 0.6), p(x + r.r(-24.0, 30.0), 1088.0 - high)]);
        a.tone(&limb(&blade, |u| 25.0 * (1.0 - u * 0.9), 0.0, 0.5), c, 1.0);
        if i % 15 == 4 {
            flower(a, p(x + 10.0, 1066.0 - high), 1.9, i as i32);
        }
    }
}

// ---- the picture ----

/// How far the camera is, from the place where it stops: it slows down over two beats.
fn camera(b: f32) -> (P, f32) {
    let r = 11.2 - b;
    let gone = if r <= 0.0 {
        0.0
    } else if r < 2.4 {
        r * r / 4.8
    } else {
        r - 1.2
    };
    let out = seg(b, 1.0, 5.4);
    // back far enough to see who cannot keep up, and later up with the hat
    let back = -176.0 * (1.0 - seg(b, 8.4, 11.6));
    let up = 58.0 * seg(b, UP - 0.1, UP + 1.0) * (1.0 - seg(b, LANDS - 0.9, LANDS + 0.4));
    (p(W / 2.0 - PACE * gone + lerp(270.0, back, out), lerp(668.0, H / 2.0 - up, out)), lerp(1.42, 1.0, out))
}
fn scene(t: f32, scale: f32, a: &mut Art) {
    let b = t / BEAT;
    let (c, zoom) = camera(b);
    let s = set(a, scale);
    a.camera(c, zoom);
    // the farther, the less it moves and grows
    let layer = |f: f32| {
        let z = zoom / (1.0 + (zoom - 1.0) * f);
        move |q: P| p(W / 2.0 + (q[0] - c[0]) * z + (c[0] - W / 2.0) * f, H / 2.0 + (q[1] - c[1]) * z + (c[1] - H / 2.0) * f)
    };
    let at = |f: f32, more: f32| {
        let l = layer(f);
        move |q: P| {
            let q = l(q);
            p(q[0] + more, q[1])
        }
    };
    a.lay_at(&s.sky, |q| {
        let q = at(0.05, 190.0)(p(q[0] - t * 5.0, q[1]));
        p(q[0], q[1].max(1.0))
    });
    a.lay_at(&s.far, at(0.25, 520.0));
    a.lay_at(&s.near, at(0.55, 1000.0));
    a.lay_at(&s.ground, at(1.0, WEST));

    let mut order: Vec<usize> = (0..8).collect();
    order.sort_by(|i, j| heroes()[*i].at[1].total_cmp(&heroes()[*j].at[1]));
    for &i in &order {
        let (h, q) = (&heroes()[i], act(i, t));
        if (q.at[0] - c[0]).abs() > W / 2.0 / zoom + 260.0 {
            continue;
        }
        let high = ((h.at[1] - h.who.reach(&q) * h.size - q.at[1]) / 60.0).max(0.0);
        a.soft(
            &oval(p(q.at[0] + 8.0, h.at[1] + 5.0), 120.0 * h.size * (1.0 + 0.6 * (h.who.build - 1.0)), 15.0),
            hex("#5a4058"),
            0.42 / (1.0 + high),
            7.0,
        );
    }
    for &i in &order {
        let (h, q) = (&heroes()[i], act(i, t));
        if (q.at[0] - c[0]).abs() > W / 2.0 / zoom + 260.0 {
            continue;
        }
        let who = Person { hat: if i == WIZARD && b >= UP { None } else { h.who.hat }, ..h.who };
        a.steady(1000 * (i as i32 + 1), |a| {
            if i == GIRL {
                balloon(a, h.who.hand(&q, 1), t);
            }
            who.draw(a, t, |t| act(i, t));
            if i == CUP_ {
                steam(a, &q, t);
            }
        });
    }
    if b >= UP {
        let (at, turn) = hat_at(b);
        a.steady(30_000, |a| heroes()[WIZARD].who.draw_hat(a, at, heroes()[WIZARD].size * lerp(1.0, 1.3, seg(b, UP, LANDS)), turn));
    }
    feathers(a, b);
    a.lay_at(&s.front, at(1.35, WEST + 420.0));
}
fn steam(a: &mut Art, q: &Pose, t: f32) {
    let h = &heroes()[CUP_];
    let head = h.who.face_at(q);
    let from = p(q.at[0], head[1] - 20.0);
    let back = if t < HALTED { 60.0 } else { 60.0 * (1.0 - seg(t, HALTED, HALTED + 1.0)) };
    for k in 0..3 {
        let u = (t * 0.45 + k as f32 / 3.0).fract();
        let way: Vec<P> = (0..7)
            .map(|i| {
                let z = i as f32 / 6.0;
                let up = 110.0 * u + 74.0 * z;
                p(from[0] - 34.0 + 34.0 * k as f32 + 13.0 * (up * 0.045 - t * 1.6 + k as f32 * 2.0).sin() - back * (up / 150.0).powi(2), from[1] - up)
            })
            .collect();
        a.soft(&tube(&line(&way), |z| (5.0 + 17.0 * u) * (z * PI).sin().max(0.05)), [1.0; 3], 0.6 * (u * PI).sin(), 5.0 + 4.0 * u);
    }
}
/// It leaves some of itself behind.
fn feathers(a: &mut Art, b: f32) {
    let u = (b - BUMP) * BEAT;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let from = p(heroes()[BEAR].at[0] - 120.0, 660.0);
    for i in 0..8 {
        let (r, z) = (hash(i, 1, 5), hash(i, 2, 5));
        let fast = 1.0 - (-u * 5.0).exp();
        // up and out, away from the faces
        let x = from[0] + (i as f32 / 7.0 - 0.45) * 250.0 * fast + 12.0 * (u * 7.0 + r * 9.0).sin() * fast;
        let y = from[1] - (170.0 + 170.0 * z) * fast + 120.0 * u * u;
        let k = 1.0 - smooth(0.55, 1.0, u);
        a.with(Aff::at(p(x, y), (u * 5.0 + r * 9.0).cos() * 0.8 + r * 3.0, k.max(0.01), k.max(0.01)), |a| {
            a.obj(
                &blob(&[p(-22.0, 0.0), p(-6.0, -9.0), p(18.0, -5.0), p(24.0, 1.0), p(14.0, 7.0), p(-8.0, 7.0)]),
                &Mat::new("#ffffff").round(8.0).seed(i),
                2.4,
            );
            a.pen(&line(&[p(-30.0, 1.0), p(0.0, 0.0), p(16.0, 1.0)]), 1.6, hex("#b8a8a8"));
        });
    }
}
/// What the camera on its stand sees around the picture: four corners, and a lamp that counts down.
fn finder(a: &mut Art, b: f32) {
    let on = seg(b, 11.8, 12.4) * if b < FLASH { 1.0 } else { 0.0 };
    if on <= 0.0 {
        return;
    }
    let far = 26.0 * (1.0 - on);
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let c = p(W / 2.0 + x * (880.0 + far), H / 2.0 + y * (470.0 + far));
        for (w, m) in [(13.0, [0.1, 0.08, 0.2]), (7.0, [1.0; 3])] {
            let l = Shape { pts: vec![p(c[0] - x * 92.0, c[1]), c, p(c[0], c[1] - y * 92.0)], closed: false };
            a.pen(&l, w, m);
        }
    }
    let last = beeps().into_iter().filter(|v| *v <= b).fold(-9.0, f32::max);
    let k = 1.0 - smooth(0.12, 0.3, b - last);
    let q = p(162.0, 146.0);
    a.tone(&oval(q, 28.0, 28.0), [0.1, 0.08, 0.2], 0.8);
    a.tone(&oval(q, 21.0, 21.0), mixc(hex("#7a2430"), hex("#ff4438"), k), 1.0);
    a.glow(q, 130.0, [1.0, 0.25, 0.2], 0.8 * k);
}
fn beeps() -> Vec<f32> {
    let mut v: Vec<f32> = (0..10).map(|i| 12.0 + i as f32).collect();
    v.extend((0..4).map(|i| 22.0 + i as f32 * 0.5));
    v
}
fn light(a: &mut Art, t: f32) {
    a.time = t;
    a.ambient = [0.46, 0.46, 0.54];
    a.lamps = vec![Lamp { at: [-1400.0, -1500.0, 2600.0], color: [1.0, 0.94, 0.8], power: 0.95, reach: 30000.0 }];
}
/// The picture that was taken, on the table.
fn photo(a: &mut Art, t: f32, scale: f32) {
    static TAKEN: OnceLock<Art> = OnceLock::new();
    let taken = TAKEN.get_or_init(|| {
        let mut s = Art::new(1920, 1080, scale);
        light(&mut s, FLASH * BEAT);
        scene(FLASH * BEAT - 0.02, scale, &mut s);
        s
    });
    static TABLE: OnceLock<Art> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut s = Art::new(2060, 1160, scale);
        light(&mut s, 0.0);
        for i in 0..6 {
            let m = Mat::new(["#a8683e", "#b4744a", "#9c5e3a"][i % 3]).round(8.0).rough(0.4).flow(0.0, 220.0, 9.0).seed(i as i32);
            s.obj(&board(-20.0, i as f32 * 196.0 - 10.0, 2100.0, 194.0, 0.6, i as i32), &m, 5.0);
            for k in 0..14 {
                let (x, y) = (hash(k, i as i32, 1) * 2000.0, i as f32 * 196.0 + 14.0 + hash(k, i as i32, 2) * 160.0);
                s.brush(&line(&[p(x, y), p(x + 160.0, y + 4.0), p(x + 380.0, y - 2.0)]), &Brush::new("#7a4028", 5.0).a(0.4).dry(0.3).seed(k));
            }
        }
        s
    });
    let u = t - FLASH * BEAT;
    let near = 1.0 + 0.012 * u;
    a.lay_at(table, |q| p(1030.0 + (q[0] - 960.0) / near, 580.0 + (q[1] - 540.0) / near));
    // it falls on the table and lies still
    let j = 1.0 + 0.3 * (1.0 - seg(u, 0.0, 0.34)) + 0.012 * squash(u - 0.3);
    let (turn, k) = (lerp(0.07, -0.035, seg(u, 0.0, 0.4)), 0.83 * j * near);
    let to = Aff::at(p(W / 2.0, H / 2.0 + 4.0), turn, k, k);
    let paper = board(-W / 2.0 - 46.0, -H / 2.0 - 46.0, W + 92.0, H + 92.0, 0.0, 1);
    a.soft(&paper.aff(to).mv(16.0 * j, 24.0 * j), hex("#2c1020"), 0.55, 20.0 * j * j);
    a.with(to, |a| {
        a.obj(&paper, &Mat::new("#fffaf0").round(3.0), 3.0);
        let window = board(-W / 2.0, -H / 2.0, W, H, 0.0, 1);
        a.clip(&window, |a| a.lay_at(taken, |q| p(q[0] + W / 2.0, q[1] + H / 2.0)));
        // light runs over the glossy paper once
        let x = lerp(-1500.0, 1700.0, seg(u, 0.5, 1.3));
        a.clip(&window, |a| {
            a.soft(&cut(&[p(x, -700.0), p(x + 190.0, -700.0), p(x - 210.0, 700.0), p(x - 400.0, 700.0)], 0.0, 1), [1.0; 3], 0.24, 40.0)
        });
        a.pen(&window, 2.0, hex("#b8a898"));
    });
}

fn main() {
    Film { width: 1920, height: 1080, fps: 60, seconds: END * BEAT, look: look("painted") }.run(
        |t, scale| {
            let mut a = Art::new(1920, 1080, scale);
            light(&mut a, t);
            let b = t / BEAT;
            if b < FLASH {
                scene(t, scale, &mut a);
                a.camera(p(W / 2.0, H / 2.0), 1.0);
                finder(&mut a, b);
            } else {
                photo(&mut a, t, scale);
            }
            let white = (1.0 - smooth(FLASH + 0.1, FLASH + 0.9, b)) * smooth(FLASH - 0.08, FLASH, b);
            if white > 0.0 {
                a.fill(&board(-20.0, -20.0, W + 40.0, H + 40.0, 0.0, 1), |_| ([1.0, 0.99, 0.95], white));
            }
            a.finish(0.3, 0.03, 0.18, (t * 12.0) as i32);
            a
        },
        || Some(sound()),
    );
}
fn sound() -> Sound {
    let mut s = Sound::new(END * BEAT);
    let at = |b: f32| b * BEAT;
    s.band(Feel::Stroll, 0.0, 120.0, "G C/G D7:3", 0.95);
    s.tune(
        Voice::Clarinet,
        0.0,
        120.0,
        "D5:.5 G5:.5 B5:.5 G5:.5 D5:1 B4:.5 D5:.5 | E5:.5 G5:.5 C6:.5 B5:.5 A5:1 -:1 | D5:.5 F#5:.5 A5:.5 F#5:.5 C6:.5 A5:.5 G5:.5",
        0.78,
    );
    // the whole row in step
    for i in 0..11 {
        s.foot(at(i as f32), 0.35, 0.75, 0.3);
        if i < 10 {
            s.foot(at(i as f32 + 0.5), 0.2, 0.3, 0.1);
        }
    }
    for b in beeps() {
        s.make(at(b), 0.09, -0.5, 0.1, |t, _| (t * 1760.0 * 2.0 * PI).sin() * 0.05 * smooth(0.0, 0.004, t) * (1.0 - smooth(0.06, 0.09, t)));
    }
    // everybody lands, and then the bear
    for i in 0..7 {
        s.foot(at(LAND[i]), 0.4, if i == BEAR { 1.4 } else { 0.5 }, 0.8 - 0.22 * i as f32);
    }
    s.drop(at(LAND[BEAR]), 120.0, 48.0, 0.3, 0.9);
    // nobody moves
    s.play(Voice::Guitar, at(11.0), "G3", 1.0, 0.6, 0.0);
    s.play(Voice::Guitar, at(11.02), "D4", 1.0, 0.5, 0.0);
    for i in 0..3 {
        s.play(Voice::Pizz, at(12.0 + i as f32), ["D4", "D4", "D4"][i], 0.3, 0.5, 0.2);
    }
    // small feet, very fast
    for i in 0..5 {
        s.foot(at(BUMP - (5 - i) as f32 / 3.0), 0.5, 0.35 + 0.1 * i as f32, -0.9 + 0.08 * i as f32);
    }
    s.tune(Voice::Pizz, at(BUMP - 1.5), 120.0, "D4:.25 E4:.25 F#4:.25 A4:.25 C5:.25 D5:.25", 0.7);
    // the push goes through the row, a note for each
    s.slap(at(BUMP), 0.8, -0.6);
    s.drop(at(BUMP), 180.0, 70.0, 0.22, 0.9);
    for (k, n) in ["G4", "A4", "B4", "D5", "E5", "F#5", "A5"].iter().enumerate() {
        let (b, side) = (hit(BEAR - k), -0.6 + 0.2 * k as f32);
        s.play(Voice::MusicBox, at(b) + 0.05, n, 0.5, 0.85, side);
        s.play(Voice::Pizz, at(b) + 0.05, n, 0.3, 0.6, side);
        if k > 0 {
            s.slap(at(b) + 0.04, 0.32, side);
        }
    }
    // the hat: up, over all heads, and down
    s.whoosh(at(UP), 0.7, 380.0, 1700.0, 0.4, [0.8, 0.4]);
    s.swell(at(UP + 0.3), 1.3, "D5 F#5 C6", 0.42);
    s.whoosh(at(LANDS) - 0.55, 0.55, 1500.0, 320.0, 0.34, [-0.3, -0.7]);
    s.drop(at(LANDS), 420.0, 130.0, 0.2, 1.0);
    s.tune(Voice::Clarinet, at(LANDS + 0.5), 120.0, "F#4:.5 D4:.75", 0.66);
    s.drop(at(PUSH + 0.05), 300.0, 640.0, 0.1, 0.6);
    s.tune(Voice::Clarinet, at(PUSH + 0.2), 120.0, "D5:.5 F#5:.5 A5:.5", 0.74);
    // the shutter, and the chord they have all been waiting for
    for (d, hz) in [(0.0, 2600.0), (0.07, 1700.0)] {
        s.knock(at(FLASH) + d, hz, 0.5);
    }
    s.hiss(at(FLASH), 0.16, 0.7, 0.16, 3);
    s.band(Feel::Stroll, at(FLASH), 120.0, "G:3", 0.9);
    s.tune(Voice::Clarinet, at(FLASH), 120.0, "B5:.5 G5:.5 A5:.5 F#5:.5 G5:1.5", 0.78);
    s.slap(at(FLASH) + 0.32, 0.25, 0.0);
    let end = at(FLASH + 3.0);
    for (i, n) in ["G3", "D4", "G4", "B4", "D5"].iter().enumerate() {
        s.play(Voice::Guitar, end - 0.5 + 0.02 * i as f32, n, 1.0, 0.6, 0.0);
    }
    s
}
