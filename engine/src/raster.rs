//! Shapes to masks: coverage of every pixel, distance to the edge, blur.
use crate::geom::*;

pub struct Mask {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub a: Vec<f32>,
}
impl Mask {
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> f32 {
        let (i, j) = (x - self.x, y - self.y);
        if i < 0 || j < 0 || i >= self.w || j >= self.h {
            0.0
        } else {
            self.a[(j * self.w + i) as usize]
        }
    }
}

/// Lines in every row of pixels. With few of them a level edge jumps when the camera moves slowly.
const SUB: i32 = 16;
/// A shape with a point that is not a number cannot be painted. It is left out, and the film is told where it asked for it, once for each place:
/// mostly it is a division by nothing, a root of a minus, `acos` of more than one.
pub(crate) fn lost(place: &'static std::panic::Location<'static>) {
    static SAID: std::sync::Mutex<Vec<(&str, u32)>> = std::sync::Mutex::new(vec![]);
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if !said.contains(&(place.file(), place.line())) {
        said.push((place.file(), place.line()));
        eprintln!("{}:{}: this shape has a point that is not a number (NaN or infinite), it is not painted", place.file(), place.line());
    }
}
#[track_caller]
pub(crate) fn raster(s: &Shape, view: &Aff, w: usize, h: usize) -> Option<Mask> {
    raster_all(&[s], view, w, h, 0)
}
/// Several overlapping shapes as one mass without seams, with `more` pixels of what lies outside the picture.
#[track_caller]
pub(crate) fn raster_all(all: &[&Shape], view: &Aff, w: usize, h: usize, more: i32) -> Option<Mask> {
    if all.iter().any(|s| s.pts.iter().any(|v| view.go(*v).iter().any(|c| !c.is_finite()))) {
        lost(std::panic::Location::caller());
        return None;
    }
    let qs: Vec<Vec<P>> = all
        .iter()
        .map(|s| {
            let mut q: Vec<P> = s.pts.iter().map(|v| view.go(*v)).collect();
            let area: f32 = (0..q.len()).map(|i| q[i][0] * q[(i + 1) % q.len()][1] - q[i][1] * q[(i + 1) % q.len()][0]).sum();
            if all.len() > 1 && area < 0.0 {
                q.reverse(); // all run the same way round, or they would cut holes into each other
            }
            q
        })
        .collect();
    let b = Shape { pts: qs.concat(), closed: true }.bounds();
    let (x0, y0) = ((b[0].floor() as i32 - 1).max(-more), (b[1].floor() as i32 - 1).max(-more));
    let (x1, y1) = ((b[2].ceil() as i32 + 1).min(w as i32 + more), (b[3].ceil() as i32 + 1).min(h as i32 + more));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (mw, mh) = (x1 - x0, y1 - y0);
    let mut a = vec![0f32; (mw * mh) as usize];
    let mut rows: Vec<Vec<(f32, i32)>> = vec![vec![]; (mh * SUB) as usize];
    for (p0, p1) in qs.iter().flat_map(|q| (0..q.len()).map(move |i| (q[i], q[(i + 1) % q.len()]))) {
        if p0[1] == p1[1] {
            continue;
        }
        let (lo, hi, d) = if p0[1] < p1[1] { (p0, p1, 1) } else { (p1, p0, -1) };
        let f = |y: f32| (y - y0 as f32) * SUB as f32 - 0.5;
        let (j0, j1) = (f(lo[1]).ceil().max(0.0) as i32, (f(hi[1]).ceil() as i32).min(mh * SUB));
        for j in j0..j1 {
            let y = y0 as f32 + (j as f32 + 0.5) / SUB as f32;
            rows[j as usize].push((lo[0] + (y - lo[1]) / (hi[1] - lo[1]) * (hi[0] - lo[0]) - x0 as f32, d));
        }
    }
    // every span adds what changes at its two ends; the sum along the row is the coverage
    let mut change = vec![0f32; mw as usize + 2];
    for (row, lines) in a.chunks_mut(mw as usize).zip(rows.chunks_mut(SUB as usize)) {
        if lines.iter().all(|r| r.is_empty()) {
            continue;
        }
        change.fill(0.0);
        let mut mark = |x: f32, k: f32| {
            let x = x.clamp(0.0, mw as f32);
            let i = x as usize;
            change[i] += (i as f32 + 1.0 - x) * k;
            change[i + 1] += (x - i as f32) * k;
        };
        for r in lines {
            r.sort_unstable_by(|m, n| m.0.total_cmp(&n.0));
            let mut wind = 0;
            for (x, d) in r.iter() {
                let was = wind;
                wind += d;
                if (was == 0) != (wind == 0) {
                    mark(*x, if was == 0 { 1.0 / SUB as f32 } else { -1.0 / SUB as f32 });
                }
            }
        }
        let mut sum = 0.0;
        for (v, c) in row.iter_mut().zip(&change) {
            sum += c;
            // what is left of adding and taking away is not coverage
            *v = if sum < 1e-4 { 0.0 } else { sum.min(1.0) };
        }
    }
    Some(Mask { x: x0, y: y0, w: mw, h: mh, a })
}

