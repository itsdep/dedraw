//! Speech: lips, head and brows that follow a recorded voice, or a text that nobody has spoken yet.
use crate::{film::stop, geom::*, person::*, sound::*};
use std::{f32::consts::PI, process::Command};

/// How often the voice is looked at, in seconds.
const STEP: f32 = 0.01;
/// The mouth is ahead of the sound, as with everybody who speaks.
const AHEAD: f32 = 0.045;
/// So many steps are kept before the first sound and after the last one: the mouth comes to the first word and leaves the last one softly.
const ROUND: usize = 25;
/// A pause of this length ends a phrase.
const PAUSE: f32 = 0.24;

/// From when to when a word is spoken, and the word.
pub type Word = (f32, f32, String);

/// What the face does at one moment.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Said {
    /// how far the mouth is open, 0..1
    pub open: f32,
    /// lips: 0 round as in "oo", 1 drawn wide as in "ee"
    pub wide: f32,
    /// 1 inside a phrase, 0 in a pause
    pub on: f32,
    /// 1 on the words that carry the weight
    pub beat: f32,
}

/// Somebody speaks. `Talk::read("voice.m4a", "Hello!")` takes a recording and what is said in it, `Talk::listen("voice.m4a")` a recording alone,
/// `Talk::words("Hello!", 0.0)` makes the lips up from a text.
pub struct Talk {
    /// the recording, one channel; empty for a text
    pub(crate) wave: Vec<f32>,
    said: Vec<Said>,
    /// for a text: how loud every moment of it is and how much of it hisses
    air: Vec<[f32; 2]>,
    /// from when to when every phrase goes
    pub phrases: Vec<(f32, f32)>,
    /// every word of the text and from when to when it is spoken; empty if only a recording is there
    pub text: Vec<Word>,
}

/// A piece of the text for a caption: from when to when it stays, and its words with their times.
#[derive(Clone, Copy, Debug)]
pub struct Line<'a> {
    pub from: f32,
    pub to: f32,
    pub words: &'a [Word],
}

/// One sound of a text.
#[derive(Clone, Copy)]
struct Letter {
    /// how the lips stand: open, wide
    lips: [f32; 2],
    /// how long it usually takes; 0.2 and more is a pause
    long: f32,
    /// 1 at the beginning of a longer word
    heavy: f32,
    /// what the ear gets: how loud, and how much of it hisses
    loud: f32,
    hiss: f32,
    /// number of the word it belongs to
    word: Option<usize>,
    /// a digit, a sign: nobody knows how long it takes to say it
    loose: bool,
    /// a letter that always sounds the same
    plain: bool,
}
impl Letter {
    fn pause(&self) -> bool {
        self.word.is_none()
    }
}

/// What the ear finds in a recording at one moment, 0..1: how loud, how far down the jaw is, how wide the lips are, how much of it hisses.
#[derive(Clone, Copy, Default)]
struct Heard {
    loud: f32,
    jaw: f32,
    lip: f32,
    hiss: f32,
}

impl Talk {
    /// A recording of a voice: any sound or video file, without music in it.
    pub fn listen(file: &str) -> Talk {
        Talk::read(file, "")
    }
    /// A recording and the words that are spoken in it, all of them and in their order. The lips close where they have to, and `text` knows when
    /// every word comes, for captions.
    pub fn read(file: &str, words: &str) -> Talk {
        if !std::path::Path::new(file).exists() {
            stop(&format!("there is no file {file}"));
        }
        let o = Command::new("ffmpeg")
            .args(["-nostdin", "-v", "error", "-i", file, "-vn", "-af", "highpass=f=75", "-ac", "1", "-ar", "44100", "-f", "f32le", "-"])
            .output()
            .unwrap_or_else(|_| stop("ffmpeg was not found. Install it and try again."));
        let wave: Vec<f32> = o.stdout.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        if wave.len() < (RATE * 0.1) as usize {
            stop(&format!("{file} has no sound"));
        }
        Talk::hear(wave, words)
    }

    /// What the command line asks for: `--voice FILE` a recording, `--text "..."` what is said, in it or without it. `words` if there is no text.
    pub fn asked(words: &str) -> Talk {
        let flag = |name: &str| std::env::args().skip_while(|a| a != name).nth(1);
        match (flag("--voice"), flag("--text")) {
            (Some(f), t) => Talk::read(&f, &t.unwrap_or_default()),
            (None, t) => Talk::words(t.as_deref().unwrap_or(words), 0.0),
        }
    }

