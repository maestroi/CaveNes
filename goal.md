# Goal — CaveNes

A fully working NES emulator written in Rust, built entirely by the caveling local model.

- Hardware-accurate 2A03 CPU, 2C02 PPU, 2A03 APU, iNES/NES 2.0, mappers 0/1/2/3/4/7.
- All hardware test ROMs pass (CPU/PPU/APU), verified by `./scripts/check.sh`.
- Frontend renders to a terminal so the game can be played over an SSH session.
- Must be able to play at least mario.nes from the roms/ folder.
- No unverified "done" claims; COMPATIBILITY.md reflects real results.
