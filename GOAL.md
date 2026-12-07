# Goal
A fully working, hardware-accurate NES emulator in Rust, built entirely by the caveling local model, that passes the hardware test ROMs and can play mario.nes.

## Success looks like
- `./scripts/check.sh` (or `cargo test --workspace`) green: CPU/PPU/APU hardware test ROMs pass.
- mario.nes (from roms/) renders and is playable from the terminal frontend, including over an SSH session, and from the desktop frontend.
- COMPATIBILITY.md reflects real, verified results.

## Non-goals
- No unverified "done" claims; no papering over failing tests.
- No new mappers/frontends beyond what the goal requires.

## Constraints
- Rust workspace: crates/nes-core (emulator), nes-cli (headless), nes-desktop (SDL2).
- Hardware accuracy: 2A03 CPU, 2C02 PPU, 2A03 APU, iNES/NES 2.0, mappers 0/1/2/3/4/7.
- Verify with `cargo check --workspace`, `cargo test --workspace`; keep changes small and commit verified increments.
