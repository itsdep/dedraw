//! Frames in, picture or video out. Frames are painted on all cores and go to ffmpeg.
use crate::{
    art::{hex, Art, C},
    geom::{board, hash, p},
    look::*,
    raster::blur,
    sound::Sound,
    steady::*,
    text::Font,
};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc, Condvar, Mutex, OnceLock,
    },
};

#[derive(Clone, Copy)]
pub struct Film {
    pub width: usize,
    pub height: usize,
    pub fps: usize,
    pub seconds: f32,
    pub look: Look,
}

/// While `check` compares frames the grain of the paper stands still, or it would hide that nothing moves.
pub(crate) static STILL: AtomicBool = AtomicBool::new(false);

static LITTER: Mutex<Vec<PathBuf>> = Mutex::new(vec![]);
fn sweep(f: &Path) {
    let _ = if f.is_dir() { std::fs::remove_dir_all(f) } else { std::fs::remove_file(f) };
}
/// A file or folder for a short time: it goes when this goes, also when a frame breaks off or the program stops.
struct Brief(PathBuf);
impl Brief {
    fn new(name: String) -> Brief {
        let f = std::env::temp_dir().join(name);
        LITTER.lock().unwrap_or_else(|e| e.into_inner()).push(f.clone());
        Brief(f)
    }
}
impl Drop for Brief {
    fn drop(&mut self) {
        sweep(&self.0);
    }
}

/// Say what is wrong and leave. For mistakes of the person at the keyboard, not of the program.
pub(crate) fn stop(text: &str) -> ! {
    eprintln!("error: {text}");
    LITTER.lock().unwrap_or_else(|e| e.into_inner()).iter().for_each(|f| sweep(f));
    std::process::exit(1)
}

/// Red, green, blue of every pixel, and how solid it is if the frame has no background.
fn bytes(a: &Art) -> Vec<u8> {
    let grit = |i: usize| (hash((i % a.w) as i32, (i / a.w) as i32, 77) - 0.5) / 255.0; // no bands in a smooth sky
    let byte = |v: f32, i: usize| ((v + grit(i)).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let Some(clear) = &a.clear else {
        return a.px.iter().enumerate().flat_map(|(i, q)| q.map(|c| byte(c, i))).collect();
    };
    // Unseen, every thing goes on for a few pixels in its own colour: a codec mixes neighbours, and would pull a dark rim out of nothing.
    let mut near: [Vec<f32>; 4] =
        std::array::from_fn(|z| (0..clear.len()).map(|i| clear[i] * if z < 3 { a.px[i][z].clamp(0.0, 1.0) } else { 1.0 }).collect());
    for v in &mut near {
        blur(v, a.w, a.h, 4);
    }
    (0..clear.len())
        .flat_map(|i| {
            let there = near[3][i];
            let c = |z: usize| if clear[i] > 0.02 || there < 1e-4 { a.px[i][z] } else { near[z][i] / there };
            // nothing stays nothing, solid stays solid
            let on = if clear[i] <= 0.002 {
                0
            } else if clear[i] >= 0.998 {
                255
            } else {
                byte(clear[i], i)
            };
            [byte(c(0), i), byte(c(1), i), byte(c(2), i), on]
        })
        .collect()
}

/// The folder a file goes to is made if it is not there.
fn folder_of(path: &str) {
    if let Some(d) = std::path::Path::new(path).parent().filter(|d| !d.as_os_str().is_empty()) {
        if std::fs::create_dir_all(d).is_err() {
            stop(&format!("the folder {} cannot be made", d.display()));
        }
    }
}

fn ffmpeg(args: &[&str]) -> Child {
    let run = crate::tool("ffmpeg").args(["-v", "error", "-y"]).args(args).stdin(Stdio::piped()).spawn();
    run.unwrap_or_else(|_| stop(&crate::ffmpeg_missing()))
}

pub fn save(a: &Art, path: &str) {
    folder_of(path);
    let size = format!("{}x{}", a.w, a.h);
    let kind = if a.clear.is_some() { "rgba" } else { "rgb24" };
    let mut f = ffmpeg(&["-f", "rawvideo", "-pix_fmt", kind, "-s", &size, "-i", "-", "-frames:v", "1", "-update", "1", path]);
    let sent = f.stdin.take().unwrap().write_all(&bytes(a));
    if !f.wait().is_ok_and(|s| s.success()) || sent.is_err() {
        stop(&format!("ffmpeg could not write {path}"));
    }
    say!("{path}");
}

/// The second of a picture on a sheet, in its corner.
fn stamp(out: &mut Art, font: &Font, t: f32, (x, y): (usize, usize)) {
    let (label, size) = (format!("{t:.2}"), 17.0);
    let wide = font.width(&label, size) + 10.0;
    let (x, y) = (x as f32, y as f32);
    // the sheet is no picture: no look of the film changes it
    let look = std::mem::replace(&mut out.style, crate::look("cartoon"));
    out.tone(&board(x, y, wide, 23.0, 0.0, 1), [0.05; 3], 0.8);
    out.words(font, &label, p(x + wide / 2.0, y + 17.0), size, [1.0; 3]);
    out.style = look;
}
/// A side of the picture where nothing was painted: a strip as black as the empty canvas, while the picture beside it is not.
fn bare_edge(a: &Art) -> Option<&'static str> {
    let (w, h) = (a.w, a.h);
    let deep = w.min(h) / 5;
    // of the two outermost rows at least a third is bare, a fifth of the picture further in nearly nothing is: a night is dark there too
    let bare = |n: usize, at: &dyn Fn(usize, usize) -> usize| {
        let count = |d: usize| (0..n).filter(|i| a.px[at(*i, d)].iter().all(|v| *v < 0.004)).count();
        count(0) * 3 > n && count(1) * 3 > n && count(deep) * 6 < n
    };
    if bare(h, &|i, d| i * w + d) {
        Some("left")
    } else if bare(h, &|i, d| i * w + w - 1 - d) {
        Some("right")
    } else if bare(w, &|i, d| d * w + i) {
        Some("top")
    } else if bare(w, &|i, d| (h - 1 - d) * w + i) {
        Some("bottom")
    } else {
        None
    }
}
#[test]
fn an_unpainted_strip_is_found() {
    let painted = |x: f32, y: f32, w: f32, h: f32| {
        let mut a = Art::new(200, 300, 1.0);
        a.fill(&crate::board(x, y, w, h, 0.0, 1), |_| ([0.2; 3], 1.0));
        bare_edge(&a)
    };
    assert_eq!(painted(-9.0, -9.0, 220.0, 320.0), None);
    assert_eq!(painted(6.0, -9.0, 220.0, 320.0), Some("left"));
    assert_eq!(painted(-9.0, -9.0, 205.0, 320.0), Some("right"));
    assert_eq!(painted(-9.0, 6.0, 220.0, 320.0), Some("top"));
    assert_eq!(painted(-9.0, -9.0, 220.0, 305.0), Some("bottom"));
    assert_eq!(painted(80.0, 120.0, 40.0, 60.0), None, "a black picture with something in the middle is meant so");
}
/// How different two frames are, 0..1.
fn differ(a: &Art, b: &Art) -> f32 {
    let on = |a: &Art, i: usize| a.clear.as_ref().map_or(1.0, |c| c[i]);
    let one = |i: usize| (0..3).map(|z| (a.px[i][z] * on(a, i) - b.px[i][z] * on(b, i)).abs()).sum::<f32>() / 3.0 + (on(a, i) - on(b, i)).abs();
    (0..a.px.len()).map(one).sum::<f32>() / a.px.len() as f32
}

