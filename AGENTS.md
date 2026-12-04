# CaveNES — engineering rules
- Rust workspace: crates/nes-core (emulator), nes-cli (headless), nes-desktop (SDL2, stub).
- Hardware accuracy: 2A03 CPU, 2C02 PPU, 2A03 APU, iNES/NES2.0, mappers 0/1/2/3/4/7.
- Verify with `cargo check --workspace`, `cargo test --workspace`.
- No unverified "done" claims; update COMPATIBILITY.md with real results.
- Keep changes small and reviewable; commit verified increments.
