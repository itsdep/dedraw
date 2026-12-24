//! A film without a background: she walks in, greets, shows something above her, and walks on. Made to be laid over your own video:
//! `render hero.mov` for an editor, `render out.mp4 --over my.mp4 --at 5` to have it done here.
use dedraw::*;

const END: f32 = 9.0;
const SIZE: f32 = 0.8;
const GROUND: f32 = 1010.0;
/// She walks 480 pixels a second, stops, and walks on.
const PACE: f32 = 480.0;
const STOP: f32 = 1.55;
const GO: f32 = 5.7;
/// How long it takes her to stop and to start.
const EASE: f32 = 0.5;
/// What she shows: put your title or logo here, it comes with her hand.
const THERE: P = [1180.0, 250.0];

fn who() -> Person {
    Person { scarf: Some(Mat::new("#d8483c").rough(0.2)), ..Person::new() }
}

/// How far she has come. A speed that changes softly, summed up, so the feet fit the ground also while she slows down.
fn way(t: f32) -> f32 {
    let ramp = |from: f32| {
        let u = clamp01((t - from) / EASE);
        EASE * (u.powi(3) - u.powi(4) / 2.0) + (t - from - EASE).max(0.0)
    };
    PACE * (t - ramp(STOP) + ramp(GO))
}

/// Where she is and what she does at any second.
fn act(t: f32) -> Pose {
    let who = who();
    let x = way(t) - 200.0;
    // 139 units of advance: she stops with one foot beside the other
    let walk = Pose::walk(p(x, GROUND), SIZE, 1.3, way(t) / SIZE + 139.0);

    // the poses between stopping and going on, each reached at its moment
    let still = |yaw: f32| Pose::stand(p(x, GROUND), SIZE, yaw);
    let face = who.face_at(&still(0.3));
    let mut calm = still(0.35);
    calm.face = Face { smile: 0.8, ..Face::CALM };
    let mut hello = still(0.2);
    hello.face = Face::JOY;
    hello.head = [-0.1, 0.03, 0.12];
    who.touch(&mut hello, 0, p(face[0] - 165.0 * SIZE, face[1] - 40.0 * SIZE));
    hello.grip[0] = OPEN;
    let mut show = still(0.6);
    show.face = Face { open: 0.35, ..Face::JOY }.look(0.8, -0.7);
    show.head = [0.25, 0.24, 0.06];
    show.lean = -0.06;
    who.touch(&mut show, 1, THERE);
    show.grip[1] = POINT;
    // from there she looks back at us, the hand still points
    let mut look = show;
    look.head = [-0.55, 0.05, 0.1];
    look.face = Face::JOY;
    let keys = [(2.0, calm), (2.45, hello), (3.35, hello), (3.85, show), (4.45, show), (4.75, look), (5.2, look), (5.75, calm)];
    let mut q = play(&keys, t).alive(t, 0.0);
    // the hand waves from the elbow, the wrist comes a little later
    let u = seg(t, 2.35, 2.55) * (1.0 - seg(t, 3.3, 3.5));
    q.arms[0][3] += 0.26 * u * (t * 17.0).sin();
    q.arms[0][4] += 0.2 * u * (t * 17.0 - 0.9).sin();

    let moving = 1.0 - seg(t, STOP + 0.2, STOP + EASE + 0.1) + seg(t, GO - 0.05, GO + 0.35);
    let mut out = q.to(&walk, moving);
    out.face = if moving > 0.5 { Face::CALM } else { q.face };
    out
}

fn main() {
    Film { width: 1920, height: 1080, fps: 60, seconds: END, look: look("painted") }.run(
        |t, scale| {
            let mut a = Art::new(1920, 1080, scale);
            a.track(); // nothing is painted behind her, so there is nothing
            a.time = t;
            a.ambient = [0.42, 0.4, 0.46];
            a.lamps = vec![Lamp { at: [500.0, 60.0, 700.0], color: [1.0, 0.95, 0.86], power: 1.0, reach: 2600.0 }];
            a.soft(&oval(p(act(t).at[0] + 20.0, GROUND + 4.0), 150.0, 14.0), hex("#120a1c"), 0.5, 10.0);
            who().draw(&mut a, t, act);
            a.finish(0.3, 0.03, 0.0, (t * 12.0) as i32);
            a
        },
        || None,
    );
}
