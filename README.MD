# rtr

A lightweight, zero-dependency command-line utility built in Rust for quick math operations, text printing, and cross-platform file management.

## Features

- **File Operations (`cp`, `mv`, `rnm`, `del`):**
  - Copy files, directories (recursively), and symlinks—with built-in protection against self-overwrites and copying a folder into itself.
  - Move files and folders seamlessly, with automatic copy-and-delete fallback across different drives/filesystems.
  - Rename files and directories directly.
  - Permanently delete files, directories, and broken symlinks.
- **Quick Math:** Addition, subtraction, multiplication, division, and floor division (supports inline `5+1`, negative numbers like `-5-3`, and space-separated `5 1` formats).
- **Text Printing:** Echo arguments directly to the terminal.
- **Greetings & Version Info:** Simple `hi` / `hello` check and a `--version` flag synced with `Cargo.toml`.

## Installation

### Option 1: Quick Install (No Rust Required)

Automatically downloads and installs the latest pre-built binary for your OS:

**macOS & Linux:**
```bash
curl -fsSL [https://raw.githubusercontent.com/woott07/rust-cli-toolkit/main/installer/install.sh](https://raw.githubusercontent.com/woott07/rust-cli-toolkit/main/installer/install.sh) | sh
```

**Windows (PowerShell):**
```powershell
irm [https://raw.githubusercontent.com/woott07/rust-cli-toolkit/main/installer/install.ps1](https://raw.githubusercontent.com/woott07/rust-cli-toolkit/main/installer/install.ps1) | iex
```

---

### Option 2: Manual Download

Download the latest archive for your OS from the [Releases](https://github.com/woott07/rust-cli-toolkit/releases/latest) page:

- **macOS (Apple Silicon — M1/M2/M3/M4):** `rtr-aarch64-apple-darwin.tar.gz`
- **macOS (Intel):** `rtr-x86_64-apple-darwin.tar.gz`
- **Linux (x86_64):** `rtr-x86_64-unknown-linux-gnu.tar.gz`
- **Windows (x86_64):** `rtr-x86_64-pc-windows-msvc.zip`

---

### Option 3: Build from Source (Requires Rust & Cargo)

If you have [Rust & Cargo](https://www.rust-lang.org/tools/install) installed:

```bash
git clone [https://github.com/woott07/rust-cli-toolkit.git](https://github.com/woott07/rust-cli-toolkit.git)
cd rust-cli-toolkit
cargo install --path .
```

This compiles a release build and places `rtr` in `~/.cargo/bin` (macOS/Linux) or `%USERPROFILE%\.cargo\bin` (Windows).

## Usage

### General
```bash
rtr --version            # Print current version (also -v, -V)
rtr help                 # Show usage guide
rtr hi                   # Output: hello back
rtr print -- hello world # Output: hello world
```

### File Operations
```bash
rtr cp notes.txt backup/                 # Copy a file or folder (recursive)
rtr mv notes.txt archive/                # Move a file or folder (works across drives)
rtr rnm old.txt new.txt                  # Rename a file or folder
rtr del archive/old.txt                  # Permanently delete a file, folder, or symlink
```

> **Note:** `rtr del` permanently deletes files and directories (bypassing the system Trash). Double-check paths before running it.

### Math Operations
Supports inline (`5+1`) or space-separated (`5 1`) arguments:

```bash
rtr sum 5+1              # Output: 6
rtr sub -5-3             # Output: -8
rtr mul 3 7              # Output: 21  (or wrap in quotes: rtr mul "3*7")
rtr dev 10/4             # Output: 2.5 (also supports `div`)
rtr flor 10/4            # Output: 2   (also supports `floor`)
```

## Updating & Uninstalling

### Updating
- **Quick Install:** Re-run the install command for your OS above to overwrite with the latest version.
- **Cargo Install:**
  ```bash
  cargo install --path .
  ```

### Uninstalling

**macOS & Linux (Quick Install):**
```bash
sudo rm /usr/local/bin/rtr
```

**Windows (PowerShell — Quick Install):**
```powershell
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\rtr"
```
*(Optional — remove `rtr` from your User `PATH` as well:)*
```powershell
$p = [Environment]::GetEnvironmentVariable("Path", "User")
$new = ($p -split ';' | Where-Object { $_ -ne "$env:LOCALAPPDATA\rtr" }) -join ';'
[Environment]::SetEnvironmentVariable("Path", $new, "User")
```

**Cargo Install:**
```bash
cargo uninstall rtr
```

## License

This project is licensed under the [MIT License](LICENSE).