    /// Finds the lips in a wave of 44100 samples a second. `words` is what is said in it, or nothing.
    pub fn hear(wave: Vec<f32>, words: &str) -> Talk {
        let n = (wave.len() as f32 / RATE / STEP) as usize;
        // vowels live below 4 kHz, so a quarter of the samples is enough for them; what hisses lives above
        let (mut a, mut b, mut c) = (Tilt::default(), Tilt::default(), Tilt::default());
        let mut high = vec![0f32; n + 1];
        let mut low = vec![];
        for (i, v) in wave.iter().enumerate() {
            let x = b.go(a.go(*v, 4300.0, 0.54)[0], 4300.0, 1.3)[0];
            if i % 4 == 0 {
                low.push(x);
            }
            high[((i as f32 / RATE / STEP) as usize).min(n)] += c.go(*v, 5000.0, 0.7)[2].powi(2) / (RATE * STEP);
        }
        // the spectrum of a window of 32 ms at every step, on a row of pitches from 200 to 4000 Hz
        const TONES: usize = 40;
        let tone = |k: usize| 200.0 * 20f32.powf(k as f32 / (TONES - 1) as f32);
        let long = (0.032 * RATE / 4.0) as usize;
        let bell: Vec<f32> = (0..long).map(|i| 0.5 - 0.5 * (2.0 * PI * (i as f32 + 0.5) / long as f32).cos()).collect();
        let waves: Vec<Vec<[f32; 2]>> =
            (0..TONES).map(|k| (0..long).map(|i| 2.0 * PI * tone(k) * i as f32 / (RATE / 4.0)).map(|w| [w.cos(), w.sin()]).collect()).collect();
        let seen: Vec<[f32; TONES]> = (0..n)
            .map(|j| {
                let from = ((j as f32 + 0.5) * STEP * RATE / 4.0) as usize;
                let cut: Vec<f32> =
                    (0..long).map(|i| (from + i).checked_sub(long / 2).and_then(|i| low.get(i)).map_or(0.0, |v| v * bell[i])).collect();
                std::array::from_fn(|k| {
                    let s = cut.iter().zip(&waves[k]).fold([0f32; 2], |s, (v, w)| [s[0] + v * w[0], s[1] + v * w[1]]);
                    (s[0] * s[0] + s[1] * s[1]) / (long as f32 / 2.0).powi(2)
                })
            })
            .collect();

        // how loud, against the loud places of the same recording
        let db = |v: f32| 10.0 * v.max(1e-10).log10();
        let mut level: Vec<f32> = seen.iter().map(|s| db(s.iter().sum())).collect();
        let part = |v: &[f32], u: f32| {
            let mut v = v.to_vec();
            v.sort_by(f32::total_cmp);
            v.get(((v.len().max(1) - 1) as f32 * u) as usize).copied().unwrap_or(0.0)
        };
        let top = part(&level, 0.95);
        let still = (part(&level, 0.08) + 9.0).clamp(top - 30.0, top - 14.0);

        // where the weight of the sound lies: low down with the jaw shut, higher with it open; and above that the lips
        let middle = |s: &[f32; TONES], from: f32, to: f32, lift: f32| {
            let (mut sum, mut all) = (0.0, 1e-12);
            for (k, v) in s.iter().enumerate().filter(|(k, _)| tone(*k) >= from && tone(*k) <= to) {
                let v = v * (tone(k) / 1000.0).powf(lift);
                sum += v * tone(k).log2();
                all += v;
            }
            sum / all
        };
        let jaw: Vec<f32> = seen.iter().map(|s| middle(s, 200.0, 1150.0, 0.0)).collect();
        // a voice loses strength towards the top, so the top counts more here
        let lip: Vec<f32> = seen.iter().map(|s| middle(s, 640.0, 3100.0, 2.0)).collect();
        let voiced: Vec<usize> = (0..n).filter(|j| level[*j] > top - 14.0).collect();
        // every voice has its own range
        let range = |v: &[f32], usual: (f32, f32)| {
            let own: Vec<f32> = voiced.iter().map(|j| v[*j]).collect();
            let (a, b) = (part(&own, 0.1), part(&own, 0.9));
            // a short recording says little about the range, so it stays near the usual one
            let trust = smooth(0.6, 4.0, own.len() as f32 * STEP) * 0.8;
            (lerp(usual.0, a, trust), lerp(usual.1, b, trust))
        };
        let (shut, wide_open) = range(&jaw, (8.3, 9.5));
        let (round, broad) = range(&lip, (9.75, 11.15));
        let mut speaks: Vec<bool> = level.iter().map(|l| *l > still + 3.0).collect();
        // a sound far below the voice with silence on both sides is a breath or a chair
        let mut j = 0;
        while let Some(from) = (j..n).find(|j| speaks[*j]) {
            j = from;
            while let Some(more) = (j + 1..(j + 1 + (PAUSE / STEP) as usize).min(n)).rev().find(|k| speaks[*k]) {
                j = more;
            }
            if level[from..=j].iter().all(|l| *l < top - 15.0) {
                speaks[from..=j].fill(false);
                level[from..=j].fill(still);
            }
            j += 1;
        }
        let ear: Vec<Heard> = (0..n)
            .map(|j| {
                let jaw = smooth(shut - 0.12, wide_open + 0.12, jaw[j]);
                Heard {
                    loud: clamp01((level[j] - still) / (top - 3.0 - still).max(6.0)),
                    jaw,
                    // "ah" is as low as "oh" up there, but the open jaw draws the lips apart
                    lip: clamp01(smooth(round - 0.1, broad + 0.1, lip[j]) + 0.36 * smooth(0.55, 0.95, jaw)),
                    hiss: smooth(0.0, 9.0, db(high[j]) - level[j]),
                }
            })
            .collect();
        let mut raw: Vec<[f32; 2]> = ear
            .iter()
            .map(|h| {
                let open = h.loud.powf(1.15) * lerp(0.24, 1.0, h.jaw);
                [lerp(open, 0.17, h.hiss * smooth(0.0, 0.25, h.loud)), lerp(lerp(0.45, h.lip, smooth(0.05, 0.4, h.loud)), 0.6, h.hiss)]
            })
            .collect();
        let mass: Vec<f32> = level.iter().map(|l| clamp01((l - still) / (top - still))).collect();
        let (row, names) = spell(words);
        let mut text = vec![];
        if !names.is_empty() {
            let place = fit(&ear, &row);
            for (l, (a, b)) in row.iter().zip(&place).filter(|(l, _)| !l.pause()) {
                // lips that meet are heard badly and seen well: at least 50 ms
                let more = if l.lips[0] < 0.1 && b > a { 5usize.saturating_sub(b - a).div_ceil(2) } else { 0 };
                for r in &mut raw[a.saturating_sub(more)..(b + more).min(n)] {
                    r[0] = if l.lips[0] < 0.1 { r[0].min(l.lips[0]) } else { r[0] };
                    // English is not written as it is spoken, Russian and Ukrainian nearly are
                    r[1] = lerp(r[1], l.lips[1], if l.plain { 0.65 } else { 0.35 });
                }
            }
            text = told(&row, &place, names);
        }
        Talk::of(wave, raw, &speaks, &mass, text)
    }

