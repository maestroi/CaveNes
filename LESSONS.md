# CaveNES playbook

## Where things live
- crates/nes-core/src: ppu/mod.rs (tick/write/read, scroll, write_toggle, OAM), console.rs ($2007 writes, render_background/sprites, $4014 DMA, controller), cpu/, apu/, mapper/mod.rs (0/1/2/3/4/7/32; IremG101=32), cartridge.rs (mapper formula, line 60), palette.rs.
- CLI: crates/nes-cli/src/main.rs (--frames, --screenshot, --press btn@frame, --tui/--tui-once, --wav). Desktop: crates/nes-desktop (SDL2).
- PPU timing: VBL flag 0x80 at 241 dot 1; nmi_pending at 241 dot 2 (ctrl bit7 && !vbl_suppressed); status cleared at 261 dot 2; sprite-0 hit 0x40 cleared at 240 dot 0; $2002 read at dot 1 clears flag + sets vbl_suppressed; write() 0x0 fires NMI immediately on 0x80-enable when VBL flag set (transition only).
- $2005/$2006: write_toggle alternates high/low; scroll in Ppu.scroll (addr stays for $2007). render_background: scroll + (ctrl&0x03)*0x1000 base, wraps eff_x/eff_y, nametable_index mirroring.
- $2007 writes: console.rs only — palette (addr>=0x3F00) or nametable (0x2000+addr); never mapper.ppu_write. $4014 copies 256 bytes, resets oam_addr; $2004 wraps at oam_addr.
- Tests: crates/nes-core/tests (nestest, blargg, cpu_ops, mapper_irq, ppu_vbl_nmi, ppu_scroll). blargg/ppu_vbl_nmi harness: ROM, step, check $6001-$6003 == DE B0 61, $6000 status (0=pass, 0x80/0x81=running, else fail). PASSING const per file; add only after it passes.
- render_background/render_sprites: bit = 7 - (pixel_idx % 8) (% 4 was the bug, fixed).

## Commands
- ./verify.sh (check+test+evidence gate); ./scripts/check.sh (failures only); cargo test --workspace
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]
- sh scripts/evidence.sh (300-frame mario.nes frame; evidence.min ratchet, never lower); scripts/mario.sh

## Conventions
- One function/edit per increment; investigate then fix; commit verified increments. NOTES.md = per-increment history; LESSONS.md = this playbook.
- cargo clippy NOT clean (bad_bit_mask + ~41 warnings) — informational only, never gate.
- openloop increments too big -> timeouts/"thrashing"/output-limit truncation; keep to one function/edit, investigate first.

## Known gaps / dead ends
- blargg instr_test 9/16 (01,02,10-16); failing 03-immediate, 04-zero_page, 06-absolute, 08-ind_x, 09-ind_y; 05/07 timeout. nestest 8991/8991.
- ppu_vbl_nmi 4/10 (01-04); failing 05-nmi_timing, 06-suppression, 07/08-nmi_timing, 09/10-even_odd. 05: NMI ~1-2 instr early (tick fires at dot 2 vs expected dot 3-ish; clock accuracy unfixed). 06: dot-1 $2002 read sets vbl_suppressed but NMI still fires lines 05-06. 07: early NMI from write() 0x0 immediate-fire (enable at 261 dot 0/1 while flag set), not tick dot-2. 08: tick dot-2 fires before the disable write at dot 2/3. 09/10: even/odd frame max_dot/even_frame toggle suspect.
- mario.nes (2x16KB PRG, 1x8KB CHR): cartridge.rs:60 is `(data[6]>>4)|(data[7]&0xF0)` -> mapper 0 (evidence 5 colours, gate 1, NOT a title screen). Standard iNES formula `(data[7]<<4)|(data[6]>>4)` gives mapper 32/IremG101 (7 colours pre-fix); IremG101 cpu_read uses 8KB banks (bank_size 0x2000, off & 0x1fff) so the reset vector reads out-of-bounds -> CPU starts at PC=0. Correct fix: bank_size 0x4000, last-bank offset 0x2000 + (addr-0xe000), mask 0x3fff. Evidence.min currently 1.
