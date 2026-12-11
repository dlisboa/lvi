//! `cargo xtask shot` and `cargo xtask gallery`: pictures of the real
//! running editor.
//!
//! A `.keys` script drives the release binary in a pty:
//!
//! ```text
//! # size 80x20 file=tests/fixtures/hello.txt
//! jw          keys in Vim notation
//! @sleep 200  wait 200 ms
//! @snap name  write name.svg and name.png
//! ```
//!
//! The output goes through `testing::vt::Screen`, then
//! `testing::svg::surface_to_svg`. `rsvg-convert` (Homebrew `librsvg`)
//! makes the PNG; without it, `qlmanage` (part of macOS) does.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use lvi::testing::pty::Pty;
use lvi::testing::svg::{SvgColors, surface_to_svg};
use lvi::testing::vt::Screen;

use crate::{cargo, root};

const QUIET: Duration = Duration::from_millis(200);

/// `cargo xtask shot <script.keys> [--out DIR]`.
pub fn run(args: &[String]) -> Result<(), String> {
    let script = args
        .first()
        .ok_or("usage: cargo xtask shot <script.keys> [--out DIR]")?;
    let out = match args.get(1).map(String::as_str) {
        Some("--out") => PathBuf::from(args.get(2).ok_or("--out needs a directory")?),
        _ => root().join("target/shots"),
    };
    build_release()?;
    for picture in run_script(Path::new(script), &out)? {
        println!("wrote {}", picture.display());
    }
    Ok(())
}

/// `cargo xtask gallery`: run each `shots/*.keys` into `docs/screenshots/`.
pub fn gallery() -> Result<(), String> {
    build_release()?;
    let out = root().join("docs/screenshots");
    let mut scripts: Vec<PathBuf> = fs::read_dir(root().join("shots"))
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "keys"))
        .collect();
    scripts.sort();
    let mut pictures = Vec::new();
    for script in scripts {
        pictures.extend(run_script(&script, &out)?);
    }
    write_gallery_readme(&out, &pictures)
}

fn build_release() -> Result<(), String> {
    cargo(&["build", "--release", "--quiet", "-p", "lvi"])
}

/// The header line: `# size WxH file=PATH`.
fn parse_header(line: &str) -> Result<((u16, u16), Option<String>), String> {
    let mut size = (80, 24);
    let mut file = None;
    for word in line.trim_start_matches('#').split_whitespace() {
        if let Some((w, h)) = word
            .split_once('x')
            .filter(|_| word.chars().next().is_some_and(|c| c.is_ascii_digit()))
        {
            size = (
                w.parse().map_err(|_| "bad size")?,
                h.parse().map_err(|_| "bad size")?,
            );
        } else if let Some(path) = word.strip_prefix("file=") {
            file = Some(path.to_string());
        }
    }
    Ok((size, file))
}

/// Run one script. Return the PNG paths.
fn run_script(script: &Path, out: &Path) -> Result<Vec<PathBuf>, String> {
    let text = fs::read_to_string(script).map_err(|e| format!("{}: {e}", script.display()))?;
    let mut lines = text.lines();
    let (size, file) = parse_header(lines.next().unwrap_or(""))?;
    let binary = root().join("target/release/lvi");
    let args: Vec<&str> = file.iter().map(String::as_str).collect();
    let mut pty = Pty::spawn(&binary, &args, size, &[]).map_err(|e| e.to_string())?;
    let mut screen = Screen::new(size.0, size.1);
    screen.feed(
        &pty.read_until_quiet(Duration::from_millis(500))
            .map_err(|e| e.to_string())?,
    );
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut pictures = Vec::new();
    for line in lines
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if let Some(name) = line.strip_prefix("@snap ") {
            pictures.push(snap(&screen, out, name.trim())?);
        } else if let Some(ms) = line.strip_prefix("@sleep ") {
            std::thread::sleep(Duration::from_millis(
                ms.trim().parse().map_err(|_| "bad @sleep")?,
            ));
            screen.feed(&pty.read_until_quiet(QUIET).map_err(|e| e.to_string())?);
        } else {
            pty.write_keys(line).map_err(|e| format!("{line}: {e}"))?;
            screen.feed(&pty.read_until_quiet(QUIET).map_err(|e| e.to_string())?);
        }
    }
    Ok(pictures)
}

/// Write `name.svg` and `name.png`. Return the PNG path.
fn snap(screen: &Screen, out: &Path, name: &str) -> Result<PathBuf, String> {
    let svg_path = out.join(format!("{name}.svg"));
    let png_path = out.join(format!("{name}.png"));
    fs::write(
        &svg_path,
        surface_to_svg(
            &screen.surface,
            screen.visible_cursor(),
            SvgColors::default(),
        ),
    )
    .map_err(|e| e.to_string())?;
    to_png(&svg_path, &png_path)?;
    Ok(png_path)
}

fn to_png(svg: &Path, png: &Path) -> Result<(), String> {
    let rsvg = Command::new("rsvg-convert")
        .args(["-z", "2"])
        .arg(svg)
        .arg("-o")
        .arg(png)
        .status();
    if rsvg.is_ok_and(|s| s.success()) {
        return Ok(());
    }
    let dir = png.parent().unwrap_or(Path::new("."));
    let ql = Command::new("qlmanage")
        .args(["-t", "-s", "2000", "-o"])
        .arg(dir)
        .arg(svg)
        .output();
    let produced = dir.join(format!(
        "{}.png",
        svg.file_name().and_then(|n| n.to_str()).unwrap_or("")
    ));
    if ql.is_ok() && produced.exists() {
        return fs::rename(&produced, png).map_err(|e| e.to_string());
    }
    Err("no SVG to PNG converter: install librsvg (brew install librsvg)".to_string())
}

fn write_gallery_readme(out: &Path, pictures: &[PathBuf]) -> Result<(), String> {
    let mut readme = String::from(
        "<!-- Generated by `cargo xtask gallery`. Do not edit by hand. -->\n\n# Screenshots\n\n",
    );
    readme.push_str("Each picture comes from a script in `shots/`, run on the real release binary in a pty.\n\n");
    for png in pictures {
        let name = png.file_stem().and_then(|n| n.to_str()).unwrap_or("");
        readme.push_str(&format!("## {name}\n\n![{name}]({name}.png)\n\n"));
    }
    fs::write(out.join("README.md"), readme).map_err(|e| e.to_string())
}
