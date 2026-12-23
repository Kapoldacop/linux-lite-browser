# Madify Linux 🌋

Browser ringan untuk Linux, ditulis **Rust**, terinspirasi
[Madify](https://getmadify.github.io/) (Windows + WebView2).
Versi Linux ini memakai engine sistem **WebKitGTK** (setara WebView2 di Windows),
jadi binary-nya kecil dan tidak membawa Chromium sendiri.

## Fitur
- Tab + alamat/pencarian (DuckDuckGo), kembali/maju/muat ulang/beranda
- **Living Crater**: beranda gunung api, glow mengikuti pemakaian memori
- **Fire meter**: RAM live di toolbar (dari `/proc/self/status`)
- **Ember tab 🔥**: tab privat (ephemeral context — cookie/history terpisah),
  otomatis hangus setelah 5 menit
- **💤 Tidurkan tab lain**: stop loading + mute tab selain yang aktif
- **12 tema** 🎨 untuk seluruh jendela
- Zoom, unduhan otomatis ke `~/Downloads`
- Shortcut: `Ctrl+T` tab, `Ctrl+Shift+T` tab bara, `Ctrl+W` tutup,
  `Ctrl+L` alamat, `Ctrl+R` muat ulang

## Belum ada (sama seperti Madify Windows)
Ekstensi Chrome, sinkronisasi antar komputer, DNS terenkripsi bawaan
(atur lewat systemd-resolved / browser lain), ad-block bawaan.

## Build & pasang
```bash
sudo apt install rustc libgtk-3-dev libwebkit2gtk-4.1-dev pkg-config  # Debian/Ubuntu/antiX
./build.sh
./install.sh
madify            # atau: madify https://example.com
```
Tanpa Cargo/crates — satu file `src/main.rs`, FFI langsung ke GTK/WebKitGTK.

## Runtime saja (tanpa -dev)
```bash
sudo apt install libgtk-3-0 libwebkit2gtk-4.1-0
```
