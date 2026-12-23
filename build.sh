#!/bin/bash
# Build Madify Linux (Rust + GTK3 + WebKitGTK). No Cargo crates needed.
set -e
cd "$(dirname "$0")"
if ! command -v rustc >/dev/null || ! pkg-config --exists gtk+-3.0 webkit2gtk-4.1 2>/dev/null; then
  echo "Install dulu (Debian/Ubuntu/antiX):"
  echo "  sudo apt install rustc libgtk-3-dev libwebkit2gtk-4.1-dev pkg-config"
  echo "Arch: sudo pacman -S rust gtk3 webkit2gtk-4.1"
  echo "Fedora: sudo dnf install rust gtk3-devel webkit2gtk4.1-devel"
  exit 1
fi
mkdir -p bin
rustc -O -C strip=symbols -C panic=abort src/main.rs -o bin/madify \
  -l gtk-3 -l gdk-3 -l webkit2gtk-4.1 -l soup-3.0 -l javascriptcoregtk-4.1 \
  -l gobject-2.0 -l glib-2.0 -l gio-2.0 -l cairo -l pango-1.0
echo "OK: bin/madify ($(du -h bin/madify | cut -f1))"
./bin/madify --version
