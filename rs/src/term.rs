use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use gtk::glib;

use crate::model;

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

/// Expand a `.desktop` `Exec=` line into a direct `argv` without invoking `/bin/sh`.
pub fn expand_desktop_exec(cmd: &str, paths: &[PathBuf]) -> Vec<String> {
    let raw_tokens: Vec<String> = match glib::shell_parse_argv(cmd) {
        Ok(v) => v.into_iter().map(|s| s.to_string_lossy().into_owned()).collect(),
        Err(_) => cmd.split_whitespace().map(str::to_string).collect(),
    };
    let mut out = Vec::new();
    let mut used_paths = false;
    for tok in raw_tokens {
        match tok.as_str() {
            "%f" => {
                used_paths = true;
                if let Some(p) = paths.first() {
                    out.push(p.to_string_lossy().into_owned());
                }
            }
            "%F" => {
                used_paths = true;
                out.extend(paths.iter().map(|p| p.to_string_lossy().into_owned()));
            }
            "%u" => {
                used_paths = true;
                if let Some(p) = paths.first() {
                    out.push(model::uri(p));
                }
            }
            "%U" => {
                used_paths = true;
                out.extend(paths.iter().map(|p| model::uri(p)));
            }
            "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m" => {}
            s if s.contains('%') => {
                let mut buf = String::new();
                let mut it = s.chars().peekable();
                while let Some(c) = it.next() {
                    if c == '%' {
                        if let Some(&n) = it.peek() {
                            it.next();
                            match n {
                                'f' => {
                                    used_paths = true;
                                    if let Some(p) = paths.first() {
                                        buf.push_str(&p.to_string_lossy());
                                    }
                                }
                                'u' => {
                                    used_paths = true;
                                    if let Some(p) = paths.first() {
                                        buf.push_str(&model::uri(p));
                                    }
                                }
                                '%' => buf.push('%'),
                                _ => {}
                            }
                            continue;
                        }
                    }
                    buf.push(c);
                }
                if !buf.is_empty() {
                    out.push(buf);
                }
            }
            _ => out.push(tok),
        }
    }
    if !used_paths {
        out.extend(paths.iter().map(|p| p.to_string_lossy().into_owned()));
    }
    out
}

pub fn build_args(bin: &str, dir: &Path, argv: Option<&[String]>) -> Vec<String> {
    let d = dir.to_string_lossy().into_owned();
    let base = basename(bin);
    let mut args = Vec::new();
    match base.as_str() {
        "foot" | "footclient" => {
            args.extend(["-D".into(), d]);
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("--".into());
                args.extend(a.iter().cloned());
            }
        }
        "kitty" => {
            args.extend(["--directory".into(), d]);
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("--".into());
                args.extend(a.iter().cloned());
            }
        }
        "alacritty" => {
            args.extend(["--working-directory".into(), d]);
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("-e".into());
                args.extend(a.iter().cloned());
            }
        }
        "ghostty" => {
            args.push(format!("--working-directory={d}"));
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("-e".into());
                args.extend(a.iter().cloned());
            }
        }
        "wezterm" => {
            args.extend(["start".into(), "--cwd".into(), d]);
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("--".into());
                args.extend(a.iter().cloned());
            }
        }
        "konsole" => {
            args.extend(["--workdir".into(), d]);
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("-e".into());
                args.extend(a.iter().cloned());
            }
        }
        "xfce4-terminal" | "tilix" | "terminator" => {
            args.push(format!("--working-directory={d}"));
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("-e".into());
                args.extend(a.iter().cloned());
            }
        }
        "gnome-terminal" => {
            args.push(format!("--working-directory={d}"));
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("--".into());
                args.extend(a.iter().cloned());
            }
        }
        "xdg-terminal-exec" => {
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("--".into());
                args.extend(a.iter().cloned());
            }
        }
        _ => {
            if let Some(a) = argv.filter(|a| !a.is_empty()) {
                args.push("-e".into());
                args.extend(a.iter().cloned());
            }
        }
    }
    args
}

fn launch(dir: &Path, argv: Option<&[String]>) -> Result<String, String> {
    let t = detect().ok_or_else(|| "no terminal emulator found (set $TERMINAL or install foot/kitty/alacritty)".to_string())?;
    let args = build_args(&t.bin, dir, argv);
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

pub fn open_argv(dir: &Path, argv: &[String]) -> Result<String, String> {
    if argv.is_empty() {
        return Err("nothing to run".into());
    }
    launch(dir, Some(argv))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_for_popular_terminals() {
        let p = Path::new("/tmp/work");
        let cmd = vec!["vim".into(), "$(id).txt".into()];
        assert_eq!(build_args("footclient", p, None), vec!["-D", "/tmp/work"]);
        assert_eq!(build_args("foot", p, Some(&cmd)), vec!["-D", "/tmp/work", "--", "vim", "$(id).txt"]);
        assert_eq!(build_args("kitty", p, None), vec!["--directory", "/tmp/work"]);
        assert_eq!(build_args("kitty", p, Some(&cmd)), vec!["--directory", "/tmp/work", "--", "vim", "$(id).txt"]);
        assert_eq!(build_args("alacritty", p, None), vec!["--working-directory", "/tmp/work"]);
        assert_eq!(
            build_args("alacritty", p, Some(&cmd)),
            vec!["--working-directory", "/tmp/work", "-e", "vim", "$(id).txt"]
        );
        assert_eq!(build_args("ghostty", p, None), vec!["--working-directory=/tmp/work"]);
        assert_eq!(build_args("wezterm", p, None), vec!["start", "--cwd", "/tmp/work"]);
    }

    #[test]
    fn desktop_exec_avoids_shell_injection() {
        let evil = vec![PathBuf::from("/tmp/a $(touch /tmp/pwn) `id` 'q'.txt")];
        let argv = expand_desktop_exec("vim \"%f\"", &evil);
        assert_eq!(argv, vec!["vim", "/tmp/a $(touch /tmp/pwn) `id` 'q'.txt"]);
        let argv2 = expand_desktop_exec("nvim -p %F", &evil);
        assert_eq!(argv2, vec!["nvim", "-p", "/tmp/a $(touch /tmp/pwn) `id` 'q'.txt"]);
        let argv3 = expand_desktop_exec("vim", &evil);
        assert_eq!(argv3, vec!["vim", "/tmp/a $(touch /tmp/pwn) `id` 'q'.txt"]);
    }
}
