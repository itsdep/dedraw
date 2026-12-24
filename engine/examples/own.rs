//! Two beings drawn from the ground up on the bones of the engine: a heron with knees that bend the wrong way and a neck like a hose, and a crab with
//! eyes on stalks and six feet that never slide. Nothing on them is ready but the bones, the eyes and the voice. How it works: `references/bodies.md`.
use dedraw::*;
use std::sync::OnceLock;

const W: f32 = 1920.0;
const H: f32 = 1080.0;
const SHORE: f32 = 905.0;
const BLUE: &str = "#7d93b4";

// ---- the heron: the bones of its trunk are its neck, so `lean` lays the head down ----

fn heron(a: &mut Art, b: &Body) {
    let side = b.turn.sin(); // 1 looks to the right: every x of the side view is multiplied by it
    let feather = Mat::new(BLUE).shade("#4d5f8c", "#2c3560").lit("#c4d4e4").rough(0.35).flow(0.5, 60.0, 7.0);
    let pale = Mat::new("#eef0ec").shade("#a9b4cc", "#66719c").rough(0.3).flow(1.4, 60.0, 6.0);
    let leg = Mat::new("#d8a24c").shade("#9c6438", "#5c3438").rough(0.1);
    let dark = Mat::new("#38406a").shade("#262a50", "#181a38").rough(0.25);
    let x = |x: f32, y: f32| p(x * side, y);
    // a leg: the bones say where hip and foot are, `bend` puts the joint on the other side than ours
    let paint_leg = |a: &mut Art, i: usize| {
        let (hip, foot) = (x(-20.0 + 34.0 * i as f32, 20.0), b.leg[i][2]);
        let [h, k, f] = bend(hip, foot, 235.0, 262.0, side);
        a.obj(&tube(&line(&[h, k, f]), |u| lerp(24.0, 15.0, u) + 9.0 * (1.0 - ((u - 0.48) / 0.05).abs()).max(0.0)), &leg.round(8.0), 5.0);
        for toe in [-52.0, 34.0, 66.0] {
            a.obj(&tube(&line(&[f, p(f[0] + toe * 0.6 * side, f[1] + 14.0), p(f[0] + toe * side, f[1] + 30.0)]), |u| lerp(14.0, 7.0, u)), &leg.round(5.0), 4.0);
        }
    };
    paint_leg(a, 1 - b.near);
    // tail and body hang behind the legs, the neck begins in front
    a.obj(&blob(&[x(-190.0, -60.0), x(-330.0, 40.0), x(-360.0, 92.0), x(-300.0, 82.0), x(-150.0, 40.0)]), &dark.round(20.0), 6.0);
    let trunk = blob(&[x(120.0, -86.0), x(60.0, -136.0), x(-90.0, -132.0), x(-220.0, -64.0), x(-262.0, 6.0), x(-160.0, 52.0), x(-10.0, 62.0), x(110.0, 18.0)]);
    a.obj(&trunk, &feather.round(70.0), 6.5);
    // the neck is always as long as it is, so it folds to an S when the head comes near
    let head = b.head.go(p(-46.0 * side, 34.0));
    let neck = rope(x(96.0, -50.0), head, 420.0, side, 2.0);
    let wide = |u: f32| lerp(104.0, 44.0, smooth(0.0, 0.45, u));
    a.contour(&tube(&neck, wide), &pale, 12.0);
    a.form(&[&tube(&neck, wide), &oval(x(70.0, -46.0), 50.0, 46.0)], &pale.round(26.0), None);
    for i in 0..7 {
        // dark strokes down its front
        let u = 0.2 + 0.09 * i as f32;
        let (q, r) = (neck.at(u), neck.at(u + 0.05));
        a.pen(&line(&[p(q[0] + 8.0 * side, q[1]), p(r[0] + 8.0 * side, r[1])]), 6.0, hex("#4a5480"));
    }
    // a wing is an arm: shoulder and wrist come from the bones of the near arm, the feathers hang on it
    let (from, lift) = (x(70.0, -80.0), smooth(120.0, -160.0, b.arm[b.near][2][1] - b.neck[1]));
    let tip = mix2(x(-250.0, 10.0), p(b.arm[b.near][2][0] - 60.0 * side, b.arm[b.near][2][1]), lift);
    let bow = mix2(from, tip, 0.45);
    let ridge = line(&[from, p(bow[0], bow[1] - 46.0), tip]);
    for i in (0..6).rev() {
        let (q, s) = (ridge.at(0.35 + 0.13 * i as f32), 1.0 - 0.07 * i as f32);
        let end = p(q[0] - (110.0 - 60.0 * lift) * s * side, q[1] + (74.0 + 90.0 * lift) * s);
        a.obj(&tube(&line(&[q, mix2(q, end, 0.55), end]), |u| 52.0 * (1.0 - u * u * 0.7)), &dark.seed(i).round(13.0), 4.5);
    }
    a.obj(&tube(&ridge, |u| lerp(112.0, 58.0, u)), &feather.round(34.0).seed(3), 6.0);
    paint_leg(a, b.near);
    // the head: two shapes, one of them a beak that opens with the voice
    let f = &b.pose.face;
    a.with(b.head, |a| {
        let x = |x: f32, y: f32| p(x * side, y);
        for (i, y) in [(0, -34.0), (1, -12.0)] {
            // the crest follows late: `trail` is how far it stays behind
            let end = p(-250.0 * side + 1.6 * b.trail[0], y + 40.0 + 22.0 * i as f32 + 1.6 * b.trail[1]);
            a.obj(&tube(&line(&[x(-30.0, y), p((x(-150.0, 0.0)[0] + end[0]) / 2.0, y - 6.0), end]), |u| lerp(24.0, 7.0, u)), &dark.round(6.0), 5.0);
        }
        for (up, open) in [(false, 0.42 * f.open), (true, -0.16 * f.open)] {
            let beak = if up { vec![x(40.0, -34.0), x(180.0, -8.0), x(372.0, 20.0), x(372.0, 20.0), x(180.0, 20.0), x(40.0, 22.0)] } else { vec![x(40.0, 12.0), x(200.0, 20.0), x(350.0, 22.0), x(350.0, 22.0), x(190.0, 44.0), x(40.0, 46.0)] };
            a.with(Aff::at(x(40.0, 10.0), open * side, 1.0, 1.0), |a| a.obj(&blob(&beak).mv(-40.0 * side, -10.0), &Mat::new("#e8b04c").shade("#b06c38", "#6c3834").round(12.0), 6.0));
        }
        a.obj(&blob(&[x(78.0, -18.0), x(40.0, -66.0), x(-34.0, -76.0), x(-92.0, -36.0), x(-88.0, 26.0), x(-30.0, 62.0), x(44.0, 48.0)]), &pale.round(40.0), 7.0);
        a.obj(&tube(&line(&[x(56.0, -46.0), x(-10.0, -54.0), x(-88.0, -20.0)]), |u| 30.0 * (1.0 - 0.6 * (2.0 * u - 1.0).powi(2))), &dark.round(9.0), 0.0);
        b.eye(a, x(20.0, -16.0), 1.05, side.signum());
    });
}