    /// The words of a text in so many seconds (0: at the usual pace), for a film in which one reads what is said.
    pub fn words(text: &str, seconds: f32) -> Talk {
        let (mut row, names) = spell(text);
        // it begins with its first sound and ends with its last
        while row.last().is_some_and(|l| l.pause()) {
            row.pop();
        }
        let usual: f32 = row.iter().map(|l| l.long).sum::<f32>().max(STEP);
        let pace = if seconds > 0.0 { seconds / usual } else { 1.0 };
        let (mut raw, mut speaks, mut mass, mut place, mut air) = (vec![], vec![], vec![], vec![], vec![]);
        let mut end = 0.0;
        for l in &row {
            let from = raw.len();
            end += l.long * pace;
            while (raw.len() as f32) * STEP < end {
                raw.push(l.lips);
                air.push([l.loud, l.hiss]);
                speaks.push(l.long < 0.2);
                mass.push(if l.long < 0.2 { 0.45 + 0.55 * l.heavy } else { 0.0 });
            }
            place.push((from, raw.len()));
        }
        let text = told(&row, &place, names);
        Talk { air, ..Talk::of(vec![], raw, &speaks, &mass, text) }
    }

    /// Gives a text a voice while nobody has recorded one: it murmurs, no words, but every syllable where the lips are, as people in games do.
    /// `pitch` in Hz: 125 a man, 210 a woman, 290 a child. A recording stays as it is.
    pub fn mumble(mut self, pitch: f32) -> Talk {
        if !self.wave.is_empty() || self.air.is_empty() {
            return self;
        }
        // every word has its note, as in a tune; a sentence comes down at its end, a question goes up
        let mut notes = vec![0.0; self.air.len()];
        let mut place = 0;
        for (i, (from, to, word)) in self.text.iter().enumerate() {
            let last = word.ends_with(['.', '!', '?', '…']);
            let step = if last { 0 } else { ((hash(i as i32, 3, 9) * 3.0) as i32 - 1 + (i as i32 % 2)).clamp(-1, 2) };
            place = if last { 0 } else { (place + step).clamp(-1, 4) };
            // steps of a scale in which nothing sounds wrong
            let tone = [-3.0, 0.0, 2.0, 4.0, 7.0, 9.0][(place + 1) as usize];
            let end = if word.ends_with('?') {
                5.0
            } else if last {
                -3.0
            } else {
                0.0
            };
            for (j, n) in notes.iter_mut().enumerate().skip((from / STEP) as usize) {
                *n = tone + end * smooth(0.35, 1.0, (j as f32 * STEP - from) / (to - from).max(0.05));
            }
        }
        let (mut first, mut second, mut third, mut body, mut air, mut dull) =
            (Tilt::default(), Tilt::default(), Tilt::default(), Tilt::default(), Tilt::default(), Tilt::default());
        let (mut turn, mut note, mut loud, mut hiss) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let slow = |ms: f32| 1.0 - (-1000.0 / (ms * RATE)).exp();
        self.wave = (0..(self.seconds() * RATE) as usize)
            .map(|i| {
                let t = i as f32 / RATE;
                let s = self.at(t);
                let j = ((t / STEP) as usize).min(self.air.len() - 1);
                note += (notes[j] + 1.6 * s.beat - note) * slow(28.0);
                loud += (self.air[j][0] * s.on - loud) * slow(9.0);
                hiss += (self.air[j][1] * s.on - hiss) * slow(6.0);
                let f = pitch * 2f32.powf(note / 12.0) * (1.0 + 0.006 * (t * 34.0).sin());
                let dt = f / RATE;
                turn = (turn + dt).fract();
                // a saw without the sharp corner that would ring
                let corner = match () {
                    _ if turn < dt => 2.0 * (turn / dt) - (turn / dt).powi(2) - 1.0,
                    _ if turn > 1.0 - dt => ((turn - 1.0) / dt + 1.0).powi(2),
                    _ => 0.0,
                };
                let cords = dull.go(2.0 * turn - 1.0 - corner, 1500.0, 0.8)[0];
                // the mouth: the first resonance goes with the jaw, the second with the lips; short throats are higher
                let short = (pitch / 125.0).powf(0.3);
                let a = first.go(cords, lerp(270.0, 820.0, s.open) * short, 0.09)[1];
                let b = second.go(cords, lerp(720.0, 2250.0, clamp01(s.wide)) * short, 0.07)[1];
                let c = third.go(cords, 2800.0 * short, 0.06)[1];
                let hum = body.go(cords, f * 1.3, 0.5)[0];
                let s = air.go(hash(i as i32, 77, 3) * 2.0 - 1.0, 5200.0, 0.35)[1];
                (0.5 * a + 0.3 * b + 0.1 * c + 0.5 * hum) * loud * (0.35 + 0.65 * smooth(0.0, 0.35, self.at(t).open)) + 0.05 * s * hiss
            })
            .collect();
        self
    }

