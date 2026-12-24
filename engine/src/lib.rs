//! Paint animated pictures in code. See examples/ramen.rs.
/// `println!` that does not mind when nobody reads on, as with `| head`.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($t)*);
    }};
}

pub mod art;
mod bands;
pub use bands::proposals;
mod cards;
pub use cards::styles_for;
pub mod cast;
pub mod critic;
mod effects;
pub mod film;
pub mod geom;
pub mod hand;
pub mod look;
pub mod person;
pub mod place;
mod print;
mod raster;
pub mod reel;
pub mod solid;
pub mod sound;
pub mod space;
pub mod steady;
pub mod talk;
pub mod text;
pub mod things;
pub mod throat;
mod tool;
#[doc(hidden)]
pub use tool::{ffmpeg_missing, tool};
pub use art::*;
pub use cast::cast;
pub use critic::*;
pub use film::*;
pub use geom::*;
pub use hand::*;
pub use look::*;
pub use person::*;
pub use place::*;
pub use reel::*;
pub use solid::*;
pub use sound::*;
pub use space::*;
pub use steady::*;
pub use talk::*;
pub use text::*;
pub use things::*;
pub use throat::*;
