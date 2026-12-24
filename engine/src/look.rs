//! A look: how everything on the sheet is painted, outlined and printed. The scene stays the same, only the look changes.
use crate::art::{hex, C};
use std::sync::OnceLock;

/// How light turns into colour on a thing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shade {
    /// four tones, borders broken by the brush
    Paint,
    /// two clean tones and a highlight
    Cel,
    /// one colour with a clean shadow
    Flat,
    /// smooth, soft, slightly dented
    Clay,
    /// sheets of paper lying on each other
    Paper,
    /// transparent paint, darker at its edges
    Wash,
    /// dark bodies, only the lines shine
    Neon,
}
/// What happens to the finished picture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Print {
    None,
    /// lines that swell in the shadow and follow the form
    Hatch,
    /// dots of a cheap print in the shadows
    Dots,
    /// big square pixels
    Pixels,
    /// powder on a dark board
    Chalk,
    /// grain of the paper shows through the paint
    Wash,
    /// a few inks, mixed by grain
    Inks,
}

/// Every field can be changed: `Look { line: 0.0, ..look("cartoon") }`.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub name: &'static str,
    pub shade: Shade,
    pub print: Print,
    /// Outline width, 1 is what the scene asks for, 0 is none.
    pub line: f32,
    /// Outline colour: 0 is `ink`, 1 is the colour of the thing itself.
    pub own: f32,
    pub ink: C,
    /// The paper, board or night under everything.
    pub ground: C,
    /// Strength of light in the air and of soft shadows, 1 is what the scene asks for.
    pub glow: f32,
    pub soft: f32,
    /// Colourfulness and brightness of all paints.
    pub vivid: f32,
    pub lift: f32,
    /// Pitch of the hatching, dots or pixels, in units of the scene.
    pub size: f32,
    /// The inks for `Print::Inks` and `Print::Pixels`; empty is all colours.
    pub colors: &'static [&'static str],
}

pub const LOOKS: [&str; 12] =
    ["painted", "cartoon", "flat", "papercut", "clay", "watercolor", "comic", "engraving", "print", "chalk", "neon", "pixel"];

pub fn look(name: &str) -> Look {
    let l = Look {
        name: "painted",
        shade: Shade::Paint,
        print: Print::None,
        line: 1.0,
        own: 0.0,
        ink: hex("#160d20"),
        ground: hex("#f3e9d6"),
        glow: 1.0,
        soft: 1.0,
        vivid: 1.0,
        lift: 0.0,
        size: 8.0,
        colors: &[],
    };
    match name {
        "painted" => l,
        "cartoon" => Look { name: "cartoon", shade: Shade::Cel, line: 1.25, vivid: 1.18, lift: 0.05, glow: 0.7, soft: 0.6, ..l },
        "flat" => Look { name: "flat", shade: Shade::Flat, line: 0.0, vivid: 1.1, lift: 0.08, glow: 0.12, soft: 0.35, ..l },
        "papercut" => Look { name: "papercut", shade: Shade::Paper, line: 0.0, vivid: 1.25, lift: 0.05, glow: 0.35, soft: 1.0, ..l },
        "clay" => Look { name: "clay", shade: Shade::Clay, line: 0.0, vivid: 1.08, lift: 0.04, glow: 0.7, ..l },
        "watercolor" => Look {
            name: "watercolor",
            shade: Shade::Wash,
            print: Print::Wash,
            line: 0.5,
            own: 0.45,
            ink: hex("#3a3040"),
            ground: hex("#f8f2e6"),
            glow: 0.35,
            soft: 0.45,
            vivid: 1.25,
            lift: 0.27,
            ..l
        },
        "comic" => Look {
            name: "comic",
            shade: Shade::Cel,
            print: Print::Dots,
            line: 1.7,
            ink: hex("#0c0910"),
            vivid: 1.4,
            lift: 0.08,
            glow: 0.45,
            soft: 0.5,
            size: 9.0,
            ..l
        },
        "engraving" => Look {
            name: "engraving",
            shade: Shade::Cel,
            print: Print::Hatch,
            line: 1.0,
            ink: hex("#1c1a22"),
            ground: hex("#f1e7d0"),
            glow: 0.8,
            size: 8.0,
            lift: 0.04,
            ..l
        },
        "print" => Look {
            name: "print",
            shade: Shade::Flat,
            print: Print::Inks,
            line: 0.9,
            ink: hex("#27306b"),
            glow: 0.4,
            lift: 0.08,
            vivid: 1.2,
            colors: &["#f4ead4", "#f2b632", "#ec5a45", "#2f8f8a", "#27306b"],
            ..l
        },
        "chalk" => Look {
            name: "chalk",
            shade: Shade::Flat,
            print: Print::Chalk,
            line: 0.9,
            own: 0.55,
            ink: hex("#f6f2e6"),
            ground: hex("#23312d"),
            glow: 0.5,
            soft: 0.6,
            vivid: 1.1,
            ..l
        },
        "neon" => Look { name: "neon", shade: Shade::Neon, line: 0.75, own: 1.0, ground: hex("#07061a"), glow: 0.8, soft: 0.6, vivid: 1.5, ..l },
        "pixel" => {
            Look { name: "pixel", shade: Shade::Cel, print: Print::Pixels, line: 1.1, vivid: 1.25, lift: 0.04, glow: 0.7, soft: 0.6, size: 8.0, ..l }
        }
        _ => crate::film::stop(&format!("there is no look \"{name}\". Looks: {}", LOOKS.join(", "))),
    }
}

static NOW: OnceLock<Look> = OnceLock::new();
/// The look of this film. `Film::run` sets it once, before the first frame.
pub fn set_look(l: Look) {
    let _ = NOW.set(l);
}
pub fn now() -> Look {
    *NOW.get_or_init(|| look("painted"))
}

pub fn grey(c: C) -> f32 {
    c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15
}
impl Look {
    /// A colour of the scene as this look mixes it.
    pub fn mix(&self, c: C) -> C {
        if self.vivid == 1.0 && self.lift == 0.0 {
            return c;
        }
        let g = grey(c);
        c.map(|v| {
            let v = g + (v - g) * self.vivid;
            (v + (1.0 - v) * self.lift).clamp(0.0, 1.0)
        })
    }
}