    /// Softens what was found: a mouth is a heavy thing and glides from sound to sound.
    fn of(wave: Vec<f32>, raw: Vec<[f32; 2]>, speaks: &[bool], mass: &[f32], text: Vec<Word>) -> Talk {
        let n = raw.len();
        let soft = |f: &dyn Fn(usize) -> f32, wide: f32| -> Vec<f32> {
            let r = (wide * 2.5 / STEP).ceil() as i32;
            let bell: Vec<f32> = (-r..=r).map(|k| (-(k as f32 * STEP / wide).powi(2) / 2.0).exp()).collect();
            (0..(n + 2 * ROUND) as i32)
                .map(|i| i - ROUND as i32)
                .map(|i| {
                    let (mut sum, mut all) = (0.0, 0.0);
                    for (k, w) in bell.iter().enumerate() {
                        let j = i + k as i32 - r;
                        // before and after the recording there is silence
                        sum += if j >= 0 && j < n as i32 { f(j as usize) * w } else { 0.0 };
                        all += w;
                    }
                    sum / all
                })
                .collect()
        };
        // phrases: speech without a longer pause in it
        let mut phrases: Vec<(f32, f32)> = vec![];
        for (j, _) in speaks.iter().enumerate().filter(|(_, s)| **s) {
            let t = j as f32 * STEP;
            match phrases.last_mut() {
                Some(l) if t - l.1 < PAUSE => l.1 = t + STEP,
                _ => phrases.push((t, t + STEP)),
            }
        }
        phrases.retain(|l| l.1 - l.0 > 0.045); // a click is not a word
        let inside = |j: usize| if phrases.iter().any(|l| (l.0..l.1).contains(&(j as f32 * STEP))) { 1.0 } else { 0.0 };
        let open = soft(&|j| raw[j][0] * inside(j), 0.024);
        let wide = soft(&|j| raw[j][1] - 0.45, 0.034);
        let on = soft(&inside, 0.07);

        // stress: the loudest syllables, not more than two in a second
        let near = soft(&|j| mass[j], 0.055).split_off(ROUND);
        let far = soft(&|j| mass[j], 0.45).split_off(ROUND);
        let mut peaks: Vec<usize> =
            (1..n.max(2) - 1).filter(|j| near[*j] >= near[j - 1] && near[*j] > near[j + 1] && near[*j] > far[*j] + 0.1).collect();
        peaks.sort_by(|a, b| (near[*b] - far[*b]).total_cmp(&(near[*a] - far[*a])));
        let mut heavy: Vec<usize> = vec![];
        for j in peaks {
            if heavy.iter().all(|h| h.abs_diff(j) as f32 * STEP > 0.5) {
                heavy.push(j);
            }
        }
        let beat = |j: usize| {
            let t = (j as f32 - ROUND as f32) * STEP;
            heavy.iter().map(|h| t - *h as f32 * STEP).map(|d| smooth(-0.13, 0.02, d) * (1.0 - smooth(0.06, 0.42, d))).fold(0.0, f32::max)
        };
        let said = (0..n + 2 * ROUND).map(|j| Said { open: open[j], wide: 0.45 + wide[j], on: on[j], beat: beat(j) }).collect();
        Talk { wave, said, phrases, text, air: vec![] }
    }

