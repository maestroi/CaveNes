# ACCEPTANCE — CaveNES goal

## Target (what the goal names)
- roms/mario.nes — Super Mario Bros. (NES), mapper 32 (IremG101), 2 PRG banks (32KB), 1 CHR bank (8KB), reset 0x4444 [known]
- crates/nes-core — emulator core (CPU/PPU/APU/mapper/controller) [known]
- crates/nes-cli — headless runner + terminal frontend (`--tui`, `--tui-once`) [known]
- crates/nes-desktop — SDL2 frontend [known]
- test-roms/ — kevtris nestest + blargg instr_test-v5 / cpu_timing_test / ppu_vbl_nmi / apu_test [known]
- scripts/evidence.sh — evidence gate; evidence.min — ratchet (7) [known]

## Milestones (in order)
1. `cargo check --workspace` → green [known]
2. `cargo test --workspace` → all pass [known]
3. `sh scripts/evidence.sh` → "evidence: 7 distinct colours ... (required >= 7)" [known]
4. `cargo run -p nes-cli -- roms/mario.nes --frames 300 --press start@90 --screenshot /tmp/m.ppm` → 256x240 PPM, >=7 distinct colours [known: 7]
5. Title screen / level 1-1 scenery visible in that frame — NOT met [known: 7 colours, near-black; COMPATIBILITY.md says NOT a real game]
6. Controller: `--press start@90` changes the frame vs no-press [known: P8b]
7. Terminal frontend: `--tui-once` prints one frame [known]; desktop: `cargo check -p nes-desktop` green [known]
8. nestest: 8991/8991 log lines [known: test passes]; blargg instr_test-v5: 9/16 pass (ratchet) [known]
9. PPU vbl_nmi: 1/10 pass [known]; APU: 0/8 pass [known]
10. COMPATIBILITY.md reflects real results — STALE [known: says 1 colour / 1/10 PPU / 0/8 APU / 6351/8991 nestest, all outdated]

## Ground truth (outside the code)
- test-roms/nestest.nes + nestest.log — kevtris CPU trace, start PC $C000, compare line by line [known]
- test-roms/instr_test-v5/*.nes — blargg, $6000 protocol ($6001-3 = DE B0 61, $6000 = $80 running / $81 reset / else result code, $6004 text) [known]
- test-roms/cpu_timing_test/cpu_timing_test.nes — blargg, screen-only, no $6000 [known]
- test-roms/ppu_vbl_nmi/*.nes — blargg, $6000 [known]
- test-roms/apu_test/*.nes — blargg, $6000 [known]
- scripts/evidence.sh — 300 frames, Start@90, screenshot, count distinct colours vs evidence.min (7) [known]
- scripts/mario.sh — 300-frame screenshot + colour count [known]
- scripts/check.sh — cargo test --workspace, prints failures only [known]
- verify.sh — cargo check + test + evidence.sh [known]
- NOTES.md — running log of increments/evidence [known]; PLAN.md — increment list [known]
- No reference images exist in the repo [known]; no documented expected colour count beyond evidence.min=7 [known]

## Honest status
Tier 1 (playable mario.nes) is NOT met: frame renders 7 colours but is near-black, no title screen/level 1-1 scenery, no visible game. Tier 2 accuracy is partial (nestest 8991/8991, blargg 9/16, PPU 1/10, APU 0/8). [known]
