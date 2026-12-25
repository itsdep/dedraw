use dedraw::*;
use std::process::Command;

fn picture() -> Art {
    let mut a = Art::new(320, 180, 1.0);
    a.ambient = [0.4; 3];
    a.lamps = vec![Lamp { at: [60.0, 20.0, 200.0], color: [1.0; 3], power: 1.0, reach: 400.0 }];
    a.fill(&board(0.0, 0.0, 320.0, 180.0, 0.0, 1), |_| ([0.5, 0.7, 0.8], 1.0));
    a.obj(&oval(p(160.0, 90.0), 60.0, 50.0), &Mat::new("#d04030").round(40.0), 5.0);
    a
}

#[test]
fn same_picture_every_time() {
    let (mut a, mut b) = (picture(), picture());
    a.finish(0.5, 0.05, 0.4, 1);
    b.finish(0.5, 0.05, 0.4, 1);
    assert!(a.px == b.px);
    assert!(a.px.iter().flatten().all(|v| v.is_finite()));
}

#[test]
fn all_looks_exist_and_differ() {
    let all: Vec<_> = LOOKS
        .iter()
        .map(|n| {
            let l = look(n);
            assert_eq!(l.name, *n);
            format!("{l:?}")
        })
        .collect();
    for i in 0..all.len() {
        for j in 0..i {
            assert_ne!(all[i], all[j]);
        }
    }
}

#[test]
fn letters_have_holes_and_lines_fit() {
    let f = Font::find("sans bold");
    let l = &f.letters("O", p(100.0, 150.0), 120.0)[0];
    assert_eq!(l.lines.len(), 2);
    let mut a = Art::new(200, 200, 1.0);
    a.fill(&board(0.0, 0.0, 200.0, 200.0, 0.0, 1), |_| ([1.0; 3], 1.0));
    a.words(&f, "O", p(100.0, 150.0), 120.0, [0.0; 3]);
    let b = l.body.bounds();
    let mid = a.px[(150.0 + (b[1] + b[3]) / 2.0) as usize * 200 + 100][0];
    assert!(mid > 0.9, "the O is filled");
    assert!(a.px.iter().any(|q| q[0] < 0.1));
    for row in f.wrap("one two three four five six seven", 40.0, 260.0).lines() {
        assert!(f.width(row, 40.0) <= 260.0);
    }
}

#[test]
fn reel_holds_its_drawings() {
    let keys = vec![vec![vec![p(0.0, 0.0), p(10.0, 0.0)]], vec![vec![p(0.0, 50.0), p(10.0, 50.0)]]];
    let r = Reel { keys: &keys, plan: &[(0.0, 0, 0.1), (1.0, 1, 0.2)] };
    let near = |a: &Drawing, b: &Drawing| a[0].iter().zip(&b[0]).all(|(p, q)| dist(*p, *q) < 0.01);
    assert!(near(&r.at(0.9), &keys[0]));
    assert!(near(&r.at(1.5), &keys[1]));
    // what comes later is still on its way
    let d = Reel { keys: &[vec![keys[0][0].clone(); 2], vec![keys[1][0].clone(); 2]], plan: r.plan }.loose(1.1, |n| n as f32 * 0.05);
    assert!(d[0][0][1] > d[1][0][1] + 5.0);
    let whip = r.tail(1.12, 0, 0.05);
    assert!(whip[0][1] > whip[1][1] + 5.0);
}

/// How different two sheets are at the worst point.
fn worst(a: &Art, b: &Art) -> f32 {
    a.px.iter().zip(&b.px).flat_map(|(p, q)| (0..3).map(move |z| (p[z] - q[z]).abs())).fold(0.0, f32::max)
}

#[test]
fn a_painted_set_can_be_filmed_with_a_moving_camera() {
    let set = picture();
    let mut still = Art::new(320, 180, 1.0);
    still.lay_at(&set, |q| q);
    assert!(worst(&still, &set) < 1e-4);
    // the camera goes to the right, the set to the left
    let mut moved = Art::new(320, 180, 1.0);
    moved.camera(p(180.0, 90.0), 1.0);
    moved.lay_at(&set, |q| q);
    assert!((0..180).all(|y| (0..290).all(|x| (0..3).all(|z| (moved.px[y * 320 + x][z] - set.px[y * 320 + x + 20][z]).abs() < 1e-4))));
    // a tracked sheet covers only where something was painted, and brings its light along
    let mut top = Art::new(320, 180, 1.0);
    top.track();
    top.tone(&board(0.0, 0.0, 40.0, 40.0, 0.0, 1), [1.0, 0.0, 0.0], 1.0);
    top.glow(p(260.0, 90.0), 30.0, [1.0; 3], 0.5);
    let mut both = set.clone();
    both.lay_at(&top, |q| q);
    assert!(both.px[20 * 320 + 20][0] > 0.99);
    assert!(both.px[90 * 320 + 260][0] > set.px[90 * 320 + 260][0] + 0.1);
    assert_eq!(both.px[170 * 320 + 160], set.px[170 * 320 + 160]);
}

#[test]
fn in_a_loop_nobody_jumps_at_the_seam() {
    let long = 3.7;
    let at = |t: f32| {
        let mut a = Art::new(240, 260, 1.0);
        (a.time, a.around) = (t, long);
        let who = Person { scarf: Some(Mat::new("#d8483c")), ..Person::new() };
        who.draw(&mut a, t, |_| Pose { wind: p(40.0, 0.0), ..Pose::stand(p(120.0, 250.0), 0.2, 0.4) });
        a
    };
    let moved = |a: &Art, b: &Art| a.px.iter().zip(&b.px).map(|(a, b)| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>()).sum::<f32>();
    let (seam, step) = (moved(&at(long - 0.004), &at(0.004)), moved(&at(1.0), &at(1.3)));
    assert!(seam < 0.2 * step, "{seam} {step}");
}

#[test]
fn a_second_camera_replaces_the_first() {
    let filmed = |times: usize| {
        let mut a = Art::new(320, 180, 1.0);
        (0..times).for_each(|_| a.camera(p(200.0, 100.0), 1.7));
        a.obj(&oval(p(190.0, 90.0), 40.0, 30.0), &Mat::new("#d04030"), 8.0);
        a
    };
    assert!(filmed(1).px == filmed(3).px);
}

#[test]
fn an_eye_that_goes_round_sees_things_where_they_are() {
    let hero = [300.0, 500.0, -200.0];
    for turn in [0.0, 0.9, 2.2, 3.1, 4.6] {
        let eye = Eye::round(hero, 1500.0, turn, 90.0, 1400.0, p(960.0, 560.0));
        // what it goes round stays in its place and keeps its size
        let (at, k) = eye.see(hero).unwrap();
        assert!(dist(at, p(960.0, 560.0)) < 0.5 && (k - 1400.0 / 1500.0).abs() < 0.01, "{at:?} {k}");
        // a point of a flat thing is found again
        let (u, v) = ([400.0, 0.0, 100.0], [0.0, -300.0, 0.0]);
        let spot = std::array::from_fn(|i| hero[i] + 0.3 * u[i] + 0.8 * v[i]);
        let e = eye.plane(eye.see(spot).unwrap().0, hero, u, v).unwrap();
        assert!(dist(e, p(0.3, 0.8)) < 0.01, "{turn} {e:?}");
        // what lies behind the eye is not seen
        assert!(eye.see([hero[0] + 4000.0 * turn.sin(), 500.0, hero[2] + 4000.0 * turn.cos()]).is_none());
    }
    use std::f32::consts::PI;
    // from the front one sees a face, from the right somebody who looks at you when he goes to the right
    let yaw = |turn: f32, heading: f32| Eye::round(hero, 1500.0, turn, 0.0, 1400.0, p(0.0, 0.0)).yaw(heading).cos();
    assert!(yaw(0.0, 0.0) > 0.99 && yaw(PI / 2.0, PI / 2.0) > 0.99 && yaw(PI, 0.0) < -0.99);
}

#[test]
fn a_stamp_looks_like_the_thing_itself() {
    let thing = |a: &mut Art| a.fill(&oval(p(100.0, 100.0), 60.0, 80.0), |_| ([0.2, 0.4, 0.1], 1.0));
    let mut plain = Art::new(320, 180, 1.0);
    plain.with(Aff::at(p(160.0, 90.0), 0.3, 0.5, 0.5).mul(Aff::at(p(-100.0, -100.0), 0.0, 1.0, 1.0)), |a| thing(a));
    let mut put = Art::new(320, 180, 1.0);
    let stamp = Stamp::new(&put, 200.0, 200.0, 1.0, |a| thing(a));
    put.stamp(&stamp, Aff::at(p(160.0, 90.0), 0.3, 0.5, 0.5).mul(Aff::at(p(-100.0, -100.0), 0.0, 1.0, 1.0)), ([1.0; 3], 0.0), 0.0);
    let off = plain.px.iter().zip(&put.px).filter(|(a, b)| (0..3).any(|i| (a[i] - b[i]).abs() > 0.12)).count();
    assert!(off < 60, "{off}");
}

#[test]
fn a_thing_keeps_its_lines_whatever_is_drawn_before_it() {
    let draw = |more: usize| {
        let mut a = Art::new(320, 180, 1.0);
        for _ in 0..more {
            a.pen(&line(&[p(400.0, 0.0), p(500.0, 0.0)]), 3.0, a.ink); // outside of the picture
        }
        a.steady(7, |a| a.obj(&oval(p(160.0, 90.0), 60.0, 50.0), &Mat::new("#d04030"), 8.0));
        a
    };
    assert!(draw(0).px == draw(5).px);
}

#[test]
fn people_turn_and_walk_without_falling_apart() {
    let cloth = Mat::new("#4a6aa0");
    let hats = [Hat::Beanie, Hat::Cap, Hat::Brim, Hat::Cone, Hat::Floppy, Hat::Helmet, Hat::Crown, Hat::Toque, Hat::Helm];
    let styles = [Hair::Bob, Hair::Short, Hair::Long, Hair::Curly, Hair::Tail, Hair::Bald];
    let wears = [Wear::Sweater, Wear::Coat, Wear::Hoodie, Wear::Tee, Wear::Dress, Wear::Robe, Wear::Shell, Wear::Jacket];
    for yaw in [-3.0f32, -1.57, -0.7, 0.0, 0.7, 1.57, 3.0] {
        // every cut and every hat once in every direction, together with changing hair
        for i in 0..16 {
            let (style, wear) = (styles[i % 6], wears[i % 8]);
            let who = Person {
                style,
                wear,
                low: [Low::Pants, Low::Skirt, Low::Shorts, Low::Cargo][i / 4],
                hose: (i % 2 == 0).then_some(cloth),
                hat: (i >= 8).then(|| (hats[i - 8], cloth)),
                beard: true,
                glasses: i % 3 > 0,
                shades: (i % 3 == 0).then_some(cloth),
                scarf: Some(Mat::new("#d8483c")),
                ..Person::new()
            };
            let mut a = Art::new(240, 260, 1.0);
            a.fill(&board(0.0, 0.0, 240.0, 260.0, 0.0, 1), |_| ([1.0; 3], 1.0));
            who.draw(&mut a, 1.3, |z| Pose::walk(p(120.0, 250.0), 0.2, yaw, 500.0 * z));
            assert!(a.px.iter().flatten().all(|v| v.is_finite()));
            // the figure stands in the middle and nothing of it flies about at the edge of the picture
            let ink = |x: usize, y: usize| a.px[y * 240 + x].iter().sum::<f32>() < 2.4;
            assert!((60..240).filter(|y| (100..140).any(|x| ink(x, *y))).count() > 170, "{style:?} {wear:?} {i} {yaw}");
            assert!((0..260).all(|y| !ink(2, y) && !ink(237, y)), "{style:?} {wear:?} {i} {yaw}");
        }
    }
}