    /// How long it takes.
    pub fn seconds(&self) -> f32 {
        (self.said.len() - 2 * ROUND) as f32 * STEP
    }

    /// The second at which a word begins, to put a picture on it. The first one that begins like this: `when("cat")` also finds "Cats!".
    pub fn when(&self, word: &str) -> f32 {
        let plain = |s: &str| s.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        let found = self.text.iter().find(|w| plain(&w.2).starts_with(&plain(word)));
        found.unwrap_or_else(|| stop(&format!("nobody says \"{word}\". The text comes with Talk::read(file, text)"))).0
    }

    /// The caption at `t`: a sentence, or a part of it that has about `long` letters.
    pub fn line(&self, t: f32, long: usize) -> Option<Line<'_>> {
        let bare = |w: &Word| w.2.trim_end_matches(['"', '\'', '»', ')', '”']).to_string();
        let mut from = 0;
        let mut sentences: Vec<&[Word]> = vec![];
        for (i, w) in self.text.iter().enumerate() {
            if i + 1 == self.text.len() || bare(w).ends_with(['.', '!', '?', '…', '。']) {
                sentences.push(&self.text[from..=i]);
                from = i + 1;
            }
        }
        let begin = |part: Option<&&[Word]>| part.map_or(f32::MAX, |p| p[0].0 - 0.08);
        let s = sentences.iter().rposition(|p| t >= begin(Some(p)))?;
        let parts = pieces(sentences[s], long);
        let k = parts.iter().rposition(|p| t >= begin(Some(p)))?;
        let next = begin(parts.get(k + 1)).min(begin(sentences.get(s + 1)));
        let to = (parts[k].last()?.1 + 0.8).min(next);
        (t < to).then_some(Line { from: begin(parts.get(k)), to, words: parts[k] })
    }

    /// What the face does `t` seconds after the first sound of the recording.
    pub fn at(&self, t: f32) -> Said {
        let get = |i: i32| self.said.get(i.max(0) as usize).filter(|_| i >= 0).copied().unwrap_or(Said { wide: 0.45, ..Said::default() });
        let x = t / STEP + ROUND as f32;
        let (i, u) = (x.floor() as i32, x - x.floor());
        let (a, b) = (get(i), get(i + 1));
        Said { open: lerp(a.open, b.open, u), wide: lerp(a.wide, b.wide, u), on: lerp(a.on, b.on, u), beat: lerp(a.beat, b.beat, u) }
    }

    /// Puts the words into the mouth of a pose. The mood stays; lips, small nods and brows go with the voice.
    pub fn on(&self, pose: Pose, t: f32) -> Pose {
        let s = self.at(t + AHEAD);
        let mut q = pose;
        let f = &mut q.face;
        f.open = lerp(f.open, s.open * lerp(0.82, 1.0, clamp01(f.open)), s.on);
        // nobody smiles in an "oo"
        let round = smooth(0.42, 0.18, s.wide) * smooth(0.06, 0.2, s.open);
        f.wide = lerp(f.wide, clamp01(0.45 + (s.wide - 0.45) * 1.15 + 0.12 * f.smile.max(0.0) * (1.0 - round)), s.on);
        f.smile *= 1.0 - s.on * (0.3 * smooth(0.2, 0.9, s.open)).max(0.75 * round);
        f.brow += 0.3 * s.beat;
        q.head[1] -= 0.055 * s.beat;
        q.head[2] += 0.05 * s.on * (noise(t * 0.9, 3.5, 41) - 0.5);
        q.head[0] += 0.09 * s.on * (noise(t * 0.7, 9.5, 42) - 0.5);
        q.lean += 0.012 * s.beat;
        q
    }
}

