# CaveNes — toolchain

- Language: Rust (edition 2021), workspace: crates/nes-core (lib), crates/nes-cli (bin `cavenes`), crates/nes-desktop (bin `cavenes-desktop`, SDL2).
- Build system: Cargo (workspace). Lockfile: Cargo.lock.
- Test runner: `cargo test --workspace` (scripts/check.sh wraps it, prints failures only).
- Lint/format: `cargo clippy --workspace` (NOT clean — 2 deny-by-default `bad_bit_mask` errors in crates/nes-core/src/console.rs:52,79 plus ~41 warnings; do not gate on it), `cargo fmt --check` (not enforced).
- CI: .github/workflows/ci.yml — `cargo check --workspace` + `cargo test --workspace` on ubuntu-latest with libsdl2-dev + pkg-config.

## Commands
- Build/check: `cargo check --workspace`
- Test: `cargo test --workspace`
- Run headless: `cargo run -p nes-cli -- <rom>` (see crates/nes-cli/src/main.rs)
- Desktop: `cargo run -p nes-desktop` (needs SDL2)

## Versions / gotchas
- Rust 1.92.0 (stable). SDL2 2.30.0 present via pkg-config; nes-desktop needs libsdl2-dev + pkg-config to build.
- `cargo clippy` currently fails (2 errors) — treat as informational, not a gate.
- roms/mario.nes and test-roms/ are test fixtures; do not delete.
