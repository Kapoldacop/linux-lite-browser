#!/bin/bash
set -e
cd "$(dirname "$0")"
[ -x bin/madify ] || ./build.sh
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications"
install -m755 bin/madify "$HOME/.local/bin/madify"
install -m644 packaging/madify.desktop "$HOME/.local/share/applications/madify.desktop"
echo "Terpasang: ~/.local/bin/madify (pastikan ~/.local/bin ada di PATH)"
echo "Jalankan: madify   atau cari 'Madify' di menu aplikasi"
