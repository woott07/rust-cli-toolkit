use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();

    let cmd = match args.get(1) {
        Some(c) => c.to_lowercase(),
        None => {
            print_usage();
            return;
        }
    };

    let rest = &args[2..];

    match cmd.as_str() {
        "hi" | "hello" => println!("hello back"),
        "print" => {
            let to_print = match rest.first().map(|s| s.as_str()) {
                Some("--") => &rest[1..],
                _ => rest,
            };
            println!("{}", to_print.join(" "));
        }
        "sum" => run_math(rest, '+', |a, b| Ok(a + b)),
        "sub" => run_math(rest, '-', |a, b| Ok(a - b)),
        "mul" => run_math(rest, '*', |a, b| Ok(a * b)),
        "dev" | "div" => run_math(rest, '/', |a, b| {
            if b == 0.0 {
                Err("Cannot divide by zero".to_string())
            } else {
                Ok(a / b)
            }
        }),
        "flor" | "floor" => run_math(rest, '/', |a, b| {
            if b == 0.0 {
                Err("Cannot divide by zero".to_string())
            } else {
                Ok((a / b).floor())
            }
        }),
        "-v" | "-V" | "--version" => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }
        "update" => {
            if let Err(e) = cmd_update() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        "cp" => run_copy(rest),
        "mv" => run_move(rest),
        "rnm" => run_rename(rest),
        "del" => run_delete(rest),
        "help" | _ => print_usage(),
    }
}

fn run_math<F>(args: &[String], sep: char, operation: F)
where
    F: Fn(f64, f64) -> Result<f64, String>,
{
    match parse_numbers(args, sep).and_then(|(a, b)| operation(a, b)) {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn parse_numbers(args: &[String], sep: char) -> Result<(f64, f64), String> {
    if args.len() == 1 {
        let input = args[0].trim();
        if let Some(rel_idx) = input.get(1..).and_then(|s| s.find(sep)) {
            let idx = rel_idx + 1;
            let a = input[..idx]
                .trim()
                .parse::<f64>()
                .map_err(|_| "Invalid first number")?;
            let b = input[idx + sep.len_utf8()..]
                .trim()
                .parse::<f64>()
                .map_err(|_| "Invalid second number")?;
            return Ok((a, b));
        }
    } else if args.len() == 2 {
        let a = args[0].parse::<f64>().map_err(|_| "Invalid first number")?;
        let b = args[1]
            .parse::<f64>()
            .map_err(|_| "Invalid second number")?;
        return Ok((a, b));
    }

    Err(format!("Provide two numbers (e.g., `5{}1` or `5 1`)", sep))
}

fn print_usage() {
    let name = env!("CARGO_PKG_NAME");
    println!("Usage:");
    println!("  {name} --version");
    println!("  {name} <hi|hello>");
    println!("  {name} print [--] <text...>");
    println!("  {name} cp <src> <dst>");
    println!("  {name} mv <src> <dst>");
    println!("  {name} rnm <old_path> <new_path>");
    println!("  {name} del <path>");
    println!("  {name} <sum|sub|mul|dev|flor> <a+b | a b>");
}

// If dst is an existing directory, place src inside it.
// Falls back to canonicalize so relative paths like `.` or `..` keep their real folder name.
fn resolve_dest(src: &Path, dst: &Path) -> PathBuf {
    if dst.is_dir() {
        if let Some(name) = src.file_name() {
            return dst.join(name);
        }
        if let Ok(canon) = fs::canonicalize(src) {
            if let Some(name) = canon.file_name() {
                return dst.join(name);
            }
        }
    }
    dst.to_path_buf()
}

fn resolve_target(path: &Path) -> io::Result<PathBuf> {
    if path.exists() {
        return fs::canonicalize(path);
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let canonical_parent = resolve_target(parent)?;
    match path.file_name() {
        Some(name) => Ok(canonical_parent.join(name)),
        None => Ok(canonical_parent),
    }
}

// Check for OS-specific cross-device move errors so other errors (like EEXIST) aren't misread
fn is_cross_device_error(err: &io::Error) -> bool {
    #[cfg(unix)]
    {
        err.raw_os_error() == Some(18) // EXDEV on Unix/macOS
    }
    #[cfg(windows)]
    {
        err.raw_os_error() == Some(17) // ERROR_NOT_SAME_DEVICE on Windows
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = err;
        false
    }
}

#[cfg(unix)]
fn copy_symlink(src: &Path, dst: &Path) -> io::Result<()> {
    let link_target = fs::read_link(src)?;
    std::os::unix::fs::symlink(link_target, dst)
}

#[cfg(windows)]
fn copy_symlink(src: &Path, dst: &Path) -> io::Result<()> {
    let link_target = fs::read_link(src)?;
    if src.is_dir() {
        std::os::windows::fs::symlink_dir(link_target, dst)
    } else {
        std::os::windows::fs::symlink_file(link_target, dst)
    }
}

fn copy_path(src: &Path, dst: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.is_symlink() {
        return copy_symlink(src, dst);
    }

    let abs_src = fs::canonicalize(src)?;
    let abs_dst = resolve_target(dst)?;

    if abs_src == abs_dst {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Source and destination are the same path",
        ));
    }

    if meta.is_dir() {
        if abs_dst.starts_with(&abs_src) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Cannot copy a directory into itself",
            ));
        }
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let target = dst.join(entry.file_name());
            copy_path(&entry.path(), &target)?;
        }
    } else {
        fs::copy(src, dst)?;
    }
    Ok(())
}

fn remove_path(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() {
        fs::remove_dir_all(path)
    } else if meta.is_file() || meta.is_symlink() {
        fs::remove_file(path)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Provide a valid path",
        ))
    }
}