// ---- the crab: its face is its shell, it goes sideways ----

fn crab(a: &mut Art, b: &Body) {
    let red = Mat::new("#e8603c").shade("#a8323c", "#5c1c38").lit("#ffb07c").rough(0.12);
    let pale = Mat::new("#ffd8a8").shade("#e09468", "#a04c4c").round(16.0).rough(0.1);
    // six feet, each on its own beat; on the ground they stand still while the shell moves on
    let way = b.pose.at[0] / b.pose.size;
    let ground = b.leg[0][2][1].max(b.leg[1][2][1]) + 39.0;
    for i in [2, 1, 0] {
        for s in [-1.0f32, 1.0] {
            let place = p(s * (150.0 + 62.0 * i as f32), ground - 20.0 + 14.0 * i as f32 * 0.5);
            let foot = step(way, 190.0, 0.31 * i as f32 + 0.5 * (s > 0.0) as i32 as f32);
            let hip = b.trunk.go(p(s * (92.0 + 14.0 * i as f32), 6.0 - 26.0 * i as f32));
            let [h, k, f] = bend(hip, p(place[0] + foot[0], place[1] + foot[1]), 118.0, 128.0, -s);
            // two stiff parts with one outline round both
            let (thigh, shin) = (hull([oval(h, 19.0, 19.0), oval(k, 14.0, 14.0)].iter().flat_map(|s| s.pts.clone()).collect()), hull([oval(k, 14.0, 14.0), oval(f, 4.0, 4.0)].iter().flat_map(|s| s.pts.clone()).collect()));
            let m = red.round(12.0).seed(i);
            a.contour(&thigh, &m, 10.0);
            a.contour(&shin, &m, 10.0);
            a.form(&[&shin], &m, None);
            a.form(&[&thigh], &m, None);
        }
    }
    // the stalks swing late
    let eye = [-1.0f32, 1.0].map(|s| {
        let q = b.trunk.go(p(s * 58.0, -262.0 - 34.0 * (b.lids() - 1.0).max(0.0)));
        p(q[0] + 0.8 * b.trail[0], q[1] + 0.5 * b.trail[1])
    });
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        a.obj(&tube(&line(&[b.trunk.go(p(s * 40.0, -140.0)), b.trunk.go(p(s * 44.0, -200.0)), eye[i]]), |_| 26.0), &red.round(9.0), 5.5);
        a.obj(&oval(eye[i], 41.0, 40.0), &red.round(20.0).seed(8), 6.0);
        b.eye(a, eye[i], 1.12, s);
    }
    a.with(b.trunk, |a| {
        let shell = blob(&[p(0.0, -172.0), p(110.0, -158.0), p(186.0, -96.0), p(172.0, -18.0), p(92.0, 34.0), p(0.0, 44.0), p(-92.0, 34.0), p(-172.0, -18.0), p(-186.0, -96.0), p(-110.0, -158.0)]);
        a.obj(&shell, &red.round(64.0), 7.0);
        a.clip(&shell, |a| {
            a.paint(&blob(&[p(-150.0, 0.0), p(-60.0, -26.0), p(60.0, -26.0), p(150.0, 0.0), p(120.0, 70.0), p(-120.0, 70.0)]), &pale);
            for (x, y, r) in [(-112.0, -112.0, 13.0), (-84.0, -136.0, 8.0), (118.0, -108.0, 11.0), (92.0, -134.0, 7.0), (0.0, -146.0, 9.0)] {
                a.tone(&oval(p(x, y), r, r * 0.8), hex("#ffc890"), 0.75);
            }
        });
        // its own mouth: `lips` gives the opening, the colours are ours
        let mouth = b.lips(p(0.0, -62.0), 52.0);
        a.tone(&mouth, hex("#4c1430"), 1.0);
        a.clip(&mouth, |a| a.tone(&oval(p(0.0, -10.0), 30.0, 26.0), hex("#f0787c"), 1.0));
        a.pen(&mouth, 5.5, a.ink);
    });
    for i in [1 - b.near, b.near] {
        // arms end in claws that shut on what is said
        let [_, e, w] = b.arm[i];
        let s = if i == 0 { -1.0 } else { 1.0 };
        a.obj(&tube(&line(&[b.trunk.go(p(s * 150.0, -90.0)), e, w]), |u| lerp(38.0, 32.0, u)), &red.round(13.0).seed(5), 6.0);
        let turn = (b.tip[i][1] - w[1]).atan2(b.tip[i][0] - w[0]);
        let gape = 0.2 + 0.5 * b.pose.own[i];
        a.with(Aff::at(w, turn, 1.0, s), |a| {
            a.with(Aff::at(p(34.0, 0.0), gape, 1.0, 1.0), |a| a.obj(&blob(&[p(0.0, -14.0), p(70.0, -10.0), p(132.0, -34.0), p(132.0, -34.0), p(96.0, 24.0), p(30.0, 36.0), p(-6.0, 20.0)]), &red.round(22.0).seed(6), 6.0));
            a.obj(&blob(&[p(-26.0, 24.0), p(-24.0, -34.0), p(40.0, -66.0), p(112.0, -52.0), p(154.0, -8.0), p(154.0, -8.0), p(84.0, -10.0), p(40.0, 10.0), p(10.0, 32.0)]), &red.round(30.0).seed(7), 6.5);
        });
    }
}