/// The lowest row of the picture with something on it, and how much of the picture is covered.
fn covered(who: &Person, q: Pose) -> (f32, usize) {
    let mut a = Art::new(300, 300, 1.0);
    a.fill(&board(0.0, 0.0, 300.0, 300.0, 0.0, 1), |_| ([0.0, 1.0, 0.0], 1.0));
    who.draw(&mut a, 0.0, |_| q);
    assert!(a.px.iter().flatten().all(|v| v.is_finite()));
    let seen: Vec<bool> = a.px.iter().map(|c| dist(p(c[0], c[2]), p(0.0, 0.0)) + 1.0 - c[1] > 0.4).collect();
    let low = (0..300).rev().find(|y| (0..300).any(|x| seen[y * 300 + x])).expect("nobody there");
    (low as f32, seen.iter().filter(|v| **v).count())
}
#[test]
fn whoever_it_is_the_feet_stay_on_the_ground() {
    fn box_of(a: &mut Art, _: f32) {
        a.obj(&card(-100.0, -400.0, 200.0, 400.0, 30.0), &Mat::new("#e8604a"), 5.0);
    }
    let cat = Person::beast(Beast::cat(), "#e08a3c");
    let all = [
        Person::new(),
        cat,
        Person::beast(Beast::duck(), "#f4e8c8"),
        Person::beast(Beast::hedgehog(), "#e8bc8c"),
        Person { trunk: 0.62, wear: Wear::Robe, ..Person::new() },
        Person::beast(Beast::lion(), "#e8aa4c"),
        Person::robot("#a8b4c4", "#6af0e0"),
        Person::thing(Thing { paint: box_of, face: [0.0, -250.0, 1.0], flat: true, arms: p(100.0, -180.0) }),
        Person { wear: Wear::Coat, gaze: Gaze::Dots, jaw: 1.0, long: 1.0, ..Person::new() },
        Person { wear: Wear::Dress, gaze: Gaze::Slim, jaw: -1.0, long: -1.0, ..Person::new() },
    ];
    for (i, who) in all.iter().enumerate() {
        for tall in [0.45, 1.0, 1.2] {
            let who = Person { tall, ..*who };
            for yaw in [0.0, 0.8, 1.5, 2.6, -1.2] {
                for q in [Pose::stand(p(150.0, 270.0), 0.2, yaw), Pose::walk(p(150.0, 270.0), 0.2, yaw, 130.0)] {
                    let (low, area) = covered(&who, q);
                    assert!((low - 270.0).abs() < 9.0, "number {i}, legs {tall}, turned {yaw}: the feet are at {low}");
                    assert!(area > 1500, "number {i} turned {yaw} is only {area} pixels");
                }
            }
        }
    }
}
#[test]
fn a_table_covers_the_body_and_not_the_hands() {
    let table = hex("#00ff00");
    for who in [Person::new(), Person { wear: Wear::Tee, ..Person::new() }, Person::beast(Beast::bear(), "#7a4c34")] {
        for yaw in [0.0, 0.6, -0.9] {
            let mut q = Pose::stand(p(200.0, 0.0), 0.6, yaw);
            q.at = p(200.0, 300.0);
            q.arms = [[0.5, 0.3, 1.0, 0.1, -1.0, 0.0]; 2];
            for (i, x) in [150.0, 250.0].into_iter().enumerate() {
                who.touch(&mut q, i, p(x, 290.0));
            }
            // the table, and something red in the right hand
            let paint = |q: Pose| {
                let (mut a, mut order) = (Art::new(400, 600, 1.0), vec![]);
                let add = |a: &mut Art, gap: Gap| {
                    order.push(gap);
                    match gap {
                        Gap::Table => a.tone(&board(0.0, 262.0, 400.0, 400.0, 0.0, 1), table, 1.0),
                        Gap::Held => a.tone(&oval(who.hand(&q, 0), 4.0, 4.0), hex("#ff0000"), 1.0),
                        _ => {}
                    }
                };
                who.draw_between(&mut a, 0.0, |_| q, add);
                assert_eq!(order, [Gap::Body, Gap::Table, Gap::Neck, Gap::Head, Gap::Held]);
                a
            };
            let is_table = |a: &Art, q: P| (0..3).map(|k| (a.px[q[1] as usize * 400 + q[0] as usize][k] - table[k]).abs()).sum::<f32>() < 0.02;
            let a = paint(q);
            assert!(is_table(&a, p(200.0, 345.0)), "the body shows through the table, turned {yaw}");
            for i in 0..2 {
                assert!(!is_table(&a, who.hand(&q, i)), "hand {i} is under the table, turned {yaw}");
            }
            // an arm that hangs down stays under it, also while the other hand holds something
            q.arms[1] = [0.1, 0.1, 0.2, 0.0, 0.0, 0.0];
            assert!(is_table(&paint(q), who.hand(&q, 1)), "a hanging hand comes through the table, turned {yaw}");
        }
    }
}
#[test]
fn places_on_the_head_are_where_the_head_is() {
    fn box_of(a: &mut Art, _: f32) {
        a.obj(&card(-100.0, -400.0, 200.0, 400.0, 30.0), &Mat::new("#e8604a"), 5.0);
    }
    let thing = Thing { paint: box_of, face: [0.0, -250.0, 1.0], flat: false, arms: p(100.0, -180.0) };
    for who in [Person::new(), Person::beast(Beast::hedgehog(), "#e8bc8c"), Person::thing(thing)] {
        let mut q = Pose::stand(p(500.0, 900.0), 0.5, 0.0);
        let r = who.on_head(&q).scale() * 100.0;
        let (f, n, m) = (who.face_at(&q), who.nose_at(&q), who.mouth_at(&q));
        assert!(f[1] < n[1] && n[1] < m[1] && m[1] < f[1] + r, "from above: middle, nose, lips");
        q.head[0] = 0.8;
        assert!(who.nose_at(&q)[0] > n[0] + r * 0.3, "the nose goes where the head turns");
        let side = |angle: f32| who.around_head(&q, angle, 0.0, 100.0).1;
        assert!(side(0.0) > 0.5 && side(3.1) < -0.5, "the nose is on our side, the back of the head is not");
    }
}
#[test]
fn hips_are_in_the_middle_of_whoever_it_is() {
    for tall in [0.6, 1.0, 1.3] {
        let who = Person { tall, ..Person::new() };
        let q = Pose::stand(p(150.0, 280.0), 0.2, 0.0);
        let up = (280.0 - who.hips(&q)[1]) / (280.0 - who.face_at(&q)[1]);
        assert!((0.3..0.65).contains(&up), "{tall} {up}");
    }
}

#[test]
fn a_hand_finds_its_point() {
    let who = Person::new();
    let mut q = Pose::walk(p(200.0, 0.0), 1.0, 1.5, 200.0);
    let goal = p(q.at[0] + 260.0, q.at[1] - 300.0);
    who.touch(&mut q, 0, goal);
    assert!(dist(who.hand(&q, 0), goal) < 25.0);
}

/// Loudness of a part of one side, from..to in seconds.
fn loud(w: &[f32], from: f32, to: f32) -> f32 {
    let v = &w[(from * RATE) as usize..(to * RATE) as usize];
    (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
}

#[test]
fn sound_is_a_wav_that_does_not_clip() {
    let mut s = Sound::new(1.0);
    for n in ["C3", "E3", "G3"] {
        s.play(Voice::Piano, 0.0, n, 1.0, 1.0, 0.0);
    }
    s.slap(0.5, 9.0, 0.0);
    let w = s.wav();
    assert_eq!(&w[0..4], b"RIFF");
    assert_eq!(w.len(), 44 + 44100 * 4);
    assert!(w[44..].chunks(2).all(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs() < 32000));
}

#[test]
fn a_sound_in_a_circle_has_no_seam() {
    let note = |mut s: Sound| {
        s.play(Voice::Strings, 1.4, "A4", 1.2, 0.8, 0.0);
        s.mix()
    };
    let (ring, plain) = (note(Sound::around(2.0)), note(Sound::new(2.0)));
    let loud = |w: &[f32]| (w.iter().map(|v| v * v).sum::<f32>() / w.len() as f32).sqrt();
    let n = ring[0].len();
    assert!(loud(&ring[0][..8000]) > 0.02 && loud(&plain[0][..8000]) < 1e-4, "what rings over the end is heard at the beginning");
    assert!((ring[0][n - 1] - ring[0][0]).abs() < 0.05, "the end meets the beginning");
    assert!(loud(&ring[0][n - 4000..]) > 0.02, "nothing fades out");
}
const FEELS: [Feel; 11] =
    [Feel::Stroll, Feel::Chase, Feel::Lofi, Feel::Calm, Feel::Dream, Feel::Chip, Feel::Synth, Feel::Beat, Feel::Saloon, Feel::Tension, Feel::Epic];
/// How much of a sound lies in each octave from 40 Hz up, in dB below the whole.
fn octaves(w: &[f32]) -> [f32; 8] {
    let all = loud(w, 0.0, w.len() as f32 / RATE).max(1e-6);
    std::array::from_fn(|k| {
        // two poles below, two above: rough, but the same for everybody
        let (low, high) = ([40.0f32, 80.0].map(|hz| 1.0 - (-std::f32::consts::TAU * hz * 2f32.powi(k as i32) / RATE).exp())).into();
        let mut m = [0.0f32; 4];
        let band: Vec<f32> = w
            .iter()
            .map(|x| {
                m[0] += (x - m[0]) * high;
                m[1] += (m[0] - m[1]) * high;
                m[2] += (m[1] - m[2]) * low;
                m[3] += (m[1] - m[2] - m[3]) * low;
                m[1] - m[2] - m[3]
            })
            .collect();
        (20.0 * (loud(&band, 0.0, w.len() as f32 / RATE) / all).max(1e-3).log10()).max(-45.0)
    })
}
/// What tells two sounds apart: the octaves, how rough and how lively they are, how high.
fn ear(w: &[f32]) -> [f32; 11] {
    let o = octaves(w);
    let move_of = |step: usize| {
        let l: Vec<f32> = w.chunks_exact(step).map(|c| 10.0 * (c.iter().map(|x| x * x).sum::<f32>() / step as f32 + 1e-6).log10()).collect();
        l.windows(2).map(|q| (q[1] - q[0]).abs()).sum::<f32>() / l.len() as f32
    };
    let turns = w.windows(2).filter(|q| q[0] < 0.0 && q[1] >= 0.0).count() as f32 / w.len() as f32 * RATE;
    std::array::from_fn(|i| match i {
        8 => 4.0 * move_of(441),
        9 => 4.0 * move_of(4410),
        10 => 12.0 * turns.max(20.0).log2(),
        i => o[i],
    })
}
fn apart(a: &[f32; 11], b: &[f32; 11]) -> f32 {
    (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / 11.0).sqrt()
}

#[test]
fn every_band_plays_and_keeps_time() {
    for feel in FEELS {
        let mut s = Sound::new(7.0);
        // 120 beats a minute: two bars and a half
        let end = s.band(feel, 0.0, 120.0, "Am7 F+G C/E:2", 0.9);
        assert!((end - 5.0).abs() < 1e-3);
        let [l, r] = s.mix();
        assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 0.9));
        let level = loudness(&[l.clone(), r]);
        assert!((level + 14.0).abs() < 1.0, "{feel:?} is not as loud as the web plays: {level:.1}");
        for t in 0..5 {
            assert!(loud(&l, t as f32, t as f32 + 1.0) > 0.01, "a hole in the music at {t} s");
        }
        // a rest may stand anywhere
        assert!((Sound::new(7.0).band(feel, 0.0, 120.0, "-:2 Am7 - G:2", 0.9) - 6.0).abs() < 1e-3);
    }
}

