//! Looks for what no still picture shows: a hand that jerks, an elbow that jumps to the other side, a part of the picture that changes
//! at once while everything around it goes on calmly. `check` and `critic` use it, and so can your own tests.
use crate::{art::*, geom::*};
use std::sync::atomic::AtomicBool;

/// While it is on, every figure leaves a note of where its joints are.
pub(crate) static NOTES: AtomicBool = AtomicBool::new(false);

/// The joints of one figure in one frame, in its own measures from its hips.
#[derive(Clone, Copy, Debug)]
pub struct Joints {
    pub(crate) who: u32,
    pub(crate) at: [P; 9],
    /// where it is in the frame, 0..1
    pub(crate) place: P,
    /// middle and radius of the head on the sheet, radius 0 if that is not known
    pub(crate) head: (P, f32),
}
pub(crate) const NAMES: [&str; 9] = [
    "the head",
    "the right elbow",
    "the left elbow",
    "the right hand",
    "the left hand",
    "the right fingers",
    "the left fingers",
    "the right foot",
    "the left foot",
];

/// Something that is not smooth: from when to when, what, where in the frame (0..1), and how much: 1 is what one just notices.
#[derive(Clone, Debug)]
pub struct Jerk {
    pub from: f32,
    pub to: f32,
    pub what: String,
    pub at: P,
    pub much: f32,
}

/// `frames[i]` are the figures of frame `i`, in the order in which they were painted. A joint that is not where its way before and after says
/// has jerked.
pub fn jerks(frames: &[Vec<Joints>], fps: f32) -> Vec<Jerk> {
    let mut out: Vec<Jerk> = vec![];
    let most = frames.iter().map(|f| f.len()).max().unwrap_or(0);
    for n in 0..most {
        for (j, name) in NAMES.iter().enumerate() {
            let get = |i: usize| frames[i].get(n);
            let mut last: Option<usize> = None;
            for i in 2..frames.len().saturating_sub(2) {
                let all: Vec<&Joints> = (i - 2..=i + 2).filter_map(get).collect();
                if all.len() < 5 || all.iter().any(|q| q.who != all[2].who) {
                    continue;
                }
                let q = |k: usize| all[k].at[j];
                let away = |z: usize| q(2)[z] - (4.0 * (q(1)[z] + q(3)[z]) - q(0)[z] - q(4)[z]) / 6.0;
                // a quick move may be rougher than a slow one
                let speed = dist(q(0), q(4)) / 4.0;
                let much = away(0).hypot(away(1)) * (60.0 / fps).powi(-2).min(1.0) / (2.2 + 0.12 * speed);
                if much < 1.0 {
                    continue;
                }
                let t = i as f32 / fps;
                match last.filter(|l| t - out[*l].to < 0.2) {
                    Some(l) => {
                        out[l].to = t;
                        out[l].much = out[l].much.max(much);
                    }
                    None => {
                        out.push(Jerk { from: t, to: t, what: format!("a jerk, {name}"), at: all[2].place, much });
                        last = Some(out.len() - 1);
                    }
                }
            }
        }
    }
    out
}

/// `frames[i]` are the places of frame `i` where two pictures of a figure go over into each other: an arm changes from behind the head to
/// before it in full view, and for some frames it is half transparent. Better the arm goes round the head.
pub(crate) fn ghosts(frames: &[Vec<(P, f32)>], fps: f32) -> Vec<Jerk> {
    let mut out: Vec<Jerk> = vec![];
    for (i, f) in frames.iter().enumerate() {
        let t = i as f32 / fps;
        for &(at, share) in f {
            let much = share / 0.0012;
            match out.iter_mut().rev().find(|j| t - j.to < 0.1 && dist(j.at, at) < 0.12) {
                Some(j) => {
                    j.to = t;
                    if much > j.much {
                        (j.much, j.at) = (much, at);
                    }
                }
                None => {
                    out.push(Jerk { from: t, to: t, what: "something shines through while it changes from behind to the front".into(), at, much })
                }
            }
        }
    }
    out.retain(|j| j.much > 1.0);
    out
}

