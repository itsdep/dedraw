//! What burns, smokes, crashes, and the signs with which a cartoon shows what somebody feels. All of it runs by the time you give, so it may
//! begin in the middle, and nothing appears or vanishes at once: what comes grows, what goes shrinks.
use crate::art::*;
use crate::geom::*;
use crate::text::Font;
use std::f32::consts::PI;

/// A drop with its tip up, `r` its half width.
fn drop(at: P, r: f32, turn: f32) -> Shape {
    let f = Aff::at(at, turn, r, r);
    let half = [(0.0, -2.1), (0.0, -2.1), (0.52, -0.8), (0.98, 0.1), (0.72, 0.8), (0.0, 1.04)];
    let mut all: Vec<P> = half.iter().map(|q| p(q.0, q.1)).collect();
    all.extend(half[2..5].iter().rev().map(|q| p(-q.0, q.1)));
    blob(&all.into_iter().map(|q| f.go(q)).collect::<Vec<_>>())
}
/// A star with five round points.
fn star(at: P, r: f32, turn: f32) -> Shape {
    let pts: Vec<P> = (0..10).map(|i| (i as f32 * PI / 5.0 + turn - PI / 2.0, if i % 2 == 0 { r } else { r * 0.48 })).map(|(a, r)| p(at[0] + a.cos() * r, at[1] + a.sin() * r)).collect();
    cut(&pts, r * 0.16, 3)
}
fn heart(at: P, r: f32, turn: f32) -> Shape {
    let f = Aff::at(at, turn, r, r);
    let half = [(0.0, -0.42), (0.0, -0.42), (0.34, -0.9), (0.86, -0.82), (1.0, -0.25), (0.62, 0.38), (0.0, 0.95), (0.0, 0.95)];
    let mut all: Vec<P> = half.iter().map(|q| p(q.0, q.1)).collect();
    all.extend(half[2..6].iter().rev().map(|q| p(-q.0, q.1)));
    blob(&all.into_iter().map(|q| f.go(q)).collect::<Vec<_>>())
}
/// 0 at both ends of a life, 1 for most of it.
fn alive(u: f32, come: f32, go: f32) -> f32 {
    smooth(0.0, come, u) * (1.0 - smooth(1.0 - go, 1.0, u))
}

