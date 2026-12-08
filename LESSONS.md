# CaveNes playbook

## Where things live
- Emulator: crates/nes-core/src/ (ppu/mod.rs, cpu/, apu/, mapper/, console.rs). CLI: crates/nes-cli/src/main.rs. Desktop: crates/nes-desktop.
- PPU timing: crates/nes-core/src/ppu/mod.rs — VBL flag set at scanline 241 dot 1 (tick), nmi_pending at dot 2 (tick), $2002 read at dot 1 suppresses (read), write() 0x0 immediate-fires NMI when ctrl bit7 enabled + VBL flag set (lines 72-78).
- Test harness: crates/nes-core/tests/ppu_vbl_nmi.rs and blargg.rs — load ROM, step, check $6001-$6003 == DE B0 61 every 29780 steps, $6000 status (0=pass, 0x80/0x81=running, else fail). Ratchet: PASSING const in each test file; add a test only after it passes.
- Test ROMs: test-roms/ppu_vbl_nmi/, test-roms/instr_test-v5/, test-roms/nestest.nes.
- verify.sh = cargo check + cargo test; scripts/check.sh = cargo test, prints failures only.

## Commands
- cargo check --workspace / cargo test --workspace / ./scripts/check.sh / ./verify.sh
- cargo run -p nes-cli -- <rom>
- cargo clippy --workspace: NOT clean (2 bad_bit_mask errors in console.rs:52,79 + ~41 warnings) — informational only, never gate on it.

## Conventions
- Keep changes small and reviewable; commit verified increments.
- Lock passing tests into the ratchet PASSING list in the test file, not in NOTES.md.
- NOTES.md = per-increment history; LESSONS.md = this playbook. Don't duplicate history here.

## Dead ends / mistakes
- openloop increments too big → session timeouts, "thrashing: same shell call 4 times", output-limit truncation. Keep increments to one function/edit; investigate first, then fix.
- Harness tasks must not fix the emulator (RUNNOTES.md); fix CPU/PPU in separate tasks.
- 05-nmi_timing: NMI fires ~1-2 instr early (dot-1 vs dot-2 clock accuracy); still failing.
- 06-suppression: read at dot 1 suppresses flag; lines 05-06 still fail (flag read back set but NMI fires).
- 07-nmi_on_timing: early NMI is write() 0x0 immediate-fire (ppu/mod.rs:72-78), NOT tick dot-2 — line 05 enable fires at scanline 261 dot 0/1 while VBL flag still set.
- 08-nmi_off_timing: NMI fires via tick() dot-2 path (ppu/mod.rs:107-111) before the disable write at dot 2/3.
- 09/10-even_odd: not yet investigated.
- blargg instr_test: 9/16 pass (01-basics, 02-implied, 10-branches, 11-stack, 12-jmp_jsr, 13-rts, 14-rti, 15-brk, 16-special); nestest passes 8991/8991.