/// Cuts a sentence into captions of about the same length: rather after a comma, never after a small word that belongs to the next one.
fn pieces(words: &[Word], long: usize) -> Vec<&[Word]> {
    let n = words.len();
    let mut sum = vec![0.0];
    for w in words {
        sum.push(sum[sum.len() - 1] + w.2.chars().count() as f32 + 1.0);
    }
    // a caption may be a third longer if the sentence then falls into its natural parts
    let most = (sum[n] as usize).div_ceil(long.max(1)).clamp(1, n);
    let full = long.max(1) as f32 * 1.34;
    let least = ((sum[n] / full).ceil() as usize).clamp(1, most);
    (least..=most).map(|count| cut_into(words, &sum, count, full)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
}
/// So many captions, none longer than `full` if that is possible, and how good they are: the mean cost of one.
fn cut_into<'a>(words: &'a [Word], sum: &[f32], count: usize, full: f32) -> (f32, Vec<&'a [Word]>) {
    let n = words.len();
    let ideal = sum[n] / count as f32;
    let cost = |i: usize, j: usize| {
        let last = &words[j - 1].2;
        let ending = match () {
            _ if j == n => 0.0,
            _ if last.ends_with([',', ':', ';', '–', '—']) => -0.16,
            _ if last.chars().count() < 3 => 0.25,
            _ => 0.0,
        };
        let over = if sum[j] - sum[i] - 1.0 > full { 1.0 } else { 0.0 };
        ((sum[j] - sum[i]) / ideal - 1.0).powi(2) + ending + over
    };
    // best[k][j]: the first j words in k captions
    let mut best = vec![vec![(f32::MAX, 0); n + 1]; count + 1];
    best[0][0].0 = 0.0;
    for k in 1..=count {
        for j in k..=n {
            for i in k - 1..j {
                if best[k - 1][i].0 < f32::MAX {
                    let c = best[k - 1][i].0 + cost(i, j);
                    if c < best[k][j].0 {
                        best[k][j] = (c, i);
                    }
                }
            }
        }
    }
    let mut cut = vec![];
    let mut j = n;
    for k in (1..=count).rev() {
        let i = best[k][j].1;
        cut.push(&words[i..j]);
        j = i;
    }
    cut.reverse();
    (best[count][n].0 / count as f32, cut)
}

/// English is written with letters nobody says; two of its small words in a text give it away.
fn english(text: &str) -> bool {
    let known = ["the", "you", "is", "and", "my", "this", "your", "are", "with", "of", "i'm", "it's", "am", "to", "have"];
    let words: Vec<String> = text.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
    known.iter().filter(|k| words.iter().any(|w| w == *k)).count() > 1
}

