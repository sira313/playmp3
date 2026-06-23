# playmp3

Pemutar MP3 sederhana dari command line, dibuat dengan Rust.

## Cara Pakai

```bash
playmp3 lagu.mp3
```

## Install

### Dari source (Rust)

```bash
cargo install --git https://github.com/sira313/playmp3
```

Atau clone lalu build sendiri:

```bash
git clone https://github.com/sira313/playmp3.git
cd playmp3
cargo build --release
./target/release/playmp3 lagu.mp3
```

### Download binary

Download dari [Releases](https://github.com/sira313/playmp3/releases) page, tersedia untuk:
- Windows (64-bit)

> Untuk Linux/macOS, build dari source.

## Build sendiri

```bash
cargo build --release
```

Binary ada di `target/release/playmp3` (atau `playmp3.exe` di Windows).

## Dependencies

- [rodio](https://crates.io/crates/rodio) — audio playback
- [cpal](https://crates.io/crates/cpal) — audio output backend

## Platform

- Windows 7+
- Linux (via build dari source)
- macOS (via build dari source)