impl Art {
    /// Somebody says something: a bubble around `mid` whose tail ends at `tip`, near the mouth but not on the face. It grows out of the speaker,
    /// `u` is the time in seconds since it came, `left` until it goes. The words fit it by themselves, `\n` begins a new line. `...` thinks: three
    /// dots that hop. A mark at the end, `✅` or `❌`, becomes a button that pops in after the words. No lamp makes the paper grey.
    #[allow(clippy::too_many_arguments)]
    pub fn says(&mut self, f: &Font, text: &str, mid: P, tip: P, size: f32, u: f32, left: f32) {
        let spring = |u: f32| 1.0 - (-u.max(0.0) * 13.0).exp() * (u.max(0.0) * 21.0).cos();
        let k = spring(u) * smooth(0.0, 0.12, left);
        if u <= 0.0 || k <= 0.02 {
            return;
        }
        if u < 0.15 || left < 0.15 {
            self.meant();
        }
        let mark = text.trim_end().chars().last().filter(|c| matches!(c, '✅' | '❌'));
        let text = text.trim_end().trim_end_matches(['✅', '❌']).trim_end();
        let dots = text == "...";
        let lines: Vec<&str> = text.split('\n').collect();
        let wide = lines.iter().map(|l| f.width(l, size)).fold(0.0, f32::max);
        let more = if mark.is_some() { size * if text.is_empty() { 0.9 } else { 1.25 } } else { 0.0 };
        let (w, h) = if dots { (size * 3.4, size * 1.75) } else { (wide + more + size * 1.15, size * (0.75 + 1.2 * lines.len() as f32)) };
        let paper = hex("#fffaf0");
        let ink = hex("#1c1c3c");
        self.with(Aff::at(tip, 0.0, k, k).mul(Aff::at(p(-tip[0], -tip[1]), 0.0, 1.0, 1.0)), |a| {
            let s = bubble(mid, w, h, tip);
            a.soft(&s.mv(size * 0.07, size * 0.13), hex("#140c28"), 0.35, size * 0.14);
            a.obj(&s, &Mat::of(paper), size * 0.075);
            a.tone(&s, paper, 1.0);
            if dots {
                for i in 0..3 {
                    let up = (u * 6.5 - i as f32 * 0.9).sin().max(0.0);
                    let at = p(mid[0] + (i as f32 - 1.0) * size * 0.8, mid[1] + size * (0.08 - 0.24 * up));
                    a.tone(&oval(at, size * 0.22, size * 0.22), mixc(hex("#a8a4c0"), ink, up), 1.0);
                }
                return;
            }
            for (i, l) in lines.iter().enumerate() {
                let y = mid[1] + size * (0.36 + 1.2 * (i as f32 - (lines.len() - 1) as f32 / 2.0));
                a.words(f, l, p(mid[0] - more / 2.0, y), size, ink);
            }
            if let Some(m) = mark {
                let pop = spring(u - 0.16);
                let r = size * 0.44;
                let c = p(mid[0] + if text.is_empty() { 0.0 } else { wide / 2.0 + size * 0.14 }, mid[1]);
                a.with(Aff::at(c, 0.0, pop, pop), |a| {
                    let green = m == '✅';
                    let c = if green { Mat::new("#2fc46e").shade("#1c8c5c", "#0c5044") } else { Mat::new("#e2483c").shade("#a82c38", "#5c1830") };
                    a.obj(&card(-r, -r, 2.0 * r, 2.0 * r, r * 0.4), &c.round(r * 0.2), size * 0.05);
                    let d = r * 0.42;
                    let ways: &[&[P]] =
                        if green { &[&[p(-r * 0.5, r * 0.02), p(-r * 0.12, r * 0.42), p(-r * 0.12, r * 0.42), p(r * 0.52, -r * 0.42)]] } else { &[&[p(-d, -d), p(d, d)], &[p(-d, d), p(d, -d)]] };
                    for l in ways {
                        a.tone(&tube(&line(l), |_| size * 0.13), [1.0; 3], 1.0);
                    }
                });
            }
        });
    }
    /// Balls that have grown into one cloud: one line around all of them, and between them the shadows that make them round. The later ones
    /// lie in front. `flat` presses them to the ground.
    fn cloud(&mut self, balls: &[(P, f32)], flat: f32, m: &Mat, w: f32) {
        let balls: Vec<(P, f32)> = balls.iter().filter(|b| b.1 > 0.5).copied().collect();
        let most = balls.iter().fold(0.0f32, |n, b| n.max(b.1));
        let all: Vec<Shape> = balls.iter().map(|(q, r)| oval(*q, *r, *r * flat)).collect();
        for (s, b) in all.iter().zip(&balls) {
            // a crumb with a line around it is a pebble
            self.contour(s, m, w * smooth(0.08, 0.4, b.1 / most));
        }
        self.form(&all.iter().collect::<Vec<_>>(), m, None);
        // light from the first lamp
        let mid = balls.iter().fold(p(0.0, 0.0), |n, b| p(n[0] + b.0[0] / balls.len() as f32, n[1] + b.0[1] / balls.len() as f32));
        let to = self.lamps.first().map_or([-0.5, -0.7, 0.5], |l| [l.at[0] - mid[0], l.at[1] - mid[1], l.at[2].max(300.0)]);
        let long = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
        let to = to.map(|v| v / long);
        for (i, (s, (c, r))) in all.iter().zip(&balls).enumerate() {
            let near: Vec<(P, f32)> = balls[i + 1..].iter().filter(|b| dist(b.0, *c) < b.1 + r).copied().collect();
            let within = |c: P, r: f32, q: P| ((q[0] - c[0]) / r).powi(2) + ((q[1] - c[1]) / (r * flat)).powi(2) < 1.0;
            self.fill(s, |q| {
                if near.iter().any(|(c, r)| within(*c, *r, q)) {
                    return (m.dark, 0.0);
                }
                let (x, y) = ((q[0] - c[0]) / r, (q[1] - c[1]) / (r * flat));
                let z = (1.0 - x * x - y * y).max(0.0).sqrt();
                let k = x * to[0] + y * to[1] + z * to[2] + 0.22 * (noise(q[0] / most * 5.0, q[1] / most * 5.0, 47) - 0.5);
                (mixc(m.dark, m.deep, smooth(0.1, -0.2, k) * 0.5), 0.6 * smooth(0.5, 0.22, k))
            });
        }
    }