/// Compares small copies of the frames in patches of 8 x 8 pixels.
pub struct Watch {
    w: usize,
    h: usize,
    last: Vec<C>,
    /// for every frame how much every patch has changed since the one before
    change: Vec<Vec<f32>>,
}
const PATCH: usize = 8;
impl Watch {
    pub fn new(w: usize, h: usize) -> Watch {
        Watch { w, h, last: vec![], change: vec![] }
    }
    pub fn see(&mut self, px: &[C]) {
        let (gw, gh) = (self.w / PATCH, self.h / PATCH);
        let mut now = vec![0.0; gw * gh];
        if self.last.len() == px.len() {
            for y in 0..gh * PATCH {
                for x in 0..gw * PATCH {
                    let (a, b) = (px[y * self.w + x], self.last[y * self.w + x]);
                    now[y / PATCH * gw + x / PATCH] +=
                        (0..3).map(|z| (a[z].clamp(0.0, 1.0) - b[z].clamp(0.0, 1.0)).abs()).sum::<f32>() / (3 * PATCH * PATCH) as f32;
                }
            }
        }
        self.last = px.to_vec();
        self.change.push(now);
    }
    /// Most of the picture is another one than in the frame before, and it was not on its way there: a cut, a flash. A camera that flies
    /// changes everything too, but in the frames around as well.
    fn cut(&self, i: usize) -> bool {
        let all = |i: usize| self.change[i].iter().sum::<f32>();
        let mut near: Vec<f32> = (i.saturating_sub(3).max(1)..(i + 4).min(self.change.len())).filter(|k| *k != i).map(all).collect();
        near.sort_by(|a, b| a.total_cmp(b));
        let usual = near.get(near.len() / 2).copied().unwrap_or(0.0);
        self.change[i].iter().filter(|v| **v > 0.04).count() * 3 > self.change[i].len() && all(i) > 2.2 * usual
    }
    /// The first frame of every shot. Give [`jerks`] one shot at a time: across a cut everything jumps.
    pub fn shots(&self) -> Vec<usize> {
        (0..self.change.len()).filter(|i| *i == 0 || self.cut(*i)).collect()
    }
    /// Places where the picture changes at once, while around it, just before and just after it does not. Cuts of the whole picture are left out.
    pub fn pops(&self, fps: f32) -> Vec<Jerk> {
        let (gw, gh) = (self.w / PATCH, self.h / PATCH);
        let mut out: Vec<Jerk> = vec![];
        for i in 2..self.change.len() {
            let now = &self.change[i];
            if self.cut(i) {
                continue;
            }
            // what the patches around it do in the two frames before and after
            let calm = |x: usize, y: usize| {
                let mut most = 0f32;
                for k in [i.wrapping_sub(2), i - 1, i + 1, i + 2] {
                    let Some(v) = self.change.get(k).filter(|_| k > 0) else { continue };
                    for y in y.saturating_sub(1)..(y + 2).min(gh) {
                        for x in x.saturating_sub(1)..(x + 2).min(gw) {
                            most = most.max(v[y * gw + x]);
                        }
                    }
                }
                most
            };
            let (mut sum, mut mid, mut top) = (0.0, p(0.0, 0.0), 0f32);
            for y in 0..gh {
                for x in 0..gw {
                    let v = now[y * gw + x];
                    if v < 0.02 {
                        continue;
                    }
                    let much = v - 2.0 * calm(x, y);
                    if much > 0.012 {
                        sum += much;
                        top = top.max(much);
                        mid = p(mid[0] + much * (x as f32 + 0.5), mid[1] + much * (y as f32 + 0.5));
                    }
                }
            }
            let much = sum / 0.2;
            if much > 1.0 {
                let t = i as f32 / fps;
                out.push(Jerk {
                    from: t,
                    to: t,
                    what: "a jerk, the picture".into(),
                    at: p(mid[0] / sum / gw as f32, mid[1] / sum / gh as f32),
                    much,
                });
            }
        }
        out
    }
}

