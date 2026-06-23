# playmp3

Single-crate Rust CLI that plays an MP3 file via `rodio`.

## Build & run

```bash
cargo build --release          # binary at target/release/playmp3[.exe]
./target/release/playmp3 lagu.mp3
```

## Key facts

- **Entrypoint**: `src/main.rs` — single module, no lib crate.
- **Only dependency**: `rodio 0.20` with the `mp3` feature enabled (Cargo.toml:7).
- **No tests, no lints, no CI, no formatter config** — any added must be introduced from scratch.
- **Rust edition 2024** — be mindful of edition-specific syntax when authoring new code.
- **Binary on Windows**: `playmp3.exe`.
- **No audio output selection** — uses `OutputStream::try_default()`, so the OS default device is always used.