    /// Flames that stand on `foot`, about `size` high and 0.8 of it wide, with licks that break off and sparks. `t` in seconds makes them run,
    /// another `seed` is another fire. A house on fire: large ones behind the roof, so that only
    /// their tongues are seen, small ones clipped to the windows, soot above them.
    pub fn fire(&mut self, foot: P, size: f32, t: f32, seed: i32) {
        let k = size / 100.0;
        self.glow(p(foot[0], foot[1] - 45.0 * k), 130.0 * k, [1.0, 0.55, 0.2], 0.4 + 0.06 * (t * 13.0 + seed as f32).sin());
        let t = t + 7.3 * hash(seed, 1, 300);
        // A field that is hot in the middle and cools on the way up, with noise that climbs through it: tongues grow, lean over and break off by
        // themselves. Every colour is what is hotter than some degree.
        let up = t * 1.45;
        let heat = |q: P| {
            let (x, h) = ((q[0] - foot[0]) / size, (foot[1] - q[1]) / size);
            let wild = smooth(0.0, 0.5, h);
            let x = x + 0.1 * h * (t * 2.3 - h * 4.2).sin() + 0.34 * wild * (noise(x * 3.4, (h - up) * 2.3, 303 + seed) - 0.5);
            // it stands on a round foot and is widest a little above it
            let low = h - 0.3 * x * x;
            let side = x / (0.43 * lerp(0.84, 1.0, smooth(-0.02, 0.16, low)) * (1.0 - 0.28 * h.clamp(0.0, 1.5)));
            // noise with sharp crests that climbs: how high the flame is here
            let crest = |x: f32, y: f32, s: i32| (1.0 - (2.0 * noise(x, y, s + seed) - 1.0).abs()).powf(1.4);
            let tongue = 0.78 * crest(x * 7.4 + 0.4, (h - up) * 0.75, 304) + 0.22 * crest(x * 15.0, (h - up) * 2.2, 305);
            (0.26 + 1.08 * tongue) * (1.0 - side * side).max(-1.0) - h - 6.0 * smooth(0.0, -0.05, low)
        };
        let around = [foot[0] - 0.75 * size, foot[1] - 1.75 * size, foot[0] + 0.75 * size, foot[1] + 0.06 * size];
        let field = Field::new(around, 60, 72, heat);
        let ink = mixc(self.ink, hex("#8c1c1c"), 0.55);
        let out = field.over(0.0);
        for s in &out {
            let b = s.bounds();
            self.pen(s, 5.0 * k.powf(0.4) * smooth(0.02, 0.25, (b[3] - b[1]) / size), ink);
        }
        for (s, c) in out.iter().map(|s| (s.clone(), "#ee4a26")).chain([(0.15, "#ff8f22"), (0.35, "#ffdb52"), (0.6, "#fff6cc")].iter().flat_map(|(l, c)| field.over(*l).into_iter().map(move |s| (s, *c)))) {
            self.tone(&s, hex(c), 1.0);
        }
        for i in 0..6 {
            let v = |q: i32| hash(i, q, 340 + seed);
            let life = t * (0.6 + 0.5 * v(1)) + v(2);
            let (n, u) = (life.floor() as i32, life.fract());
            let x = foot[0] + (50.0 * k * (2.0 * hash(i, n, 341 + seed) - 1.0)) * (0.4 + 0.8 * u) + 6.0 * k * (u * 9.0 + 6.0 * v(3)).sin();
            let r = (0.7 + 0.9 * v(4)) * k * alive(u, 0.1, 0.5);
            self.tone(&oval(p(x, foot[1] - (50.0 + 130.0 * u) * k), r, r), hex("#ffe08a"), 1.0);
        }
    }

