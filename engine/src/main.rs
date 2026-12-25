//! `cargo run --release -- new DIR [WIDTHxHEIGHT]` starts a film, `doctor` looks whether everything is there,
//! `style "THE REQUEST"` shows how bodies, faces and places are built in the style it asks for, `music` rolls three ideas for the music, `critic VIDEO [FOLDER]` measures any finished video and cuts it up for a critic.
use std::path::{Path, PathBuf};

/// How a film finds the engine. Inside one repository the way is relative: the same repository on another computer lies somewhere else.
fn way(film: &Path, engine: &str) -> String {
    let whole = engine.replace('\\', "/");
    let (Ok(film), Ok(engine)) = (film.canonicalize(), Path::new(engine).canonicalize()) else { return whole };
    let same = film.components().zip(engine.components()).take_while(|(a, b)| a == b).count();
    let shared: PathBuf = film.components().take(same).collect();
    if same == 0 || !shared.ancestors().any(|d| d.join(".git").exists()) {
        return whole;
    }
    let up = film.components().skip(same).map(|_| "..".to_string());
    let down = engine.components().skip(same).map(|c| c.as_os_str().to_string_lossy().to_string());
    up.chain(down).collect::<Vec<_>>().join("/")
}

/// What stands behind `things` and `places`: names, one picture, flags with a value.
struct Words {
    names: Vec<String>,
    picture: Option<String>,
    flags: Vec<(String, String)>,
}
impl Words {
    fn of(arg: &[String], known: &[&str]) -> Words {
        let mut o = Words { names: vec![], picture: None, flags: vec![] };
        let mut arg = arg.iter();
        while let Some(a) = arg.next() {
            if a.starts_with("--") {
                if !known.contains(&a.as_str()) {
                    wrong(&format!("there is no {a} here, only {}", known.join(", ")));
                }
                let Some(v) = arg.next() else { wrong(&format!("{a} needs a value")) };
                o.flags.push((a.clone(), v.clone()));
            } else if a.ends_with(".png") {
                o.picture = Some(a.clone());
            } else {
                o.names.push(a.clone());
            }
        }
        o
    }
    fn get<'a>(&'a self, flag: &str, or: &'a str) -> &'a str {
        self.flags.iter().find(|f| f.0 == flag).map_or(or, |f| &f.1)
    }
    fn num(&self, flag: &str, or: f32) -> f32 {
        let read = |v: &str| v.parse().ok().filter(|v: &f32| v.is_finite());
        self.flags.iter().find(|f| f.0 == flag).map_or(or, |f| read(&f.1).unwrap_or_else(|| wrong(&format!("{flag} takes a number, not \"{}\"", f.1))))
    }
    fn out<'a>(&'a self, or: &'a str) -> &'a str {
        self.picture.as_deref().unwrap_or(or)
    }
}
fn wrong(text: &str) -> ! {
    eprintln!("error: {text}");
    std::process::exit(1)
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).collect();
    match arg.first().map(|s| s.as_str()) {
        Some("new") if arg.len() > 1 => {
            let dir = Path::new(&arg[1]);
            if dir.join("src/main.rs").exists() {
                eprintln!("{} already has a film", dir.display());
                std::process::exit(1);
            }
            let size = |s: &String| {
                let (a, b) = s.split_once(['x', 'X'])?;
                Some((a.parse().ok()?, b.parse().ok()?)).filter(|(w, h)| (16..=16384).contains(w) && (16..=16384).contains(h))
            };
            let (w, h): (usize, usize) = arg.get(2).map_or((1920, 1080), |s| {
                size(s).unwrap_or_else(|| wrong(&format!("the size is two numbers like 1080x1920, not \"{s}\"")))
            });
            let name: String = dir
                .file_name()
                .map_or("film".into(), |n| n.to_string_lossy().to_lowercase())
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect();
            let name = if name.starts_with(|c: char| c.is_ascii_lowercase()) { name } else { format!("film-{name}") };
            let put = |p: &str, s: String| std::fs::write(dir.join(p), s).unwrap_or_else(|e| panic!("{p}: {e}"));
            std::fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            let engine = way(dir, env!("CARGO_MANIFEST_DIR"));
            put("Cargo.toml", format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ndedraw = {{ path = \"{engine}\" }}\n\n[workspace]\n"));
            put(".gitignore", "target/\nout/\n".into());
            put(
                "src/main.rs",
                include_str!("../examples/start.rs")
                    .replace("const W: f32 = 1920.0;", &format!("const W: f32 = {w}.0;"))
                    .replace("const H: f32 = 1080.0;", &format!("const H: f32 = {h}.0;")),
            );
            println!("{0}/src/main.rs is the film. In {0}:\n  cargo run --release -- sheet out/sheet.png\n  cargo run --release -- looks 2 out/looks.png\n  cargo run --release -- check\n  cargo run --release -- render out/video.mp4", dir.display());
        }
        Some("style") => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| (d.as_nanos() / 1000 % 65521) as i32);
            print!("{}", dedraw::styles_for(&arg[1..].join(" "), now));
        }
        Some("music") => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| (d.as_nanos() / 1000 % 65521) as i32);
            println!("Three ideas for the music of this film, from dice. Take the one that can be made to fit, sound.md says how:");
            for idea in dedraw::proposals(arg.get(1).and_then(|s| s.parse().ok()).unwrap_or(now), 3) {
                println!("  {idea}");
            }
        }
        Some("things") => {
            let a = Words::of(&arg[1..], &["--look", "--turn", "--above"]);
            dedraw::save(&dedraw::catalog(&a.names, dedraw::look(a.get("--look", "painted")), a.num("--turn", 0.5), a.num("--above", 0.22)), a.out("things.png"));
        }
        Some("places") => {
            let a = Words::of(&arg[1..], &["--look", "--hour", "--season", "--weather", "--turn", "--seed"]);
            dedraw::set_look(dedraw::look(a.get("--look", "painted")));
            let (h, s, w) = (a.get("--hour", "day"), a.get("--season", "summer"), a.get("--weather", "clear"));
            dedraw::save(&dedraw::places(&a.names, h, s, w, a.num("--turn", 0.0), a.num("--seed", 1.0) as i32), a.out("places.png"));
        }
        Some("doctor") => {
            let ok = dedraw::tool("ffmpeg").arg("-version").output().is_ok_and(|o| o.status.success());
            println!("engine  ok\nffmpeg  {}", if ok { "ok".into() } else { dedraw::ffmpeg_missing() });
            if ok {
                let have = |names: &[&str]| names.iter().all(|n| dedraw::can_write(n));
                let word = |good: bool, else_: &'static str| if good { "ok" } else { else_ };
                let poor = "works, but larger files: this ffmpeg has no libx264. Fedora: enable RPM Fusion, then sudo dnf swap ffmpeg-free ffmpeg --allowerasing";
                println!("mp4     {}", word(have(&["libx264"]), poor));
                println!("mov     {}", word(have(&["prores_ks"]), "no see-through films: this ffmpeg has no prores_ks"));
                println!("webm    {}", word(have(&["libvpx-vp9", "libopus"]), "not possible: this ffmpeg has no libvpx-vp9 or no libopus"));
            }
            let f = dedraw::Font::find("sans bold");
            println!("font    ok{}", if f.has('Ж') { "" } else { ", without Cyrillic" });
            if !ok {
                std::process::exit(1);
            }
        }
        Some("critic") if arg.len() > 1 => dedraw::critic(&arg[1], arg.get(2).map_or("critic", |s| s)),
        _ => println!("new DIR [WIDTHxHEIGHT]   a film\ndoctor                   is everything there\nstyle \"THE REQUEST\"      how things are built in the style it asks for, or three that suit it; style list\nmusic                    three ideas from dice\nthings [OUT.png] [NAMES] what the engine can draw\nplaces [OUT.png] [NAMES] where a film can happen\ncritic VIDEO [FOLDER]    measures a finished video"),
    }
}
