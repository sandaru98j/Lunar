use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SysTerm {
    pub bin: String,
    pub name: String,
}

fn is_exec(p: &Path) -> bool {
    fs::metadata(p).map(|m| m.is_file() && (m.permissions().mode() & 0o111 != 0)).unwrap_or(false)
}

fn on_path(bin: &str) -> bool {
    let p = Path::new(bin);
    if p.components().count() > 1 {
        return is_exec(p);
    }
    let Some(path) = env::var_os("PATH") else { return false };
    env::split_paths(&path).any(|dir| is_exec(&dir.join(bin)))
}

fn foot_server_running() -> bool {
    let Some(dir) = env::var_os("XDG_RUNTIME_DIR") else { return false };
    let Ok(rd) = fs::read_dir(dir) else { return false };
    rd.flatten().any(|e| {
        let n = e.file_name();
        let s = n.to_string_lossy();
        s.starts_with("foot") && s.ends_with(".sock")
    })
}

fn basename(bin: &str) -> String {
    Path::new(bin)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| bin.to_string())
}

pub fn detect() -> Option<SysTerm> {
    if let Ok(raw) = env::var("TERMINAL") {
        if let Some(first) = raw.split_whitespace().next() {
            let base = basename(first);
            if base == "footclient" && !foot_server_running() && on_path("foot") {
                return Some(SysTerm { bin: "foot".into(), name: "foot".into() });
            }
            if on_path(first) {
                return Some(SysTerm { bin: first.to_string(), name: base });
            }
        }
    }

    if on_path("xdg-terminal-exec") {
        return Some(SysTerm { bin: "xdg-terminal-exec".into(), name: "terminal".into() });
    }

    let candidates = [
        "footclient",
        "foot",
        "kitty",
        "alacritty",
        "ghostty",
        "wezterm",
        "st",
        "konsole",
        "xfce4-terminal",
        "gnome-terminal",
        "tilix",
        "terminator",
        "urxvt",
        "xterm",
    ];
    for c in candidates {
        if c == "footclient" && !foot_server_running() {
            continue;
        }
        if on_path(c) {
            return Some(SysTerm { bin: c.into(), name: c.into() });
        }
    }
    None
}

pub fn build_args(bin: &str, dir: &Path, cmd: Option<&str>) -> Vec<String> {
    let d = dir.to_string_lossy().into_owned();
    let base = basename(bin);
    let mut args = Vec::new();
    match base.as_str() {
        "foot" | "footclient" => {
            args.extend(["-D".into(), d]);
            if let Some(c) = cmd {
                args.extend(["/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "kitty" => {
            args.extend(["--directory".into(), d]);
            if let Some(c) = cmd {
                args.extend(["/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "alacritty" => {
            args.extend(["--working-directory".into(), d]);
            if let Some(c) = cmd {
                args.extend(["-e".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "ghostty" => {
            args.push(format!("--working-directory={d}"));
            if let Some(c) = cmd {
                args.extend(["-e".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "wezterm" => {
            args.extend(["start".into(), "--cwd".into(), d]);
            if let Some(c) = cmd {
                args.extend(["--".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "konsole" => {
            args.extend(["--workdir".into(), d]);
            if let Some(c) = cmd {
                args.extend(["-e".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "xfce4-terminal" | "tilix" | "terminator" => {
            args.push(format!("--working-directory={d}"));
            if let Some(c) = cmd {
                args.extend(["-e".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "gnome-terminal" => {
            args.push(format!("--working-directory={d}"));
            if let Some(c) = cmd {
                args.extend(["--".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        "xdg-terminal-exec" => {
            if let Some(c) = cmd {
                args.extend(["--".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
        _ => {
            if let Some(c) = cmd {
                args.extend(["-e".into(), "/bin/sh".into(), "-c".into(), c.into()]);
            }
        }
    }
    args
}

fn launch(dir: &Path, cmd: Option<&str>) -> Result<String, String> {
    let t = detect().ok_or_else(|| "no terminal emulator found (set $TERMINAL or install foot/kitty/alacritty)".to_string())?;
    let args = build_args(&t.bin, dir, cmd);
    Command::new(&t.bin)
        .args(&args)
        .current_dir(dir)
        .env("LUNAR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("could not start {}: {e}", t.name))?;
    Ok(t.name)
}

pub fn open_dir(dir: &Path) -> Result<String, String> {
    launch(dir, None)
}

pub fn open_cmd(dir: &Path, cmd: &str) -> Result<String, String> {
    launch(dir, Some(cmd))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_for_popular_terminals() {
        let p = Path::new("/tmp/work");
        assert_eq!(build_args("footclient", p, None), vec!["-D", "/tmp/work"]);
        assert_eq!(build_args("foot", p, Some("vim a")), vec!["-D", "/tmp/work", "/bin/sh", "-c", "vim a"]);
        assert_eq!(build_args("kitty", p, None), vec!["--directory", "/tmp/work"]);
        assert_eq!(build_args("kitty", p, Some("htop")), vec!["--directory", "/tmp/work", "/bin/sh", "-c", "htop"]);
        assert_eq!(build_args("alacritty", p, None), vec!["--working-directory", "/tmp/work"]);
        assert_eq!(
            build_args("alacritty", p, Some("vim")),
            vec!["--working-directory", "/tmp/work", "-e", "/bin/sh", "-c", "vim"]
        );
        assert_eq!(build_args("ghostty", p, None), vec!["--working-directory=/tmp/work"]);
        assert_eq!(build_args("wezterm", p, None), vec!["start", "--cwd", "/tmp/work"]);
    }
}
