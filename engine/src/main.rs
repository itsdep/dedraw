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

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).collect();
    match arg.first().map(|s| s.as_str()) {
        Some("new") if arg.len() > 1 => {
            let dir = Path::new(&arg[1]);
            if dir.join("src/main.rs").exists() {
                eprintln!("{} already has a film", dir.display());
                std::process::exit(1);
            }
            let (w, h) = arg
                .get(2)
                .and_then(|s| s.split_once('x'))
                .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)))
                .unwrap_or((1920, 1080));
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
            let opt = |n: &str| arg.iter().position(|a| a == n).and_then(|i| arg.get(i + 1));
            let num = |n: &str, d: f32| opt(n).and_then(|v| v.parse().ok()).unwrap_or(d);
            let end = arg.iter().position(|a| a.starts_with("--")).unwrap_or(arg.len());
            let out = arg.get(1).filter(|a| a.ends_with(".png")).cloned().unwrap_or("things.png".into());
            let which: Vec<String> = arg[1..end].iter().filter(|a| !a.ends_with(".png")).cloned().collect();
            let look = dedraw::look(opt("--look").map_or("painted", |s| s.as_str()));
            dedraw::save(&dedraw::catalog(&which, look, num("--turn", 0.5), num("--above", 0.22)), &out);
        }
        Some("places") => {
            let opt = |n: &str| arg.iter().position(|a| a == n).and_then(|i| arg.get(i + 1)).cloned();
            let end = arg.iter().position(|a| a.starts_with("--")).unwrap_or(arg.len());
            let out = arg.get(1).filter(|a| a.ends_with(".png")).cloned().unwrap_or("places.png".into());
            let which: Vec<String> = arg[1..end].iter().filter(|a| !a.ends_with(".png")).cloned().collect();
            dedraw::set_look(dedraw::look(&opt("--look").unwrap_or("painted".into())));
            let num = |n: &str, d: f32| opt(n).and_then(|v| v.parse().ok()).unwrap_or(d);
            let (h, s, w) = (opt("--hour").unwrap_or("day".into()), opt("--season").unwrap_or("summer".into()), opt("--weather").unwrap_or("clear".into()));
            dedraw::save(&dedraw::places(&which, &h, &s, &w, num("--turn", 0.0), num("--seed", 1.0) as i32), &out);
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
