//! The sheet of the heroes: everybody from all sides, their faces, and all of them as black shapes side by side.
use crate::{art::*, film::*, geom::*, hand::*, person::*, text::*};
use std::sync::Mutex;

static CAST: Mutex<Vec<(String, Person, f32)>> = Mutex::new(vec![]);

/// Name the heroes of the film at the start of `main`: name, person, and the `size` they have beside each other.
/// Then the command `cast out.png` paints all of them, whatever the film does with them.
pub fn cast(who: &[(&str, Person, f32)]) {
    *CAST.lock().unwrap() = who.iter().map(|(n, p, s)| (n.to_string(), *p, *s)).collect();
}

const WIDE: f32 = 1800.0;
const ROW: f32 = 420.0;

/// How high and how wide a being of your own is at size 1: nobody knows but its picture.
fn own_size(who: &Person) -> P {
    const N: usize = 300;
    const K: f32 = 0.09;
    let mut a = Art::new(N, N, 1.0);
    a.track();
    who.draw(&mut a, 0.4, |_| Pose::stand(p(150.0, 270.0), K, 0.6));
    let seen: Vec<P> = a.covered().iter().enumerate().filter(|(_, c)| c[3] > 0.3).map(|(i, _)| p((i % N) as f32, (i / N) as f32)).collect();
    let top = seen.iter().map(|q| q[1]).fold(260.0, f32::min);
    let out = seen.iter().map(|q| (q[0] - 150.0).abs()).fold(1.0, f32::max);
    p((270.0 - top) / K, 2.0 * out / K)
}
/// The size at which somebody fills a cell of the sheet.
fn fits(who: &Person) -> f32 {
    let size = (ROW - 60.0) / high(who);
    if let Kind::Own(_) = who.kind { size.min(290.0 / own_size(who)[1]) } else { size }
}
/// From the ground to the top of the head and what stands on it, at size 1.
fn high(who: &Person) -> f32 {
    if let Kind::Own(_) = who.kind {
        return own_size(who)[0] + 20.0;
    }
    let q = Pose::stand(p(0.0, 0.0), 1.0, 0.0);
    let f = who.on_head(&q);
    let top = match who.kind {
        Kind::Thing(_) => 440.0 + who.reach(&q) * who.tall,
        _ => -f.go(p(0.0, -130.0))[1],
    };
    top + if who.hat.is_some() { 60.0 } else { 0.0 }
        + match who.kind {
            Kind::Human => 0.0,
            Kind::Beast(Beast { coat: Coat::Spines(z), .. }) => 80.0 * z * who.head,
            _ => 50.0,
        }
}

pub(crate) fn paint_cast(path: &str) {
    let all = CAST.lock().unwrap().clone();
    if all.is_empty() {
        stop("the film has not said who is in it. At the start of main: cast(&[(\"anna\", anna(), 0.8), (\"bear\", bear(), 1.0)]);");
    }
    let h = ROW * (all.len() + 1) as f32;
    let mut a = Art::new(WIDE as usize, h as usize, 1.0);
    a.ambient = [0.5, 0.48, 0.55];
    a.lamps = vec![Lamp { at: [200.0, -600.0, 1100.0], color: [1.0, 0.94, 0.84], power: 1.1, reach: 6000.0 }];
    a.fill(&board(-9.0, -9.0, WIDE + 18.0, h + 18.0, 0.0, 1), |_| (hex("#c3ccc8"), 1.0));
    let (f, ink) = (Font::find("sans"), hex("#3a3040"));
    for (r, (name, who, _)) in all.iter().enumerate() {
        let floor = ROW * (r + 1) as f32 - 18.0;
        let size = fits(who);
        for c in 0..4 {
            let mut q = Pose::stand(p(150.0 + 300.0 * c as f32, floor), size, [0.0, 0.6, 1.25, 2.7][c]);
            if c == 1 {
                // a hand up beside the head, not before it
                (q.grip[0], q.face, q.arms[0]) = (OPEN, Face::JOY, [1.6, 1.0, 1.0, 0.6, 0.1, 0.0]);
                let (f, r) = (who.face_at(&q), who.on_head(&q).scale());
                who.touch(&mut q, 0, p(f[0] - 165.0 * r, f[1] - 20.0 * r));
            }
            if c == 2 {
                q = Pose::walk(q.at, size, 1.25, 330.0 * who.tall);
                q.at[0] = 150.0 + 300.0 * c as f32;
                q.at[1] = floor - who.reach(&q) * size;
            }
            one(&mut a, who, q, 10 * r as i32 + c as i32, p(300.0 * c as f32, floor), 300.0);
        }
        for (c, face) in [Face::CALM.look(0.5, 0.0), Face::WOW].into_iter().enumerate() {
            let mut q = Pose::stand(p(0.0, 0.0), 1.0, [0.45, -0.3][c]);
            q.face = face;
            q.size = 1.35 / who.on_head(&q).scale();
            let at = who.face_at(&q);
            let x = 1200.0 + 300.0 * c as f32;
            q.at = p(q.at[0] + x + 150.0 - at[0], q.at[1] + floor - 190.0 - at[1]);
            one(&mut a, who, q, 10 * r as i32 + 5 + c as i32, p(x, floor), 300.0);
        }
        a.words(&f, name, p(150.0, floor - ROW + 44.0), 26.0, ink);
    }
    // who can be told apart as a black shape can be told apart in the film
    let floor = h - 24.0;
    let tall = all.iter().map(|(_, w, s)| high(w) * s).fold(1.0, f32::max);
    let step = WIDE / all.len() as f32;
    let k = ((ROW - 60.0) / tall).min(step / (tall * 0.42));
    for (i, (_, who, s)) in all.iter().enumerate() {
        let mut b = Art::new(WIDE as usize, h as usize, 1.0);
        b.track();
        let q = Pose::stand(p(step * (i as f32 + 0.5), floor), k * s, 0.3);
        who.draw(&mut b, 0.4, |_| q);
        a.lay_dark(&b, ink);
    }
    a.finish(0.3, 0.0, 0.0, 1);
    save(&a, path);
}

fn one(a: &mut Art, who: &Person, q: Pose, id: i32, corner: P, wide: f32) {
    a.clip(&board(corner[0] + 4.0, corner[1] - ROW + 22.0, wide - 8.0, ROW - 4.0, 0.0, 1), |a| {
        a.steady(500 + id, |a| {
            a.soft(&oval(p(q.at[0], corner[1]), 190.0 * q.size, 16.0 * q.size), hex("#2a2438"), 0.35, 6.0);
            who.draw(a, 0.4, |_| q)
        })
    });
}