    /// A column of smoke or steam out of `foot`, `size` wide where it is widest and 2.4 times as high. `#5a5566` is a fire, `#f4f0ee` steam.
    pub fn smoke(&mut self, foot: P, size: f32, t: f32, color: &str, seed: i32) {
        let t = t + 9.1 * hash(seed, 2, 350);
        let n = 13;
        let mut balls: Vec<(f32, P, f32)> = (0..n)
            .flat_map(|i| {
                let age = t * 0.24 + i as f32 / n as f32;
                let (turn, u) = (age.floor() as i32, age.fract());
                let v = |q: i32| hash(i + n * turn, q, 351 + seed) - 0.5;
                let r = size * (0.13 + 0.3 * u.powf(0.7)) * (0.85 + 0.4 * v(1)) * alive(u, 0.07, 0.24);
                let c = p(foot[0] + size * (0.45 * v(2) * u + 0.14 * (u * 5.0 + t * 0.7).sin() * u + 0.25 * u * u), foot[1] - size * 2.35 * u.powf(0.85));
                // small ones roll round every large one
                let own = (0..4).map(move |j| {
                    let an = j as f32 * 1.57 + 6.3 * (v(3) + 0.5) + if v(4) > 0.0 { 2.6 } else { -2.6 } * u;
                    (u, p(c[0] + an.cos() * r * 0.78, c[1] + an.sin() * r * 0.74), r * (0.42 + 0.12 * (an * 2.0 + j as f32).sin()))
                });
                own.chain([(u, c, r)]).collect::<Vec<_>>()
            })
            .collect();
        balls.sort_by(|a, b| b.0.total_cmp(&a.0));
        let m = Mat::new(color).round(size * 0.1).rough(0.1);
        let balls: Vec<(P, f32)> = balls.iter().map(|b| (b.1, b.2)).collect();
        let around = [foot[0] - 1.3 * size, foot[1] - 3.1 * size, foot[0] + 1.5 * size, foot[1] + 0.4 * size];
        // at the top it gets thin and is gone
        self.fade_by(around, |q| smooth(2.45, 1.55, (foot[1] - q[1]) / size + 0.25 * (noise(q[0] / size * 3.0, q[1] / size * 3.0 + t, 352) - 0.5)), |a| a.cloud(&balls, 0.95, &m, 5.0));
    }