/// Distance from every pixel to the edge of the mask, up to a little more than `r`. The edge lies where the coverage says, not at the border of a
/// pixel, or the light on a thing would jump when the camera moves slowly.
pub(crate) fn depth(m: &Mask, r: f32) -> Vec<f32> {
    let (w, h) = (m.w as usize, m.h as usize);
    let far = r * r + 4.0;
    // the nearest pixel outside in the same row
    let mut near = vec![-1i32; w * h];
    let mut d = vec![far; w * h];
    for j in 0..h {
        let (a, near, d) = (&m.a[j * w..(j + 1) * w], &mut near[j * w..(j + 1) * w], &mut d[j * w..(j + 1) * w]);
        let mut last = -1i32;
        for i in 0..w {
            if a[i] <= 0.5 {
                last = i as i32;
            }
            near[i] = last;
        }
        last = -1;
        for i in (0..w).rev() {
            if a[i] <= 0.5 {
                last = i as i32;
            }
            if last >= 0 && (near[i] < 0 || last - (i as i32) < i as i32 - near[i]) {
                near[i] = last;
            }
            if near[i] >= 0 {
                d[i] = ((near[i] - i as i32).pow(2) as f32).min(far);
            }
        }
    }
    // then the nearest of these rows, for every column
    let mut out = vec![0f32; w * h];
    let (mut src, mut v, mut z) = (vec![0f32; h], vec![0usize; h], vec![0f32; h + 1]);
    for i in 0..w {
        let mut flat = true;
        for j in 0..h {
            src[j] = d[j * w + i];
            flat &= src[j] >= far;
        }
        if flat {
            (0..h).for_each(|j| out[j * w + i] = far.sqrt());
            continue;
        }
        let mut k = 0usize;
        v[0] = 0;
        z[0] = -1e9;
        z[1] = 1e9;
        for q in 1..h {
            loop {
                let s = ((src[q] + (q * q) as f32) - (src[v[k]] + (v[k] * v[k]) as f32)) / (2.0 * (q as f32 - v[k] as f32));
                if s <= z[k] && k > 0 {
                    k -= 1;
                } else {
                    if s > z[k] {
                        k += 1;
                    }
                    v[k] = q;
                    z[k] = if k == 0 { -1e9 } else { s };
                    z[k + 1] = 1e9;
                    break;
                }
            }
        }
        k = 0;
        for j in 0..h {
            while z[k + 1] < j as f32 {
                k += 1;
            }
            let e = j as f32 - v[k] as f32;
            let all = e * e + src[v[k]];
            out[j * w + i] = if all >= far {
                far.sqrt()
            } else if all == 0.0 {
                m.a[j * w + i]
            } else {
                // how much of the pixel outside and of the one next to it is covered says where between them the edge is
                let l = all.sqrt();
                let (x, y) = (near[v[k] * w + i], v[k] as i32);
                let (dx, dy) = ((i as i32 - x) as f32 / l, e / l);
                let next = (y + dy.round() as i32) as usize * w + (x + dx.round() as i32) as usize;
                (l + m.a[y as usize * w + x as usize] + m.a[next] - 1.0).max(0.0)
            };
        }
    }
    out
}

pub(crate) fn blur(v: &mut [f32], w: usize, h: usize, r: usize) {
    if r == 0 || w == 0 || h == 0 {
        return;
    }
    let mut tmp = vec![0f32; v.len()];
    let k = 1.0 / (2 * r + 1) as f32;
    for _ in 0..2 {
        for j in 0..h {
            let row = &v[j * w..(j + 1) * w];
            let mut s: f32 = (0..=2 * r).map(|i| row[(i.saturating_sub(r)).min(w - 1)]).sum();
            for i in 0..w {
                tmp[j * w + i] = s * k;
                s += row[(i + r + 1).min(w - 1)] - row[i.saturating_sub(r)];
            }
        }
        let mut s: Vec<f32> = (0..w).map(|i| (0..=2 * r).map(|j| tmp[(j.saturating_sub(r)).min(h - 1) * w + i]).sum()).collect();
        for j in 0..h {
            let (add, sub) = ((j + r + 1).min(h - 1) * w, j.saturating_sub(r) * w);
            for i in 0..w {
                v[j * w + i] = s[i] * k;
                s[i] += tmp[add + i] - tmp[sub + i];
            }
        }
    }
}
