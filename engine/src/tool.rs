//! Where `ffmpeg` is. An installer changes the PATH only for the terminals opened after it, and some forget it altogether (winget does with a
//! zip): so when the PATH does not know it, the engine looks where the installers put it.
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

/// What to do when there is none.
pub fn ffmpeg_missing() -> String {
    let how = match env::consts::OS {
        "windows" => "winget install Gyan.FFmpeg.Essentials (no administrator needed)",
        "macos" if env::consts::ARCH == "x86_64" => {
            "Homebrew has no ready ffmpeg for a Mac with an Intel processor and would build one for hours. Take the ready one that ffmpeg.org links to:\n\
             mkdir -p ~/.local/bin; for t in ffmpeg ffprobe; do curl -fL --speed-time 15 --retry 3 --retry-max-time 60 -o /tmp/$t.zip https://evermeet.cx/ffmpeg/$t-9.1.zip && unzip -o /tmp/$t.zip -d ~/.local/bin; done"
        }
        "macos" => "brew install ffmpeg",
        _ => "sudo dnf install ffmpeg, or sudo apt install ffmpeg, or sudo pacman -S ffmpeg",
    };
    format!("ffmpeg was not found. Install it: {how}")
}

/// The program as a command: `ffmpeg` or `ffprobe`.
pub fn tool(name: &str) -> Command {
    static FFMPEG: OnceLock<PathBuf> = OnceLock::new();
    static FFPROBE: OnceLock<PathBuf> = OnceLock::new();
    let kept = if name == "ffprobe" { &FFPROBE } else { &FFMPEG };
    Command::new(kept.get_or_init(|| {
        let path: Vec<PathBuf> = env::var_os("PATH").map(|p| env::split_paths(&p).collect()).unwrap_or_default();
        let home = env::var_os("USERPROFILE").or(env::var_os("HOME")).map(PathBuf::from);
        let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
        find(name, &path, home.as_deref(), local.as_deref()).unwrap_or(name.into())
    }))
}
fn find(name: &str, path: &[PathBuf], home: Option<&Path>, local: Option<&Path>) -> Option<PathBuf> {
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    let inside = |d: &Path| Some(d.join(&file)).filter(|f| f.is_file());
    if let Some(f) = path.iter().find_map(|d| inside(d)) {
        return Some(f);
    }
    let mut dirs: Vec<PathBuf> = vec![];
    if let Some(h) = home {
        dirs.extend([".cargo/bin", ".local/bin", "bin", "scoop/shims"].map(|d| h.join(d)));
    }
    if let Some(l) = local {
        let winget = l.join("Microsoft/WinGet");
        dirs.push(winget.join("Links"));
        // Packages/Gyan.FFmpeg.Essentials_.../ffmpeg-9.1-essentials_build/bin
        let below = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        let packs = below(&winget.join("Packages")).into_iter().filter(|d| d.to_string_lossy().to_lowercase().contains("ffmpeg"));
        dirs.extend(packs.flat_map(|d| below(&d)).map(|d| d.join("bin")));
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin", "C:/ffmpeg/bin", "C:/ProgramData/chocolatey/bin"].map(PathBuf::from));
    dirs.iter().find_map(|d| inside(d))
}

#[test]
fn ffmpeg_is_found_where_winget_leaves_it() {
    let at = env::temp_dir().join(format!("dedraw-tool-{}", std::process::id()));
    let name = format!("nosuchtool{}", env::consts::EXE_SUFFIX);
    let bin = at.join("Microsoft/WinGet/Packages/Gyan.FFmpeg.Essentials_x/ffmpeg-9.1-essentials_build/bin");
    std::fs::create_dir_all(&bin).unwrap();
    assert_eq!(find("nosuchtool", &[], None, Some(&at)), None);
    std::fs::write(bin.join(&name), "").unwrap();
    assert_eq!(find("nosuchtool", &[], None, Some(&at)), Some(bin.join(&name)));
    // what the PATH knows comes first
    std::fs::write(at.join(&name), "").unwrap();
    assert_eq!(find("nosuchtool", std::slice::from_ref(&at), None, Some(&at)), Some(at.join(&name)));
    std::fs::remove_dir_all(&at).unwrap();
}