fn bird() -> Person {
    Person { head: 0.62, trunk: 1.3, tall: 1.04, iris: hex("#e0a020"), eyes: 0.95, ..Person::own(heron) }
}
fn pinch() -> Person {
    Person { tall: 0.24, build: 1.9, arm: 0.72, trunk: 0.8, iris: hex("#2c6a78"), ..Person::own(crab).face_on(0.0, -80.0, 1.0) }
}

// ---- what happens ----

fn lines() -> &'static [Talk; 3] {
    static ALL: OnceLock<[Talk; 3]> = OnceLock::new();
    ALL.get_or_init(|| {
        let small = Throat { pitch: 300.0, size: 0.62, nose: 0.4, rough: 0.2, ..Throat::child() };
        let long = Throat { pitch: 118.0, size: 0.9, nose: 0.3, tune: 0.5, ..Throat::old_man() };
        [Talk::words("Nice pole.", 0.0).murmur(&small), Talk::words("That is my leg.", 0.0).murmur(&long), Talk::words("Nice leg.", 0.0).murmur(&small)]
    })
}
const SAID: [f32; 3] = [2.35, 4.75, 7.1];

fn bird_act(t: f32) -> Pose {
    let mut up = Pose::stand(p(1120.0, SHORE), 0.74, -1.3);
    up.legs = [[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]];
    up.at[1] = SHORE - bird().reach(&up) * up.size;
    // one leg is drawn up under the feathers
    up.legs[1] = [0.9, 0.0, 2.0, 0.0];
    up.lean = 0.35;
    up.face = Face { eyes: 0.32, ..Face::CALM };
    let mut wakes = up;
    wakes.face = Face { eyes: 1.0, frown: 0.2, ..Face::CALM }.look(-0.6, 0.6);
    wakes.lean = 0.22;
    let mut down = wakes;
    // the head comes down to the crab: the bones of the trunk are the neck
    down.lean = 1.72;
    down.head = [0.0, 0.75, 0.0];
    down.face = Face { eyes: 0.72, frown: 0.5, ..Face::CALM }.look(-0.8, 0.0);
    let mut stare = down;
    stare.face = Face { eyes: 1.0, brow: 0.6, ..Face::CALM }.look(-0.8, 0.1);
    let q = play(&[(0.0, up), (3.0, up), (3.35, wakes), (3.75, wakes), (4.5, down), (6.6, down), (7.9, down), (8.2, stare), (9.4, stare)], t).alive(t, 0.4);
    lines()[1].on(q, t - SAID[1])
}
/// Where the leg of the heron is, for the elbow that leans on it.
const POLE: f32 = 1085.0;
fn crab_act(t: f32) -> Pose {
    let x = lerp(-260.0, POLE - 225.0, seg(t, 0.2, 1.9)) - 90.0 * seg(t, 5.9, 6.55);
    let who = pinch();
    let rest = |t: f32| {
        let mut q = Pose::stand(p(x, SHORE + 14.0), 0.7, 0.0);
        q.arms = [[0.5, 0.75, 1.3, 0.2, 0.0, 0.0]; 2];
        // numbers of our own: how far the claws are open
        (q.own[0], q.own[1]) = (0.5, 0.5);
        q.face = Face::CALM.look(0.7, 0.0);
        q.alive(t, 0.0)
    };
    let mut lean = rest(t);
    lean.side = 0.12;
    lean.face = Face { smile: 0.7, squint: 0.2, ..Face::CALM }.look(0.2, 0.0);
    who.touch(&mut lean, 1, p(POLE - 36.0, SHORE - 235.0));
    let mut stiff = lean;
    stiff.face = Face { eyes: 1.65, fear: 0.75, open: 0.12, smile: -0.4, ..Face::CALM }.look(0.8, -0.3);
    stiff.side = -0.04;
    stiff.own[1] = 1.0;
    let mut away = rest(t);
    away.face = Face { eyes: 1.25, smile: 0.9, wide: 0.9, ..Face::CALM }.look(0.8, -0.2);
    away.arms = [[1.0, 0.9, 1.9, 0.4, 0.0, 0.0]; 2];
    (away.own[0], away.own[1]) = (1.0, 1.0);
    let q = play(&[(0.0, rest(t)), (1.9, rest(t)), (2.25, lean), (4.7, lean), (4.95, stiff), (5.9, stiff), (6.55, away), (9.4, away)], t);
    let mut q = lines()[2].on(lines()[0].on(q, t - SAID[0]), t - SAID[2]);
    // the claws clap with the words
    for (n, from) in [(0, SAID[0]), (2, SAID[2])] {
        q.own[0] = lerp(q.own[0], 1.0 - lines()[n].at(t - from).open, lines()[n].at(t - from).on);
    }
    q
}

