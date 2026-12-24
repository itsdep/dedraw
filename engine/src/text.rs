//! Words as drawn shapes. Letters come from a TrueType font of the computer, so any language it has works, and they can be painted, outlined and moved like everything else.
use crate::{art::*, film::stop, geom::*, look::*};
use std::{
    collections::HashMap,
    process::Command,
    sync::{Arc, Mutex},
};

pub struct Font {
    d: Vec<u8>,
    glyf: usize,
    loca: usize,
    hmtx: usize,
    cmap: usize,
    long: bool,
    wides: usize,
    count: usize,
    em: f32,
    pub up: f32,
    pub down: f32,
    /// fonts for signs this one does not have
    spare: Mutex<HashMap<char, Option<Arc<Font>>>>,
}
/// One letter: `body` to paint, `lines` to outline. Coordinates are around its own middle at the baseline, `at` is where it stands.
#[derive(Clone)]
pub struct Letter {
    pub body: Shape,
    pub lines: Vec<Shape>,
    pub at: P,
    pub wide: f32,
    pub sign: char,
}

impl Font {
    fn u16(&self, i: usize) -> usize {
        self.d.get(i..i + 2).map_or(0, |b| u16::from_be_bytes([b[0], b[1]]) as usize)
    }
    fn i16(&self, i: usize) -> f32 {
        self.u16(i) as u16 as i16 as f32
    }
    fn u32(&self, i: usize) -> usize {
        self.u16(i) << 16 | self.u16(i + 2)
    }
    /// A font file: .ttf or .ttc. Fonts with PostScript outlines (.otf) do not work.
    pub fn open(path: &str) -> Result<Font, String> {
        let d = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        let mut f = Font {
            d,
            glyf: 0,
            loca: 0,
            hmtx: 0,
            cmap: 0,
            long: false,
            wides: 0,
            count: 0,
            em: 1000.0,
            up: 0.8,
            down: 0.2,
            spare: Default::default(),
        };
        let start = if f.d.starts_with(b"ttcf") { f.u32(12) } else { 0 };
        let mut maps = 0;
        for i in 0..f.u16(start + 4) {
            let e = start + 12 + i * 16;
            let at = f.u32(e + 8);
            match f.d.get(e..e + 4).unwrap_or(b"") {
                b"glyf" => f.glyf = at,
                b"loca" => f.loca = at,
                b"hmtx" => f.hmtx = at,
                b"cmap" => maps = at,
                b"maxp" => f.count = f.u16(at + 4),
                b"head" => {
                    f.em = f.u16(at + 18) as f32;
                    f.long = f.u16(at + 50) == 1;
                }
                b"hhea" => {
                    f.wides = f.u16(at + 34);
                    f.up = f.i16(at + 4);
                    f.down = -f.i16(at + 6);
                }
                _ => {}
            }
        }
        if f.glyf == 0 || f.loca == 0 || maps == 0 {
            return Err(format!("{path} has no TrueType outlines"));
        }
        f.up /= f.em;
        f.down /= f.em;
        for want in [12, 4] {
            if f.cmap == 0 {
                for i in 0..f.u16(maps + 2) {
                    let at = maps + f.u32(maps + 4 + i * 8 + 4);
                    if f.u16(at) == want {
                        f.cmap = at;
                    }
                }
            }
        }
        if f.cmap == 0 {
            return Err(format!("{path}: unknown table of signs"));
        }
        Ok(f)
    }
    /// The font of this computer that is closest to a description: "Georgia", "sans bold", "Noto Serif:bold".
    /// Falls back to the usual fonts of Windows, macOS and Linux and says so.
    pub fn find(name: &str) -> Font {
        let (plain, bold) = match name.strip_suffix(" bold").or(name.strip_suffix(":bold")) {
            Some(n) => (n, true),
            None => (name, name == "bold"),
        };
        let ask = |more: &str, n: usize| -> Vec<(String, String)> {
            let what = format!("{plain}{}{more}", if bold { ":bold" } else { "" });
            let o = Command::new("fc-match").args(["-s", "-f", "%{family}\t%{file}\n", &what]).output();
            let text = o.map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
            text.lines().take(n).filter_map(|l| l.split_once('\t').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
        };
        let mut list = vec![(name.to_string(), name.to_string())];
        list.extend(ask(":fontformat=TrueType", 12));
        // where there is no fc-match
        let short = plain.to_lowercase().replace(' ', "");
        let tails: &[&str] = if bold { &["bd", "b", "-bold", "z"] } else { &["", "-regular"] };
        list.extend(tails.iter().map(|t| (plain.to_string(), format!("C:/Windows/Fonts/{short}{t}.ttf"))));
        for d in ["/System/Library/Fonts/Supplemental", "/System/Library/Fonts", "/Library/Fonts"] {
            list.extend(["ttf", "ttc"].map(|e| (plain.to_string(), format!("{d}/{plain}{}.{e}", if bold { " Bold" } else { "" }))));
        }
        for p in if bold {
            [
                "C:/Windows/Fonts/arialbd.ttf",
                "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            ]
        } else {
            ["C:/Windows/Fonts/arial.ttf", "/System/Library/Fonts/Supplemental/Arial.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
        } {
            list.push(("another font".into(), p.into()));
        }
        let (family, font) = list
            .into_iter()
            .find_map(|(n, p)| Some((n, Font::open(&p).ok()?)))
            .unwrap_or_else(|| stop("no TrueType font was found. Install one (Linux: sudo apt install fonts-dejavu-core) or give a .ttf file to Font::open"));
        let any = ["sans", "serif", "mono", "monospace", "sans-serif", "bold", "cursive", "fantasy", ""];
        let same = |family: &str| family.to_lowercase().contains(&plain.to_lowercase());
        if !any.contains(&plain.to_lowercase().as_str()) && !same(&family) {
            let why = match ask("", 1).first() {
                Some((n, file)) if same(n) => format!("is here only as {file}, and only .ttf and .ttc can be read"),
                _ => "is not on this computer".into(),
            };
            // once, also when a film looks for its font in every frame
            static SAID: Mutex<Vec<String>> = Mutex::new(vec![]);
            let mut said = SAID.lock().unwrap();
            if !said.iter().any(|n| n == name) {
                eprintln!("warning: the font \"{name}\" {why}. Taken instead: {}", family.split(',').next().unwrap_or(&family));
                said.push(name.into());
            }
        }
        font
    }
    fn glyph(&self, c: char) -> usize {
        let (m, c) = (self.cmap, c as usize);
        if self.u16(m) == 12 {
            for i in 0..self.u32(m + 12) {
                let g = m + 16 + i * 12;
                if c >= self.u32(g) && c <= self.u32(g + 4) {
                    return self.u32(g + 8) + c - self.u32(g);
                }
            }
            return 0;
        }
        let n = self.u16(m + 6) / 2;
        for i in 0..n {
            let end = self.u16(m + 14 + i * 2);
            if c <= end {
                let start = self.u16(m + 16 + (n + i) * 2);
                if c < start {
                    return 0;
                }
                let delta = self.u16(m + 16 + (2 * n + i) * 2);
                let at = m + 16 + (3 * n + i) * 2;
                let r = self.u16(at);
                if r == 0 {
                    return (c + delta) & 0xffff;
                }
                let g = self.u16(at + r + (c - start) * 2);
                return if g == 0 { 0 } else { (g + delta) & 0xffff };
            }
        }
        0
    }
    /// Does the font have this sign?
    pub fn has(&self, c: char) -> bool {
        c.is_whitespace() || self.glyph(c) != 0
    }
    fn rings(&self, g: usize, deep: usize) -> Vec<Vec<P>> {
        if g >= self.count || deep > 5 {
            return vec![];
        }
        let off = |i: usize| if self.long { self.u32(self.loca + i * 4) } else { self.u16(self.loca + i * 2) * 2 };
        let (s, e) = (off(g), off(g + 1));
        if e <= s {
            return vec![];
        }
        let s = self.glyf + s;
        let n = self.i16(s);
        let mut i = s + 10;
        if n < 0.0 {
            // made of other letters
            let mut out = vec![];
            loop {
                let (fl, part) = (self.u16(i), self.u16(i + 2));
                i += 4;
                let b = |i: usize| self.d.get(i).map_or(0.0, |v| *v as i8 as f32);
                let (x, y) = if fl & 1 != 0 {
                    i += 4;
                    (self.i16(i - 4), self.i16(i - 2))
                } else {
                    i += 2;
                    (b(i - 2), b(i - 1))
                };
                let k = |i: usize| self.i16(i) / 16384.0;
                let mut m = [1.0, 0.0, 0.0, 1.0];
                if fl & 8 != 0 {
                    m = [k(i), 0.0, 0.0, k(i)];
                    i += 2;
                } else if fl & 0x40 != 0 {
                    m = [k(i), 0.0, 0.0, k(i + 2)];
                    i += 4;
                } else if fl & 0x80 != 0 {
                    m = [k(i), k(i + 2), k(i + 4), k(i + 6)];
                    i += 8;
                }
                let (x, y) = if fl & 2 != 0 { (x, y) } else { (0.0, 0.0) };
                for r in self.rings(part, deep + 1) {
                    out.push(r.iter().map(|q| [q[0] * m[0] + q[1] * m[2] + x, q[0] * m[1] + q[1] * m[3] + y]).collect());
                }
                if fl & 0x20 == 0 {
                    break;
                }
            }
            return out;
        }
        let n = n as usize;
        let ends: Vec<usize> = (0..n).map(|k| self.u16(i + k * 2)).collect();
        let Some(total) = ends.last().map(|v| v + 1) else { return vec![] };
        i += n * 2;
        i += 2 + self.u16(i);
        let byte = |i: usize| self.d.get(i).copied().unwrap_or(0);
        let mut fl = vec![];
        while fl.len() < total {
            let f = byte(i);
            i += 1;
            fl.push(f);
            if f & 8 != 0 {
                for _ in 0..byte(i) {
                    fl.push(f);
                }
                i += 1;
            }
        }
        let mut axis = |short: u8, same: u8| -> Vec<f32> {
            let mut v = 0.0;
            (0..total)
                .map(|k| {
                    if fl[k] & short != 0 {
                        let d = byte(i) as f32;
                        i += 1;
                        v += if fl[k] & same != 0 { d } else { -d };
                    } else if fl[k] & same == 0 {
                        v += self.i16(i);
                        i += 2;
                    }
                    v
                })
                .collect()
        };
        let xs = axis(2, 16);
        let ys = axis(4, 32);
        let mut first = 0;
        ends.iter()
            .map(|end| {
                let q: Vec<(P, bool)> = (first..=*end).map(|k| ([xs[k], ys[k]], fl[k] & 1 != 0)).collect();
                first = end + 1;
                // between two points off the curve lies one on it
                let mut full: Vec<(P, bool)> = vec![];
                for k in 0..q.len() {
                    let (a, b) = (q[k], q[(k + 1) % q.len()]);
                    full.push(a);
                    if !a.1 && !b.1 {
                        full.push((mix2(a.0, b.0, 0.5), true));
                    }
                }
                let Some(on) = full.iter().position(|v| v.1) else { return vec![] };
                full.rotate_left(on);
                let mut out = vec![];
                let m = full.len();
                let mut k = 0;
                while k < m {
                    let a = full[k];
                    let b = full[(k + 1) % m];
                    if b.1 {
                        let n = 4;
                        for z in 0..n {
                            out.push(mix2(a.0, b.0, z as f32 / n as f32));
                        }
                        k += 1;
                    } else {
                        let c = full[(k + 2) % m];
                        for z in 0..7 {
                            let u = z as f32 / 7.0;
                            out.push(mix2(mix2(a.0, b.0, u), mix2(b.0, c.0, u), u));
                        }
                        k += 2;
                    }
                }
                out
            })
            .filter(|r: &Vec<P>| r.len() > 2)
            .collect()
    }
    fn wide(&self, g: usize) -> f32 {
        self.i16(self.hmtx + g.min(self.wides.max(1) - 1) * 4) / self.em
    }
    /// Another font of this computer for a sign that is missing here. Without one the sign is left out, with a warning, instead of an empty box.
    fn other(&self, c: char) -> Option<Arc<Font>> {
        let mut all = self.spare.lock().unwrap();
        all.entry(c)
            .or_insert_with(|| {
                let o = Command::new("fc-match")
                    .args(["-s", "-f", "%{file}\n", &format!("sans:bold:fontformat=TrueType:charset={:x}", c as u32)])
                    .output();
                let list = o.map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
                let found = list.lines().take(6).find_map(|p| Font::open(p).ok().filter(|f| f.glyph(c) != 0 && !f.rings(f.glyph(c), 0).is_empty()));
                if found.is_none() && !c.is_control() {
                    eprintln!("warning: no TrueType font here has the sign {c:?}, it is left out");
                }
                found.map(Arc::new)
            })
            .clone()
    }
    fn step(&self, c: char) -> f32 {
        if self.has(c) {
            self.wide(self.glyph(c))
        } else {
            self.other(c).map_or(0.0, |f| f.wide(f.glyph(c)))
        }
    }
    /// Length of a line of text.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        text.chars().map(|c| self.step(c) * size).sum()
    }
    /// Lines of text around `at`: `\n` starts a new line, `at` is the middle of the first baseline. One `Letter` for every visible sign.
    pub fn letters(&self, text: &str, at: P, size: f32) -> Vec<Letter> {
        let mut out = vec![];
        for (row, l) in text.lines().enumerate() {
            let mut x = at[0] - self.width(l, size) / 2.0;
            let y = at[1] + row as f32 * size * 1.16;
            for c in l.chars() {
                let w = self.step(c) * size;
                let other = if self.has(c) {
                    None
                } else {
                    let Some(f) = self.other(c) else { continue };
                    Some(f)
                };
                let f = other.as_deref().unwrap_or(self);
                let k = size / f.em;
                let lines: Vec<Shape> = f
                    .rings(f.glyph(c), 0)
                    .iter()
                    .map(|r| Shape { pts: r.iter().map(|q| [q[0] * k - w / 2.0, -q[1] * k]).collect(), closed: true })
                    .collect();
                // rings joined by a bridge without width: one shape with holes
                let mut pts = vec![];
                for s in &lines {
                    pts.extend(&s.pts);
                    pts.push(s.pts[0]);
                }
                for s in lines.iter().rev().skip(1) {
                    pts.push(s.pts[0]);
                }
                if !lines.is_empty() {
                    out.push(Letter { body: Shape { pts, closed: true }, lines, at: p(x + w / 2.0, y), wide: w, sign: c });
                }
                x += w;
            }
        }
        out
    }
    /// Break a sentence so that no line is longer than `wide` and no word is left alone in the last one.
    pub fn wrap(&self, text: &str, size: f32, wide: f32) -> String {
        let rows = self.fold(text, size, wide).lines().count();
        let mut w = wide;
        while w > wide * 0.4 && self.fold(text, size, w * 0.96).lines().count() == rows {
            w *= 0.96;
        }
        self.fold(text, size, w)
    }
    fn fold(&self, text: &str, size: f32, wide: f32) -> String {
        let mut out = String::new();
        let mut l = String::new();
        for w in text.split_whitespace() {
            let next = if l.is_empty() { w.to_string() } else { format!("{l} {w}") };
            if !l.is_empty() && self.width(&next, size) > wide {
                out += &l;
                out.push('\n');
                l = w.into();
            } else {
                l = next;
            }
        }
        out + &l
    }
}
impl Art {
    /// A letter as a solid thing in the current look. `width` 0 leaves the outline out.
    pub fn letter(&mut self, l: &Letter, m: &Mat, width: f32) {
        self.with(Aff::at(l.at, 0.0, 1.0, 1.0), |a| a.glyph(l, m, width));
    }
    /// The same around 0,0, for letters that move: `a.with(Aff::at(l.at, turn, sx, sy), |a| a.glyph(l, &m, 4.0))`.
    pub fn glyph(&mut self, l: &Letter, m: &Mat, width: f32) {
        self.paint(&l.body, m);
        if width > 0.0 {
            for s in &l.lines {
                self.contour(s, m, width);
            }
        }
    }
    /// Plain words in one colour, for captions. No look may make them pale, and where bodies are dark the words shine.
    pub fn words(&mut self, f: &Font, text: &str, at: P, size: f32, c: C) {
        let old = self.style;
        (self.style.vivid, self.style.lift) = (1.0, 0.0);
        let c = if old.shade == Shade::Neon && grey(c) < 0.45 { hex("#fff2d8") } else { c };
        for l in f.letters(text, at, size) {
            let s = l.body.mv(l.at[0], l.at[1]);
            self.tone(&s, c, 1.0);
        }
        self.style = old;
    }
}
