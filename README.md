# html-social-hub-rust

## Purpose

`html-social-hub-rust` is a small social-hub project with an HTML interface, built in Rust. Version 0.1.0 is the first runnable release: a simple HTTP server written using only the Rust standard library, with no external dependencies, that serves a Persian HTML page titled "HTML Social Hub" with a short project description and a link to https://ho3seintork.ir.

## Current status: v0.1.0

- `Cargo.toml` defines the `html-social-hub` package, version `0.1.0`, Rust edition 2021.
- `src/main.rs` contains the whole application: a standard-library-only HTTP server listening on `127.0.0.1:8080`.
- `.github/workflows/release.yml` builds the Windows executable with `cargo build --release` on `windows-latest` when a `v*` tag is pushed (or when run manually) and attaches `html-social-hub.exe` to the GitHub release for that tag.
- This is an early release: it serves a single static page. There are no accounts, posts, or database features yet.

## Running the Windows executable

1. Download `html-social-hub.exe` from the v0.1.0 GitHub release.
2. Run `html-social-hub.exe` (double-click it, or start it from a terminal). It prints the local address in the terminal.
3. Open http://127.0.0.1:8080 in your browser.
4. To stop the server, close the terminal window or press `Ctrl+C` in it.

## Running from source

With a Rust toolchain installed:

```sh
cargo run --release
```

Then open http://127.0.0.1:8080 in your browser.

## Next steps

1. Grow the single page into a real social hub (profiles, posts, links).
2. Add tests and configuration for the listen address.
3. Document each new feature here as it lands.