#[test]
fn no_band_shouts_and_no_two_are_the_same_music() {
    let play = |feel, bpm: f32, chords: &str| {
        let mut s = Sound::new(720.0 / bpm);
        s.band(feel, 0.0, bpm, chords, 0.9);
        s
    };
    let all = FEELS.map(|feel| (feel, play(feel, 100.0, "Am F C")));
    // one can take another feel without mixing the film anew
    for (feel, s) in &all {
        assert!((-25.0..-16.5).contains(&s.level()), "{feel:?} plays at {:.1}", s.level());
    }
    let ears = all.each_ref().map(|(_, s)| ear(&s.mix()[0]));
    for i in 5..FEELS.len() {
        for j in 0..i {
            assert!(apart(&ears[i], &ears[j]) > 1.5, "{:?} sounds like {:?}: {:.1}", FEELS[i], FEELS[j], apart(&ears[i], &ears[j]));
        }
    }
    // two films with one feel: other chords, another way to play them
    for feel in &FEELS[5..] {
        let hits = |chords| {
            let w = play(*feel, 150.0, chords).mix();
            (0..64).map(|i| loud(&w[0], i as f32 * 0.05, i as f32 * 0.05 + 0.05)).collect::<Vec<f32>>()
        };
        // the first two bars have the same chords, so what differs there is the way
        let ways: Vec<Vec<f32>> = ["Am F C", "Am F E", "Am F Em", "Am F D"].map(hits).to_vec();
        let other = ways[1..].iter().map(|w| w.iter().zip(&ways[0]).map(|(a, b)| (a - b).abs()).sum::<f32>() / 64.0).fold(0.0, f32::max);
        assert!(other > 0.008, "{feel:?} is always played in one way: {other}");
    }
}

#[test]
fn the_dice_know_every_music_and_only_chords_that_exist() {
    let mut met = std::collections::HashSet::new();
    for seed in 0..60 {
        let ideas = proposals(seed * 977, 3);
        let feels: Vec<&str> = ideas.iter().map(|i| i.split(',').next().unwrap()).collect();
        assert!(feels[0] != feels[1] && feels[1] != feels[2] && feels[0] != feels[2], "{feels:?}");
        met.extend(feels.iter().map(|f| f.to_string()));
        for idea in &ideas {
            // a name that is not a chord stops the film
            Sound::new(0.1).band(Feel::Chip, 0.0, 6000.0, idea.split('"').nth(1).unwrap(), 0.0);
        }
    }
    assert_eq!(met.len(), FEELS.len());
}

#[test]
fn every_throat_murmurs_in_time_with_the_lips() {
    let text = "Hello! I fixed the button, as you asked. Do you like it?";
    let say = |z: &Throat| {
        let talk = Talk::words(text, 0.0).murmur(z);
        let mut s = Sound::new(talk.seconds() + 0.4);
        s.voice(&talk, 0.1);
        (talk, s.mix()[0].clone())
    };
    let all: Vec<_> = Throat::all().iter().map(|(name, z)| (*name, say(z))).collect();
    for (name, (talk, w)) in &all {
        assert!(w.iter().all(|v| v.is_finite() && v.abs() < 0.95), "{name}");
        let level = loudness(&[w.clone(), w.clone()]);
        assert!((-20.0..-13.0).contains(&level), "{name} is not as loud as a voice: {level:.1}");
        // the ear of the engine, which knows nothing but the sound, has to see the same mouth
        let heard = Talk::hear(w.clone(), "");
        let n = (talk.seconds() * 40.0) as usize;
        let same = (0..n).map(|i| i as f32 / 40.0).filter(|t| (heard.at(t + 0.1).open > 0.2) == (talk.at(*t).open > 0.2)).count();
        assert!(same as f32 > 0.8 * n as f32, "{name}: the lips go with {same} of {n}");
    }
    let ears: Vec<_> = all.iter().map(|(name, (_, w))| (name, ear(w))).collect();
    for i in 0..ears.len() {
        for j in 0..i {
            assert!(apart(&ears[i].1, &ears[j].1) > 1.0, "{} sounds like {}: {:.1}", ears[i].0, ears[j].0, apart(&ears[i].1, &ears[j].1));
        }
    }
    // the same throat twice is the same voice, with another seed another one
    let one = |z: Throat| say(&z).1;
    assert_eq!(one(Throat::man()), one(Throat::man()));
    assert_ne!(one(Throat::man()), one(Throat { seed: 5, ..Throat::man() }));
}

#[test]
fn a_hero_has_the_voice_one_expects() {
    let hz = |who: Person| who.throat().pitch;
    let man = hz(Person { beard: true, ..Person::new() });
    let girl = hz(Person { head: 1.4, ..Person::new() });
    let mouse = hz(Person { head: 1.5, tall: 0.5, trunk: 0.7, ..Person::beast(Beast::mouse(), "#a0a0a8") });
    let bear = hz(Person { build: 1.55, ..Person::beast(Beast::bear(), "#94623f") });
    assert!(bear < man && man < girl && girl < mouse, "{bear} {man} {girl} {mouse}");
    // plain ones, as they come
    let plain = |b: Beast| Person::beast(b, "#94623f").throat();
    assert!(plain(Beast::bear()).pitch < 130.0 && plain(Beast::bear()).rough > 0.6);
    assert!(plain(Beast::mouse()).pitch > 380.0 && plain(Beast::owl()).whistle > 0.5 && plain(Beast::cat()).pitch > 220.0);
    assert!(plain(Beast::dog()).pitch < plain(Beast::rabbit()).pitch);
    assert!(Person::robot("#a9bccb", "#7af4dc").throat().metal > 0.5);
    assert!(Person::beast(Beast::duck(), "#ffdc5c").throat().nose > 0.5);
    assert!(Person { age: 1.0, ..Person::new() }.throat().shake > 0.5);
    let who = Person::new();
    assert_eq!(who.throat(), who.throat());
    assert_ne!(who.throat(), Person { top: Mat::new("#ff0000"), ..Person::new() }.throat(), "two of a kind are two voices");
}

#[test]
fn a_tune_ends_on_its_beat_and_the_room_is_even() {
    for v in [Voice::Guitar, Voice::Piano, Voice::Rhodes, Voice::Strings, Voice::Flute, Voice::Clarinet, Voice::MusicBox, Voice::Pizz, Voice::Bass, Voice::Chip, Voice::ChipBass, Voice::Synth, Voice::Sub, Voice::Honky, Voice::Brass, Voice::Choir] {
        let mut s = Sound::new(4.0);
        assert!((s.tune(v, 0.5, 60.0, "A4:1 -:.5 C#5:.5 | D5:1", 0.8) - 3.5).abs() < 1e-3);
        let [l, r] = s.mix();
        let side = 20.0 * (loud(&l, 0.5, 3.5) / loud(&r, 0.5, 3.5)).log10();
        assert!(side.abs() < 4.0, "all on one side: {side:.1} dB");
    }
}

/// The start film in its own folder, built once for all the tests below. `Clear` has no background, `Broken` one frame that cannot be painted.
#[derive(Clone, Copy)]
enum Kind {
    Start,
    Clear,
    Broken,
}
fn folder(kind: Kind) -> &'static std::path::Path {
    static DIRS: [std::sync::OnceLock<std::path::PathBuf>; 3] = [const { std::sync::OnceLock::new() }; 3];
    DIRS[kind as usize].get_or_init(|| {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(["My film", "See through", "Broken"][kind as usize]);
        let _ = std::fs::remove_dir_all(&dir);
        let new = Command::new(env!("CARGO_BIN_EXE_dedraw")).arg("new").arg(&dir).arg("540x960").output().unwrap();
        assert!(new.status.success(), "{}", String::from_utf8_lossy(&new.stderr));
        if let Kind::Clear = kind {
            let main = dir.join("src/main.rs");
            let text = std::fs::read_to_string(&main).unwrap();
            assert!(text.contains("set(&mut a);"));
            std::fs::write(main, format!("#![allow(dead_code)]\n{}", text.replace("set(&mut a);", "a.track();").replacen("//!", "//", 1))).unwrap();
        }
        if let Kind::Broken = kind {
            let main = dir.join("src/main.rs");
            let text = std::fs::read_to_string(&main).unwrap();
            assert!(text.contains("|t, scale| {"));
            std::fs::write(main, text.replacen("|t, scale| {", "|t, scale| {\nassert!((t - 1.0).abs() > 0.001, \"this frame is broken\");", 1)).unwrap();
        }
        dir
    })
}
fn film() -> &'static std::path::Path {
    folder(Kind::Start)
}