fn beach(a: &mut Art) {
    a.fill(&board(-20.0, -20.0, W + 40.0, 700.0, 0.0, 1), |q| (mixc(mixc(hex("#7a6cb0"), hex("#f0a878"), smooth(0.0, 470.0, q[1])), hex("#ffe0a0"), 0.75 * smooth(430.0, 640.0, q[1])), 1.0));
    a.glow(p(420.0, 560.0), 520.0, [1.0, 0.75, 0.45], 0.7);
    a.tone(&oval(p(420.0, 560.0), 92.0, 92.0), hex("#fff2c4"), 1.0);
    for (x, y, s) in [(1250.0, 210.0, 1.0), (1560.0, 300.0, 0.6), (720.0, 150.0, 0.7)] {
        let puff = [(-150.0, 10.0, 70.0), (-60.0, -22.0, 96.0), (50.0, -8.0, 84.0), (140.0, 14.0, 60.0)].map(|(dx, dy, r): (f32, f32, f32)| oval(p(x + dx * s, y + dy * s), r * s * 1.3, r * s * 0.62));
        a.form(&puff.iter().collect::<Vec<_>>(), &Mat::new("#f6b89c").shade("#b47ca4", "#8a68a8").lit("#ffe8c4").round(40.0).rough(0.3), None);
    }
    // the sea, and sand that is still wet
    a.fill(&board(-20.0, 640.0, W + 40.0, 240.0, 0.0, 2), |q| {
        let wave = fbm(q[0] / 260.0, q[1] / 13.0, 5);
        (mixc(mixc(hex("#4c5c9c"), hex("#c48a94"), smooth(640.0, 860.0, q[1])), hex("#ffdca8"), 0.8 * smooth(0.56, 0.66, wave) * (1.0 - smooth(120.0, 620.0, (q[0] - 420.0).abs()) * 0.8)), 1.0)
    });
    a.fill(&board(-20.0, 800.0, W + 40.0, 320.0, 0.0, 3), |q| {
        let edge = 812.0 + 22.0 * (q[0] / 210.0).sin() + 12.0 * (q[0] / 77.0).sin();
        (mixc(mixc(hex("#d8a08c"), hex("#a86c78"), smooth(820.0, 1090.0, q[1])), hex("#f0c8a0"), 0.35 * fbm(q[0] / 320.0, q[1] / 40.0, 8)), smooth(edge, edge + 5.0, q[1]))
    });
    let foam = line(&(0..=24).map(|i| i as f32 * 84.0 - 40.0).map(|x| p(x, 812.0 + 22.0 * (x / 210.0).sin() + 12.0 * (x / 77.0).sin())).collect::<Vec<_>>());
    a.pen(&foam, 13.0, hex("#fff0e0"));
    for i in 0..26 {
        let q = p(W * hash(i, 1, 4), 880.0 + 190.0 * hash(i, 2, 4));
        a.obj(&oval(q, 7.0 + 9.0 * hash(i, 3, 4), 4.0 + 5.0 * hash(i, 3, 4)), &Mat::new(["#c88c84", "#f0d4b8", "#8c6880"][i as usize % 3]).round(5.0), 3.0);
    }
}