/// What a film without a background is laid over: `--over`.
#[derive(Clone)]
enum Under {
    Color(C),
    Checks,
    /// A video or a photo, and the second where the film begins in it.
    File(String, f32),
}
impl Under {
    fn new(what: &str, at: f32) -> Under {
        let hexed = what.strip_prefix('#').filter(|h| [3, 6].contains(&h.len()) && h.chars().all(|c| c.is_ascii_hexdigit()));
        match hexed {
            Some(c) => Under::Color(hex(c)),
            None if what == "checks" => Under::Checks,
            None if std::path::Path::new(what).exists() => Under::File(what.into(), at),
            None => stop(&format!("--over takes a video, a photo or a colour like #00b140, and there is no file {what}")),
        }
    }
    fn photo(file: &str) -> bool {
        let f = file.to_lowercase();
        [".png", ".jpg", ".jpeg", ".webp", ".bmp"].iter().any(|e| f.ends_with(e))
    }
    /// How the video is read by ffmpeg.
    fn input(file: &str, at: f32) -> Vec<String> {
        let words = if Under::photo(file) { ["-loop".into(), "1".into()] } else { ["-ss".into(), at.to_string()] };
        words.into_iter().chain(["-i".into(), file.into()]).collect()
    }
    /// Fills the frame, what does not fit is cut off.
    fn fit(w: usize, h: usize) -> String {
        format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},setsar=1")
    }
    fn lay(&self, a: &mut Art, t: f32) {
        if a.clear.is_none() {
            if matches!(self, Under::Checks) {
                return;
            }
            stop("--over is for a film without a background: call a.track() on the sheet before anything is painted, and paint no background");
        }
        match self {
            Under::Color(c) => a.lay_over(|_, _| *c),
            Under::Checks => {
                let n = (a.w.max(a.h) / 60).max(4);
                a.lay_over(|x, y| if (x / n + y / n) % 2 == 0 { [0.86; 3] } else { [0.72; 3] })
            }
            Under::File(file, at) => {
                let (w, h) = (a.w, a.h);
                let out = crate::tool("ffmpeg")
                    .args(["-nostdin", "-v", "error"])
                    .args(Under::input(file, at + t))
                    .args(["-vf", &Under::fit(w, h), "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
                    .output();
                let Some(px) = out.ok().map(|o| o.stdout).filter(|v| v.len() == w * h * 3) else {
                    stop(&format!("{file} has no picture at {:.2} s", at + t))
                };
                a.lay_over(|x, y| std::array::from_fn(|z| px[(y * w + x) * 3 + z] as f32 / 255.0))
            }
        }
    }
}

/// The sound as a file, with a word if long parts of it are silent.
fn heard(s: &Sound) -> Vec<u8> {
    let w = s.mix();
    if let Some(word) = crate::sound::silent(&w, crate::sound::RATE) {
        eprintln!("sound: {word}");
    }
    crate::sound::wav(&w)
}

const HELP: &str = "frame SECONDS out.png [scale]        one moment
zoom SECONDS out.png X Y WIDTH ...    close-ups of one moment, painted twice as fine: three numbers for each face, hand, thing
sheet out.png [count] [from] [to]    moments side by side
sheet out.png at 1.2 3.4 7           these moments
looks SECONDS out.png                one moment in every look
cast out.png                         the heroes from all sides, their faces, their black shapes (needs cast(&[...]) in main)
check [from] [to]                    jerks, dead time, frames that depend on others; the worst ten go to out/check.png
render out.mp4 [scale] [from] [to]   the film; out.gif makes a GIF
sound out.wav                        only what one hears, in a second
critic out.mp4 [folder]              the finished film measured and cut up for a critic

--look NAME     paint in another look
--fps N         more or fewer frames a second
--grey          without colour: does the hero stand out from what is behind?
--music FILE    your own music instead of the sound of the film
--voice FILE    a recording for a film in which somebody speaks (Talk::asked)
--text WORDS    what is said in it, in quotes, for lips and captions

A film without a background (a.track() on its sheet, nothing painted behind the hero):
render out.mov or out.webm           see-through, to be laid over other video in an editor
--over X        laid over X right here: your video, a photo or a colour like #00b140
--at SECONDS    where in that video the film begins";

/// What one knows the heroes and the style by, as the film's own list says. Printed after every picture, so that somebody looks for each of them.
fn marks(list: Option<String>) -> String {
    // the fault that critics name most often, in every style
    const LIMBS: &str = "And every arm, leg, wing and neck: can the eye follow it from the body to its end, does it grow out of the body (a.grow, and for an arm with its sleeve b.sleeve or who.arm_on) instead of lying on it like a sausage, does the hand close round what it holds?";
    let Some(list) = list else {
        return format!("no marks.md beside Cargo.toml: write down first by what one knows each hero and the style, one line each (SKILL.md, step 3).\n{LIMBS}");
    };
    let lines: Vec<&str> = list.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let n = lines.iter().filter(|l| !l.starts_with('#')).count();
    format!("Open the picture and look for each of the {n} marks. What a stranger does not see at once is missing: draw it, or make it larger.\n  {}\n{LIMBS}", lines.join("\n  "))
}
#[test]
fn the_marks_are_counted_without_their_headings() {
    let s = marks(Some("# storm librarian\n1. hovers\n\n2. copper gloves\n# style\nno outline\n".into()));
    assert!(s.contains("each of the 3 marks") && s.contains("  2. copper gloves"), "{s}");
    assert!(marks(None).contains("no marks.md"));
}

/// The command line, taken apart.
struct Ask {
    words: Vec<String>,
}
impl Ask {
    fn flag(&mut self, name: &str) -> Option<String> {
        let i = self.words.iter().position(|a| a == name)?;
        if i + 1 >= self.words.len() {
            stop(&format!("{name} needs a value"));
        }
        self.words.remove(i);
        Some(self.words.remove(i))
    }
    fn get(&self, i: usize) -> Option<&str> {
        self.words.get(i).map(|s| s.as_str())
    }
    fn num(&self, i: usize, or: f32) -> f32 {
        let read = |s: &str| s.parse().ok().filter(|v: &f32| v.is_finite());
        self.get(i).map_or(or, |s| read(s).unwrap_or_else(|| stop(&format!("a number was expected, not \"{s}\""))))
    }
    /// How large the picture gets: 1 is the size the film says.
    fn scale(&self, i: usize) -> f32 {
        let s = self.num(i, 1.0);
        if s <= 0.0 {
            stop(&format!("the scale is a number above 0, not {s}: 1 is the full size, 0.5 half of it"));
        }
        s
    }
}

impl Film {
    /// `draw(t, scale)` paints the moment t and depends on nothing else. The command line decides what is painted, see `HELP`.
    pub fn run(&self, draw: impl Fn(f32, f32) -> Art + Sync, sound: impl Fn() -> Option<Sound>) {
        let mut ask = Ask { words: std::env::args().skip(1).collect() };
        if ask.get(0) == Some("critic") {
            return crate::critic::critic(ask.get(1).unwrap_or("video.mp4"), ask.get(2).unwrap_or("critic"));
        }
        let style = match ask.flag("--look") {
            None => self.look,
            Some(n) if n == self.look.name || LOOKS.contains(&n.as_str()) => {
                if n == self.look.name {
                    self.look
                } else {
                    look(&n)
                }
            }
            Some(n) => stop(&format!("there is no look \"{n}\". Looks: {}", LOOKS.join(", "))),
        };
        set_look(style);
        let fps = ask.flag("--fps").map(|s| match s.parse() {
            Ok(n) if (1..=240).contains(&n) => n,
            _ => stop(&format!("--fps takes a number from 1 to 240, not \"{s}\"")),
        });
        let me = &Film { fps: fps.unwrap_or(self.fps), ..*self };
        let grey = ask.words.iter().position(|w| w == "--grey").map(|i| ask.words.remove(i)).is_some();
        let draw = |t: f32, scale: f32| {
            let mut a = draw(t, scale);
            if grey {
                for q in &mut a.px {
                    *q = [0.3 * q[0] + 0.59 * q[1] + 0.11 * q[2]; 3];
                }
            }
            a
        };
        // read by Talk::asked, wherever the film calls it
        let speech: Vec<String> = ["--voice", "--text"].iter().filter_map(|n| Some([n.to_string(), ask.flag(n)?])).flatten().collect();
        let music = ask.flag("--music");
        let at = ask.flag("--at").map_or(0.0, |s| s.parse().unwrap_or_else(|_| stop(&format!("--at takes seconds, not \"{s}\""))));
        let over = ask.flag("--over");
        let under = over.as_ref().map(|x| Under::new(x, at));
        let draw = |t: f32, scale: f32| {
            let mut a = draw(t, scale);
            a.cut_out(); // for films that do not call finish()
            a
        };
        // on a sheet nobody sees what is empty, so there it lies on something
        let shown = |t: f32, scale: f32, or: Option<Under>| {
            let mut a = draw(t, scale);
            if let Some(u) = under.clone().or(or) {
                u.lay(&mut a, t);
            }
            a
        };
        match ask.get(0) {
            Some("frame") => save(&shown(ask.num(1, 0.0), ask.scale(3), None), ask.get(2).unwrap_or("frame.png")),
            Some("zoom") => me.zoom(&ask, |t, scale| shown(t, scale, None)),
            Some("sheet") => me.sheet(&ask, |t, scale| shown(t, scale, Some(Under::Checks))),
            Some("looks") => me.looks(&ask, over.as_deref().unwrap_or("checks"), at, &speech),
            Some("moments") => me.moments(&ask, |t, scale| shown(t, scale, Some(Under::Checks))),
            Some("sound") => {
                let path = ask.get(1).unwrap_or("sound.wav");
                folder_of(path);
                match sound() {
                    Some(s) if std::fs::write(path, heard(&s)).is_ok() => say!("{path}"),
                    Some(_) => stop(&format!("{path} cannot be written")),
                    None => stop("this film has no sound"),
                }
            }
            Some("cast") => crate::cast::paint_cast(ask.get(1).unwrap_or("cast.png")),
            Some("check") => me.check(&ask, style.name, &speech, draw, sound),
            Some("render") => me.render(&ask, music, under.clone(), draw, sound),
            _ => say!("{HELP}\n\nLooks: {}", LOOKS.join(", ")),
        }
        if let Some("frame" | "zoom" | "sheet" | "cast" | "render") = ask.get(0) {
            say!("{}", marks(std::fs::read_to_string("marks.md").ok()));
        }
    }
    /// Places of one frame cut out and painted at twice the size, side by side.
    fn zoom(&self, ask: &Ask, draw: impl Fn(f32, f32) -> Art) {
        let places: Vec<[f32; 3]> = (3..).step_by(3).take_while(|i| ask.get(i + 2).is_some()).map(|i| [ask.num(i, 0.0), ask.num(i + 1, 0.0), ask.num(i + 2, 300.0).max(20.0)]).collect();
        if places.is_empty() {
            stop("which places? zoom 3.2 out/zoom.png 860 340 300 1180 720 200: the middle and the width of each, in the measures of the scene");
        }
        let a = draw(ask.num(1, 0.0), 2.0);
        let (side, cols) = (640usize, places.len().min(3));
        let mut out = Art::new((side + 8) * cols, (side + 8) * places.len().div_ceil(cols), 1.0);
        for (i, [x, y, wide]) in places.iter().enumerate() {
            let step = wide * 2.0 / side as f32;
            for v in 0..side {
                for u in 0..side {
                    // the mean of what a pixel of the tile covers, so that a wide place does not flicker
                    let n = step.ceil().max(1.0) as usize;
                    let mut sum = [0.0; 3];
                    for k in 0..n * n {
                        let at = |c: f32, m: usize, j: usize, max: usize| ((c - wide / 2.0) * 2.0 + (m as f32 + (j as f32 + 0.5) / n as f32) * step).clamp(0.0, max as f32 - 1.0) as usize;
                        let q = a.px[at(*y, v, k / n, a.h) * a.w + at(*x, u, k % n, a.w)];
                        (0..3).for_each(|c| sum[c] += q[c] / (n * n) as f32);
                    }
                    let w = out.w;
                    out.px[((i / cols) * (side + 8) + v) * w + (i % cols) * (side + 8) + u] = sum;
                }
            }
        }
        save(&out, ask.get(2).unwrap_or("zoom.png"));
    }

    fn sheet(&self, ask: &Ask, draw: impl Fn(f32, f32) -> Art + Sync) {
        // `at` and the moments themselves, or so many of them from one second to another
        let own: Vec<f32> = if ask.get(2) == Some("at") { (3..ask.words.len()).map(|i| ask.num(i, 0.0)).collect() } else { vec![] };
        let n = if ask.get(2) != Some("at") {
            ask.num(2, 12.0).max(1.0) as usize
        } else if own.is_empty() {
            stop("which moments? sheet out.png at 1.2 3.4 7")
        } else {
            own.len()
        };
        let (from, to) = if own.is_empty() { (ask.num(3, 0.0), ask.num(4, self.seconds - 0.05)) } else { (0.0, 0.0) };
        // upright pictures stand in more columns, so that the sheet stays readable
        let cols = if n <= 4 {
            n.min(2)
        } else if self.height > self.width {
            6
        } else {
            3
        };
        let s = if self.height > self.width { 320.0 } else { 600.0 } / self.width as f32;
        let at = |i: usize| own.get(i).copied().unwrap_or(from + (to - from) * i as f32 / (n.max(2) - 1) as f32);
        let mut out: Option<Art> = None;
        let font = Font::find("sans bold");
        self.each(
            n,
            |i| draw(at(i), s),
            |i, a| {
                let o = out.get_or_insert_with(|| Art::new((a.w + 8) * cols, (a.h + 8) * n.div_ceil(cols), 1.0));
                for y in 0..a.h {
                    let start = ((i / cols) * (a.h + 8) + y) * o.w + (i % cols) * (a.w + 8);
                    o.px[start..start + a.w].copy_from_slice(&a.px[y * a.w..(y + 1) * a.w]);
                }
                stamp(o, &font, at(i), ((i % cols) * (a.w + 8), (i / cols) * (a.h + 8)));
            },
        );
        save(&out.unwrap(), ask.get(1).unwrap_or("sheet.png"));
    }

    /// For `check`: a row of five frames for every place `from:to:x:y`, cut out around it.
    fn moments(&self, ask: &Ask, draw: impl Fn(f32, f32) -> Art + Sync) {
        let spots: Vec<[f32; 4]> = (2..)
            .map_while(|i| ask.get(i))
            .filter_map(|s| s.split(':').map(|v| v.parse().ok()).collect::<Option<Vec<f32>>>()?.try_into().ok())
            .collect();
        if spots.is_empty() {
            stop("moments takes places like 3.5:3.6:0.4:0.6, from, to, where in the frame");
        }
        const COLS: usize = 5;
        let (step, k) = (1.0 / self.fps as f32, 1200.0 / self.width.max(self.height) as f32);
        // the frame before it, what happens, the frame after it
        let at = |i: usize| {
            let [from, to, ..] = spots[i / COLS];
            let (a, b) = if to - from < 2.5 * step { (from - 2.0 * step, from + 2.0 * step) } else { (from - step, to + step) };
            (a + (b - a) * (i % COLS) as f32 / (COLS - 1) as f32).clamp(0.0, self.seconds - step)
        };
        let (w, h, gap) = (380, 300, 6);
        let mut out = Art::new((w + gap) * COLS, (h + gap) * spots.len(), 1.0);
        let font = Font::find("sans bold");
        self.each(
            spots.len() * COLS,
            |i| draw(at(i), k),
            |i, a| {
                let [.., x, y] = spots[i / COLS];
                let corner = |at: f32, all: usize, part: usize| ((at * all as f32) as usize).saturating_sub(part / 2).min(all.saturating_sub(part));
                let (x0, y0) = (corner(x, a.w, w), corner(y, a.h, h));
                let (ox, oy) = (i % COLS * (w + gap), i / COLS * (h + gap));
                for y in 0..h.min(a.h) {
                    let to = (oy + y) * out.w + ox;
                    let n = w.min(a.w);
                    out.px[to..to + n].copy_from_slice(&a.px[(y0 + y) * a.w + x0..][..n]);
                }
                stamp(&mut out, &font, at(i), (ox, oy));
            },
        );
        save(&out, ask.get(1).unwrap_or("moments.png"));
    }

    /// The same moment in every look, each painted by its own process because scenes keep their background.
    fn looks(&self, ask: &Ask, over: &str, at: f32, speech: &[String]) {
        let (t, path) = (ask.num(1, self.seconds / 2.0).to_string(), ask.get(2).unwrap_or("looks.png"));
        let me = std::env::current_exe().unwrap_or_else(|_| stop("the program does not know where it is"));
        folder_of(path);
        let brief = Brief::new(format!("dedraw-looks-{}", std::process::id()));
        let dir = &brief.0;
        if std::fs::create_dir_all(dir).is_err() {
            stop("no room for temporary pictures");
        }
        let s = (1280.0 / self.width.max(self.height) as f32).to_string(); // fine hatching needs room
        for (part, names) in LOOKS.chunks(6).enumerate() {
            let paint = |(i, l): (usize, &&str)| {
                Command::new(&me)
                    .args(["frame", &t])
                    .arg(dir.join(format!("{:02}.png", part * 6 + i)))
                    .args([&s, "--look", l, "--over", over, "--at", &at.to_string()])
                    .args(speech)
                    .stdout(Stdio::null())
                    .spawn()
            };
            let jobs: Vec<Child> = names.iter().enumerate().filter_map(|j| paint(j).ok()).collect();
            for mut j in jobs {
                if !j.wait().is_ok_and(|s| s.success()) {
                    stop("one of the looks could not be painted");
                }
            }
        }
        let tile = if self.height > self.width {
            "scale=320:-2:flags=area,tile=6x2:padding=10:color=white"
        } else {
            "scale=640:-2:flags=area,tile=3x4:padding=10:color=white"
        };
        let ok = crate::tool("ffmpeg")
            .args(["-nostdin", "-v", "error", "-y", "-i"])
            .arg(dir.join("%02d.png"))
            .args(["-vf", tile, "-frames:v", "1", "-update", "1", path])
            .status();
        if !ok.is_ok_and(|s| s.success()) {
            stop(&format!("ffmpeg could not write {path}"));
        }
        say!("{path}\nleft to right, top to bottom: {}", LOOKS.join(", "));
    }

    /// What a sheet hides: dead time, jumps, frames that depend on other frames.
    fn check(&self, ask: &Ask, look: &str, speech: &[String], draw: impl Fn(f32, f32) -> Art + Sync, sound: impl Fn() -> Option<Sound>) {
        let (start, end) = (ask.num(1, 0.0).max(0.0), ask.num(2, self.seconds).min(self.seconds));
        if end - start < 0.1 {
            stop("check takes from and to in seconds: check 10 12.5");
        }
        STILL.store(true, Ordering::Relaxed);
        // Every frame as the film has it: does anything jerk or pop? All of it at one size: films keep what they have painted once.
        let full = self.fps as f32;
        let first = (start * full).round() as usize;
        let all = ((end * full).round() as usize).saturating_sub(first).max(2);
        let s = 640.0 / self.width.max(self.height) as f32;
        // for dead time 24 pictures a second are enough
        let step = self.fps.div_ceil(24).max(1);
        let fps = full / step as f32;
        let n = all.div_ceil(step);
        let (mut last, mut change, mut keep): (Option<Art>, Vec<f32>, Vec<(usize, Art)>) = (None, vec![], vec![]);
        let (mut watch, mut bodies): (Option<Watch>, Vec<Vec<Joints>>) = (None, vec![]);
        let (mut mixed, mut bare) = (vec![], vec![]);
        // four times a second: can one see the heads?
        let quarter = (self.fps / 4).max(1);
        let mut heads: Vec<Vec<(u32, [bool; 2])>> = vec![];
        let mut meant: Vec<f32> = vec![];
        let begun = std::time::Instant::now();
        crate::steady::NOTES.store(true, Ordering::Relaxed);
        self.each(
            all,
            |i| draw((first + i) as f32 / full, s),
            |i, mut a| {
                if (i + 1) % (5 * self.fps) == 0 && i + 1 < all {
                    eprintln!("{:.0} of {:.0} s looked at, {:.0} s", (i + 1) as f32 / full, all as f32 / full, begun.elapsed().as_secs_f32());
                }
                if a.meant {
                    meant.push((first + i) as f32 / full);
                }
                bodies.push(std::mem::take(&mut a.bodies));
                if i % quarter == 0 {
                    heads.push(bodies.last().unwrap().iter().filter_map(|j| crate::steady::head(&a, j).map(|w| (j.who, w))).collect());
                }
                mixed.push(std::mem::take(&mut a.mixed));
                watch.get_or_insert_with(|| Watch::new(a.w, a.h)).see(&a.px);
                if i % step == 0 {
                    bare.extend(bare_edge(&a).map(|side| (first + i, side)));
                }
                if i % step > 0 {
                    return;
                }
                if let Some(l) = &last {
                    change.push(differ(l, &a));
                }
                if i / step % (n / 5).max(2) == 1 {
                    keep.push((i / step, a.clone()));
                }
                last = Some(a);
            },
        );
        crate::steady::NOTES.store(false, Ordering::Relaxed);
        let mut bad = 0;
        for (i, a) in keep.iter().rev() {
            let t = (first + *i * step) as f32 / full;
            if differ(a, &draw(t, s)) > 1e-4 {
                bad += 1;
                say!("{t:.2} s: looks different when it is painted again. draw() must depend on t alone.");
            }
        }

        let mut found = crate::steady::ghosts(&mixed, full);
        if let Some(w) = watch {
            let mut ends = w.shots();
            ends.push(bodies.len());
            for v in ends.windows(2) {
                let first = v[0] as f32 / full;
                found.extend(jerks(&bodies[v[0]..v[1]], full).into_iter().map(|j| Jerk { from: j.from + first, to: j.to + first, ..j }));
            }
            found.extend(w.pops(full));
        }
        let begin = first as f32 / full;
        found.iter_mut().for_each(|j| (j.from, j.to) = (j.from + begin, j.to + begin));
        // what the film says it wants
        let before = found.len();
        found.retain(|j| !meant.iter().any(|t| *t > j.from - 0.12 && *t < j.to + 0.12));
        let wanted = before - found.len();
        // what goes on for some frames, a wipe, a flash, a thing that flies, is one thing
        found.sort_by(|a, b| a.what.cmp(&b.what).then(a.from.total_cmp(&b.from)));
        found = found.into_iter().fold(vec![], |mut all: Vec<Jerk>, j| {
            match all.last_mut() {
                Some(l) if l.what == j.what && j.what.contains("picture") && j.from - l.to < 0.13 => {
                    if j.much > l.much {
                        (l.much, l.at) = (j.much, j.at);
                    }
                    l.to = l.to.max(j.to);
                }
                _ => all.push(j),
            }
            all
        });
        found.sort_by(|a, b| b.much.total_cmp(&a.much));
        let mut worst: Vec<Jerk> = found.iter().take(10).cloned().collect();
        let more = found.len().saturating_sub(40);
        found.truncate(40);
        found.sort_by(|a, b| a.from.total_cmp(&b.from));
        for j in &found {
            let to = if j.to > j.from { format!("-{:.2}", j.to) } else { String::new() };
            say!("{:.2}{to} s: {}, at {:.2} {:.2} of the frame, {:.1} times what one notices", j.from, j.what, j.at[0], j.at[1], j.much);
        }
        if more > 0 {
            say!("and {more} smaller ones");
        }
        if wanted > 0 {
            say!("{wanted} left out where the film calls a.meant()");
        }
        // the worst of them to look at, painted by a process of its own: films keep what they have painted once, and this is larger
        if !worst.is_empty() {
            worst.sort_by(|a, b| a.from.total_cmp(&b.from));
            let mut me = Command::new(std::env::current_exe().unwrap_or_else(|_| stop("the film cannot find itself")));
            // parts of a film can be checked at the same time, each has its own picture
            let picture = ask.get(1).map_or("out/check.png".to_string(), |from| format!("out/check-{from}.png"));
            me.arg("moments").arg(picture).args(worst.iter().map(|j| format!("{}:{}:{}:{}", j.from, j.to, j.at[0], j.at[1])));
            let _ = me.args(["--look", look]).args(speech).status();
        }

        // what critics find in every second film
        for (what, say_it) in [
            "is as bright as what is behind it: on a phone it drowns. Look at the frame with --grey, then make the wall darker or lighter there, or put a light behind it",
            "is cut off by the upper edge: lower it or go further away, unless you want just that",
        ]
        .iter()
        .enumerate()
        {
            for (from, to) in crate::steady::spells(&heads, what) {
                bad += 1;
                let sec = |i: usize| begin + (i * quarter) as f32 / full;
                say!("{:.1}-{:.1} s: a head {say_it}.", sec(from), sec(to));
            }
        }

        // and nobody who writes the film hears it
        let ear = if start == 0.0 { sound() } else { None };
        if let Some(word) = ear.and_then(|s| crate::sound::silent(&s.mix(), crate::sound::RATE)) {
            bad += 1;
            say!("sound: {word}.");
        }

        // nobody looks at the edge of the picture while he draws
        if !bare.is_empty() {
            bad += 1;
            let at: Vec<String> = bare.iter().take(4).map(|(i, side)| format!("{:.2} s ({side})", *i as f32 / full)).collect();
            say!("the picture does not reach its edge at {}{}: a bare strip. Paint the ground and the sky further out than the camera ever sees.", at.join(", "), if bare.len() > 4 { ", ..." } else { "" });
        }
        let sec = |i: usize| begin + i as f32 / fps;
        let mut from = 0;
        for i in 0..=change.len() {
            if i < change.len() && change[i] < 0.00002 {
                continue;
            }
            if sec(i) - sec(from) > 0.7 {
                bad += 1;
                say!("{:.1}-{:.1} s: nothing moves at all. Let something small live: breath, blink, steam.", sec(from), sec(i));
            }
            from = i + 1;
        }
        // a cut stands out from the frames around it, a camera that moves does not
        let usual = |i: usize| {
            let mut v: Vec<f32> = (i.saturating_sub(4)..(i + 5).min(change.len())).filter(|k| *k != i).map(|k| change[k]).collect();
            v.sort_by(f32::total_cmp);
            v.get(v.len() / 2).copied().unwrap_or(0.0)
        };
        let cuts: Vec<String> =
            (0..change.len()).filter(|i| change[*i] > 0.05 && change[*i] > 1.7 * usual(*i)).map(|i| format!("{:.2}", sec(i + 1))).collect();
        if !cuts.is_empty() {
            say!("the whole picture changes at {} s: right if these are cuts or flashes", cuts.join(", "));
        }
        // every second frame the same: the drawing moves in steps
        let lone = (1..change.len().saturating_sub(1)).filter(|i| change[*i] < 0.00002 && change[i - 1] > 0.0002 && change[i + 1] > 0.0002).count();
        if lone * 4 > change.len() {
            say!(
                "the drawing moves in steps, about {:.0} times a second. For fluid motion everything must follow t itself.",
                fps * (1.0 - lone as f32 / change.len() as f32)
            );
        }
        say!("{}", if bad == 0 && found.is_empty() { "nothing wrong found" } else { "look at these moments" });
    }

    fn render(
        &self,
        ask: &Ask,
        music: Option<String>,
        under: Option<Under>,
        draw: impl Fn(f32, f32) -> Art + Sync,
        sound: impl Fn() -> Option<Sound>,
    ) {
        let path = ask.get(1).unwrap_or("video.mp4");
        let (s, fps) = (ask.scale(2), self.fps as f32);
        let first = (ask.num(3, 0.0) * fps).round() as usize;
        let end = (ask.num(4, self.seconds).min(self.seconds) * fps).round() as usize;
        if end <= first {
            stop("the end lies before the start");
        }
        let (n, from) = (end - first, first as f32 / fps);
        let long = n as f32 / fps;
        let kind = path.rsplit('.').next().unwrap_or("").to_lowercase();
        folder_of(path);
        let brief = Brief::new(format!("dedraw-{}.wav", std::process::id()));
        let wav = &brief.0;
        let mut ear = None;
        let mut fade = true;
        if let Some(m) = music {
            if !std::path::Path::new(&m).exists() {
                stop(&format!("there is no file {m}"));
            }
            ear = Some(m);
        } else if kind != "gif" {
            if let Some(s) = sound() {
                // a whole film that runs in a circle goes on where it began
                fade = !(s.ring && first == 0 && end == (self.seconds * fps).round() as usize);
                if std::fs::write(wav, heard(&s)).is_ok() {
                    ear = Some(wav.to_string_lossy().to_string());
                }
            }
        }
        let holds = matches!(kind.as_str(), "mov" | "webm" | "gif"); // these can be see-through
        let (file, below) = match &under {
            Some(Under::File(f, at)) => (Some((f.clone(), at + from)), None),
            other => (None, other.clone()),
        };
        let start = std::time::Instant::now();
        let mut out: Option<(Child, bool)> = None;
        self.each(
            n,
            |i| {
                let t = (i + first) as f32 / fps;
                let mut a = draw(t, s);
                let clear = a.clear.is_some();
                if let Some(u) = &below {
                    u.lay(&mut a, t);
                } else if clear && !holds && file.is_none() {
                    Under::Color([0.8; 3]).lay(&mut a, t);
                }
                (a.w, a.h, clear, a.clear.is_some(), bytes(&a))
            },
            |i, (w, h, clear, open, data)| {
                let (f, was) = out.get_or_insert_with(|| {
                    // the first frame knows the size
                    if clear && !holds && under.is_none() {
                        say!("{path} cannot be see-through, so the film lies on grey. Take .mov or .webm, or lay it over something with --over");
                    }
                    if !clear && file.is_some() {
                        stop("--over is for a film without a background: call a.track() on the sheet before anything is painted, and paint no background");
                    }
                    let job = Job { path, kind: &kind, size: (w, h), fps: self.fps, long, from, clear: open, file: file.clone(), ear: ear.clone(), fade };
                    (ffmpeg(&job.words().iter().map(|s| s.as_str()).collect::<Vec<_>>()), clear)
                });
                if *was != clear {
                    stop("some frames have a background and some have none: call a.track() in all of them or in none");
                }
                if f.stdin.as_mut().unwrap().write_all(&data).is_err() {
                    stop(&format!("ffmpeg could not write {path}"));
                }
                if (i + 1) % 60 == 0 || i + 1 == n {
                    eprintln!("{}/{n}  {:.0} s", i + 1, start.elapsed().as_secs_f32());
                }
            },
        );
        let (mut f, _) = out.unwrap();
        drop(f.stdin.take());
        if !f.wait().is_ok_and(|s| s.success()) {
            stop(&format!("ffmpeg could not write {path}"));
        }
        say!("{path}");
    }

    /// Paint on all cores, hand over in order. Workers wait when they are too far ahead, so memory stays small.
    fn each<T: Send>(&self, n: usize, work: impl Fn(usize) -> T + Sync, mut done: impl FnMut(usize, T)) {
        let cores = std::thread::available_parallelism().map_or(4, |c| c.get()).min(n);
        let next = AtomicUsize::new(0);
        let written = (Mutex::new(0usize), Condvar::new());
        let broken = AtomicBool::new(false);
        /// If one frame panics nobody waits for it any more.
        struct Fall<'a>(&'a AtomicBool, &'a (Mutex<usize>, Condvar));
        impl Drop for Fall<'_> {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    let _lock = self.1 .0.lock();
                    self.0.store(true, Ordering::Relaxed);
                    self.1 .1.notify_all();
                }
            }
        }
        let (tx, rx) = mpsc::channel();
        std::thread::scope(|s| {
            for _ in 0..cores {
                let (tx, next, work, written, broken) = (tx.clone(), &next, &work, &written, &broken);
                s.spawn(move || {
                    let _fall = Fall(broken, written);
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= n {
                            break;
                        }
                        let mut w = written.0.lock().unwrap();
                        while i > *w + cores * 2 && !broken.load(Ordering::Relaxed) {
                            w = written.1.wait(w).unwrap();
                        }
                        drop(w);
                        if broken.load(Ordering::Relaxed) || tx.send((i, work(i))).is_err() {
                            break;
                        }
                    }
                });
            }
            let _fall = Fall(&broken, &written);
            drop(tx);
            let (mut wait, mut at) = (BTreeMap::new(), 0);
            for (i, a) in rx {
                wait.insert(i, a);
                while let Some(a) = wait.remove(&at) {
                    done(at, a);
                    at += 1;
                    *written.0.lock().unwrap() = at;
                    written.1.notify_all();
                }
            }
        });
    }
}