/// The sounds of a text, letter by letter, and its words. It begins and ends with a pause.
fn spell(text: &str) -> (Vec<Letter>, Vec<String>) {
    let quiet = |long: f32, open: f32| Letter { lips: [open, 0.43], long, heavy: 0.0, loud: 0.0, hiss: 0.0, word: None, loose: false, plain: false };
    let mut row: Vec<Letter> = vec![];
    let mut names: Vec<String> = vec![];
    let english = english(text);
    for name in text.split_whitespace() {
        let all: Vec<char> = name.chars().flat_map(|c| c.to_lowercase()).collect();
        if !all.iter().any(|c| c.is_alphanumeric()) {
            // a dash between two words
            row.push(quiet(0.26, 0.0));
            if let Some(last) = names.last_mut() {
                *last += &format!(" {name}");
            }
            continue;
        }
        let word = Some(names.len());
        names.push(name.into());
        if row.last().is_some_and(|l| !l.pause()) {
            row.push(quiet(0.03, 0.12));
        }
        let heavy = if all.iter().filter(|c| c.is_alphabetic()).count() >= 4 { 1.0 } else { 0.0 };
        let mut first = true;
        let letters: String = all.iter().filter(|c| c.is_alphabetic()).collect();
        let mut past = 0;
        for c in &all {
            past += c.is_alphabetic() as usize;
            let (loose, plain) = (!c.is_alphabetic() || *c > '\u{2e7f}', ('\u{400}'..'\u{530}').contains(c));
            let one = |lips: [f32; 2], long: f32, loud: f32, hiss: f32| Letter { lips, long, heavy: 0.0, loud, hiss, word, loose, plain };
            let vowel = |open: f32, wide: f32| vec![one([open, wide], 0.115, 0.9, 0.0)];
            let mut new = match c {
                'a' | 'а' | 'я' | 'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => vowel(0.95, 0.5),
                'e' | 'е' | 'э' | 'є' | 'é' | 'è' | 'ê' | 'ę' => vowel(0.62, 0.7),
                'i' | 'и' | 'і' | 'ї' | 'й' | 'y' | 'í' | 'î' => vowel(0.34, 0.95),
                'ы' => vowel(0.4, 0.75),
                'o' | 'о' | 'ё' | 'ó' | 'ô' | 'ö' | 'õ' => vowel(0.7, 0.12),
                'u' | 'у' | 'ю' | 'ú' | 'ü' | 'ů' | 'w' => vowel(0.36, 0.0),
                'm' | 'м' => vec![one([0.0, 0.4], 0.075, 0.6, 0.0)],
                'b' | 'p' | 'б' | 'п' => vec![one([0.0, 0.4], 0.075, 0.2, 0.0)],
                'v' | 'в' => vec![one([0.08, 0.5], 0.07, 0.5, 0.1)],
                'f' | 'ф' => vec![one([0.08, 0.5], 0.07, 0.25, 0.7)],
                'ш' | 'щ' | 'ч' | 'ж' | 'j' | 'q' => vec![one([0.24, 0.2], 0.08, 0.4, 0.8)],
                's' | 'z' | 'x' | 'c' | 'с' | 'з' | 'ц' | 'ß' => vec![one([0.2, 0.5], 0.08, 0.35, 1.0)],
                'l' | 'n' | 'r' | 'л' | 'н' | 'р' => vec![one([0.2, 0.5], 0.062, 0.65, 0.0)],
                'ь' | 'ъ' | '\'' | '’' => vec![],
                ',' | ';' | ':' => vec![quiet(0.26, 0.0)],
                '.' | '!' | '?' | '…' | '。' | '、' => vec![quiet(0.42, 0.0)],
                c if c.is_ascii_alphabetic() || ('а'..='я').contains(c) || *c == 'ґ' => vec![one([0.2, 0.5], 0.062, 0.25, 0.2)],
                // a digit is a whole word, a zero often none
                '0' => vec![one([0.2, 0.5], 0.06, 0.4, 0.2), one([0.5, 0.4], 0.1, 0.8, 0.0)],
                '1'..='9' => {
                    let part = |lips, long, loud| one(lips, long, loud, 0.1);
                    vec![part([0.2, 0.5], 0.07, 0.35), part([0.6, 0.5], 0.115, 0.9), part([0.2, 0.5], 0.062, 0.4), part([0.4, 0.6], 0.115, 0.8)]
                }
                // any other writing: something before a vowel
                c if c.is_alphanumeric() => {
                    let h = |k| hash(*c as i32, k, 5);
                    vec![one([0.12 * h(1).round(), 0.4], 0.06, 0.4, 0.2), one([0.35 + 0.6 * h(2), h(3)], 0.115, 0.9, 0.0)]
                }
                _ => vec![],
            };
            if english && matches!(c, 'i' | 'y' | 'e') {
                let end = past == letters.chars().count();
                if end && ["i", "hi", "my", "by", "why", "try", "fly", "sky", "dry", "cry", "buy"].contains(&letters.as_str()) {
                    // "eye": the mouth opens wide and closes to a smile
                    new = vec![one([0.95, 0.5], 0.12, 0.9, 0.0), one([0.4, 0.95], 0.07, 0.7, 0.0)];
                } else if end && *c == 'e' && letters.chars().rev().skip(1).any(|c| "aeiouy".contains(c)) && !letters.ends_with("ee") {
                    // "code", "wrote": nobody says this one
                    new = vec![];
                }
            }
            for l in new.iter_mut().filter(|l| !l.pause()) {
                l.heavy = if first { heavy } else { 0.0 };
                first = false;
            }
            row.extend(new);
        }
    }
    (row, names)
}

/// The words with their times, out of the places of their letters.
fn told(row: &[Letter], place: &[(usize, usize)], names: Vec<String>) -> Vec<Word> {
    let mut out: Vec<Word> = names.into_iter().map(|n| (f32::MAX, 0.0, n)).collect();
    for (l, (a, b)) in row.iter().zip(place) {
        if let Some(w) = l.word {
            out[w].0 = out[w].0.min(*a as f32 * STEP);
            out[w].1 = out[w].1.max(*b as f32 * STEP);
        }
    }
    out
}

