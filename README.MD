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

## Prerequisites

- [Rust & Cargo](https://www.rust-lang.org/tools/install) installed on your system.

## Installation

Clone the repository and install the binary globally using Cargo:

```bash
git clone [https://github.com/woott07/rust-cli-toolkit.git](https://github.com/woott07/rust-cli-toolkit.git)
cd rust-cli-toolkit
cargo install --path .