/// What is wrong with a head in this frame: as bright as what is behind it, cut off by the upper edge. `None` if it is too small to matter or
/// not in the picture.
pub(crate) fn head(a: &Art, j: &Joints) -> Option<[bool; 2]> {
    let (m, r) = j.head;
    let (w, h) = (a.w as f32, a.h as f32);
    if r < 0.035 * h || m[0] < 0.0 || m[1] < -r || m[0] > w || m[1] > h {
        return None;
    }
    let cut = m[1] < 0.9 * r && r < 0.2 * h;
    let mean = |from: f32, to: f32, all: bool| {
        let (mut sum, mut n) = (0.0, 0.0);
        for i in 0..48 {
            let (s, c) = (i as f32 / 48.0 * 2.0 * std::f32::consts::PI).sin_cos();
            // below is the neck, and the body
            if !all && s > 0.45 {
                continue;
            }
            for k in 0..4 {
                let d = r * (from + (to - from) * k as f32 / 3.0);
                let (x, y) = (m[0] + d * c, m[1] + d * s);
                if x >= 0.0 && y >= 0.0 && x < w && y < h {
                    sum += crate::look::grey(a.px[y as usize * a.w + x as usize].map(|v| v.clamp(0.0, 1.0)));
                    n += 1.0;
                }
            }
        }
        if n > 24.0 { sum / n } else { f32::NAN }
    };
    // the face, the edge of the head with the hair, and the ring around it
    let (face, edge, behind) = (mean(0.1, 0.7, true), mean(0.82, 0.98, false), mean(1.3, 1.75, false));
    Some([(face - behind).abs() < 0.13 && (edge - behind).abs() < 0.07, cut])
}
/// Where fault `what` stays with one figure for a second or longer: from and to, in steps of `heads`.
pub(crate) fn spells(heads: &[Vec<(u32, [bool; 2])>], what: usize) -> Vec<(usize, usize)> {
    let mut all: Vec<u32> = heads.iter().flatten().map(|h| h.0).collect();
    all.sort();
    all.dedup();
    let mut out: Vec<(usize, usize)> = vec![];
    for who in all {
        let mut from = None;
        for i in 0..=heads.len() {
            let bad = heads.get(i).is_some_and(|f| f.iter().any(|h| h.0 == who && h.1[what]));
            match (bad, from) {
                (true, None) => from = Some(i),
                (false, Some(k)) => {
                    if i - k >= 5 {
                        out.push((k, i - 1));
                    }
                    from = None;
                }
                _ => {}
            }
        }
    }
    out.sort();
    out
}
#[test]
fn a_head_that_drowns_or_is_cut_off_is_found() {
    use crate::person::*;
    NOTES.store(true, std::sync::atomic::Ordering::Relaxed);
    let who = Person { hair: Mat::new("#a08070"), skin: Mat::new("#c8a088"), ..Person::new() };
    let see = |wall: f32, y: f32| {
        let mut a = Art::new(400, 400, 1.0);
        a.ambient = [1.0; 3];
        a.fill(&board(0.0, 0.0, 400.0, 400.0, 0.0, 1), |_| ([wall; 3], 1.0));
        who.draw(&mut a, 0.0, |_| Pose { at: p(200.0, y), ..Pose::stand(p(200.0, y), 0.4, 0.3) });
        let j = a.bodies[0];
        head(&a, &j).unwrap()
    };
    let [drowns, cut] = see(0.6, 330.0);
    assert!(drowns && !cut);
    assert_eq!(see(0.05, 330.0), [false, false]);
    assert_eq!(see(0.05, 195.0), [false, true]);
    NOTES.store(false, std::sync::atomic::Ordering::Relaxed);
    let bad = |n: usize| vec![vec![(7, [true, false])]; n];
    assert_eq!(spells(&[bad(6), vec![vec![]], bad(3)].concat(), 0), [(0, 5)]);
}
