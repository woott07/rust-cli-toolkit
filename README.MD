# rtr

A lightweight, zero-dependency command-line utility built in Rust for quick math operations, printing text, and renaming files.

## Features

- **Greetings:** Simple `hi` / `hello` response check.
- **Text Printing:** Echo arguments directly to the terminal.
- **File Renaming:** Rename or move files using standard `/` paths across macOS and Windows.
- **Quick Math:** Addition, subtraction, multiplication, division, and floor division (supports both inline `5+1` and space-separated `5 1` formats).
- **Version Info:** Built-in `--version` flag synced with `Cargo.toml`.

## Prerequisites

- [Rust & Cargo](https://www.rust-lang.org/tools/install) installed on your system.

## Installation

Clone the repository and install the binary globally using Cargo:

```bash
git clone https://github.com/woott07/rust-cli-toolkit.git
cd rust-cli-toolkit
cargo install --path . 