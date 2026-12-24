//! Cuts a finished film up for a critic: numbers for the sound, and the pictures in which faults hide. Works with any video file.
use crate::{art::*, film::*, geom::*, text::*};
use std::{
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

/// Runs ffmpeg: what it wrote, and what it said.
fn ffmpeg(args: &[&str]) -> (Vec<u8>, String) {
    let o = Command::new("ffmpeg").args(["-nostdin", "-hide_banner"]).args(args).output();
    let o = o.unwrap_or_else(|_| stop("ffmpeg was not found. Install it and try again."));
    (o.stdout, String::from_utf8_lossy(&o.stderr).to_string())
}

struct Video<'a> {
    file: &'a str,
    size: (usize, usize),
    fps: f32,
    /// every frame, small and grey
    small: Vec<Vec<u8>>,
    font: Font,
}
impl Video<'_> {
    fn open(file: &str) -> Video<'_> {
        let ask = ["-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height,avg_frame_rate", "-of", "csv=p=0", file];
        let o = Command::new("ffprobe").args(ask).output().unwrap_or_else(|_| stop("ffprobe was not found. It comes with ffmpeg."));
        let text = String::from_utf8_lossy(&o.stdout).to_string();
        let v: Vec<&str> = text.trim().split(',').collect();
        let read = || {
            let (a, b) = v.get(2)?.split_once('/')?;
            let fps = a.parse::<f32>().ok()? / b.parse::<f32>().ok()?;
            Some(((v[0].parse().ok()?, v[1].parse().ok()?), fps)).filter(|x| x.1.is_finite() && x.1 > 0.0)
        };
        let Some((size, fps)) = read() else { stop(&format!("{file} is not a video")) };
        let (w, h) = fit(size, 160);
        let (raw, _) = ffmpeg(&["-v", "error", "-i", file, "-vf", &format!("scale={w}:{h}:flags=area,format=gray"), "-f", "rawvideo", "-"]);
        let small: Vec<Vec<u8>> = raw.chunks_exact(w * h).map(|c| c.to_vec()).collect();
        if small.len() < 3 {
            stop(&format!("{file} has no moving picture"));
        }
        Video { file, size, fps, small, font: Font::find("sans bold") }
    }
    fn seconds(&self) -> f32 {
        self.small.len() as f32 / self.fps
    }
    fn at(&self, i: usize) -> f32 {
        i as f32 / self.fps
    }
    fn frame(&self, t: f32) -> usize {
        ((t * self.fps).round().max(0.0) as usize).min(self.small.len() - 1)
    }
    /// Reads the film once and takes the frames of all sheets out of it, then puts the sheets together side by side.
    fn sheets(&self, jobs: &[Sheet], to: impl Fn(&str) -> String + Sync) {
        let raw = |i: usize| std::env::temp_dir().join(format!("dedraw-critic-{}-{i}.rgb", std::process::id()));
        let (mut graph, mut out) = (format!("[0:v]split={}", jobs.len()), vec![]);
        graph += &(0..jobs.len()).map(|i| format!("[s{i}]")).collect::<String>();
        for (i, j) in jobs.iter().enumerate() {
            let (w, h) = fit(self.size, j.long);
            let pick: Vec<String> = j.order().iter().map(|n| format!("eq(n\\,{n})")).collect();
            graph += &format!(";[s{i}]select='{}',setpts=N/25/TB,scale={w}:{h}:flags=area[o{i}]", pick.join("+"));
            let words = ["-map", &format!("[o{i}]"), "-r", "25", "-f", "rawvideo", "-pix_fmt", "rgb24", &raw(i).to_string_lossy()].map(String::from);
            out.extend(words);
        }
        let mut words = vec!["-v", "error", "-y", "-i", self.file, "-filter_complex", &graph];
        words.extend(out.iter().map(|s| s.as_str()));
        ffmpeg(&words);
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..6 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(j) = jobs.get(i) else { break };
                    let px = std::fs::read(raw(i)).unwrap_or_default();
                    let _ = std::fs::remove_file(raw(i));
                    self.sheet(&to(&j.name), j, &px);
                });
            }
        });
    }
    /// Some frames of the film, side by side with their seconds.
    fn sheet(&self, path: &str, job: &Sheet, raw: &[u8]) {
        let (w, h) = fit(self.size, job.long);
        let (order, frames, cols, grey) = (job.order(), &job.frames, job.cols, job.grey);
        let got: Vec<&[u8]> = raw.chunks_exact(w * h * 3).collect();
        let (gap, times) = (6, if grey { 2 } else { 1 });
        let rows = frames.len().div_ceil(cols);
        let mut a = Art::new(cols * (w + gap), rows * times * (h + gap), 1.0);
        let font = &self.font;
        for (n, f) in frames.iter().enumerate() {
            let Some(px) = order.iter().position(|o| o == f).and_then(|k| got.get(k)) else { continue };
            for k in 0..times {
                let (x0, y0) = ((n % cols) * (w + gap), ((n / cols) * times + k) * (h + gap));
                for y in 0..h {
                    for x in 0..w {
                        let i = (y * w + x) * 3;
                        let c: C = std::array::from_fn(|z| px[i + z] as f32 / 255.0);
                        let g = c[0] * 0.21 + c[1] * 0.72 + c[2] * 0.07;
                        a.px[(y0 + y) * a.w + x0 + x] = if k == 1 { [g; 3] } else { c };
                    }
                }
            }
            let (x, y) = ((n % cols * (w + gap)) as f32, ((n / cols) * times * (h + gap)) as f32);
            let label = format!("{:.2}", self.at(*f));
            let size = 17.0;
            let wide = font.width(&label, size) + 10.0;
            a.tone(&board(x, y, wide, 23.0, 0.0, 1), [0.05; 3], 0.8);
            a.words(font, &label, p(x + wide / 2.0, y + 17.0), size, [1.0; 3]);
        }
        save(&a, path);
    }
    /// Share of the picture that is visibly different between two frames.
    fn share(&self, a: usize, b: usize) -> f32 {
        let (p, q) = (&self.small[a], &self.small[b]);
        p.iter().zip(q).filter(|(p, q)| p.abs_diff(**q) > 15).count() as f32 / p.len() as f32
    }
    fn step(&self, a: usize, b: usize) -> f32 {
        let (p, q) = (&self.small[a], &self.small[b]);
        p.iter().zip(q).map(|(p, q)| p.abs_diff(*q) as f32).sum::<f32>() / p.len() as f32 / 255.0
    }
    /// Where the picture is still the same 0.7 seconds later: from, to.
    fn quiet(&self) -> Vec<(usize, usize)> {
        let k = (0.7 * self.fps).round() as usize;
        let n = self.small.len().saturating_sub(k);
        let later: Vec<f32> = (0..n).map(|i| self.share(i, i + k)).collect();
        let limit = (0.35 * median(&later)).clamp(0.025, 0.1);
        let mut out: Vec<(usize, usize)> = vec![];
        for i in (0..n).filter(|i| later[*i] < limit) {
            match out.last_mut() {
                Some(l) if i <= l.1 => l.1 = i + k,
                _ => out.push((i, i + k)),
            }
        }
        out
    }
    /// One frame, or two, unlike those before and after, which are alike: something jumped away and back.
    fn odd(&self) -> Vec<(usize, usize)> {
        let n = self.small.len();
        let mut out: Vec<(usize, usize)> = vec![];
        for long in 1..=(self.fps / 25.0).round().max(1.0) as usize {
            for i in 1..n.saturating_sub(long) {
                let away = self.share(i - 1, i).min(self.share(i + long - 1, i + long));
                // what moves on is farther away after two steps than after one
                if away > 0.004 && away > 1.4 * self.share(i - 1, i + long) && out.iter().all(|o| o.0.abs_diff(i) > 2) {
                    out.push((i, long));
                }
            }
        }
        out.sort();
        out
    }
    /// Frames at which the whole picture or a big part of it changes at once: cuts, blows, things that come in fast.
    fn jumps(&self) -> Vec<(usize, f32)> {
        let c: Vec<f32> = (1..self.small.len()).map(|i| self.step(i - 1, i)).collect();
        let (near, wide) = ((0.12 * self.fps).round() as usize, (0.3 * self.fps).round().max(2.0) as usize);
        let mut out = vec![];
        for i in 0..c.len() {
            let round: Vec<f32> = (i.saturating_sub(wide)..(i + wide + 1).min(c.len())).filter(|k| k.abs_diff(i) > 1).map(|k| c[k]).collect();
            let first = c[i.saturating_sub(near)..i].iter().all(|v| *v < c[i]);
            let top = c[i..(i + near + 1).min(c.len())].iter().all(|v| *v <= c[i]);
            if c[i] > 0.015 && first && top && c[i] > 2.5 * median(&round) {
                // a blow shakes the picture for some frames: what counts is where it began
                let start = (i.saturating_sub(near)..i).find(|k| c[*k] > 0.4 * c[i]).unwrap_or(i);
                out.push((start + 1, c[i]));
            }
        }
        out
    }
}
/// A picture for the critic made of frames of the film.
struct Sheet {
    name: String,
    frames: Vec<usize>,
    cols: usize,
    /// longer side of one frame
    long: usize,
    /// below every row the same in shades of grey
    grey: bool,
}
impl Sheet {
    fn order(&self) -> Vec<usize> {
        let mut o = self.frames.clone();
        o.sort();
        o.dedup();
        o
    }
}
/// The picture made to fit: `long` is its longer side.
fn fit((w, h): (usize, usize), long: usize) -> (usize, usize) {
    let k = long as f32 / w.max(h) as f32;
    ((((w as f32 * k) / 2.0).round() as usize * 2).max(2), (((h as f32 * k) / 2.0).round() as usize * 2).max(2))
}
fn median(v: &[f32]) -> f32 {
    let mut v = v.to_vec();
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// The loudest sudden sounds, in seconds, how loud its last and its first fifth of a second are against the whole film, in dB, and where it is silent.
fn hits(file: &str) -> (Vec<f32>, [f32; 2], Option<String>) {
    let (raw, _) = ffmpeg(&["-v", "error", "-i", file, "-vn", "-ac", "1", "-ar", "16000", "-f", "f32le", "-"]);
    let w: Vec<f32> = raw.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    let part: Vec<f32> = w.chunks(80).map(|c| c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32 + 1e-9).collect(); // 5 ms each
    let db = |v: f32| 10.0 * v.log10();
    let top = part.iter().copied().fold(1e-9, f32::max);
    let (mut out, mut i) = (vec![], 12);
    while i < part.len() {
        let before = part[i - 12..i - 1].iter().sum::<f32>() / 11.0;
        if db(part[i]) - db(before) > 7.0 && db(part[i]) > db(top) - 13.0 {
            out.push(i as f32 * 0.005);
            i += 20;
        } else {
            i += 1;
        }
    }
    let mean = |v: &[f32]| db(v.iter().sum::<f32>() / v.len().max(1) as f32 + 1e-9);
    let (n, all) = (part.len().min(40), mean(&part));
    (out, [mean(&part[part.len() - n..]) - all, mean(&part[..n]) - all], crate::sound::silent(&[w], 16000.0))
}

/// Look at the finished film the way a stranger does, and write everything a critic needs into a folder.
pub fn critic(file: &str, dir: &str) {
    let (v, (log, (hits, ends, silent))) = std::thread::scope(|s| {
        let ear = s.spawn(|| (ffmpeg(&["-i", file, "-vn", "-af", "ebur128=peak=true", "-f", "null", "-"]).1, hits(file)));
        (Video::open(file), ear.join().unwrap_or_default())
    });
    if std::fs::create_dir_all(dir).is_err() {
        stop(&format!("the folder {dir} cannot be made"));
    }
    // sheets of the version before would be taken for this one
    for old in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = old.file_name().to_string_lossy().to_string();
        let ours = ["story-", "still-"].iter().any(|n| name.starts_with(n)) || ["quiet.png", "flicker.png", "jumps.png"].contains(&&*name);
        if ours && name.ends_with(".png") {
            let _ = std::fs::remove_file(old.path());
        }
    }
    let to = |name: &str| std::path::Path::new(dir).join(name).to_string_lossy().to_string();
    let mut text = format!("{file}: {}x{}, {:.1} s, {:.0} frames a second\n", v.size.0, v.size.1, v.seconds(), v.fps);
    let mut say = |s: String| {
        text += &s;
        text.push('\n');
    };

    // the ear
    let last = |key: &str| -> Option<f32> {
        log.lines().rev().find_map(|l| l.trim().strip_prefix(key)?.split_whitespace().next()?.parse().ok())
        // the summary comes last
    };
    let jumps = v.jumps();
    match (last("I:"), last("Peak:")) {
        (Some(loud), Some(peak)) if loud > -69.0 => {
            let word = match loud {
                l if l < -16.0 => format!("too quiet by {:.0} dB", -14.0 - l),
                l if l > -12.0 => format!("too loud by {:.0} dB", l + 14.0),
                _ => "good".into(),
            };
            say(format!(
                "sound   {loud:.1} LUFS: {word} (-14 is what the web plays). Highest peak {peak:.1} dBFS: {}",
                if peak > -1.0 { "too high, it has to stay under -1" } else { "good" }
            ));
            if let Some(word) = &silent {
                say(format!("silent  {word}"));
            }
            for (f, _) in &jumps {
                let t = v.at(*f);
                let Some(h) = hits.iter().copied().min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs())) else { break };
                let off = (h - t) * 1000.0;
                if off.abs() < 200.0 {
                    let word = if off.abs() < 60.0 { "together" } else { "no sound at this moment, right if nothing hits anything here" };
                    say(format!("hit     {t:.2} s the picture jumps, a loud sound comes {off:+.0} ms: {word}"));
                }
            }
        }
        _ => say("sound   there is none".into()),
    }

    // the eye
    let quiet = v.quiet();
    let spans: Vec<String> = quiet.iter().map(|(a, b)| format!("{:.1}-{:.1} s", v.at(*a), v.at(*b))).collect();
    say(if spans.is_empty() {
        "quiet   no place where the picture stays the same for 0.7 s".into()
    } else {
        format!("quiet   nearly the same picture for 0.7 s or more: {}. A pause for the joke, or dead time? See quiet.png", spans.join(", "))
    });
    let odd = v.odd();
    if !odd.is_empty() {
        let at: Vec<String> = odd.iter().take(12).map(|o| format!("{:.2}", v.at(o.0))).collect();
        say(format!(
            "flicker at {} s for a moment something is where it was not before and is not after. A flash you wanted, or a mistake? See flicker.png",
            at.join(", ")
        ));
    }
    let n = v.small.len();
    let usual = median(&(1..n).map(|i| v.step(i - 1, i)).collect::<Vec<_>>()).max(1e-4);
    let seam = v.step(n - 1, 0) / usual;
    say(format!(
        "loop    from the last frame back to the first the picture moves {seam:.1} times its usual step{}{}",
        if seam > 4.0 { ": in a loop this would show" } else { "" },
        if ends[0] < -18.0 && ends[1] > -18.0 { ". The sound goes out at the end: in a loop this would be heard" } else { "" }
    ));

    // the pictures
    let sheet = |name: &str, frames: Vec<usize>, cols: usize, long: usize| Sheet { name: name.into(), frames, cols, long, grey: false };
    let mut jobs: Vec<Sheet> = vec![];
    let mut story: Vec<usize> = (0..).map(|i| v.frame(i as f32 * 0.35)).take_while(|f| *f < n - 1).collect();
    story.dedup();
    for (i, part) in story.chunks(20).take(6).enumerate() {
        jobs.push(sheet(&format!("story-{}.png", i + 1), part.to_vec(), 5, 400));
    }
    jobs.push(sheet("first-second.png", (0..6).map(|i| v.frame(i as f32 * 0.2)).collect(), 3, 640));
    let phone = (0..8).map(|i| v.frame(v.seconds() * (i as f32 + 0.5) / 8.0)).collect();
    jobs.push(Sheet { grey: true, ..sheet("phone.png", phone, 4, if v.size.0 >= v.size.1 { 360 } else { 400 }) });
    if !quiet.is_empty() {
        jobs.push(sheet("quiet.png", quiet.iter().take(6).flat_map(|(a, b)| [*a, (a + b) / 2, *b]).collect(), 3, 480));
    }
    if !odd.is_empty() {
        jobs.push(sheet("flicker.png", odd.iter().take(6).flat_map(|(i, long)| [i - 1, *i, i + long]).collect(), 3, 640));
    }
    let mut big = jumps.clone();
    big.sort_by(|a, b| b.1.total_cmp(&a.1));
    big.truncate(5);
    big.sort_by_key(|j| j.0);
    if !big.is_empty() {
        let gap = (v.fps / 30.0).round().max(1.0) as usize;
        let around = |f: usize| (0..6).map(move |k| (f + k * gap).saturating_sub(2 * gap).min(n - 1));
        jobs.push(sheet("jumps.png", big.iter().flat_map(|j| around(j.0)).collect(), 6, 320));
    }
    jobs.push(sheet("loop.png", vec![n.saturating_sub(5), n.saturating_sub(3), n - 1, 0, 2.min(n - 1), 4.min(n - 1)], 3, 480));
    // full size where the picture is calm: between the changes, not in the blur of one
    let stills = ((v.seconds() / 1.5).round() as usize).clamp(4, 8);
    for i in 0..stills {
        let t = v.seconds() * (i as f32 + 0.5) / stills as f32;
        let calm = (v.frame(t - 0.25).max(1)..=v.frame(t + 0.25)).min_by(|a, b| v.step(a - 1, *a).total_cmp(&v.step(b - 1, *b))).unwrap_or(0);
        jobs.push(sheet(&format!("still-{:05.2}.png", v.at(calm)), vec![calm], 1, v.size.0.max(v.size.1).min(1920)));
    }
    v.sheets(&jobs, to);
    if std::fs::write(to("report.txt"), &text).is_err() {
        stop(&format!("nothing can be written to {dir}"));
    }
    say!("\n{}", text.trim_end());
}