#[test]
fn a_film_finds_the_engine_here_and_on_another_computer() {
    let engine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
    let way = |dir: &std::path::Path| {
        let text = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        let way = text.split("path = \"").nth(1).unwrap().split('"').next().unwrap().to_string();
        assert_eq!(dir.join(&way).canonicalize().unwrap(), engine, "{way}");
        way
    };
    // in one repository with the engine the way is relative: it stays right wherever the repository lies
    let together = film().canonicalize().unwrap().ancestors().any(|d| d.join(".git").exists() && engine.starts_with(d));
    assert_eq!(way(film()).starts_with(".."), together);
    let far = std::env::temp_dir().join(format!("dedraw-far-{}", std::process::id()));
    assert!(Command::new(env!("CARGO_BIN_EXE_dedraw")).arg("new").arg(&far).output().unwrap().status.success());
    assert!(std::path::Path::new(&way(&far)).is_absolute());
    let _ = std::fs::remove_dir_all(&far);
}
fn ask_of(kind: Kind, words: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO"))
        .current_dir(folder(kind))
        .env("CARGO_TARGET_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("target"))
        .args(["run", "--release", "--quiet", "--"])
        .args(words)
        .output()
        .unwrap();
    (out.status.success(), String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).to_string())
}
fn ask(words: &[&str]) -> (bool, String) {
    ask_of(Kind::Start, words)
}
/// The first picture of a video: red, green, blue, how solid. With the size of a row.
fn picture_of(file: &std::path::Path, wide: usize) -> impl Fn(usize, usize) -> [u8; 4] {
    // only its own decoder reads the see-through part of a webm
    let own: &[&str] = if file.extension().is_some_and(|e| e == "webm") { &["-c:v", "libvpx-vp9"] } else { &[] };

    let o = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin"])
        .args(own)
        .arg("-i")
        .arg(file)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
        .output()
        .unwrap();
    let px = o.stdout;
    assert!(px.len() >= wide * 4, "{} has no picture: {}", file.display(), String::from_utf8_lossy(&o.stderr));
    move |x, y| std::array::from_fn(|z| px[(y * wide + x) * 4 + z])
}
fn probe(file: &str, what: &str) -> String {
    let o = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            if what == "codec_type" { "a" } else { "v" },
            "-count_frames",
            "-show_entries",
            &format!("stream={what}"),
            "-of",
            "csv=p=0",
        ])
        .arg(film().join(file))
        .output();
    String::from_utf8_lossy(&o.unwrap().stdout).trim().replace("\r", "")
}

#[test]
fn a_new_film_renders() {
    let (ok, text) = ask(&["render", "v.mp4", "0.5", "1", "2", "--look", "clay"]);
    assert!(ok, "{text}");
    assert_eq!(probe("v.mp4", "width,height,nb_read_frames"), "270,480,60");
}

#[test]
fn odd_sizes_and_gifs_work() {
    // into a folder that is not there yet
    let (ok, text) = ask(&["render", "out/new/odd.mp4", "0.351", "0", "0.25"]);
    assert!(ok, "{text}");
    assert_eq!(probe("out/new/odd.mp4", "width,height"), "190,336");
    let (ok, text) = ask(&["render", "small.gif", "0.3", "0", "0.5"]);
    assert!(ok, "{text}");
    assert_eq!(probe("small.gif", "codec_name,width"), "gif,162");
}

#[test]
fn the_whole_film_has_sound() {
    let (ok, text) = ask(&["render", "whole.mp4", "0.2"]);
    assert!(ok, "{text}");
    assert!(probe("whole.mp4", "codec_type").contains("audio"));
}

#[test]
fn a_film_without_a_background_is_see_through() {
    // 270 wide: the bird stands on the left, nothing is in the upper right corner
    let (wide, bird, corner) = (270, (72, 400), (265, 5));
    for name in ["hero.mov", "hero.webm", "hero.gif"] {
        let (ok, text) = ask_of(Kind::Clear, &["render", name, "0.5", "0", "0.1"]);
        assert!(ok, "{name}: {text}");
        let at = picture_of(&folder(Kind::Clear).join(name), wide);
        assert!(at(corner.0, corner.1)[3] < 4, "{name}: the background is not empty: {:?}", at(corner.0, corner.1));
        let body = at(bird.0, bird.1);
        assert!(body[3] > 250 && body[0] > body[2], "{name}: the bird is not there: {body:?}");
    }
}

#[test]
fn it_lies_over_a_colour_and_over_a_video_with_its_sound() {
    let (ok, text) = ask_of(Kind::Clear, &["render", "green.mp4", "0.5", "0", "0.1", "--over", "#00b140"]);
    assert!(ok, "{text}");
    let at = picture_of(&folder(Kind::Clear).join("green.mp4"), 270)(265, 5);
    assert!((0..3).all(|z| at[z].abs_diff([0, 177, 64][z]) < 9), "not the colour that was asked for: {at:?}");

    let (ok, text) = ask(&["render", "below.mp4", "0.4", "0", "1.5"]);
    assert!(ok, "{text}");
    let below = film().join("below.mp4").to_string_lossy().to_string();
    let (ok, text) = ask_of(Kind::Clear, &["render", "both.mp4", "0.5", "0", "0.5", "--over", &below, "--at", "0.5"]);
    assert!(ok, "{text}");
    let both = folder(Kind::Clear).join("both.mp4").to_string_lossy().to_string();
    assert_eq!(probe(&both, "width,height,nb_read_frames"), "270,480,30");
    assert!(probe(&both, "codec_type").contains("audio"));

    let (ok, text) = ask(&["render", "x.mp4", "0.3", "0", "0.1", "--over", "#00b140"]);
    assert!(!ok && text.contains("a.track()"), "a film with a background cannot lie over anything: {text}");
}

