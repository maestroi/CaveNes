# Goal
A working NES emulator in Rust, built entirely by the caveling local model, that plays mario.nes. Cycle-exact hardware accuracy is a stretch goal that only starts once the game is playable.

## Success looks like
### Tier 1: playable (required, do this first)
- mario.nes boots and renders the title screen and level 1-1 with correct background scrolling and sprites. Show it with a headless screenshot from nes-cli.
- Controller input works: Start begins the game, the d-pad, A and B move and jump (checked with a scripted headless input test).
- Both frontends play mario.nes from the keyboard: the terminal frontend (ANSI colours, works over an SSH session) and the desktop frontend (SDL2).
- The official 6502 opcodes are correct (nestest official section matches) and mapper 0 (NROM) works. Basic audio from the desktop frontend is nice to have.
- COMPATIBILITY.md reflects real, verified results.

### Tier 2: accuracy (stretch, only after Tier 1 is verified)
- Hardware test ROMs pass (blargg CPU/PPU/APU, in the order listed in PLAN.md). Cycle-exact PPU/APU timing is nice to have, not required: if an item costs too much, block it and move on.

## Non-goals
- No unverified "done" claims; no papering over failing tests.
- No new mappers/frontends beyond what the goal requires.

## Constraints
- Rust workspace: crates/nes-core (emulator), nes-cli (headless + terminal), nes-desktop (SDL2).
- Keep scanline-level PPU timing good enough for Mario first (vblank NMI, sprite-0 hit, scroll); exact dot timing is Tier 2.
- Verify with `cargo check --workspace`, `cargo test --workspace`; keep changes small and commit verified increments.

Evidence rule: nothing counts as working because a test passes or a note says so. Rendering and input are only done when `sh scripts/evidence.sh` (a real frame of roms/mario.nes) shows it; never mark such an increment done without pasting that output into NOTES.md.