    /// Dust that a blow drives out of the ground to both sides. `u` runs from 0, the blow, to 1, when it has settled: 0.5 to 0.8 s are right.
    /// `size` is how far it flies to one side.
    pub fn dust(&mut self, at: P, size: f32, u: f32, color: &str, seed: i32) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let far = 1.0 - (1.0 - u).powi(3);
        let m = Mat::new(color).round(size * 0.05).rough(0.15);
        // it sinks together at the end
        let flat = lerp(0.95, 0.5, smooth(0.45, 1.0, u));
        let balls: Vec<(P, f32)> = (0..14)
            .flat_map(|i| {
                let v = move |q: i32| hash(i, q, 360 + seed);
                let s = if i < 7 { -1.0 } else { 1.0 };
                let out = (0.06 + 0.94 * ((i % 7) as f32 + 0.6 * v(1)) / 7.0) * far;
                // the first go farthest and lowest, the last hang above the place of the blow
                let up = (0.03 + 0.22 * v(2) * (1.0 - 0.6 * out)) * (PI * u.powf(0.6)).sin();
                // each goes in its own time: they shrink, they do not fade
                let r = size * (0.16 - 0.07 * out) * (0.6 + 0.7 * v(3)) * smooth(0.0, 0.12, u) * (1.0 - smooth(0.4 + 0.3 * v(4), 0.8 + 0.2 * v(4), u));
                let c = p(at[0] + s * size * out, at[1] - size * up - r * 0.6 * flat);
                let own = (0..4).map(move |j| {
                    let an = -0.4 - j as f32 * 0.8 + 0.6 * (v(5) - 0.5) + 1.2 * s * u;
                    (p(c[0] + an.cos() * r * 0.8, c[1] + an.sin() * r * 0.75 * flat), r * (0.36 + 0.16 * hash(i, j, 366 + seed)))
                });
                own.chain([(c, r)]).collect::<Vec<_>>()
            })
            .collect();
        self.cloud(&balls, flat, &m, 4.5);
    }

    /// The star of a blow: rays that shoot out and a flash in the middle. `u` from 0 to 1 in 0.25 to 0.4 s, `size` is how far they go.
    pub fn bang(&mut self, at: P, size: f32, u: f32, color: &str, seed: i32) {
        if u <= 0.0 || u >= 1.0 {
            return;
        }
        let c = hex(color);
        let flash = 1.0 - smooth(0.12, 0.5, u);
        if flash > 0.0 {
            let n = 11;
            let r = size * 0.42 * smooth(-0.1, 0.12, u) * flash.sqrt();
            let pts: Vec<P> = (0..2 * n)
                .map(|i| {
                    let a = i as f32 * PI / n as f32 + 0.3 * hash(seed, 1, 370);
                    let r = r * if i % 2 == 0 { 0.85 + 0.4 * hash(i, 2, 370 + seed) } else { 0.5 };
                    p(at[0] + a.cos() * r, at[1] + a.sin() * r)
                })
                .collect();
            self.obj(&cut(&pts, 0.0, 1), &Mat::of(c).glow(1.0).round(4.0), 5.0 * flash);
            let core: Vec<P> = pts.iter().map(|q| mix2(at, *q, 0.55)).collect();
            self.tone(&cut(&core, 0.0, 1), [1.0, 1.0, 0.96], 0.9);
        }
        let (from, to) = (1.0 - (1.0 - (u - 0.18).max(0.0) / 0.82).powi(2), 1.0 - (1.0 - u).powi(4));
        for i in 0..13 {
            let v = |q: i32| hash(i, q, 371 + seed);
            let a = (i as f32 + 0.6 * v(1)) / 13.0 * 2.0 * PI;
            let long = size * (0.7 + 0.4 * v(2));
            let q = |k: f32| p(at[0] + a.cos() * long * (0.36 + 0.64 * k), at[1] + a.sin() * long * (0.36 + 0.64 * k));
            let w = size * 0.05 * (1.0 - u).powf(0.6);
            let s = tube(&line(&[q(from), q((from + to) / 2.0), q(to.max(from + 0.02))]), |k| w * (0.3 + 1.7 * k * (1.0 - k) * 2.0));
            self.pen(&s, 3.0 * (1.0 - u), self.ink);
            self.tone(&s, c, 1.0);
        }
    }

    // ---- signs at a head: paint them in its frame, `a.with(who.on_head(&q), |a| a.sweat(t, 1.0))`. `k` from 0 to 1 lets them come and go.

    /// Drops that fly off: effort, fear, a lie. For one large drop that runs down a temple give `k` as you like and draw it yourself.
    pub fn sweat(&mut self, t: f32, k: f32) {
        for i in 0..6 {
            let s = if i % 2 == 0 { -1.0 } else { 1.0 };
            let life = t * 1.7 + i as f32 / 6.0 + 0.13 * s;
            let (n, u) = (life.floor() as i32, life.fract());
            let v = |q: i32| hash(i + 6 * n, q, 380);
            let a = 0.35 + 0.85 * v(1);
            let far = 134.0 + 62.0 * (1.0 - (1.0 - u).powi(2));
            let at = p(s * a.sin() * far, -a.cos() * far + 46.0 * u * u);
            let r = 9.5 * (0.75 + 0.5 * v(2)) * alive(u, 0.18, 0.35) * k;
            if r > 0.4 {
                // the tip points back to where it comes from
                self.obj(&drop(at, r, s * (a + 0.9 * u) + PI), &Mat::new("#8fdcf6").glow(0.35).gloss(0.6).round(r * 0.8), 4.0);
            }
        }
    }
    /// Stars that go round over the head of somebody who has had a blow. Paint it twice: `behind: true` before the figure, `false` after it.
    pub fn dizzy(&mut self, t: f32, k: f32, behind: bool) {
        for i in 0..4 {
            let a = t * 3.4 + i as f32 * PI / 2.0;
            // the far half of the ring lies behind the head
            if (a.sin() < 0.0) != behind {
                continue;
            }
            let near = 0.82 + 0.18 * a.sin();
            // at the ends of the ring they are narrow, so nobody sees them change sides
            let at = p(132.0 * a.cos(), -136.0 + 27.0 * a.sin());
            let r = 24.0 * near * k * (1.0 - 0.75 * smooth(0.25, 0.0, a.sin().abs()));
            if r > 0.5 {
                self.obj(&star(at, r, 0.5 * (t * 3.0 + i as f32).sin()), &Mat::new("#ffd23c").glow(0.5).round(r * 0.5), 4.0);
            }
        }
    }
    /// The mark of anger at the temple, and two puffs out of the ears when `k` is above 0.7.
    pub fn anger(&mut self, t: f32, k: f32) {
        let beat = 1.0 + 0.12 * (t * 9.0).sin();
        let (at, r) = (p(70.0, -82.0), 25.0 * k * beat);
        for i in 0..4 {
            let f = Aff::at(at, i as f32 * PI / 2.0 + 0.3, r, r);
            let l = line(&[p(0.28, -1.0), p(0.32, -0.42), p(0.42, -0.32), p(1.0, -0.28)].map(|q| f.go(q)));
            self.pen(&l, 9.0 * k, hex("#d8283c"));
        }
        let hot = smooth(0.7, 1.0, k);
        if hot > 0.0 {
            for s in [-1.0f32, 1.0] {
                let balls: Vec<(P, f32)> = (0..5)
                    .map(|i| {
                        let u = (t * 1.6 + i as f32 / 5.0 + 0.1 * s).fract();
                        let r = (7.0 + 17.0 * u) * alive(u, 0.15, 0.35) * hot;
                        (p(s * (108.0 + 92.0 * u), -22.0 - 34.0 * u * u), r)
                    })
                    .collect();
                self.cloud(&balls, 0.92, &Mat::new("#f8f4f0").round(8.0).rough(0.1), 4.0);
            }
        }
    }
    /// Hearts that rise from the head.
    pub fn love(&mut self, t: f32, k: f32) {
        for i in 0..5 {
            let life = t * 0.62 + i as f32 / 5.0;
            let (n, u) = (life.floor() as i32, life.fract());
            let x = 150.0 * (hash(i, n, 390) - 0.5);
            let at = p(x * (1.0 + 0.4 * u) + 14.0 * (u * 7.0 + i as f32).sin(), -138.0 - 150.0 * u);
            let r = 21.0 * (0.7 + 0.5 * hash(i, n, 391)) * alive(u, 0.2, 0.3) * k;
            if r > 0.5 {
                self.obj(&heart(at, r, 0.25 * (u * 7.0 + i as f32).cos()), &Mat::new("#f2506c").glow(0.35).gloss(0.5).round(r * 0.6), 4.0);
            }
        }
    }
    /// Z Z Z: they rise from the head and grow.
    pub fn sleep(&mut self, t: f32, k: f32) {
        for i in 0..3 {
            let u = (t * 0.36 + i as f32 / 3.0).fract();
            let at = p(104.0 + 74.0 * u + 9.0 * (u * 8.0).sin(), -118.0 - 128.0 * u);
            let r = (9.0 + 17.0 * u) * alive(u, 0.15, 0.2) * k;
            if r > 0.5 {
                let f = Aff::at(at, 0.18 * (u * 8.0).cos(), r, r);
                let z = cut(&[p(-0.8, -1.0), p(0.86, -1.0), p(0.86, -0.62), p(-0.26, 0.62), p(0.9, 0.62), p(0.9, 1.0), p(-0.9, 1.0), p(-0.9, 0.62), p(0.22, -0.62), p(-0.8, -0.62)].map(|q| f.go(q)), 0.0, 1);
                self.obj(&z, &Mat::new("#f4f0ff").glow(0.5).round(3.0), 4.5);
            }
        }
    }
    /// Lines of a start or a stop: from `from` against the way to `to`, thin at both ends. `k` 1 is the fullest.
    pub fn speed(&mut self, from: P, to: P, wide: f32, k: f32, seed: i32) {
        let d = p(to[0] - from[0], to[1] - from[1]);
        let l = d[0].hypot(d[1]).max(1.0);
        let n = p(-d[1] / l, d[0] / l);
        for i in 0..7 {
            let v = |q: i32| hash(i, q, 395 + seed);
            let off = wide * ((i as f32 + 0.7 * v(1)) / 7.0 - 0.5);
            let (a, b) = (0.25 * v(2), 0.55 + 0.45 * v(3));
            let q = |u: f32| p(from[0] + d[0] * u + n[0] * off, from[1] + d[1] * u + n[1] * off);
            let w = 5.0 * k * (0.6 + 0.6 * v(4));
            if w > 0.2 {
                let c = self.ink;
                self.tone(&tube(&line(&[q(a), q((a + b) / 2.0), q(b)]), |u| w * (u * PI).sin()), c, 0.75 * k);
            }
        }
    }
}
