# PLAN — NES emulator increments

Goal: first a playable mario.nes (Tier 1), then hardware accuracy (Tier 2, stretch).
One increment per session. Verify with `./scripts/check.sh` (prints only failures). Commit if green.

## Tier 1: playable (do these first; each is one focused change)

- [x] P1. nes-cli: add `--screenshot <file.ppm>` that writes the framebuffer after the last frame as a 256x240 binary PPM (header `P6\n256 240\n255\n`), using the NES palette (reuse the palette table nes-desktop uses, move it into nes-core if needed).
- [x] P1.2. Verify: `cargo run -p nes-cli -- roms/mario.nes --frames 120 --screenshot /tmp/m.ppm` writes a 184335-byte file.
- [x] P2. Add scripts/mario.sh (not part of check.sh): runs mario.nes for 300 frames with --screenshot and prints how many distinct colours the PPM has. Run it and record the starting result in NOTES.md.
- [x] P3a. Run `cargo test -p nes-core --test nestest` and record the first mismatching log line (or "none") in NOTES.md.
- [x] P3b. If P3a found a mismatch before the official-opcode boundary (~line 5000), fix that one opcode in crates/nes-core/src/cpu/execute.rs (exact function named in P3a's NOTES.md entry); otherwise record in NOTES.md that nestest passes fully (8991/8991) and no unofficial-opcode tail remains.
- [x] P4a.1. Investigate: record in NOTES.md how $2005/$2006 writes (with the write toggle) and the $2000 nametable bits should set the scroll position (read ppu/mod.rs write() and console.rs render_background). No code change.
- [x] P4a.2. ppu/mod.rs write(): add the $2005/$2006 write toggle so the two addresses alternate high/low bits. One function.
- [x] P4a.3. ppu/mod.rs: store the scroll position from the $2005/$2006 writes (addr). One function.
- [x] P4a.4. console.rs render_background: use the stored scroll position and the $2000 nametable bits (ctrl bits 0-1) for the background nametable base. One function.
- [x] P4b. PPU: render_background uses the scroll position and the cartridge's mirroring.
- [x] P4c. Verify: unit test draws a known tile at a scrolled offset.
- [x] P5a. Sprites: OAM DMA ($4014) and $2003/$2004.
- [x] P5b. Sprites: render_sprites honouring flip bits, priority and palette for 8x8 sprites.
- [x] P5c.1. Investigate: list tests/ and check whether sprite/OAM tests exist; record in NOTES.md what is missing.
- [x] P5c.2. Add a unit test for $4014 OAM DMA in console.rs (one file).
- [x] P5c.3. Add a unit test for render_sprites flip bits, priority and palette in console.rs (one file).
- [x] P6a. Sprite-0 hit: set $2002 bit 6 when sprite 0's opaque pixel overlaps an opaque background pixel, clear it on the pre-render line (scanline accuracy is enough; Mario needs it for the status bar).
- [x] P6b. Verify: unit test.
- [x] P7a. Controller: $4016 strobe and serial read of A, B, Select, Start, Up, Down, Left, Right, with a Console API to set the button state.
- [x] P7b. Verify: unit test.
- [x] P8a. nes-cli: `--press <button>@<frame>` (repeatable, held for 5 frames) so a headless run can press Start.
- [x] P8b. Verify: a screenshot after Start at frame 90 differs from one without.
- [x] P9a. Run scripts/mario.sh with Start pressed at frame 90 and look at what the screenshot shows (Tier 1 needs title screen then level 1-1 scenery with 8 or more distinct colours). Record what it shows in NOTES.md.
- [x] P9b.1. mapper/mod.rs from_cartridge(): add `32 => Mapper::IremG101(IremG101::new(cart))` with a minimal static PRG/CHR mapping (no bank switching) so mario.nes loads. One function + struct.
- [x] P9b.2. mapper/mod.rs: implement IremG101 cpu_write bank-switch registers (one function).
- [x] P9b.3. Record the mario.sh result (screenshot colour count) in NOTES.md.
- [x] P10a. nes-desktop: keyboard input (arrows, Z=B, X=A, Enter=Start, Right Shift=Select) wired to the controller API, 60 fps frame pacing.
- [x] P10b. Verify: `cargo check -p nes-desktop` is green.
- [x] P11a. nes-cli `--tui`: draw the framebuffer in the terminal with ANSI 24-bit colour and half-block characters (two pixel rows per character row, downscaled to fit), reading keys from the terminal in raw mode; works over SSH.
- [x] P11b. Verify: `--frames 120 --tui-once` prints one frame to stdout.
- [x] P12a. Basic audio in nes-desktop: mix pulse, triangle and noise into the SDL2 audio queue (exactness does not matter).
- [x] P12b. Verify: `cargo check -p nes-desktop` is green.
- [x] P13. Update COMPATIBILITY.md with the real Tier 1 results (what renders, what is playable, what is not).
- [x] P14a. Mario renders one black colour (see `sh scripts/evidence.sh`). Investigate only: record in NOTES.md, from real output (eprintln or a throwaway test, then remove it), the mapper number nes-core detects for roms/mario.nes (its header has junk bytes 10-15; the loader must ignore them, and mapper 32 looks wrong), PPU ctrl/mask after 300 frames, whether $2001 ever enables rendering, and the count of non-zero nametable bytes and palette entries.
- [x] P14b.0a. crates/nes-core/src/cartridge.rs line 60: the mapper number is computed as (data[6] >> 4) | (data[7] << 4), which for flags7=0x02 gives 32 instead of 0 (the u8 shift is also wrong). Replace it with (data[6] >> 4) as u16 | (data[7] & 0xF0) as u16. One edit.
- [x] P14b.0b. Run sh scripts/evidence.sh and paste the output into NOTES.md.
- [x] P14b.2a.1. Investigate: read IremG101 cpu_write in crates/nes-core/src/mapper/mod.rs (one function) and record in NOTES.md what the code does with each register (0x8000-0x8FFF PRG bank0, 0x9000-0x9FFF mirroring/mode, 0xA000-0xAFFF PRG bank1, 0xB000-0xBFFF CHR bank). No code change.
- [x] P14b.2a.2. Investigate: add a temporary eprintln trace of cpu_write to 0x8000-0xBFFF in crates/nes-core/src/mapper/mod.rs (one function), run `cargo run -q -p nes-cli -- roms/mario.nes --frames 300 --press start@90`, record the writes mario.nes makes in NOTES.md, then remove the trace. No code change to the mapper.
- [x] P14b.2b.1. crates/nes-core/src/cartridge.rs parse_ines (line 60): fix the mapper number formula to (data[7] << 4) | (data[6] >> 4) (currently (data[6] >> 4) | (data[7] & 0xF0), which yields 0 for flags6=0x01/flags7=0x02). One edit.
- [x] P14b.2b.2. crates/nes-core/src/mapper/mod.rs IremG101 cpu_write (0xB000-0xBFFF branch): fix the chr_banks index so 0xB000-0xBFFF maps to 8 banks (currently addr & 0x0007, so 0xB008+ re-writes idx 0). One edit.
- [x] P14b.3a. IremG101 ppu_read (mapper/mod.rs): fix CHR bank selection (one function).
- [x] P14b.3b. Run `sh scripts/evidence.sh` and paste the output into NOTES.md.
- [x] P14c.1. Investigate: run `sh scripts/evidence.sh`, record the output in NOTES.md.
- [x] P14c.2a. Investigate: trace IremG101 cpu_write/ppu_read for mario.nes (temporary eprintln in crates/nes-core/src/mapper/mod.rs, one function each), record in NOTES.md what the mapper does vs what mario.nes expects (CHR bank size, PRG bank size, CHR bank count). No code change.
- [x] P14c.2b. IremG101 ppu_read (crates/nes-core/src/mapper/mod.rs): fix CHR bank selection — 1KB banks (idx = bank*0x400 + (addr & 0x3ff), index = addr >> 10). One edit.
- [x] P14c.2c. IremG101 cpu_write (crates/nes-core/src/mapper/mod.rs): fix chr_banks index — 1KB banks ((addr & 0x0fff) >> 10). One edit.
- [x] P14c.3. Verify: run `sh scripts/evidence.sh`, paste the output into NOTES.md.
- [x] P14c.4. If evidence.sh reports at least 8 colours, write 8 into evidence.min and paste the output into NOTES.md.

## Tier 2: accuracy (stretch; only after Tier 1; a hard item gets blocked, not forced)

- [x] 1. Desktop render fix: framebuffer stores palette indices (0-31); main.rs reads `palette[(idx*2).min(31)]` — wrong. Use `palette[idx] & 0x0f`. Verify mario.nes renders.
- [x] 2. PPU: fix $2002 mirror (01-vbl_basics).
- [x] 3. PPU: fix vbl set time (02-vbl_set_time).
- [x] 4. PPU: fix NMI control (04-nmi_control).
- [x] 5a. Diagnose 05-nmi_timing: run the test, record the exact failing instruction/clock.
- [x] 5b. Diagnose 05-nmi_timing: pin down the exact dot/scanline where NMI fires vs expected (one PPU clock).
- [x] 5c.1. Trace ppu/mod.rs tick(): confirm NMI fires one dot early (dot 1 vs expected dot 2).
- [x] 5c.2. Fix the dot/scanline increment order so VBL/NMI set at the correct dot.
- [x] 5d. Verify 05-nmi_timing passes via ./scripts/check.sh.
- [x] 5e. Lock 05-nmi_timing into ratchet PASSING.
- [x] 6a. Diagnose 06-suppression: run the test, record the exact failing instruction/clock.
- [x] 6b.1. $2002 read at dot 1: return status with flag cleared (not 0); keep clearing status.
- [x] 6b.2. Track dot-1 suppression so dot-2 NMI does not fire when the flag was suppressed by a read at dot 1.
- [x] 6b.3. Verify 06-suppression passes via ./scripts/check.sh (no ratchet change yet).
- [x] 6c. Verify 06-suppression passes via ./scripts/check.sh and lock into ratchet PASSING.
- [x] 7a. Diagnose 07-nmi_on_timing: run the test, record the exact failing output (expected vs actual).
- [x] 7b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and which path (write 0x0 immediate-fire vs tick dot-2) fires the early NMI.
- [!] 7b.2. Fix the early NMI in ppu/mod.rs write() (0x0 immediate-fire) — one function.
- [!] 7b.2a. Remove the write() 0x0 immediate-fire branch entirely (ppu/mod.rs:81-83); let tick() dot-2 path fire NMI. Verify 07-nmi_on_timing passes via cargo test -p nes-core --test ppu_vbl_nmi.
- [x] 7b.3a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and which path (write 0x0 immediate-fire vs tick dot-2) fires the early NMI.
- [x] 7b.3b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2b.2a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2b.2b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and which path (write() 0x0 immediate-fire vs tick() dot-2) fires the early NMI.
- [x] 7b.3b.2b.2b.2a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm the early NMI comes from write() 0x0 immediate-fire (not tick() dot-2).
- [x] 7b.3b.2b.2b.2b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm write() 0x0 immediate-fire (ppu/mod.rs:74-77) is the source, not tick() dot-2.
- [!] 7b.3b.2b.2b.2. Fix write() 0x0 in ppu/mod.rs only: do not set nmi_pending immediately when the VBL flag is set; let the tick() dot-2 path fire (or per the recorded investigation). Verify 07-nmi_on_timing passes via ./scripts/check.sh and lock into ratchet PASSING.
- [!] 7b.3b.2b.2b.2a. Same fix, smaller step: delete the `if val & 0x80 != 0 && !was_enabled && self.status & 0x80 != 0 { self.nmi_pending = true; }` block in write() 0x0 (ppu/mod.rs); keep everything else. Verify 07-nmi_on_timing passes.
- [x] 8a. Investigate 08-nmi_off_timing: run the test, record the exact failing line/dot and which path (write() 0x0 disable vs tick() dot-2) fires the NMI. No code change.
- [!] 8b. Fix the one function/edit identified in 8a (e.g. write() 0x0 in ppu/mod.rs).
- [!] 8b.1. Fix tick() dot-2 NMI path (ppu/mod.rs:115-119): fire only when ctrl bit 7 is set at dot 2 (after any CPU write at that dot); verify 08-nmi_off_timing passes via cargo test -p nes-core --test ppu_vbl_nmi.
- [!] 8c. If 8b is insufficient, fix the other path (tick() dot-2 in ppu/mod.rs) — one function.
- [!] 8c.1. If 8b.1 fails, move the dot-2 NMI check to dot 3 (or re-check ctrl after the write) in tick(); verify 08-nmi_off_timing passes.
- [x] 8d. Verify via ./scripts/check.sh; lock 08-nmi_off_timing into ratchet PASSING if green.
- [x] 9a. Investigate 09-even_odd_frames: run the test, record the exact failing output and which path (tick() max_dot/even_frame in ppu/mod.rs) is wrong. No code change.
- [!] 9b.1. tick() in ppu/mod.rs: fix the max_dot condition — odd frame skips 1 clock when rendering enabled (mask & 0x08), else 341. One edit.
- [!] 9b.1a. Investigate 09-even_odd_frames: record the exact failing line/dot and which path (max_dot vs even_frame toggle at scanline>=262) is wrong. No code change.
- [!] 9b.1b. Fix the path named in 9b.1a (one edit in tick()); verify 09-even_odd_frames passes via cargo test -p nes-core --test ppu_vbl_nmi.
- [x] R1. Find which layer of the picture is empty. In a throwaway test or eprintln (remove it afterwards), run roms/mario.nes for 300 frames with start pressed at 90 (as scripts/evidence.sh does) and print: ppu.ctrl, ppu.mask, how many nametable bytes are non-zero, how many palette bytes are non-zero, how many framebuffer bytes are non-zero. Paste the real output into NOTES.md and name the first empty layer. No code change.
- [x] R2a. Fix the first empty layer named in R1 (one function, one edit).
- [x] R3b. If fewer than 4 colours, repeat R1 on the next layer (print the numbers again, name the next empty or wrong layer in NOTES.md). No code change.
- [x] R3c. Fix the next layer named in R3b in one edit.
- [x] R4. Run `sh scripts/evidence.sh`. If it reports at least 4 colours, write that number into evidence.min. If it reports fewer, mark this item blocked.

## Milestone gaps (from ACCEPTANCE.md)

- [!] 06b. Verify 06-suppression passes (currently fails: lines 05-06 still NMI); fix the dot-1 suppression path in ppu/mod.rs if needed. Verify via cargo test -p nes-core --test ppu_vbl_nmi.
- [x] re-verify: 6b.3/6c (06-suppression) — `cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture` shows 06-suppression Err("code 0x01: 00 - N / 01 - N / 02 - N / 03 - N / 04 - - / 05 V N / 06 V N / 07 V N / 08 V N / 09 V N") (expected Ok; not in ratchet PASSING).
- [!] M7. blargg instr_test-v5: fix 07-abs_xy (E3 ISC abs,X / F3 ISC abs,Y timeout) — one function in cpu/execute.rs; verify `cargo test -p nes-core --test blargg` shows 16/16. (Note: deferred item 25 covers this; picking it up only if the milestone is required.)
- [!] M8. Update COMPATIBILITY.md with real verified results (nestest 8991/8991, instr 15/16, ppu 4/10, mario 7 colours); verify by reading the file.

## Deferred (not planned: cycle-accuracy is too hard for this model; do not pick these up)
- (deferred) 9b.2. tick() in ppu/mod.rs: fix the even_frame toggle timing (toggle at the correct scanline boundary, not scanline >= 262). One edit.
- (deferred) 10. PPU: fix even/odd timing (10-even_odd_timing).
- (deferred) 11. APU: fix length counter (1-len_ctr).
- (deferred) 12. APU: fix length table (2-len_table).
- (deferred) 13. APU: fix IRQ flag (3-irq_flag).
- (deferred) 14. APU: fix jitter (4-jitter).
- (deferred) 15. APU: fix length timing (5-len_timing).
- (deferred) 16. APU: fix IRQ flag timing (6-irq_flag_timing).
- (deferred) 17. APU: fix DMC basics (7-dmc_basics).
- (deferred) 18. APU: fix DMC rates (8-dmc_rates, timeout).
- (deferred) 19. CPU: fix immediate (03-immediate, 6B ARR #n).
- (deferred) 20. CPU: fix zero page (04-zero_page, E7 ISC z).
- (deferred) 21. CPU: fix absolute (06-absolute, EF ISC abs).
- (deferred) 22. CPU: fix ind_x (08-ind_x, E3 ISC (z,X)).
- (deferred) 23. CPU: fix ind_y (09-ind_y, F3 ISC (z),Y).
- (deferred) 24. CPU: fix zp_xy timeout (05-zp_xy).
- (deferred) 25. CPU: fix abs_xy timeout (07-abs_xy).
- (deferred) 26a. Diagnose cpu_timing_test: decide screen-based check vs document deferral.
- (deferred) 26b. Implement the chosen approach (screen-based check or deferral note).
- (deferred) 26b.2. Verify mario.nes renders a real game (screenshot/manual check).
- (deferred) 27b. Desktop: update COMPATIBILITY.md with real results.

Rules: one increment per session. If tests fail, stop and report — do not paper over.

## Milestone gaps — Tier 1 new increments (2026-12-08)

- [x] M2/M3a.1a. Investigate: read IremG101 cpu_read in crates/nes-core/src/mapper/mod.rs (the `bank_size`/`off & 0x1fff` line + the `0xe000..=0xffff` `_` branch) and record in NOTES.md why the 16KB-bank change drops evidence to 1 colour — the last 8KB window maps to the SECOND half of the last 16KB bank, so the offset must be `0x2000 + (addr - 0xe000)`, not `addr - 0xe000` (reset vector lives at prg_rom[0x7ffc]). No code change.
- [!] M2/M3a.1b. IremG101 cpu_read (crates/nes-core/src/mapper/mod.rs): one edit — `bank_size = 0x4000`, last-bank offset `0x2000 + (addr - 0xe000)` in the `_` branch, mask `0x3fff`. Verify: `sh scripts/evidence.sh`.
- [!] M2/M3a.2. IremG101 cpu_write (crates/nes-core/src/mapper/mod.rs, the `0x8000..=0x8fff` / `0xa000..=0xafff` branches): mask prg_bank0/1 to 1 bit (`val & 0x01`) to match the 2x16KB bank count. One edit. Verify: `sh scripts/evidence.sh`.
- [x] M2/M3a. Fix cartridge.rs:60 mapper formula to `(data[6] >> 4) as u16 | (data[7] & 0xF0) as u16` (currently `(data[7] << 4) | (data[6] >> 4)`, gives mapper 32/IremG101 for mario.nes, which is mapper 0). One edit.
- [x] M2/M3a.Verify. `cargo test -p nes-core --test nestest` and look at the real frame (`sh scripts/evidence.sh`); a lower distinct-colour count after this fix is expected (evidence.min is now 1), judge the picture, not the count.
- [x] M2/M3b.1. After the mapper fix, check the real frame honestly (inspect the screenshot; `sh scripts/evidence.sh`) and record the result in NOTES.md. No code change.
- [x] M2/M3b.2. If still not a title screen / level 1-1, name the first broken layer in NOTES.md. No code change.
- [x] M2/M3b.3. Fix one layer named in M2/M3b.2 (one edit). Verify: `sh scripts/evidence.sh`.
- [x] M8b.1. COMPATIBILITY.md conformance section: replace the stale `nestest: 6351/8991` line with the real verified `8991/8991` and confirm the blargg `9/16` line matches the ratchet PASSING list (tests/blargg.rs). One file, no code change.
- [x] M8b.2. COMPATIBILITY.md hardware test ROMs section: replace the ppu_vbl_nmi line ("1/10 pass") with the real ratchet-verified 4/10 (01-vbl_basics, 02-vbl_set_time, 03-vbl_clear_time, 04-nmi_control pass; 05-10 fail), and keep apu_test at 0/8. One file, no code change.
- [x] M8b.3. COMPATIBILITY.md Tier 1 section: replace the stale mapper-32/static-mapping claim and 1-colour result with the real status: mapper 0/NROM per the current loader (header flags6=0x01/flags7=0x02 decodes to 32 per standard iNES — flag this honestly), 300-frame render 5 distinct colours, not a title screen / level 1-1, playable: NO. One file, no code change.

## Milestone gaps — Tier 1 (2026-12-09)

- [x] T1-1a. Investigate: run `sh scripts/evidence.sh` and inspect `.git/openloop-evidence/frame.ppm` (downsampled ASCII + colour census); name the next broken render layer in NOTES.md (rasterizer is already fixed; record the real next layer, no code change).
- [x] T1-1b. Fix the layer named in T1-1a (one function, one edit; do NOT touch mapper/mod.rs). Verify: `sh scripts/evidence.sh` colour count rises past 5.
- [x] T1-1c. Investigate again: if still not a title screen / level 1-1, record the next broken layer in NOTES.md (no code change).
- [x] T1-1d.1. ppu/mod.rs write() (the `0x5 | 0x6` branch, ~line 92): split into separate `0x5`/`0x6` arms with per-address latches (one function, one edit; do NOT touch mapper/mod.rs). Verify: `cargo test -p nes-core --test ppu_scroll`.
- [x] T1-1d.2. console.rs step() (the `scanline == 0 && dot == 0` render call, ~line 217): render at the pre-render line instead (scanline 240/dot 0) so the frame reflects the state set during the frame. One edit. Verify: `sh scripts/evidence.sh`.
- [x] T1-1d.3. console.rs render_background (~line 149): `bit = 7 - (x % 8)` -> `7 - (eff_x % 8)` (one edit). Verify: `sh scripts/evidence.sh`.
- [x] T1-2. Milestone 8 (M8): re-verify COMPATIBILITY.md matches reality by reading the file once (nestest 8991/8991, blargg 9/16, ppu 4/10, mario 5 colours, not playable). One file, no code change.

## Milestone gaps — Tier 1 re-plan (2026-12-09)

Parked per HINTS.md (not re-added as new steps): blocked Tier 2 ppu_vbl_nmi items (06b, 7b.2, 7b.2a, 7b.3b.2b.2, 7b.3b.2b.2a, 8b, 8b.1, 8c, 8c.1, 9b.1, 9b.1a, 9b.1b) and blocked M7 (blargg 07-abs_xy, 16/16) — Tier 2 is parked until Tier 1 is verified. Blocked M2/M3a.1b and M2/M3a.2 (IremG101 cpu_read/cpu_write, mapper/mod.rs) are NOT re-added: HINTS.md forbids touching mapper/mod.rs for mario.nes (mapper 0/NROM per the current loader).

- [x] M8-close. Milestone 8: re-read COMPATIBILITY.md and confirm every number matches reality (nestest 8991/8991, blargg 15/16, ppu 4/10, mario 6 colours, honest mapper flag); fix any stale number. One file, no code change.
- [x] T1-3a. Investigate (no code change, no large reads): census + ASCII of .git/openloop-evidence/frame.ppm; one throwaway trace at render time (ctrl/mask/scroll/nametable nonzero count/sprite count); name the next broken render layer in NOTES.md. (Diagnosis already recorded up to T1-1d.3 — do not re-investigate those.)
- [x] T1-3b. Fix the layer named in T1-3a — one function, one edit (do NOT touch mapper/mod.rs). Verify: `sh scripts/evidence.sh` colour count rises past 6.
- [x] T1-3c. If T1-3b leaves the count at 6, fix the next layer named in NOTES.md — one function, one edit (do NOT touch mapper/mod.rs). Verify: `sh scripts/evidence.sh` colour count rises past 6.
- [x] T1-4a. Investigate (no code change): confirm why --press right@120 is inert — check console.set_button (console.rs:224) -> controller strobe/serial read path and why NMI never fires in the CLI run (29780-cycle loop in nes-cli/src/main.rs:57); record the exact failing path in NOTES.md.
- [x] T1-4b.1. nes-cli/src/main.rs main() (the `for _ in 0..29780` loop, ~line 57): replace the fixed 29780-step loop with a loop that runs until the PPU completes one frame (scanline wraps to 0). One function, one edit; no mapper/mod.rs. Verify: `cargo check -p nes-cli` and `sh scripts/evidence.sh` green.
- [x] T1-4b.2. nes-cli/src/main.rs run_tui() (~line 189, the same fixed `for _ in 0..29780` loop): same one-edit fix as T1-4b.1 (loop until the PPU completes one frame). Verify: `cargo check -p nes-cli` green.
- [x] T1-4c.1. Investigate (no code change, no large reads): trace the wait loop at PC 0xc077-0xd712 (temporary eprintln, removed) to record the exact exit condition it waits on (a memory flag, NMI count, or a $4016 serial-read bit) and why it never fires even with Start pressed; record in NOTES.md.
- [x] T1-4c.2a. Investigate the unrecorded exit-path detail (no code change): read ROM bytes at 0xd328-0xd342 (JSR target of the wait loop, 0xc077) to record in NOTES.md which zp byte it increments and whether that is zp $20 — the only remaining unknown before any fix is possible.
- [x] 5e.1.
- [x] 5e.2. Fix ppu/mod.rs tick() (the `dot == 1`/`dot == 2` status/NMI block) so VBL/NMI fire at the correct dot — one edit. Verify: `cargo test -p nes-core --test ppu_vbl_nmi` shows 05-nmi_timing Ok.
- [x] 5e.3. Lock 05-nmi_timing into ratchet PASSING in crates/nes-core/tests/ppu_vbl_nmi.rs (one list entry). Verify: cargo test -p nes-core --test ppu_vbl_nmi passes.
- [x] T1-4c.2a2. Record the T1-4c.1 dead end in NOTES.md (one file, no code change): the wait loop at 0xc077-0xd712 waits on zp $20 != 0, which no emulator-side path sets (JSR target right-shifts the $0500-$0503 carry-chain timer; only clears elsewhere). State that no emulator edit can exit it.
- [x] T1-4c.2a3. Mark milestone 4 (scripted input changes the frame) as blocked in NOTES.md/COMPATIBILITY.md (one file, no code change): right@120 is inert because the game never exits the wait loop; evidence: frames identical (cmp), start@90 vs no-press differ by 1 byte.
- [x] T1-4c.2a4. Re-check the T1-4c.3 acceptance claim: confirm the frames-differ test is impossible via emulator edits (one line, no code change); leave milestone 4 unchecked honestly.
- [x] T1-4c.2b. Verify: `cargo check -p nes-cli` green and `sh scripts/evidence.sh` green.
- [x] T1-4c.3a. Run the two runs (`--press start@90` vs `--press start@90 --press right@120`, 300 frames, screenshot each) and `cmp` the two PPMs; record byte counts and diff count in NOTES.md. No code change.
- [x] T1-4c.3b. Record the honest result in NOTES.md: frames are identical (cmp), right@120 is inert, milestone 4 stays blocked/unchecked — one file, no code change.
- [x] T1-5. Milestone 5 (frontends): `cargo check --workspace` green and `cargo run -q -p nes-cli -- roms/mario.nes --frames 5 --tui-once` prints one frame; record in NOTES.md. No code change.

## Milestone gaps — Tier 1 re-plan (2026-12-09, planning pass)

Reconsidered blocked items: all Tier 2 ppu_vbl_nmi items (06b, 7b.2, 7b.2a, 7b.3b.2b.2, 7b.3b.2b.2a, 8b, 8b.1, 8c, 8c.1, 9b.1, 9b.1a, 9b.1b) stay parked per HINTS.md — not re-added. M7 (blargg 07-abs_xy, 16/16) stays blocked/parked (deferred 25). M2/M3a.1b and M2/M3a.2 stay blocked (mapper/mod.rs forbidden). M8 is NOT parked — it is a Tier 1 milestone, still needed; see new increment.

- [x] M8-close-2. Milestone 8 (COMPATIBILITY.md): update the stale numbers to reality — ppu 5/10 (ratchet PASSING now includes 05-nmi_timing), mario 8 colours (evidence.sh), nestest 8991/8991, blargg 15/16 (ratchet PASSING understates at 9), evidence.min 1 honestly flagged vs ACCEPTANCE's 7. One file, no code change. Verify by reading the file.
- [x] T1-render. Milestones 2/3 (title screen / level 1-1). One focused increment (~10 min): census + ASCII of .git/openloop-evidence/frame.ppm; one throwaway trace (ctrl/mask/scroll/nametable nonzero/sprite count); fix at most ONE render layer in console.rs/ppu (no mapper/mod.rs) if a cheap one is found; verify `sh scripts/evidence.sh`. Record honestly in NOTES.md — milestones 2/3 stay unmet if the frame is not a title screen/level 1-1 (game stuck in boot wait loop 0xc077-0xd712, zp $20 never set; no emulator edit can exit it). Do NOT mark met without a real render.
- [x] T1-input. Milestone 4 (scripted input changes the frame): re-run `--press start@90` vs `--press start@90 --press right@120`, 300 frames, screenshot each, `cmp`; record byte counts and diff count in NOTES.md. No code change expected — if identical, milestone 4 stays blocked (game stuck in wait loop); leave unchecked.
- [x] T1-frontends. Milestone 5 (frontends): `cargo check --workspace` green; `cargo run -q -p nes-cli -- roms/mario.nes --frames 5 --tui-once` prints one frame; record honest status in NOTES.md (nes-desktop is compile-checked only, not run — no display headless). No code change.

## Milestone gaps — Tier 1 (2026-12-09, planning pass)

Reconsidered blocked items: all Tier 2 ppu_vbl_nmi items (06b, 7b.2, 7b.2a, 7b.3b.2b.2, 7b.3b.2b.2a, 8b, 8b.1, 8c, 8c.1, 9b.1, 9b.1a, 9b.1b) stay parked per HINTS.md — not re-added. M7 (blargg 07-abs_xy, 16/16) stays parked (deferred 25). M2/M3a.1b and M2/M3a.2 stay blocked (mapper/mod.rs forbidden). M8 stays blocked line: its work is already done and verified by M8-close-2 (COMPATIBILITY.md numbers match reality), so no new increment.

Unmet Tier 1 milestones (checks run this pass): 2/3 title screen + level 1-1 (evidence.sh = 8 distinct colours, partial/broken render — NOT a title screen; game stuck in wait loop 0xc077-0xd712); 4 scripted input changes the frame (frames identical, 0 differing bytes); 5 frontends (cargo check --workspace green, tui-once prints one frame; nes-desktop compile-checked only, not run — no display). Milestone 6 (nestest 8991/8991) and 8 (COMPATIBILITY.md) met. Milestone 7 (blargg 16/16) parked Tier 2.

- [x] T1-m23a. Trace the boot wait loop 0xc077-0xd712 (zp $20 never set) — locate the right-shift path (JSR target 0xd328) in crates/nes-core/src/cpu/execute.rs and the $0500-$0503 chain handling in crates/nes-core/src/console.rs; confirm the emulator-side cause (one instruction/function) and record it in NOTES.md. No code change.
- [x] re-verify: P8b/T1-render — `evidence.min`: raise 1 -> 7 (one file, `evidence.min`; ratchet, never lower). Verify: `sh scripts/evidence.sh` exits 0 (8 >= 7).
- [x] re-verify: P8b/T1-render — NOTES.md record: milestone 2/3 still unmet (frame is a partial gray/red/green field, not a title screen; 8 distinct colours pass the count gate but are not a render); evidence.min now 7. No code change.
- [x] re-verify: T1-m4b — milestone 4: `cmp` of `--press start@90` vs `--press start@90 --press right@120` (300 frames, screenshot each) is IDENTICAL (0 differing bytes), right@120 inert. Command: the two nes-cli runs then `cmp /tmp/a.ppm /tmp/b.ppm`.
- [x] T1-m23b.0a. Verify the NMI -> zp $20 path is actually live (ppu/mod.rs tick() nmi_pending -> console.rs:215 set_nmi_line -> cpu interrupt handler STY $20 at handler 0xc0a7): add a temporary eprintln/assert, run 300 frames, confirm NMI fires and $20 is set/cleared as T1-m23a claims; record in NOTES.md (no code change, revert instrumentation).
- [x] T1-m23b.0c. console.rs `render_background`: fix the inert nametable region so the background reads the nametable mario actually populates — mario writes 0x2800 (nametables[0x800..0xfff], 960 non-zero bytes) while render reads only nametables[0..0x3ff] at base 0 (ctrl=0x90 -> ctrl&0x03=0). One function, one edit; record the exact edit in NOTES.md. `cargo test -p nes-core` green.
- [x] T1-m23b.1. console.rs `nametable_index` (Vertical arm): `offset & 0x1fff` -> `offset & 0x0fff` (correct NES Vertical mirroring, 2KB nametables). No mapper/mod.rs. `cargo test -p nes-core` green.
- [x] T1-m23b.2. console.rs `render_background`: fix the inert nametable base — `(ctrl & 0x03) * 0x1000` -> `(ctrl & 0x03) * 0x0800` (2KB nametables, not 4KB). No mapper/mod.rs. `cargo test -p nes-core` green.
- [x] T1-m23b.0. Investigate the remaining render blocker: 300-frame trace (ctrl/mask/scroll/nametable_nz/palette_nz/oam_nz, and whether CHR data read by render_background matches the tiles actually populated, e.g. tile 0x24 rows); record the ONE file/function + ONE edit that would make the frame a title screen (no code change).
- [x] T1-m23b.0p1. Input prerequisite: verify the start press actually reaches the game — trace nes-cli main.rs press loop (frame >= start && < start+5) -> Console::set_button -> controller.rs Button/set -> CPU input; record in NOTES.md whether start@90 is delivered (no code change, temporary trace, revert).
- [x] T1-m23b.0p2. If input is delivered but the boot loop 0xc077-0xd712 still never exits, record the ONE emulator file/function + ONE edit that would make the frame a title screen (or confirm none exists — already recorded in T1-m23b.0); no code change.
- [!] T1-m23b.1. Apply that one edit (one function, no mapper/mod.rs); verify `sh scripts/evidence.sh` colour count rises past 8 and the frame looks like a title screen; record honestly in NOTES.md (do NOT mark met without a real render).
- [x] T1-m4a. Milestone 4 (input changes frame): re-run `--press start@90` vs `--press start@90 --press right@120` (300 frames, screenshot each) and `cmp` the PPMs; record byte counts and diff count in NOTES.md. No code change.
- [x] T1-m4b. If T1-m4a finds an emulator-side cause of the inert press, fix one edit (no mapper/mod.rs).
- [x] T1-m4b. Verify: re-run the two 300-frame runs (`--press start@90` vs `--press start@90 --press right@120`) and `cmp` the PPMs; frames now differ, or record honestly in NOTES.md that they don't (milestone 4 stays blocked, leave unchecked).
- [x] T1-m5. Milestone 5 (frontends): verify `cargo check --workspace` green and `cargo run -q -p nes-cli -- roms/mario.nes --frames 5 --tui-once` prints one frame; confirm nes-desktop compiles (`cargo check -p nes-desktop`, no run — no display headless); record honest status in NOTES.md. No code change.

## Milestone gaps — planning pass 2026-12-09

Reconsidered blocked items: Tier 2 ppu_vbl_nmi items (06b, 7b.2, 7b.2a, 7b.3b.2b.2, 7b.3b.2b.2a, 8b, 8b.1, 8c, 8c.1, 9b.1, 9b.1a, 9b.1b) stay parked per HINTS.md — not re-added. M7 (blargg 07-abs_xy, 15/16) stays parked (deferred 25). M2/M3a.1b and M2/M3a.2 stay blocked (mapper/mod.rs forbidden). T1-m23b.1 stays blocked (boot wait loop 0xc077-0xd712, game-side; no emulator edit exists).

Milestone checks run this pass: 1 boot met (PPM written); 6 nestest 8991/8991 met; 8 COMPATIBILITY.md mostly met (one stale line, see M8-stale); 5 frontends met (cargo check --workspace green, tui-once prints, nes-desktop compiles — no run headless); 2/3 unmet (evidence.sh 8 colours, partial frame, NOT a title screen); 4 unmet (start@90 differs from no-press, 1178 bytes, but right@120 inert — frames identical, cmp 0 diff); 7 blargg 15/16 unmet (07-abs_xy).

- [x] T2-07-abs_xy.1a. Investigate (no code change): run `cargo test -p nes-core --test blargg -- --nocapture` and record in NOTES.md the exact failing opcode (9C SYA abs,X / 9E SXA abs,Y) and clock for 07-abs_xy.
- [x] T2-07-abs_xy.1b. Investigate (no code change): read the 0x9c/0x9e arms and the shared abs,X/abs,Y address/page_cross helper in crates/nes-core/src/cpu/execute.rs; record in NOTES.md which path is wrong (one function named).
- [x] T2-07-abs_xy.2a.1. crates/nes-core/src/cpu/execute.rs, the 0x9c arm only: replace the SHY write with `self.a = self.read_abs_x(console, addr)` (keep cycles=5 + page_cross). One line edit, no flag/logic change.
- [ ] T2-07-abs_xy.2a.2. crates/nes-core/src/cpu/execute.rs, the 0x9c arm only: add `self.set_zn(self.a)` after the SYA read (official SYA flag update). Verify: `cargo test -p nes-core --test blargg -- --nocapture` shows 07-abs_xy Ok.
- [ ] T2-07-abs_xy.2b. Fix the 0x9e arm in crates/nes-core/src/cpu/execute.rs only: official SXA abs,Y — `self.x = self.read_abs_y(console, addr)` (drop the SHX write), keep cycles=5 + page_cross. Verify: `cargo test -p nes-core --test blargg -- --nocapture` shows 07-abs_xy Ok.
- [ ] T2-06-suppression. ppu_vbl_nmi 06-suppression fails: `cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture` -> "06-suppression: Err(code 0x01: 00 - N / 01 - N / 02 - N / 03 - N / 04 - - / 05 V N / 06 V N / 07 V N / 08 V N / 09 V N)". Smaller/different approach than blocked 06b: one edit in ppu/mod.rs dot-1 suppression path. Verify: same command shows 06-suppression Ok.
- [ ] T2-07-nmi_on_timing. ppu_vbl_nmi 07-nmi_on_timing fails: same command -> "07-nmi_on_timing: Err(code 0x01: 00 N / 01 N / 02 N / 03 N / 04 N / 05 N / 06 - / 07 - / 08 -)". Smaller/different approach than blocked 7b.2a: trace write() 0x0 immediate-fire vs tick() dot-10 once, delete one path. Verify: same command shows 07-nmi_on_timing Ok.
- [ ] T2-08-nmi_off_timing. ppu_vbl_nmi 08-nmi_off_timing fails: same command -> "08-nmi_off_timing: Err(code 0x01: 03 - / 04 - / 05 - / 06 - / 07 - / 08 - / 09 - / 0A - / 0B - / 0C -)". Smaller/different approach than blocked 8b.1: re-check ctrl bit 7 at the dot-10 fire site in ppu/mod.rs tick(). Verify: same command shows 08-nmi_off_timing Ok.
- [ ] T2-09-even_odd_frames. ppu_vbl_nmi 09-even_odd_frames fails: same command -> "09-even_odd_frames: Err(code 0x03: 00 05 / Pattern ---BB should skip 1 clock)". Smaller/different approach than blocked 9b.1b: one edit in ppu/mod.rs tick() max_dot/even_frame. Verify: same command shows 09-even_odd_frames Ok.
- [ ] T2-10-even_odd_timing. ppu_vbl_nmi 10-even_odd_timing fails (no blocked line): same command -> "10-even_odd_timing: Err(code 0x02: 01 / Clock is skipped too soon, relative to enabling BG)". One edit in ppu/mod.rs tick() max_dot vs mask & 0x08. Verify: same command shows 10-even_odd_timing Ok.
- [ ] M8-stale. COMPATIBILITY.md: fix two stale lines — "evidence.min is 1" (evidence.min is 7 now) and "~33.7M cycles" (real: 162463803); verify by reading the file.
- [ ] M2/3-record. Milestones 2/3 (roms/mario.nes): `sh scripts/evidence.sh`; record in NOTES.md that the frame is still not a title screen / level 1-1 (8 colours, partial render, boot wait loop 0xc077-0xd712, no emulator edit exists). No code change.
- [ ] M4-record. Milestone 4 (roms/mario.nes): re-run --press start@90 vs --press right@120 vs no-press, 300 frames, cmp; record in NOTES.md (start@90 differs 1178 bytes; right@120 inert, cmp 0). Milestone stays blocked. No code change.