fn scene(t: f32, scale: f32) -> Art {
    static SET: OnceLock<Art> = OnceLock::new();
    let sun = || vec![Lamp { at: [420.0, 300.0, 620.0], color: [1.0, 0.84, 0.62], power: 1.25, reach: 3200.0 }];
    let set = SET.get_or_init(|| {
        let mut s = Art::new(W as usize, H as usize, scale);
        (s.ambient, s.lamps) = ([0.55, 0.5, 0.62], sun());
        beach(&mut s);
        s
    });
    let mut a = Art::new(W as usize, H as usize, scale);
    a.time = t;
    (a.ambient, a.lamps) = ([0.55, 0.5, 0.62], sun());
    let near = smooth(4.3, 5.0, t);
    a.camera(mix2(p(960.0, 540.0), p(930.0, 640.0), near), lerp(1.0, 1.32, near));
    a.lay_at(set, |q| q);
    let q = crab_act(t);
    a.soft(&oval(p(1120.0, SHORE + 4.0), 170.0, 17.0), hex("#4c2c58"), 0.4, 9.0);
    a.soft(&oval(p(q.at[0], SHORE + 16.0), 215.0, 19.0), hex("#4c2c58"), 0.45, 9.0);
    a.steady(1, |a| bird().draw(a, t, bird_act));
    a.steady(2, |a| pinch().draw(a, t, crab_act));
    static FONT: OnceLock<Font> = OnceLock::new();
    let f = FONT.get_or_init(|| Font::find("sans bold"));
    a.camera(p(960.0, 540.0), 1.0);
    a.says(f, "Nice pole.", p(560.0, 400.0), p(760.0, 640.0), 62.0, t - SAID[0], 4.1 - t);
    a.says(f, "That is my leg.", p(330.0, 200.0), p(610.0, 296.0), 66.0, t - SAID[1], 6.5 - t);
    a.says(f, "Nice leg.", p(260.0, 600.0), p(585.0, 690.0), 62.0, t - SAID[2], 9.6 - t);
    a.finish(0.45, 0.04, 0.35, (t * 12.0) as i32);
    a
}

fn score() -> Sound {
    let mut s = Sound::new(9.4);
    s.band(Feel::Lofi, 0.0, 78.0, "F:4 Dm:4 Bb:4 C:4", 0.55);
    for (n, at) in SAID.into_iter().enumerate() {
        s.voice(&lines()[n], at);
    }
    for i in 0..14 {
        s.knock(0.3 + 0.115 * i as f32, 900.0 + 240.0 * (i % 3) as f32, 0.1);
    }
    s
}

fn main() {
    cast(&[("heron", bird(), 0.74), ("crab", pinch(), 0.7)]);
    Film { width: W as usize, height: H as usize, fps: 60, seconds: 9.4, look: look("painted") }.run(scene, || Some(score()));
}
