//! The last step of a look: ink on paper, dots, pixels, powder.
use crate::{art::*, geom::*, look::*};

impl Art {
    /// The last step of a look: ink on paper, dots, pixels, powder.
    pub(crate) fn print(&mut self, corners: f32, seed: i32) {
        let st = self.style;
        let k = self.w.max(self.h) as f32 / 1920.0; // the paper does not grow when the camera comes closer
        let (w, h) = (self.w, self.h);
        let inks: Vec<C> = st.colors.iter().map(|c| hex(c)).collect();
        let near = |c: C, push: f32| -> C {
            // the closest ink, or the second one if the grain says so
            let mut d: Vec<(f32, C)> = inks
                .iter()
                .map(|q| {
                    let g = grey(*q) - grey(c);
                    ((0..3).map(|z| (q[z] - c[z]).powi(2)).sum::<f32>() + g * g * 0.7, *q)
                })
                .collect();
            d.sort_by(|a, b| a.0.total_cmp(&b.0));
            if d.len() < 2 {
                return d.first().map_or(c, |q| q.1);
            }
            let (a, b) = (d[0].0.sqrt(), d[1].0.sqrt());
            if a / (a + b).max(1e-6) > push {
                d[1].1
            } else {
                d[0].1
            }
        };
        let clear = self.clear.take();
        let mut solid = clear.clone();
        if st.print == Print::Pixels {
            let n = (st.size * k).round().max(1.0) as usize;
            const B: [f32; 16] = [0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.];
            for y0 in (0..h).step_by(n) {
                for x0 in (0..w).step_by(n) {
                    let (x1, y1) = ((x0 + n).min(w), (y0 + n).min(h));
                    // the middle counts more than the mean, so thin lines and eyes stay crisp
                    let (mut m, mut there) = ([0f32; 3], 0f32);
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let a = clear.as_ref().map_or(1.0, |c| c[y * w + x]);
                            there += a;
                            for z in 0..3 {
                                m[z] += self.px[y * w + x][z] * a;
                            }
                        }
                    }
                    let f = 1.0 / there.max(1e-3);
                    let mid = ((y0 + y1) / 2) * w + (x0 + x1) / 2;
                    let mid = if clear.as_ref().is_some_and(|c| c[mid] < 0.5) { m.map(|v| v * f) } else { self.px[mid] };
                    let b = B[(y0 / n % 4) * 4 + x0 / n % 4] / 16.0 - 0.47;
                    let c: C = std::array::from_fn(|z| (m[z] * f * 0.5 + mid[z] * 0.5).clamp(0.0, 1.0));
                    let c =
                        if inks.is_empty() { c.map(|v| ((v * 7.0 + b * 0.4).round() / 7.0).clamp(0.0, 1.0)) } else { near(c, 0.5 - b.abs() * 0.35) };
                    // without a background a pixel is there or it is not
                    let on = there / ((x1 - x0) * (y1 - y0)) as f32 + b * 0.8 > 0.5;
                    for y in y0..y1 {
                        for x in x0..x1 {
                            self.px[y * w + x] = c;
                            if let Some(s) = &mut solid {
                                s[y * w + x] = on as i32 as f32;
                            }
                        }
                    }
                }
            }
            self.clear = solid;
            return;
        }
        self.clear = solid;
        let (rs, rc) = 0.42f32.sin_cos();
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let (sx, sy) = (x as f32 / k, y as f32 / k);
                let c = self.px[i].map(|v| v.clamp(0.0, 1.0));
                let g = grey(c);
                let (u, v) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32 - 0.5);
                let far = smooth(0.34, 0.8, (u * u + v * v * 0.9).sqrt()) * corners;
                let tooth = noise(sx / 2.3, sy / 2.3, 91) * 0.6 + hash(x as i32, y as i32, seed) * 0.4;
                self.px[i] = match st.print {
                    Print::Hatch => {
                        // two sets of lines: the first swells with the shadow, the second crosses it where it is deep
                        let dark = 1.0 - (g * 1.12).powf(0.66).min(1.0);
                        if self.grain[i] == SOLID {
                            self.px[i] = mixc(st.ground, st.ink, 0.9 + 0.1 * tooth);
                            continue;
                        }
                        let wave = |q: f32, d: f32| {
                            let f = (q / st.size).fract().abs();
                            let f = (f - 0.5).abs() * 2.0;
                            smooth(0.13, -0.13, f - d * 1.15 + (noise(sx / 9.0, sy / 9.0, 3) - 0.5) * 0.16)
                        };
                        let a = wave(self.grain[i], (dark - 0.1) * 1.05);
                        let b = if dark < 0.55 { 0.0 } else { wave(sx * 0.8 - sy * 0.6, (dark - 0.55) * 1.5) };
                        let ink = a.max(b).max(smooth(0.175, 0.13, g)) * (0.9 + 0.1 * tooth);
                        let p = st.ground.map(|v| v * (1.0 + (tooth - 0.5) * 0.05) * (1.0 - far * 0.18));
                        mixc(p, st.ink, ink)
                    }
                    Print::Dots => {
                        let (a, b) = ((sx * rc - sy * rs) / st.size, (sx * rs + sy * rc) / st.size);
                        let r = ((a.fract().abs() - 0.5).powi(2) + (b.fract().abs() - 0.5).powi(2)).sqrt();
                        let want = smooth(0.62, 0.12, g) * 0.62;
                        let dot = if g < 0.05 { 0.0 } else { smooth(0.07, -0.07, r - want) };
                        let c = c.map(|v| (v * 1.12 + 0.02).min(1.0));
                        std::array::from_fn(|z| c[z] * (1.0 - dot * 0.42) * (1.0 + (tooth - 0.5) * 0.04))
                    }
                    Print::Chalk => {
                        let rub = fbm((sx + sy * 0.7) / 26.0, (sy - sx * 0.7) / 3.2, 17) * 0.5 + tooth * 0.62;
                        // a strong colour is drawn as firmly as a light one: red and orange chalk is not grey chalk
                        let g =
                            g.max(lerp(g, c[0].max(c[1]).max(c[2]), 0.6 * smooth(0.12, 0.4, c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]))));
                        let on = smooth(0.0, 0.3, g.powf(0.8) * 1.15 + 0.08 - rub) * smooth(0.07, 0.24, g);
                        let dust = (fbm(sx / 260.0, sy / 150.0, 8) - 0.35) * 0.09;
                        let top = c[0].max(c[1]).max(c[2]).max(0.1);
                        let pastel: C = std::array::from_fn(|z| lerp(c[z] / top, 1.0, 0.25) * (0.55 + 0.45 * g.sqrt()));
                        let b = st.ground.map(|v| (v + dust) * (1.0 - far * 0.35));
                        mixc(b, pastel, on * 0.9)
                    }
                    Print::Wash => {
                        let gran = (tooth - 0.5) * 0.16 * (1.0 - g) + (fbm(sx / 190.0, sy / 190.0, 4) - 0.5) * 0.12;
                        // the sheet stays white at its edge
                        let d = if clear.is_some() { 900.0 } else { (sx.min(w as f32 / k - sx)).min(sy.min(h as f32 / k - sy)) }
                            + (fbm(sx / 60.0, sy / 60.0, 12) - 0.5) * 46.0
                            + (noise(sx / 7.0, sy / 7.0, 13) - 0.5) * 7.0;
                        let on = smooth(22.0, 27.0, d) * (0.95 - 0.16 * smooth(0.45, 0.75, fbm(sx / 330.0, sy / 210.0, 21)));
                        let ring = smooth(40.0, 26.0, d) * 0.14;
                        std::array::from_fn(|z| lerp(st.ground[z] * (1.0 + (tooth - 0.5) * 0.04), c[z] * (1.0 + gran - ring), on))
                    }
                    // a few flat inks, the grain only softens where they meet
                    Print::Inks => {
                        let c = near(c, 0.5 - (1.0 - tooth) * 0.1);
                        let miss = smooth(0.8, 0.95, noise(sx / 1.7, sy / 1.7, 33));
                        mixc(c, inks.first().copied().unwrap_or(st.ground), miss * 0.35)
                    }
                    _ => c,
                };
            }
        }
    }
}