#[test]
fn the_critic_gets_numbers_and_pictures() {
    let (ok, text) = ask(&["render", "judge.mp4", "0.3"]);
    assert!(ok, "{text}");
    let dir = film().join("critic");
    let out = Command::new(env!("CARGO_BIN_EXE_dedraw")).arg("critic").arg(film().join("judge.mp4")).arg(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let report = std::fs::read_to_string(dir.join("report.txt")).unwrap();
    assert!(report.contains("LUFS: good") && report.contains("dBFS: good") && !report.contains("nothing is heard"), "{report}");
    for name in ["story-1.png", "first-second.png", "phone.png", "loop.png"] {
        assert!(dir.join(name).metadata().is_ok_and(|m| m.len() > 5000), "{name} is missing");
    }
}

#[test]
fn mistakes_get_an_answer_and_not_a_crash() {
    for words in [
        &["frame", "abc"][..],
        &["frame", "1", "x.png", "--look", "anime"],
        &["render", "x.mp4", "1", "3", "2"],
        &["render", "x.mp4", "--music", "no.mp3"],
        &["frame", "1", "--look"],
        &["frame", "1", "x.png", "0"],
        &["render", "x.mp4", "-1"],
        &["render", "x.mp4", "1", "nan"],
    ] {
        let (ok, text) = ask(words);
        assert!(!ok && text.contains("error: ") && !text.contains("panicked"), "{words:?}: {text}");
    }
    let away = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    for words in [
        &["new", "no film", "640"][..],
        &["new", "no film", "0x0"],
        &["places", "nowhere", "no.png"],
        &["places", "no.png", "--hour", "noon"],
        &["things", "no.png", "car", "--turn", "left"],
        &["things", "no.png", "car", "--lok", "clay"],
        &["things", "no.png", "car", "--look", "anime"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_dedraw")).current_dir(away).args(words).output().unwrap();
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && text.contains("error: ") && !text.contains("panicked"), "{words:?}: {text}");
    }
    assert!(!away.join("no film").exists());
}

/// One frame of many breaks off: the others wait for it, and once they waited for ever.
#[test]
fn a_broken_frame_ends_the_film_and_does_not_hang_it() {
    ask_of(Kind::Broken, &["help"]);
    for words in [&["render", "x.mp4", "0.1"][..], &["check"], &["sheet", "x.png", "301", "0", "5"]] {
        let (send, done) = std::sync::mpsc::channel();
        std::thread::spawn(move || send.send(ask_of(Kind::Broken, words)));
        let (ok, text) = done.recv_timeout(std::time::Duration::from_secs(60)).unwrap_or_else(|_| panic!("{words:?} hangs"));
        assert!(!ok && text.contains("this frame is broken"), "{words:?}: {text}");
    }
}

#[test]
fn a_colour_may_be_short() {
    assert_eq!(hex("#fff"), [1.0; 3]);
    assert_eq!(hex("#1a8"), hex("#11aa88"));
    assert!(std::panic::catch_unwind(|| hex("#ff8800cc")).is_err());
}

#[test]
fn a_step_of_no_length_is_a_step() {
    assert_eq!([0.9, 1.0, 1.1].map(|x| smooth(1.0, 1.0, x)), [0.0, 1.0, 1.0]);
    assert_eq!(line(&[p(3.0, 4.0)]).at(0.5), p(3.0, 4.0));
}

/// A film may change its look on the way: a layer in one look over a sheet in another.
#[test]
fn a_layer_in_another_look_can_be_laid() {
    for (below, above) in [("engraving", "cartoon"), ("cartoon", "engraving"), ("engraving", "engraving")] {
        let mut a = Art::styled(look(below), 60, 60, 1.0);
        let mut b = Art::styled(look(above), 60, 60, 1.0);
        b.track();
        b.paint(&oval(p(30.0, 30.0), 20.0, 20.0), &Mat::new("#e86040"));
        let bare = a.px[30 * 60 + 30];
        a.lay(&b);
        a.lay_at(&b, |q| q);
        assert_ne!(a.px[30 * 60 + 30], bare, "{above} over {below}");
    }
}

/// The Cyrillic soft sign has no sound: as a word of its own it had no time either, and its caption was gone.
#[test]
fn a_word_without_a_sound_has_its_time() {
    let talk = Talk::words("The letter \u{44c} is soft.", 0.0);
    assert!(talk.text.windows(2).all(|w| w[0].0 <= w[0].1 && w[0].1 <= w[1].0 + 0.001), "{:?}", talk.text);
    assert_eq!(talk.line(talk.text[4].0, 60).unwrap().words.len(), 5);
}

/// A noise that began before the film was once heard as a whole at its first moment, a voice then came too late for its lips.
#[test]
fn what_began_before_the_film_is_heard_from_its_middle() {
    let peak = |s: &Sound| s.wave[0].iter().position(|v| *v != 0.0).map(|i| i as f32 / RATE);
    let mut s = Sound::new(2.0);
    s.make(-1.0, 0.5, 0.0, 0.0, |_, _| 1.0);
    assert_eq!(peak(&s), None);
    s.make(-1.0, 1.5, 0.0, 0.0, |t, _| if t > 1.2 { 1.0 } else { 0.0 });
    assert!((peak(&s).unwrap() - 0.2).abs() < 0.001);
    let mut s = Sound::around(2.0);
    s.make(-0.5, 0.2, 0.0, 0.0, |_, _| 1.0);
    assert!((peak(&s).unwrap() - 1.5).abs() < 0.001);
}

/// A sample that is not a number went round in the room for ever: after it the whole film was silent.
#[test]
fn a_broken_noise_does_not_silence_the_film() {
    let mut s = Sound::new(3.0);
    s.play(Voice::Piano, 0.1, "A4", 1.0, 0.8, 0.0);
    s.make(0.5, 0.2, 0.0, 0.3, |t, _| (t - 0.1).sqrt());
    s.play(Voice::Piano, 1.5, "C5", 1.0, 0.8, 0.0);
    let w = s.mix();
    assert!(w.iter().flatten().all(|v| v.is_finite()) && loud(&w[0], 1.6, 2.2) > 0.01);
}

#[test]
fn the_start_film_passes_the_check() {
    let (ok, text) = ask(&["check"]);
    assert!(ok && text.contains("nothing wrong found"), "{text}");
}

/// A vowel for `long` seconds: a buzz of 120 Hz through two resonances.
fn vowel(low: f32, high: f32, long: f32) -> Vec<f32> {
    let n = (long * RATE) as usize;
    let mut out = vec![0.0; n];
    for (hz, wide, power) in [(low, 80.0, 1.0), (high, 120.0, 0.5)] {
        let r = (-std::f32::consts::PI * wide / RATE).exp();
        let turn = 2.0 * r * (std::f32::consts::TAU * hz / RATE).cos();
        let (mut a, mut b) = (0.0, 0.0);
        for (i, o) in out.iter_mut().enumerate() {
            let y = if i % (RATE as usize / 120) == 0 { 1.0 } else { 0.0 } + turn * a - r * r * b;
            (a, b) = (y, a);
            let edge = (i.min(n - i) as f32 / RATE / 0.03).min(1.0);
            *o += y * power * (1.0 - r) * edge;
        }
    }
    let top = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    out.iter().map(|v| v / top * 0.5).collect()
}

#[test]
fn lips_and_captions_follow_a_voice() {
    let quiet = |long: f32| vec![0.0; (long * RATE) as usize];
    let wave = [quiet(0.4), vowel(750.0, 1200.0, 0.45), quiet(0.5), vowel(280.0, 2300.0, 0.45), quiet(0.4)].concat();
    let talk = Talk::hear(wave, "Ah! Eee.");
    let (first, second) = (talk.when("ah"), talk.when("eee"));
    assert!((first - 0.4).abs() < 0.1 && (second - 1.35).abs() < 0.1, "words at {first} and {second}");
    let (still, ah, ee) = (talk.at(0.15), talk.at(0.62), talk.at(1.58));
    assert!(still.open < 0.1 && ah.open > 0.5, "{still:?} {ah:?}");
    assert!(ee.wide > ah.wide + 0.15 && ee.open < ah.open, "{ah:?} {ee:?}");
    assert_eq!(talk.phrases.len(), 2, "{:?}", talk.phrases);
    assert!(talk.line(0.6, 24).is_some_and(|l| l.words[0].2 == "Ah!") && talk.line(0.1, 24).is_none());
}

#[test]
fn captions_are_about_the_same_length_and_lose_nothing() {
    let text = "Look: first she turns her head, then the shoulders, and only then the paws. A cat! Yes.";
    let talk = Talk::words(text, 0.0);
    let mut lines: Vec<String> = vec![];
    for i in 0..(talk.seconds() * 50.0) as usize {
        if let Some(l) = talk.line(i as f32 / 50.0, 22) {
            let words = l.words.iter().map(|w| w.2.as_str()).collect::<Vec<_>>().join(" ");
            if lines.last() != Some(&words) {
                lines.push(words);
            }
        }
    }
    // nobody has recorded it: it murmurs, and the ear finds the same mouth in that
    let voice = Talk::words(text, 0.0).mumble(200.0);
    let mut s = Sound::new(talk.seconds() + 0.5);
    s.voice(&voice, 0.0);
    let ear = Talk::hear(s.mix()[0].clone(), "");
    let (mut same, mut all) = (0, 0);
    for i in 0..(talk.seconds() * 20.0) as usize {
        let t = i as f32 / 20.0;
        all += 1;
        same += ((ear.at(t).open > 0.2) == (talk.at(t).open > 0.2)) as i32;
    }
    assert!(same as f32 > all as f32 * 0.75, "{same} of {all}");
    assert_eq!(lines.join(" "), text);
    assert!(lines.iter().all(|l| l.chars().count() <= 30), "{lines:#?}");
    assert!(lines[..lines.len() - 2].iter().all(|l| l.chars().count() >= 12), "{lines:#?}");
}

/// "Done!" is shorter than the window of the loudness meter. It once read as silence, was blown up a million times, and the music of the
/// whole film was gone.
#[test]
fn a_short_word_does_not_swallow_the_music() {
    use dedraw::sound::loudness;
    let alone = |talk: &Talk| {
        let mut s = Sound::new(4.0);
        s.voice(talk, 1.0);
        s.level()
    };
    let phrase = alone(&Talk::words("You are absolutely right, my friend!", 0.0).mumble(320.0));
    for word in ["Done!", "You", "right!", "No", "¡Listo!"] {
        let level = alone(&Talk::words(word, 0.0).mumble(320.0));
        assert!((level - phrase).abs() < 4.0, "{word}: {level:.1} LUFS, a phrase has {phrase:.1}");
    }
    let mut s = Sound::new(12.0);
    s.band(Feel::Chase, 0.0, 120.0, "C:4 Am:4 F:4 G:4 C:4 Am:4", 0.5);
    s.voice(&Talk::words("Done!", 0.0).mumble(330.0), 6.0);
    // a recording in which nobody speaks: its hiss must not be blown up either
    s.voice(&Talk::hear((0..RATE as usize).map(|i| ((i * 7919) % 101) as f32 * 1e-7).collect(), ""), 9.0);
    let done = s.mix();
    let part = |from: f32, to: f32| loudness(&std::array::from_fn(|z| done[z][(from * RATE) as usize..(to * RATE) as usize].to_vec()));
    for (from, to) in [(0.0, 5.0), (7.5, 11.0)] {
        assert!((part(from, to) + 14.0).abs() < 4.0, "the music at {from}-{to} s: {:.1} LUFS", part(from, to));
    }
}

/// One crash in a film of music: the limiter takes the blow, the music stays as loud as the web plays it. And the noises are of one family:
/// with the same gain none of them is lost and none of them shouts.
#[test]
fn a_blow_does_not_make_the_film_quiet() {
    use dedraw::sound::loudness;
    let mut s = Sound::new(20.0);
    s.band(Feel::Chase, 0.0, 120.0, "C:4 Am:4 F:4 G:4 C:4 Am:4 F:4 G:4", 0.5);
    s.crash(6.0, 1.0, 1.6, 0.0);
    let level = loudness(&s.mix());
    assert!((level + 14.0).abs() < 1.0, "{level:.1} LUFS");
    let one = |f: &dyn Fn(&mut Sound)| {
        let mut s = Sound::new(1.4);
        f(&mut s);
        s.level()
    };
    let all = [
        ("knock", one(&|s| s.knock(0.0, 330.0, 1.0))),
        ("slap", one(&|s| s.slap(0.0, 1.0, 0.0))),
        ("clang", one(&|s| s.clang(0.0, 420.0, 0.4, 1.0, 0.0))),
        ("crash", one(&|s| s.crash(0.0, 1.0, 1.0, 0.0))),
        ("sack", one(&|s| s.crash(0.0, 0.0, 1.0, 0.0))),
        ("whistle", one(&|s| s.whistle(0.0, 0.5, 2800.0, 1.0, 0.0))),
        ("beep", one(&|s| s.beep(0.0, 880.0, 0.15, 1.0, 0.0))),
        ("slide", one(&|s| s.slide(0.0, 0.5, 1.0, 0.0, |u| 300.0 + 500.0 * u))),
        ("crunch", one(&|s| s.crunch(0.0, 1.0, 0.0))),
        ("keys", one(&|s| s.keys(0.0, 1.3, 9.0, 1.0, 0.0))),
        ("crackle", one(&|s| s.crackle(0.0, 1.3, 1.0, 0.0))),
    ];
    for (name, v) in all {
        println!("{name}: {v:.1} LUFS");
        assert!((-34.0..-9.0).contains(&v), "{name}: {v:.1} LUFS");
    }
}

/// The camera moves by a tenth of a pixel at a time: the level edge of a long thing moves along with it and does not jump.
#[test]
fn a_level_edge_does_not_jump() {
    let grey = |c: [f32; 3]| (c[0] + c[1] + c[2]) / 3.0;
    for line in [0.0, 6.0] {
        // the picture of one column at each step, averaged along the bar
        let look = |i: usize| -> Vec<f32> {
            let mut a = Art::new(300, 60, 1.0);
            a.ambient = [0.5; 3];
            a.lamps = vec![Lamp { at: [100.0, -100.0, 200.0], color: [1.0; 3], power: 1.0, reach: 700.0 }];
            a.fill(&board(0.0, 0.0, 300.0, 60.0, 0.0, 1), |_| ([1.0; 3], 1.0));
            let y = 20.0 + 0.1 * i as f32;
            a.steady(5, |a| a.obj(&Shape { pts: vec![p(-20.0, y), p(320.0, y), p(320.0, y + 19.0), p(-20.0, y + 19.0)], closed: true }, &Mat::new("#c04030").round(8.0), line));
            (0..60).map(|y| (60..240).map(|x| grey(a.px[y * 300 + x])).sum::<f32>() / 180.0).collect()
        };
        let all: Vec<Vec<f32>> = (0..30).map(look).collect();
        // how much changes from one step to the next; the same for every step, if nothing jumps
        let steps: Vec<f32> = all.windows(2).map(|w| w[0].iter().zip(&w[1]).map(|(a, b)| (a - b).abs()).sum()).collect();
        let mean = steps.iter().sum::<f32>() / steps.len() as f32;
        let most = steps.iter().fold(0.0f32, |m, v| m.max(*v));
        println!("line {line}: {:?}", steps.iter().map(|v| (v * 1000.0) as i32).collect::<Vec<_>>());
        assert!(most < mean * 1.8, "line {line}: one step of a tenth of a pixel changes {:.1} times as much as usual", most / mean);
    }
}

/// Muscles make somebody wide and nothing else, and long arms reach over a large head.
#[test]
fn muscles_and_long_arms() {
    let wide = |who: Person| {
        let mut a = Art::new(300, 300, 1.0);
        a.ambient = [1.0; 3];
        who.draw(&mut a, 0.0, |_| Pose::stand(p(150.0, 290.0), 0.24, 0.0));
        let row = |y: usize| (0..300).filter(|x| a.px[y * 300 + x].iter().any(|v| *v > 0.01)).count();
        (130..200).map(row).max().unwrap()
    };
    let usual = Person { wear: Wear::Tank, ..Person::new() };
    let by = |muscle: f32| wide(Person { muscle, ..usual });
    let (thin, fit, big) = (by(0.0), by(0.5), by(1.0));
    assert!(fit as f32 > thin as f32 * 1.1 && big as f32 > fit as f32 * 1.1, "{thin} {fit} {big}");

    let small = Person { trunk: 0.65, ..Person::beast(Beast::mouse(), "#e0a860") };
    let mut q = Pose::stand(p(150.0, 290.0), 0.24, 0.0);
    q.arms[0] = [0.0, 3.1, 0.0, 0.0, 0.0, 0.0];
    let up = |arm: f32| Person { arm, ..small }.arm_at(&q, 0);
    let (usual, long) = (up(1.0), up(1.8));
    let far = |a: [P; 3]| (a[2][0] - a[0][0]).hypot(a[2][1] - a[0][1]);
    assert!((far(long) / far(usual) - 1.8).abs() < 0.25, "{usual:?} {long:?}");
}

/// An edge that lies just outside the picture lights a thing as it would in a wider picture, or the light jumps when the thing comes in.
#[test]
fn the_frame_does_not_change_the_light() {
    let paint = |w: usize, x: f32| {
        let mut a = Art::new(w, 200, 1.0);
        a.ambient = [0.5; 3];
        a.lamps = vec![Lamp { at: [40.0, -40.0, 260.0], color: [1.0, 0.95, 0.88], power: 0.8, reach: 700.0 }];
        a.paint(&board(x, 20.0, 150.0, 160.0, 30.0, 1), &Mat::new("#e0e0e0"));
        a
    };
    for x in [48.0, 52.0, 70.0] {
        let (small, big) = (paint(200, x), paint(400, x));
        let other = (0..200 * 200).filter(|i| (0..3).any(|z| (small.px[*i][z] - big.px[i / 200 * 400 + i % 200][z]).abs() > 0.02)).count();
        assert!(other < 30, "{other} points are lit differently at the frame with the thing at {x}");
    }
}

#[test]
fn speech_begins_and_ends_softly() {
    // the first word is at 0: the mouth must be on its way before it, and nothing may switch on from one frame to the next
    let talk = Talk::words("Go! Now.", 0.0);
    let at = |i: i32| talk.at(i as f32 / 60.0);
    for i in -30..(talk.seconds() * 60.0) as i32 + 30 {
        let (a, b) = (at(i), at(i + 1));
        assert!((a.on - b.on).abs() < 0.13 && (a.open - b.open).abs() < 0.4, "{i}: {a:?} {b:?}");
    }
    assert!(at(-30).on == 0.0 && at((talk.seconds() * 60.0) as i32 + 30).on == 0.0);
}

#[test]
fn a_shape_that_is_not_there_does_not_end_the_film() {
    let mut a = Art::new(200, 200, 1.0);
    let before = a.px.clone();
    let bad = Shape { pts: vec![p(10.0, 10.0), p(f32::NAN, 40.0), p(90.0, 90.0)], closed: true };
    a.obj(&bad, &Mat::new("#ff0000"), 4.0);
    a.tone(&bad, [1.0; 3], 1.0);
    a.pen(&line(&[p(0.0, 0.0), p(f32::INFINITY, 3.0)]), 4.0, [1.0; 3]);
    a.brush(&line(&[p(0.0, 0.0), p(f32::NAN, 3.0)]), &Brush::new("#ffffff", 9.0));
    assert!(a.px == before);
}

#[test]
fn the_tail_of_a_bubble_is_slim_on_every_side() {
    for tip in [p(40.0, 160.0), p(-50.0, -150.0), p(320.0, 20.0), p(-260.0, 130.0)] {
        let b = bubble(p(0.0, 0.0), 400.0, 110.0, tip);
        // halfway from the edge to the tip
        let s = mix2(p(0.0, 0.0), tip, 0.8);
        let away = |q: P| ((q[0] - s[0]) * tip[0] + (q[1] - s[1]) * tip[1]).abs() / dist(tip, p(0.0, 0.0));
        let side = |q: P| ((q[0] - s[0]) * tip[1] - (q[1] - s[1]) * tip[0]) / dist(tip, p(0.0, 0.0));
        let near: Vec<f32> = b.pts.iter().filter(|q| away(**q) < 8.0).map(|q| side(*q)).collect();
        let wide = near.iter().fold(0f32, |m, v| m.max(*v)) - near.iter().fold(0f32, |m, v| m.min(*v));
        assert!(!near.is_empty() && wide < 60.0, "{tip:?}: {wide}");
    }
}

#[test]
fn a_layer_of_sound_can_be_set_as_a_whole() {
    let mut noises = Sound::new(2.0);
    noises.slap(0.5, 0.5, 0.0);
    let mut s = Sound::new(2.0);
    s.lay(&noises, 0.5);
    let (a, b) = (loud(&noises.wave[0], 0.4, 0.8), loud(&s.wave[0], 0.4, 0.8));
    assert!((a / b - 2.0).abs() < 0.01, "{a} {b}");
}
#[test]
fn nobody_sees_through_a_cut() {
    // one sits still in both shots, the other did something quite different before the cut and does so after it
    let who = Person { scarf: Some(Mat::new("#d04030")), ..Person::new() };
    let pet = Person::beast(Beast::dog(), "#b88850");
    let still = |t: f32| Pose::stand(p(200.0, 380.0), 0.4, 0.3 + 0.1 * t);
    let wild = |t: f32| if (1.0..2.0).contains(&t) { still(t) } else { Pose::run(p(200.0 + 90.0 * t, 380.0), 0.4, -1.3, 300.0 * t) };
    let (lies, runs) = (|t: f32| Paws::lie(p(400.0, 380.0), 0.3, 1.3 + 0.1 * t), |t: f32| Paws::gallop(p(400.0, 300.0), 0.3, -1.3, 900.0 * t));
    let one = |t: f32, shot: bool, cut: bool| {
        let mut a = Art::new(600, 400, 1.0);
        if shot {
            a.shot = (1.0, 2.0);
        }
        who.draw(&mut a, t, |t| if cut { wild(t) } else { still(t.clamp(1.0, 1.999)) });
        pet.draw_four(&mut a, t, |t| if cut && !(1.0..2.0).contains(&t) { runs(t) } else { lies(t.clamp(1.0, 1.999)) });
        a
    };
    for t in [1.0, 1.01, 1.99] {
        assert!(worst(&one(t, true, true), &one(t, false, false)) < 0.02, "at {t} the other side of the cut shows");
    }
    assert!(worst(&one(1.01, false, true), &one(1.01, false, false)) > 0.1, "the test sees nothing");
}
#[test]
fn a_cup_comes_to_the_lips() {
    let all = [Person::new(), Person::beast(Beast::fox(), "#d8703c"), Person { head: 1.6, trunk: 0.62, tall: 0.36, arm: 1.6, ..Person::beast(Beast::mouse(), "#c89058") }, Person::robot("#a9bccb", "#7af4dc")];
    for who in &all {
        for yaw in [-1.4, -0.7, 0.0, 0.5, 1.3] {
            let mut q = Pose::stand(p(500.0, 900.0), 0.8, yaw);
            let cup = who.sip(&mut q, 0, p(520.0, 500.0), 0.8, 1.0);
            let (rim, lips) = (cup.go(p(-40.0 * (yaw + q.head[0]).sin(), 0.0)), who.mouth_at(&q));
            assert!((rim[0] - lips[0]).hypot(rim[1] - lips[1]) < 2.0, "{yaw}: {rim:?} {lips:?}");
            let (hand, side) = (who.hand(&q, 0), cup.go(p(0.0, 56.0)));
            assert!((hand[0] - side[0]).hypot(hand[1] - side[1]) < 45.0, "{yaw}: the hand is {hand:?} and not at {side:?}");
        }
    }
}
#[test]
fn a_hand_closes_across_the_handle() {
    let small = Person { head: 1.6, trunk: 0.62, tall: 0.36, arm: 1.6, ..Person::beast(Beast::mouse(), "#c89058") };
    for who in [Person::new(), small] {
        for yaw in [-1.2, -0.5, 0.0, 0.6, 1.2f32] {
            let q = Pose::stand(p(500.0, 900.0), 0.8, yaw);
            let hips = who.hips(&q);
            let at = p(hips[0] + 170.0, hips[1] - 160.0 * who.trunk);
            for along in [0.0, 0.7, 1.57, 2.2] {
                let mut q = q;
                who.grab(&mut q, 1, at, along, 20.0);
                let hand = who.hand(&q, 1);
                assert!((hand[0] - at[0]).hypot(hand[1] - at[1]) < 12.0, "yaw {yaw}, handle {along}: the hand is {hand:?} and not at {at:?}");
            }
        }
    }
}
/// What is on the other side of a body has no points: nothing of it is painted, and nothing falls over.
#[test]
fn an_empty_shape_paints_nothing() {
    let none = Shape { pts: vec![], closed: true };
    for name in LOOKS {
        let mut a = Art::styled(look(name), 60, 60, 1.0);
        let old = a.px.clone();
        let m = Mat::new("#d04030");
        a.obj(&none, &m, 3.0);
        a.bent(&none, &m, 3.0);
        a.contour(&none, &m, 3.0);
        a.tone(&none, [1.0; 3], 1.0);
        a.soft(&none, [1.0; 3], 1.0, 4.0);
        a.pen(&none, 3.0, [1.0; 3]);
        a.brush(&none, &Brush::of([1.0; 3], 5.0));
        a.clip(&none, |a| a.fill(&board(0.0, 0.0, 60.0, 60.0, 0.0, 1), |_| ([1.0; 3], 1.0)));
        assert!(a.px == old, "{name}");
    }
}
/// A badge on the chest is in the middle of it from the front, goes round with the body, and is gone from behind.
#[test]
fn a_badge_stays_on_the_chest() {
    for who in [Person::new(), Person { build: 1.5, muscle: 1.0, wear: Wear::Tee, ..Person::new() }, Person { trunk: 0.6, tall: 0.4, ..Person::robot("#a8b4c4", "#6af0e0") }] {
        let at = |yaw: f32| {
            let q = Pose::stand(p(500.0, 900.0), 0.8, yaw);
            (who.around_body(&q, 0.0, 0.7), who.hips(&q), who.patch(&q, &[(-0.3, 0.6), (0.3, 0.6), (0.3, 0.8), (-0.3, 0.8)]))
        };
        let ((q, z), hips, s) = at(0.0);
        assert!((q[0] - hips[0]).abs() < 20.0 && q[1] < hips[1] && z > 0.99, "{q:?} {z} {hips:?}");
        let b = s.bounds();
        assert!(b[0] < q[0] && b[2] > q[0] && b[1] < q[1] && b[3] > q[1], "the patch lies round the badge");
        let ((r, _), hips, _) = at(1.0);
        assert!(r[0] > hips[0] + 20.0, "turned to the right it is at the right");
        let ((_, z), _, s) = at(2.9);
        assert!(z < -0.8 && s.pts.is_empty(), "from behind it is gone");
    }
}

/// Limbs you draw yourself: as long as they are said to be, and a foot on the ground stays where it is.
#[test]
fn own_limbs_keep_their_measures() {
    for (to, side) in [(p(180.0, 40.0), 1.0), (p(60.0, 210.0), -1.0), (p(900.0, 0.0), 1.0), (p(1.0, 0.0), 1.0)] {
        let [a, k, f] = bend(p(0.0, 0.0), to, 140.0, 110.0, side);
        assert!((dist(a, k) - 140.0).abs() < 0.5 && (dist(k, f) - 110.0).abs() < 0.5, "{to:?}: {k:?} {f:?}");
    }
    let (l, r) = (bend(p(0.0, 0.0), p(200.0, 0.0), 140.0, 110.0, 1.0)[1], bend(p(0.0, 0.0), p(200.0, 0.0), 140.0, 110.0, -1.0)[1]);
    assert!(l[1] > 50.0 && r[1] < -50.0);
    for far in [20.0, 150.0, 290.0] {
        let long: f32 = rope(p(0.0, 0.0), p(far, 30.0), 300.0, 1.0, 2.0).pts.windows(2).map(|e| dist(e[0], e[1])).sum();
        assert!((long - 300.0).abs() < 3.0, "{far}: {long}");
    }
    let mut last = step(0.0, 200.0, 0.3);
    for i in 1..400 {
        let now = step(i as f32, 200.0, 0.3);
        assert!(now[1] <= 0.0 && dist(now, last) < 9.0, "a foot jumps at {i}: {last:?} {now:?}");
        if now[1] == 0.0 && last[1] == 0.0 {
            assert!((last[0] - now[0] - 1.0).abs() < 1e-2, "a foot slides at {i}");
        }
        last = now;
    }
}

fn blot(a: &mut Art, b: &Body) {
    a.with(b.trunk, |a| a.obj(&oval(p(0.0, -160.0), 150.0, 170.0), &Mat::new("#c04848").round(60.0), 6.0));
    b.hand(a, 0);
}
/// A body of one's own does what the others do: it takes things into its hand, its fingers close over them, every gap comes once, the voice opens its mouth.
#[test]
fn a_body_of_your_own_holds_and_speaks() {
    let who = Person { skin: Mat::new("#30c040"), ..Person::own(blot) }.face_on(0.0, -200.0, 1.0);
    let act = |_: f32| {
        let mut q = Pose::stand(p(250.0, 480.0), 0.42, 0.3);
        who.grab(&mut q, 0, p(170.0, 330.0), std::f32::consts::FRAC_PI_2, 24.0);
        q
    };
    let paint = |held: bool| {
        let mut a = Art::new(500, 500, 1.0);
        a.ambient = [1.0; 3];
        let mut gaps = vec![];
        who.draw_between(&mut a, 0.0, act, |a, gap| {
            gaps.push(gap);
            if held && gap == Gap::Held {
                a.tone(&board(158.0, 230.0, 24.0, 200.0, 0.0, 1), hex("#2020e0"), 1.0);
            }
        });
        for g in [Gap::Body, Gap::Table, Gap::Neck, Gap::Head, Gap::Held] {
            assert_eq!(gaps.iter().filter(|h| **h == g).count(), 1, "{g:?} in {gaps:?}");
        }
        a
    };
    let a = paint(true);
    let count = |f: &dyn Fn(&[f32; 3]) -> bool| (0..500 * 500).filter(|i| (i % 500) > 158 && (i % 500) < 182 && (i / 500) > 230 && (i / 500) < 430).filter(|i| f(&a.px[*i])).count();
    let (stick, hand) = (count(&|c| c[2] > 0.4 && c[1] < 0.3), count(&|c| c[1] > c[2] + 0.1));
    assert!(stick > 1500, "the stick is not to be seen: {stick}");
    assert!(hand > 100, "no finger lies over the stick: {hand}");
    let talk = Talk::words("Ah! Oh! Ah!", 0.0);
    let open = (0..60).map(|i| talk.on(act(0.0), i as f32 / 60.0 * talk.seconds()).face.open).fold(0.0, f32::max);
    assert!(open > 0.4, "{open}");
    let m = who.mouth_at(&act(0.0));
    assert!((m[0] - 250.0).abs() < 60.0 && m[1] > 130.0 && m[1] < 260.0, "{m:?}");
}

/// A limb grows out of its body in every look: where it crosses the edge of the body there is no line, and further on it can be told from it.
#[test]
fn a_limb_grows_out_of_its_body() {
    for name in ["painted", "cartoon", "flat", "papercut", "clay", "print"] {
        let mut a = Art::new(600, 600, 1.0);
        a.style = look(name);
        a.ambient = [1.0; 3];
        a.fill(&board(0.0, 0.0, 600.0, 600.0, 0.0, 1), |_| ([0.9; 3], 1.0));
        let m = Mat::new("#d99a2e").round(40.0);
        let body = blob(&[p(200.0, 80.0), p(400.0, 80.0), p(440.0, 300.0), p(400.0, 560.0), p(200.0, 560.0), p(160.0, 300.0)]);
        a.obj(&body, &m, 6.0);
        let bare = a.px.clone();
        let out = line(&[p(230.0, 180.0), p(120.0, 260.0), p(60.0, 180.0)]);
        a.grow(&body, &out, |_| 70.0, &m, 6.0);
        let across = line(&[p(380.0, 180.0), p(390.0, 360.0), p(260.0, 440.0)]);
        a.grow(&body, &across, |_| 70.0, &m, 6.0);
        let light = |px: &[C], v: P| px[v[1] as usize * 600 + v[0] as usize].iter().sum::<f32>();
        let mid = light(&a.px, p(300.0, 200.0));
        for i in 0..=20 {
            let v = out.at(i as f32 / 40.0);
            assert!(light(&a.px, v) > mid * 0.62, "{name}: a line across the root at {v:?}: {} beside {mid}", light(&a.px, v));
        }
        // the lower edge of the arm on the body: a line or a shadow
        let changed = (380..480).filter(|y| (light(&a.px, p(330.0, *y as f32)) - light(&bare, p(330.0, *y as f32))).abs() > mid * 0.08).count();
        assert!(changed > 3, "{name}: nobody sees the arm on the body, {changed} px");
    }
}

/// A hand at the end of a bare arm grows out of it: no dark line across the wrist.
#[test]
fn no_seam_between_an_arm_of_your_own_and_its_hand() {
    fn stick(a: &mut Art, b: &Body) {
        let [s, e, w] = b.arm[0];
        a.obj(&tube(&line(&[s, e, w]), |_| 34.0), &b.who.skin.round(12.0), 6.0);
        b.hand(a, 0);
    }
    let who = Person { skin: Mat::new("#e0c040"), ..Person::own(stick) };
    let mut q = Pose::stand(p(300.0, 560.0), 0.5, 0.0);
    q.arms[0] = [0.0, 1.3, 0.0, 0.0, 0.0, 0.0];
    let mut a = Art::new(600, 600, 1.0);
    a.ambient = [1.0; 3];
    who.draw(&mut a, 0.0, |_| q);
    let [_, e, w] = who.arm_at(&q, 0);
    let palm = who.hand(&q, 0);
    let light = |v: P| {
        let c = a.px[v[1] as usize * 600 + v[0] as usize];
        c[0] + c[1] + c[2]
    };
    let arm = light(mix2(e, w, 0.6));
    for i in 0..=40 {
        let u = i as f32 / 40.0;
        let at = if u < 0.5 { mix2(mix2(e, w, 0.7), w, u * 2.0) } else { mix2(w, palm, u * 2.0 - 1.0) };
        assert!(light(at) > arm * 0.6, "a dark line across the wrist at {u}: {} beside {arm}", light(at));
    }
}

/// Who sits and looks at us has his knees before the hem of his top, also in a coat, and stands up again behind it.
#[test]
fn the_knees_of_a_sitter_come_before_his_belly() {
    for wear in [Wear::Sweater, Wear::Jacket, Wear::Coat] {
        let who = Person { wear, top: Mat::new("#c03020"), legs: Mat::new("#2040c0"), ..Person::new() };
        let blue = |sits: bool, yaw: f32| {
            let mut q = Pose::stand(p(300.0, 560.0), 0.5, yaw);
            q.at = p(300.0, 340.0);
            // his hands are away
            q.arms = [[0.0, 1.4, 0.0, 0.0, 0.0, 0.0]; 2];
            if sits {
                q.legs = [[1.45, 0.05, 1.4, 0.0], [1.45, 0.05, 1.5, 0.0]];
            }
            let mut a = Art::new(600, 600, 1.0);
            a.ambient = [1.0; 3];
            who.draw(&mut a, 0.0, |_| q);
            // above the seat, where a standing one has only the top
            (330..352).flat_map(|y| (200..420).map(move |x| y * 600 + x)).filter(|i| a.px[*i][2] > a.px[*i][0] * 1.5 && a.px[*i][2] > 0.08).count()
        };
        for yaw in [0.0, 0.4, 0.8] {
            assert!(blue(true, yaw) > 900, "{wear:?} {yaw}: knees behind the belly, {} px", blue(true, yaw));
            assert!(blue(false, yaw) < 60, "{wear:?} {yaw}: standing legs before the top, {} px", blue(false, yaw));
        }
    }
}

/// However loud somebody shouts: below his mouth there is still a chin.
#[test]
fn a_wide_open_mouth_stays_in_the_face() {
    for (long, lips) in [(-0.6, None), (0.0, Some(hex("#c8283c"))), (1.0, None)] {
        let who = Person { long, lips, skin: Mat::new("#e0c040"), wear: Wear::Sweater, top: Mat::new("#2040c0"), ..Person::new() };
        for open in [1.2, 1.9] {
            for wide in [0.1, 0.95] {
                let mut q = Pose::stand(p(300.0, 1000.0), 1.0, 0.0);
                q.face = Face { open, wide, ..Face::CALM };
                let mut a = Art::new(600, 600, 1.0);
                a.ambient = [1.0; 3];
                who.draw(&mut a, 0.0, |_| q);
                let head = who.on_head(&q);
                let kind = |y: f32| {
                    let v = head.go(p(0.0, y));
                    let c = a.px[v[1] as usize * 600 + v[0] as usize];
                    // 1 skin, 2 the top, 0 something else
                    if c[0] > c[2] * 2.5 && c[1] > c[2] * 1.6 && c[1] > 0.12 { 1 } else if c[2] > c[0] * 2.0 { 2 } else { 0 }
                };
                // the line of the chin has a grain, so all skin counts and not only one piece of it
                let chin = (110..200).map(|y| kind(y as f32)).take_while(|k| *k != 2).filter(|k| *k == 1).count();
                assert!(chin >= 6, "long {long}, open {open}, wide {wide}: {chin} px of chin below the mouth");
            }
        }
    }
}

/// A pattern lies on the cloth, sleeves and all, and nowhere else.
#[test]
fn a_pattern_covers_the_cloth_with_its_sleeves() {
    for wear in [Wear::Sweater, Wear::Tee, Wear::Coat, Wear::Dress, Wear::Robe, Wear::Tank] {
        let plain = Person { wear, top: Mat::new("#e8e0d0"), skin: Mat::new("#c86a50"), ..Person::new() };
        let mut q = Pose::stand(p(300.0, 780.0), 0.9, 0.3);
        q.arms[1] = [1.4, 0.3, 0.6, 0.0, 0.0, 0.0];
        let shot = |who: &Person| {
            let mut a = Art::new(600, 800, 1.0);
            a.style = look("flat");
            a.ambient = [1.0; 3];
            a.fill(&board(0.0, 0.0, 600.0, 800.0, 0.0, 1), |_| ([0.2, 0.9, 0.3], 1.0));
            who.draw(&mut a, 0.0, |_| q);
            a.px
        };
        let (before, after) = (shot(&plain), shot(&Person { pattern: Some(|a, c| c.stripes(a, 40.0, 20.0, hex("#2030c0"))), ..plain }));
        let blue = |c: &C| c[2] > c[0] * 1.6 && c[2] > c[1] * 1.6;
        let new: Vec<P> = (0..before.len()).filter(|i| blue(&after[*i]) && !blue(&before[*i])).map(|i| p((i % 600) as f32, (i / 600) as f32)).collect();
        for v in &new {
            let c = before[v[1] as usize * 600 + v[0] as usize];
            assert!(!(c[1] > 0.8 && c[0] < 0.3), "{wear:?}: a stripe on the wall at {v:?}");
        }
        let near = |at: P, r: f32| new.iter().filter(|v| dist(**v, at) < r).count();
        let [s, e, w] = plain.arm_at(&q, 1);
        let hips = plain.hips(&q);
        let chest = p(hips[0], hips[1] - 120.0);
        assert!(near(chest, 60.0) > 800, "{wear:?}: {} on the chest", near(chest, 60.0));
        if wear != Wear::Tank {
            // a short sleeve ends before the elbow
            let on = mix2(s, e, if matches!(wear, Wear::Tee | Wear::Dress) { 0.4 } else { 0.7 });
            assert!(near(on, 30.0) > 200, "{wear:?}: {} on the sleeve", near(on, 30.0));
        }
        if matches!(wear, Wear::Sweater | Wear::Coat) {
            assert!(near(mix2(e, w, 0.5), 30.0) > 200, "{wear:?}: {} on the lower sleeve", near(mix2(e, w, 0.5), 30.0));
        }
    }
}

/// The arm of the engine on a trunk of one's own: no hole and no fading where the trunk is narrower than the shoulders, and it follows the pose.
#[test]
fn a_sleeve_grows_on_a_body_of_your_own() {
    fn paint(a: &mut Art, b: &Body) {
        let m = Mat::new("#b8683a").round(40.0);
        let n = b.neck;
        let trunk = blob(&[p(n[0] - 50.0, n[1]), p(n[0] + 50.0, n[1]), p(160.0, 0.0), p(150.0, 150.0), p(-150.0, 150.0), p(-160.0, 0.0)]);
        a.obj(&trunk, &m, 6.0);
        for i in 0..2 {
            b.sleeve(a, i, Some(&trunk), &m);
        }
    }
    let who = Person { wear: Wear::Sweater, skin: Mat::new("#3060e0"), ..Person::own(paint) };
    for lift in [0.2, 1.0, 1.7] {
        let mut q = Pose::stand(p(300.0, 780.0), 0.9, 0.0);
        q.arms = [[lift, 0.9, 0.3, 0.0, 0.0, 0.0]; 2];
        let mut a = Art::new(600, 800, 1.0);
        a.style = look("cartoon");
        a.ambient = [1.0; 3];
        a.fill(&board(0.0, 0.0, 600.0, 800.0, 0.0, 1), |_| ([1.0; 3], 1.0));
        who.draw(&mut a, 0.0, |_| q);
        for i in 0..2 {
            let [s, e, _] = who.arm_at(&q, i);
            for k in 0..=10 {
                let v = mix2(s, e, k as f32 / 10.0);
                let c = a.px[v[1] as usize * 600 + v[0] as usize];
                assert!(c[2] < 0.5 && c[0] < 0.9, "lift {lift}, arm {i}: the wall shines through at {v:?}: {c:?}");
            }
            let hand = who.hand(&q, i);
            let c = a.px[hand[1] as usize * 600 + hand[0] as usize];
            assert!(c[2] > c[0], "lift {lift}: no hand at {hand:?}: {c:?}");
        }
    }
}

/// `arm_on`: an arm for a body that has no bones. It is as long as an arm is, begins at the shoulder it was given, comes where it was sent, follows
/// a place that moves without a jump, and there is no hole in it.
#[test]
fn an_arm_for_a_body_without_bones() {
    let trunk = blob(&[p(230.0, 200.0), p(370.0, 200.0), p(430.0, 350.0), p(450.0, 600.0), p(150.0, 600.0), p(170.0, 350.0)]);
    let m = Mat::new("#b8683a").round(40.0);
    let blue = Mat::new("#3060e0");
    let paint = |who: &Person, r: &Reach, held: bool| {
        let mut a = Art::new(600, 640, 1.0);
        a.style = look("cartoon");
        a.ambient = [1.0; 3];
        a.fill(&board(0.0, 0.0, 600.0, 640.0, 0.0, 1), |_| ([1.0; 3], 1.0));
        a.obj(&trunk, &m, 6.0);
        let k = who.arm_on(&mut a, Some(&trunk), r, |a| if held { a.obj(&card(r.to[0] - 50.0, r.to[1] - 60.0, 100.0, 120.0, 8.0), &Mat::new("#30b040"), 5.0) });
        (a, k)
    };
    let who = Person { wear: Wear::Sweater, top: m, skin: blue, ..Person::new() };
    for arm in 0..2 {
        let side = if arm == 1 { 1.0 } else { -1.0 };
        let from = p(300.0 + 88.0 * side, 254.0);
        let mut last: Option<[P; 4]> = None;
        for i in 0..=48 {
            // round the shoulder: from beside the hip, outside, over the head
            let an = -1.3 + 2.9 * i as f32 / 48.0;
            let to = p(from[0] + side * 200.0 * an.cos(), from[1] - 200.0 * an.sin());
            let (a, [s, e, h, tip]) = paint(&who, &Reach::to(arm, from, to, 0.86, OPEN), false);
            assert!(dist(s, from) < 3.0, "arm {arm}: the shoulder is at {s:?} and not at {from:?}");
            assert!(dist(tip, to) < 14.0, "arm {arm}, {i}: sent to {to:?}, came to {tip:?}");
            assert!(dist(s, e) < 160.0 * 0.87 * 1.12 && dist(e, h) < 146.0 * 0.87 * 1.2, "arm {arm}, {i}: too long, {s:?} {e:?} {h:?}");
            if let Some(q) = last {
                let step = [s, e, h, tip].iter().zip(&q).map(|(x, y)| dist(*x, *y)).fold(0.0, f32::max);
                assert!(step < 40.0, "arm {arm}, {i}: a jump of {step}");
            }
            last = Some([s, e, h, tip]);
            if i % 6 == 0 {
                for k in 0..=10 {
                    let v = mix2(s, e, k as f32 / 10.0);
                    let c = a.px[v[1] as usize * 600 + v[0] as usize];
                    assert!(c[2] < 0.6 && c[0] < 0.95, "arm {arm}, {i}: the wall shines through at {v:?}: {c:?}");
                }
            }
        }
    }
    // a stick that turns in the hand, half round in one second: the elbow goes from high to low on its way, but does not jump
    let mut last: Option<[P; 4]> = None;
    let dry = |r: &Reach| {
        let mut a = Art::new(60, 64, 0.1);
        who.arm_on(&mut a, Some(&trunk), r, |_| {})
    };
    for i in 0..=60 {
        let k = dry(&Reach::grab(1, p(388.0, 254.0), p(485.0, 340.0), 0.86, std::f32::consts::PI * i as f32 / 60.0, 26.0));
        if let Some(q) = last {
            // once on the way the hand turns over, for no wrist bends that far
            let step = [1, 2, 3].map(|j| dist(k[j], q[j]));
            assert!(step[0] < 20.0 && step[1] < 40.0 && step[2] < 40.0, "the stick at {} degrees: a jump of {step:?}", i * 3);
        }
        last = Some(k);
    }
    // a card held against the body: the hand lies on it together with the lower arm, nothing is sawn off at the wrist
    let who = Person { wear: Wear::Tee, ..who };
    let (a, [_, e, h, _]) = paint(&who, &Reach::grab(1, p(388.0, 254.0), p(450.0, 380.0), 0.86, 1.57, 90.0), true);
    for k in [0.6, 0.8, 1.0] {
        let v = mix2(e, h, k);
        let c = a.px[v[1] as usize * 600 + v[0] as usize];
        assert!(c[2] > c[1] && c[2] > c[0], "the lower arm lies under the card at {v:?}: {c:?}");
    }
    // gloves: the hand has their colour, and a cuff covers the end of the sleeve
    let who = Person { wear: Wear::Coat, gloves: Some(Mat::new("#30b040")), ..who };
    let (a, [_, e, h, tip]) = paint(&who, &Reach::to(1, p(388.0, 254.0), p(540.0, 400.0), 0.86, OPEN), false);
    for v in [tip, mix2(e, h, 0.85)] {
        let c = a.px[v[1] as usize * 600 + v[0] as usize];
        assert!(c[1] > c[0] && c[1] > c[2], "no glove at {v:?}: {c:?}");
    }
}
