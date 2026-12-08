# CaveNES playbook

## Where things live
- Emulator: crates/nes-core/src/ (ppu/mod.rs, cpu/, apu/, mapper/mod.rs, console.rs, palette.rs, controller.rs, cartridge.rs). CLI: crates/nes-cli/src/main.rs. Desktop: crates/nes-desktop.
- PPU timing (ppu/mod.rs tick): VBL flag at scanline 241 dot 1; nmi_pending at dot 2 (ctrl bit7 && !vbl_suppressed); status cleared at 261 dot 2; sprite-0 hit bit (0x40) cleared at 240 dot 0. read() at dot 1 suppresses (clears flag, sets vbl_suppressed). write() 0x0 immediate-fires NMI when ctrl bit7 enabled + VBL flag set (ppu/mod.rs:81-83).
- Scroll: Ppu.scroll u16 set in $2005/$2006 write branch (write_toggle alternates high/low byte); addr stays for $2007. render_background (console.rs:126) uses ppu.scroll + nametable_base=(ctrl&0x03)*0x1000, wraps eff_x/eff_y, nametable_index mirroring.
- OAM: $4014 DMA in console.rs (copies 256 bytes, resets oam_addr); $2004 always writes at oam_addr and wraps. render_sprites (console.rs:151): mask bit 1, size ctrl bit 2 (0x04), priority ctrl bit 5 (0x20).
- Harness: crates/nes-core/tests/ppu_vbl_nmi.rs + blargg.rs — load ROM, step, check $6001-$6003 == DE B0 61 every 29780 steps, $6000 status (0=pass, 0x80/0x81=running, else fail). Ratchet: PASSING const in each test file; add a test only after it passes.
- Test ROMs: test-roms/ppu_vbl_nmi/, test-roms/instr_test-v5/, test-roms/nestest.nes.

## Commands
- ./verify.sh (cargo check + test + evidence gate) / ./scripts/check.sh (failures only) / cargo test --workspace
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]
- scripts/mario.sh (300 frames + screenshot; mario.nes loads — mapper 32 IremG101, static PRG/CHR, no bank switching)
- cargo clippy --workspace: NOT clean (bad_bit_mask + ~41 warnings) — informational only, never gate on it.

## Conventions
- Keep changes small and reviewable; commit verified increments.
- Lock passing tests into the ratchet PASSING list in the test file, not in NOTES.md.
- NOTES.md = per-increment history; LESSONS.md = this playbook. Don't duplicate history here.

## Dead ends / mistakes
- openloop increments too big → session timeouts, "thrashing: same shell call 4 times", output-limit truncation. Keep increments to one function/edit; investigate first, then fix.
- Harness tasks must not fix the emulator (RUNNOTES.md); fix CPU/PPU in separate tasks.
- 05-nmi_timing: NMI fires ~1-2 instr early (dot-1 vs dot-2 clock accuracy); still failing.
- 06-suppression: read at dot 1 suppresses flag; lines 05-06 still fail (flag read back set but NMI fires).
- 07-nmi_on_timing: early NMI is write() 0x0 immediate-fire (ppu/mod.rs:81-83), NOT tick dot-2 — line 05 enable fires at scanline 261 dot 0/1 while VBL flag still set.
- 08-nmi_off_timing: NMI fires via tick() dot-2 path (ppu/mod.rs:115) before the disable write at dot 2/3.
- 09-even_odd_frames / 10-even_odd_timing: still failing (clock skip too early); not yet investigated.
- blargg instr_test: 9/16 pass (01-basics, 02-implied, 10-branches, 11-stack, 12-jmp_jsr, 13-rts, 14-rti, 15-brk, 16-special); nestest passes 8991/8991.
- mario.nes renders blank (1 distinct colour) — mapper 32 static mapping is the known blocker; Tier 1 not met.
- cartridge.rs:60 mapper number is WRONG: (data[6] >> 4) | (data[7] & 0xF0) gives 0 for flags6=0x01/flags7=0x02; correct iNES formula is (data[7] << 4) | (data[6] >> 4) = 32. mario.nes currently loads as mapper 0 (Nrom), not 32 — fix before mapper-32 work.
