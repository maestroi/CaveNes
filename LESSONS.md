# CaveNES playbook

## Where things live
- crates/nes-core/src/: ppu/mod.rs (tick/write/read, scroll, OAM), cpu/, apu/, mapper/mod.rs (0/1/2/3/4/7/32; IremG101=32), console.rs (Console::read/write, render_background ~131, render_sprites ~156, $4014 DMA), cartridge.rs (mapper formula line 60: (data[7]<<4)|(data[6]>>4)), controller.rs, palette.rs.
- CLI: crates/nes-cli/src/main.rs (--screenshot, --press, --tui/--tui-once, --wav). Desktop: crates/nes-desktop.
- PPU timing (ppu/mod.rs tick): VBL flag 0x80 at scanline 241 dot 1; nmi_pending at dot 2 (ctrl bit7 && !vbl_suppressed); status cleared at 261 dot 2; sprite-0 hit 0x40 cleared at 240 dot 0; $2002 read at dot 1 suppresses (clears flag, sets vbl_suppressed). write() 0x0 immediate-fires NMI when ctrl bit7 enabled && VBL flag set.
- $2005/$2006: write toggle alternates high/low byte; scroll stored in Ppu.scroll (addr stays for $2007). render_background uses scroll + (ctrl&0x03)*0x1000 nametable base, wraps eff_x/eff_y, nametable_index mirroring.
- $2007 writes go to console.rs write(): palette (addr>=0x3F00) or nametable (0x2000+addr) — never mapper.ppu_write. $4014 DMA copies 256 bytes, resets oam_addr; $2004 always writes at oam_addr, wraps.
- Harness: tests/blargg.rs + tests/ppu_vbl_nmi.rs — ROM, step, check $6001-$6003 == DE B0 61 every 29780 steps, $6000 status (0=pass, 0x80/0x81=running, else fail). PASSING const per file; add only after it passes. ROMs: test-roms/instr_test-v5/, test-roms/ppu_vbl_nmi/.

## Commands
- ./verify.sh (check+test+evidence gate) / ./scripts/check.sh (failures only) / cargo test --workspace
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]
- sh scripts/evidence.sh (real 300-frame mario.nes frame; evidence.min ratchet, never lower) / scripts/mario.sh

## Conventions
- One function/edit per increment; investigate then fix; commit verified increments.
- NOTES.md = per-increment history (don't duplicate); LESSONS.md = this playbook.
- cargo clippy --workspace NOT clean (bad_bit_mask + ~41 warnings) — informational only, never gate on it.

## Known gaps / dead ends
- blargg instr_test 9/16 pass (01,02,10-16); failing: 03-immediate, 04-zero_page, 06-absolute, 08-ind_x, 09-ind_y; 05/07-xy timeout. nestest 8991/8991.
- ppu_vbl_nmi 4/10 pass (01-04). Still failing: 05-nmi_timing (~1-2 instr early), 06-suppression, 07/08-nmi_timing, 09/10-even_odd (clock accuracy). 07/08: early NMI is write() 0x0 immediate-fire, not tick dot-2 (line 05 enable fires scanline 261 dot 0/1 while flag still set); 08: tick dot-2 fires before disable write at dot 2/3.
- mario.nes loads as mapper 32 (IremG101, static PRG/CHR, no bank switching). Evidence 7 distinct colours (gate >=7) but frame is near-black: IremG101 cpu_read still uses 8KB PRG banks (bank_size 0x2000, mapper/mod.rs:643) vs mario's 2x16KB — reset-vector read returns 0 (known blocker, not fixed).
- openloop increments too big -> timeouts/"thrashing"/output-limit truncation; keep to one function/edit, investigate first.