/// One call of ffmpeg: frames come in, a film goes out.
struct Job<'a> {
    path: &'a str,
    kind: &'a str,
    size: (usize, usize),
    fps: usize,
    long: f32,
    /// second of the film where the rendered part begins
    from: f32,
    /// the frames carry how solid they are
    clear: bool,
    /// the video below, and where to begin in it
    file: Option<(String, f32)>,
    ear: Option<String>,
    /// the sound goes out with the last picture
    fade: bool,
}
impl Job<'_> {
    fn words(&self) -> Vec<String> {
        let ((w, h), rate) = (self.size, self.fps);
        let mut o: Vec<String> = vec![];
        let mut add = |s: &str| o.extend(s.split(' ').map(String::from));
        add(&format!("-f rawvideo -pix_fmt {} -s {w}x{h} -r {rate} -i -", if self.clear { "rgba" } else { "rgb24" }));
        let (mut voices, mut next) = (vec![], 1);
        let mut film = "[0:v]".to_string();
        if let Some((file, at)) = &self.file {
            o.extend(Under::input(file, *at));
            film = format!("[1:v]{},fps={rate},format=gbrp[under];[under][0:v]overlay=format=gbrp", Under::fit(w, h));
            if has_sound(file) {
                voices.push("[1:a]");
            }
            next = 2;
        }
        if let Some(e) = &self.ear {
            o.extend(["-ss".into(), self.from.to_string(), "-i".into(), e.clone()]);
            voices.push(if next == 1 { "[1:a]" } else { "[2:a]" });
        }
        let clear = self.clear && self.file.is_none();
        // the colours of HD video, and the file says so: without it every player guesses for itself
        let hd = "scale=out_color_matrix=bt709:out_range=tv";
        // players want an even number of rows and columns
        let even = "crop=trunc(iw/2)*2:trunc(ih/2)*2";
        let comma = if self.file.is_some() { "," } else { "" };
        let (video, codec) = match self.kind {
            "gif" => {
                let (p, u) = if clear { (":reserve_transparent=1", ":alpha_threshold=128") } else { ("", "") };
                (
                    format!("fps=20,split[a][b];[a]palettegen=stats_mode=diff{p}[p];[b][p]paletteuse=dither=bayer:bayer_scale=4{u}"),
                    if clear { "-gifflags -offsetting -loop 0" } else { "-loop 0" },
                )
            }
            "mov" if clear => (format!("{hd},format=yuva444p10le"), "-c:v prores_ks -profile:v 4444 -vendor apl0"),
            "webm" => (
                format!("{even},{hd},format={}", if clear { "yuva420p" } else { "yuv420p" }),
                "-c:v libvpx-vp9 -crf 24 -b:v 0 -row-mt 1 -deadline good -cpu-used 3 -auto-alt-ref 0",
            ),
            _ => (format!("{even},{hd},format=yuv420p"), mp4()),
        };
        let mut graph = format!("{film}{comma}{video}[v]");
        let long = self.long;
        if self.kind != "gif" && !voices.is_empty() {
            let mix = if voices.len() > 1 { "amix=inputs=2:duration=longest:normalize=0,alimiter=limit=0.95:level=0," } else { "" };
            let end = if self.fade { format!("afade=t=out:st={}:d=0.6", (long - 0.6).max(0.0)) } else { "anull".into() };
            graph += &format!(";{}{mix}{end}[a]", voices.concat());
        }
        o.extend(["-filter_complex".into(), graph, "-map".into(), "[v]".into()]);
        let mut add = |s: &str| o.extend(s.split(' ').map(String::from));
        if self.kind != "gif" {
            if !voices.is_empty() {
                add("-map [a]");
                add(match self.kind {
                    "mov" if clear => "-c:a pcm_s16le",
                    "webm" => "-c:a libopus -b:a 160k",
                    _ => "-c:a aac -b:a 192k",
                });
            }
            add("-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv");
        }
        add(codec);
        o.extend(["-t".into(), long.to_string(), self.path.into()]);
        o
    }
}
/// Some systems ship ffmpeg without the usual encoder for mp4 (Fedora does): take what is there.
fn mp4() -> &'static str {
    [("libx264", "-c:v libx264 -crf 17 -preset medium -movflags +faststart"), ("libopenh264", "-c:v libopenh264 -b:v 16M -movflags +faststart")]
        .iter()
        .find(|(name, _)| can_write(name))
        .map_or("-c:v mpeg4 -q:v 2 -movflags +faststart", |(_, words)| words)
}
/// Whether the ffmpeg of this computer has an encoder.
pub fn can_write(encoder: &str) -> bool {
    static LIST: OnceLock<String> = OnceLock::new();
    let list = LIST.get_or_init(|| {
        let o = crate::tool("ffmpeg").args(["-hide_banner", "-nostdin", "-encoders"]).output();
        o.map_or(String::new(), |o| String::from_utf8_lossy(&o.stdout).to_string())
    });
    list.split_whitespace().any(|w| w == encoder)
}
fn has_sound(file: &str) -> bool {
    let out = crate::tool("ffmpeg").args(["-hide_banner", "-nostdin", "-i", file]).output();
    out.is_ok_and(|o| String::from_utf8_lossy(&o.stderr).contains("Audio:"))
}
