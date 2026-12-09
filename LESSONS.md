# CaveNES playbook

## Where things live
- crates/nes-core/src: ppu/mod.rs (tick/write/read, scroll, write_toggle, OAM), cpu/, apu/, mapper/mod.rs (0/1/2/3/4/7/32; IremG101=32), console.rs (Console::read/write, render_background, render_sprites, $4014 DMA), cartridge.rs (mapper formula line 60), controller.rs, palette.rs.
- CLI: crates/nes-cli/src/main.rs (--frames, --screenshot, --press btn@frame, --tui/--tui-once, --wav). Desktop: crates/nes-desktop (SDL2, stub).
- PPU timing (ppu/mod.rs tick): VBL flag 0x80 at scanline 241 dot 1; nmi_pending at dot 2 (ctrl bit7 && !vbl_suppressed); status cleared at 261 dot 2; sprite-0 hit 0x40 cleared at 240 dot 0; $2002 read at dot 1 clears flag + sets vbl_suppressed. write() 0x0 immediate-fires NMI when ctrl bit7 enabled && VBL flag set.
- $2005/$2006: write_toggle alternates high/low byte; scroll in Ppu.scroll (addr stays for $2007). render_background uses scroll + (ctrl&0x03)*0x1000 nametable base, wraps eff_x/eff_y, nametable_index mirroring.
- $2007 writes: console.rs write() only — palette (addr>=0x3F00) or nametable (0x2000+addr), never mapper.ppu_write. $4014 DMA copies 256 bytes, resets oam_addr; $2004 writes at oam_addr and wraps.
- Tests: crates/nes-core/tests (nestest.rs, blargg.rs, cpu_ops.rs, mapper_irq.rs, ppu_vbl_nmi.rs, ppu_scroll.rs). blargg/ppu_vbl_nmi harness: ROM, step, check $6001-$6003 == DE B0 61, $6000 status (0=pass, 0x80/0x81=running, else fail). PASSING const per file; add only after it passes.

## Commands
- ./verify.sh (check+test+evidence gate); ./scripts/check.sh (failures only); cargo test --workspace
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]
- sh scripts/evidence.sh (real 300-frame mario.nes frame; evidence.min gate, never lower); scripts/mario.sh

## Conventions
- One function/edit per increment; investigate then fix; commit verified increments.
- NOTES.md = per-increment history (don't duplicate it here); LESSONS.md = this playbook.
- cargo clippy --workspace NOT clean (bad_bit_mask + ~41 warnings) — informational only, never gate on it.

## Known gaps / dead ends
- blargg instr_test 9/16 pass (01,02,10-16); failing: 03-immediate, 04-zero_page, 06-absolute, 08-ind_x, 09-ind_y; 05/07 timeout. nestest 8991/8991.
- ppu_vbl_nmi 4/10 pass (01-04); failing: 05-nmi_timing (~1-2 instr early), 06-suppression, 07/08-nmi_timing, 09/10-even_odd (clock accuracy). 07/08 early NMI comes from write() 0x0 immediate-fire, not tick dot-2 (line 05 enable fires scanline 261 dot 0/1 while flag still set); 08: tick dot-2 fires before the disable write at dot 2/3.
- mario.nes (roms/mario.nes, 2x16KB PRG, 1x8KB CHR): mapper number unsettled — cartridge.rs:60 currently `(data[6]>>4)|(data[7]&0xF0)` (mapper 0), but NOTES.md QA flags the standard iNES formula `(data[7]<<4)|(data[6]>>4)` (mapper 32/IremG101) as correct and this fix as wrong; evidence 5 colours, gate 1, frame not a title screen. IremG101 static mapping also has a bank-size mismatch (8KB banks vs 2x16KB) — don't switch bank_size without fixing the last-bank offset (0x2000+(addr-0xe000)), or the reset vector reads 0 and the CPU starts at PC=0.
- openloop increments too big -> timeouts/"thrashing"/output-limit truncation; keep to one function/edit, investigate first.
