#!/bin/sh
set -e

REPO="woott07/rust-cli-toolkit"
OS=$(uname -s)
ARCH=$(uname -m)

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64)  TARGET="aarch64-apple-darwin" ;;
      x86_64) TARGET="x86_64-apple-darwin" ;;
      *) echo "Unsupported macOS architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64) TARGET="x86_64-unknown-linux-gnu" ;;
      *) echo "Unsupported Linux architecture: $ARCH"; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS"
    exit 1
    ;;
esac

URL="https://github.com/$REPO/releases/latest/download/rtr-$TARGET.tar.gz"
TMP_DIR=$(mktemp -d)
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading rtr ($TARGET)..."
curl -fsSL "$URL" -o "$TMP_DIR/rtr.tar.gz"
tar -xzf "$TMP_DIR/rtr.tar.gz" -C "$TMP_DIR"

INSTALL_DIR="/usr/local/bin"
if [ -w "$INSTALL_DIR" ]; then
  mv "$TMP_DIR/rtr" "$INSTALL_DIR/rtr"
else
  echo "Installing to $INSTALL_DIR (requires sudo)..."
  sudo mv "$TMP_DIR/rtr" "$INSTALL_DIR/rtr"
fi

chmod +x "$INSTALL_DIR/rtr"
echo "Installed! Run 'rtr --version' to verify."