/// Lays the letters of a text along a recording: from which moment to which every one goes. Of all ways to do it the one that costs least, where
/// a letter costs what it sounds unlike the recording and how much longer or shorter it is than usual.
fn fit(ear: &[Heard], row: &[Letter]) -> Vec<(usize, usize)> {
    const BY: usize = 2; // two steps at a time are fine enough
    let n = ear.len() / BY;
    // a pause may stand at both ends
    let none = Letter { lips: [0.0, 0.43], long: 0.0, heavy: 0.0, loud: 0.0, hiss: 0.0, word: None, loose: false, plain: false };
    let all: Vec<Letter> = std::iter::once(none).chain(row.iter().copied()).chain([none]).collect();
    let mean = |j: usize, f: fn(&Heard) -> f32| (0..BY).map(|k| f(&ear[j * BY + k])).sum::<f32>() / BY as f32;
    let ear: Vec<Heard> =
        (0..n).map(|j| Heard { loud: mean(j, |h| h.loud), jaw: mean(j, |h| h.jaw), lip: mean(j, |h| h.lip), hiss: mean(j, |h| h.hiss) }).collect();
    // how fast this voice speaks
    let voice = ear.iter().filter(|h| h.loud > 0.12).count() as f32;
    let usual: f32 = all.iter().filter(|l| !l.pause()).map(|l| l.long).sum();
    let pace = voice / usual.max(0.01);
    let mut best = vec![f32::INFINITY; n + 1];
    best[0] = 0.0;
    let mut from: Vec<Vec<u32>> = vec![];
    for l in &all {
        let mut next = vec![f32::INFINITY; n + 1];
        let mut back = vec![0u32; n + 1];
        let mut sum = vec![0f32; n + 1];
        for (j, h) in ear.iter().enumerate() {
            sum[j + 1] = sum[j]
                + if l.pause() {
                    1.8 * h.loud * h.loud
                } else {
                    let vowel = if l.loud > 0.8 { h.loud } else { 0.0 };
                    2.0 * (h.loud - l.loud).powi(2)
                        + 0.8 * (h.hiss * smooth(0.02, 0.2, h.loud) - l.hiss).powi(2)
                        + vowel * (0.5 * (h.jaw - l.lips[0]).powi(2) + 0.4 * (h.lip - l.lips[1]).powi(2))
                };
        }
        if l.pause() {
            // as long as it likes
            let skip = if l.long > 0.2 { 1.0 } else { 0.0 };
            let (mut open, mut at) = (f32::INFINITY, 0);
            for j in 0..=n {
                (next[j], back[j]) = (best[j] + skip, j as u32);
                if open + sum[j] < next[j] {
                    (next[j], back[j]) = (open + sum[j], at);
                }
                let enter = best[j] - sum[j] + if l.long > 0.2 { 0.0 } else { 0.4 };
                if enter < open {
                    (open, at) = (enter, j as u32);
                }
            }
        } else {
            let usual = (l.long * pace).max(1.0);
            let most = (usual * 4.0).ceil() as usize;
            let (gone, stretch) = match (l.loose, l.loud > 0.75) {
                (true, _) => (0.4, 0.2),
                (_, true) => (3.0, 0.9),
                _ => (1.6, 0.9),
            };
            let price: Vec<f32> = (0..=most).map(|d| if d == 0 { gone } else { stretch * (d as f32 / usual).ln().powi(2) }).collect();
            for j in 0..=n {
                for (d, more) in price.iter().enumerate().take(j + 1) {
                    let v = best[j - d] + sum[j] - sum[j - d] + more;
                    if v < next[j] {
                        (next[j], back[j]) = (v, (j - d) as u32);
                    }
                }
            }
        }
        best = next;
        from.push(back);
    }
    let mut end = n;
    let mut out: Vec<(usize, usize)> = from
        .iter()
        .rev()
        .map(|back| {
            let start = back[end] as usize;
            let part = (start * BY, end * BY);
            end = start;
            part
        })
        .collect();
    out.reverse();
    out[1..=row.len()].to_vec()
}

impl Sound {
    /// A recorded voice. The music that is already there steps back while somebody speaks, so call this after the music and before the noises.
    pub fn voice(&mut self, talk: &Talk, at: f32) {
        if talk.wave.is_empty() {
            return;
        }
        // as loud as the music, then the music goes down
        // a recording in which nobody speaks is not blown up until its hiss roars
        let own = loudness(&[talk.wave.clone(), talk.wave.clone()]).max(-60.0);
        let band = loudness(&self.wave);
        let gain = 10f32.powf(((if band > -60.0 { band + 2.0 } else { -16.0 }) - own) / 20.0);
        let level = |t: f32| {
            // it goes down before the first word and comes back slowly
            let near = talk.phrases.iter().map(|l| smooth(l.0 - 0.35, l.0 - 0.05, t) * (1.0 - smooth(l.1 + 0.25, l.1 + 1.1, t))).fold(0.0, f32::max);
            lerp(1.0, 0.22, near)
        };
        self.quiet(|t| level(t - at));
        self.put(at, &talk.wave, gain, 0.0, 0.012);
    }
}
