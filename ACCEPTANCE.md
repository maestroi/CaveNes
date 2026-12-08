# ACCEPTANCE — CaveNES goal

Goal (GOAL.md): a working NES emulator in Rust that plays roms/mario.nes. Tier 1 (required): boots, renders title screen + level 1-1, controller input works, both frontends play it, nestest official opcodes + mapper 0 pass, COMPATIBILITY.md reflects real results. Tier 2 (stretch): blargg CPU/PPU/APU test ROMs pass.

## Targets
- roms/mario.nes — Super Mario Bros. (NES). NES 2.0 header: 2 PRG banks (32KB), 1 CHR bank (8KB), flags6=0x01/flags7=0x02 → mapper 33 per header decode [known: xxd/python decode]; COMPATIBILITY.md says mapper 32 IremG101 [known: COMPATIBILITY.md] — discrepancy, do not trust either blindly. 40976 bytes, name "Ni0330".
- test-roms/nestest.nes + nestest.log + nestest.txt — official 6502 opcode trace (8991 lines) [known: test-roms/README.md].
- test-roms/instr_test-v5/*.nes (16 ROMs) — blargg instruction tests, $6000 status [known: README].
- test-roms/cpu_timing_test/cpu_timing_test.nes — blargg cycle counts, screen-only [known: README].
- test-roms/ppu_vbl_nmi/*.nes (10) — blargg VBlank/NMI timing, $6000 [known: README].
- test-roms/apu_test/*.nes (8) — blargg APU length/IRQ/DMC, $6000 [known: README].
- scripts/evidence.sh — the evidence gate: screenshot after 300 frames with Start pressed at frame 90, counts distinct colours, ratchet evidence.min (currently 7) [known: scripts/evidence.sh].

## Milestones (in order)
1. Boot: `cargo run -p nes-cli -- roms/mario.nes --frames 300 --screenshot /tmp/m.ppm` writes a 256x240 PPM. [known: scripts/mario.sh]
2. Title screen: screenshot shows the Mario title screen — dark blue/black background, "SUPER MARIO BROS." logo text, Mario sprite, "PRESS START" prompt [from memory]. Check: distinct colours >= evidence.min (7) via `sh scripts/evidence.sh`.
3. Start pressed at frame 90: game transitions to level 1-1 — sky-blue background, green/brown ground, brick blocks, question blocks, pipes, Mario sprite [from memory]. Check: `sh scripts/evidence.sh` prints "evidence: N distinct colours" with N >= 7; `sh scripts/mario.sh` prints distinct colour count.
4. Input: `--press start@90` then d-pad/A/B move and jump [from memory]. Check: scripted headless run with --press start@90 and --press right@120 etc. produces a frame differing from no-input run (P8b pattern).
5. Frontends: `cargo run -p nes-cli -- roms/mario.nes --tui` (ANSI, SSH-safe) and `cargo run -p nes-desktop -- roms/mario.nes` (SDL2) both show the game [from memory]. Check: `cargo check --workspace` green; manual run.
6. nestest: `cargo test -p nes-core --test nestest` — 8991/8991 log lines match [known: COMPATIBILITY.md says 6351/8991 currently].
7. blargg instr_test-v5: `cargo test -p nes-core --test blargg` — 16/16 pass [known: COMPATIBILITY.md says 9/16 currently].
8. COMPATIBILITY.md updated with real verified results [known: COMPATIBILITY.md exists].

## Ground truth
- test-roms/nestest.log — expected CPU trace, compare line by line [known: README].
- test-roms/README.md — $6000 protocol: $6001-$6003 = DE B0 61 when running; $6000 = $80 running, $81 reset, else result code ($00 = pass); zero-terminated text at $6004 [known: README].
- evidence.min = 7 — ratchet floor for distinct colours in the mario frame [known: evidence.min].
- COMPATIBILITY.md — current real results: mario renders 1 distinct colour (blank), not playable; nestest 6351/8991; instr 9/16; ppu 1/10; apu 0/8 [known: COMPATIBILITY.md].

## Honest status (as of 2026-12-08)
Tier 1 NOT met: mario.nes renders 1 distinct colour (blank), no title screen, no level 1-1, not playable [known: COMPATIBILITY.md]. Tier 2 not started.