fn run_copy(args: &[String]) {
    if args.len() != 2 {
        eprintln!("Usage: {} cp <src> <dst>", env!("CARGO_PKG_NAME"));
        return;
    }

    let src = Path::new(&args[0]);
    // Use symlink_metadata so broken symlinks are still recognized as existing entries
    if src.symlink_metadata().is_err() {
        eprintln!("Error: '{}' does not exist.", src.display());
        return;
    }

    let dst = resolve_dest(src, Path::new(&args[1]));
    match copy_path(src, &dst) {
        Ok(_) => println!("Copied '{}' -> '{}'", src.display(), dst.display()),
        Err(e) => eprintln!("Failed to copy: {}", e),
    }
}

fn run_move(args: &[String]) {
    if args.len() != 2 {
        eprintln!("Usage: {} mv <src> <dst>", env!("CARGO_PKG_NAME"));
        return;
    }

    let src = Path::new(&args[0]);
    // Use symlink_metadata so broken symlinks can still be moved
    if src.symlink_metadata().is_err() {
        eprintln!("Error: '{}' does not exist.", src.display());
        return;
    }

    let dst = resolve_dest(src, Path::new(&args[1]));

    // Try a fast same-filesystem rename first; fall back to copy + delete across drives
    let result = match fs::rename(src, &dst) {
        Ok(()) => Ok(()),
        Err(e) if is_cross_device_error(&e) => copy_path(src, &dst).and_then(|_| remove_path(src)),
        Err(e) => Err(e),
    };

    match result {
        Ok(_) => println!("Moved '{}' -> '{}'", src.display(), dst.display()),
        Err(e) => eprintln!("Failed to move: {}", e),
    }
}

fn run_rename(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Usage: {} rnm <old_path> <new_path>",
            env!("CARGO_PKG_NAME")
        );
        return;
    }

    let old_path = Path::new(&args[0]);
    let new_path = Path::new(&args[1]);

    if old_path.symlink_metadata().is_err() {
        eprintln!("Error: '{}' does not exist.", old_path.display());
        return;
    }

    match fs::rename(old_path, new_path) {
        Ok(_) => println!(
            "Renamed '{}' -> '{}'",
            old_path.display(),
            new_path.display()
        ),
        Err(e) => eprintln!("Failed to rename: {}", e),
    }
}

fn run_delete(args: &[String]) {
    if args.len() != 1 {
        eprintln!("Usage: {} del <path>", env!("CARGO_PKG_NAME"));
        return;
    }

    let target = Path::new(&args[0]);
    // Use symlink_metadata so broken symlinks can still be deleted
    if target.symlink_metadata().is_err() {
        eprintln!("Error: '{}' does not exist.", target.display());
        return;
    }

    match remove_path(target) {
        Ok(_) => println!("Deleted '{}'", target.display()),
        Err(e) => eprintln!("Failed to delete: {}", e),
    }
}

fn get_latest_version() -> Result<String, String> {
    #[cfg(unix)]
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "-o",
            "/dev/null",
            "-w",
            "%{url_effective}",
            "https://github.com/woott07/rust-cli-toolkit/releases/latest",
        ])
        .output()
        .map_err(|e| format!("Failed to check for updates: {}", e))?;

    #[cfg(windows)]
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; ([Net.WebRequest]::Create('https://github.com/woott07/rust-cli-toolkit/releases/latest').GetResponse()).ResponseUri.AbsoluteUri",
        ])
        .output()
        .map_err(|e| format!("Failed to check for updates: {}", e))?;

    if !output.status.success() {
        return Err("Could not reach GitHub to check for updates.".into());
    }

    let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let tag = raw.rsplit('/').next().unwrap_or(&raw);
    let version = tag.trim_start_matches('v').to_string();

    if version.is_empty() || version == "releases" {
        return Err("No published releases found.".into());
    }

    Ok(version)
}

fn parse_semver(v: &str) -> Option<(u64, u64, u64)> {
    let clean = v.trim().trim_start_matches('v');
    let mut parts = clean.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.split('-').next()?.parse().ok()?;
    Some((major, minor, patch))
}

fn is_cargo_install() -> bool {
    std::env::current_exe()
        .ok()
        .map(|p| p.components().any(|c| c.as_os_str() == ".cargo"))
        .unwrap_or(false)
}

fn cmd_update() -> Result<(), String> {
    if is_cargo_install() {
        return Err(
            "Cargo install detected. Update via: git pull && cargo install --path .".into(),
        );
    }

    let current = env!("CARGO_PKG_VERSION");
    let latest = get_latest_version()?;

    match (parse_semver(current), parse_semver(&latest)) {
        (Some(curr_ver), Some(lat_ver)) if lat_ver <= curr_ver => {
            println!("Already up to date (v{}).", current);
            return Ok(());
        }
        (None, _) | (_, None) if latest == current => {
            println!("Already up to date (v{}).", current);
            return Ok(());
        }
        _ => {}
    }

    println!("Updating v{} -> v{}...", current, latest);

    #[cfg(unix)]
    {
        let status = Command::new("sh")
            .args([
                "-c",
                "curl -fsSL https://raw.githubusercontent.com/woott07/rust-cli-toolkit/main/installer/install.sh | sh",
            ])
            .status()
            .map_err(|e| format!("Failed to run updater: {}", e))?;

        if !status.success() {
            return Err("Update failed. Check your internet connection or permissions.".into());
        }
    }

    #[cfg(windows)]
    {
        Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Start-Sleep -Seconds 1; irm https://raw.githubusercontent.com/woott07/rust-cli-toolkit/main/installer/install.ps1 | iex",
                ])
                .spawn()
                .map_err(|e| format!("Failed to launch updater: {}", e))?;

        println!("Updater started. Run 'rtr --version' in a few seconds.");
    }

    Ok(())
}
