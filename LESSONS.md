# CaveNES playbook

## Where things live
- crates/nes-core/src: console.rs ($2007 writes: palette addr>=0x3F00 else nametable; render_background/render_sprites; $4014 OAM DMA; controller), ppu/mod.rs (tick/write/read, scroll, write_toggle, OAM, VBL/NMI), cpu/, apu/, mapper/mod.rs (0/1/2/3/4/7/32; IremG101=32), cartridge.rs:60 (mapper formula), palette.rs.
- nes-cli (crates/nes-cli/src/main.rs): --frames, --screenshot, --press btn@frame (held 5 frames), --tui/--tui-once, --wav. nes-desktop: SDL2.
- Tests: crates/nes-core/tests (nestest, blargg, cpu_ops, mapper_irq, ppu_vbl_nmi, ppu_scroll). blargg/ppu_vbl_nmi harness: ROM → step → $6001..$6003 == DE B0 61, $6000 (0=pass, 0x80/0x81=running, else fail); PASSING const per file, add only after it passes.
- PPU timing (tick): VBL flag 0x80 at 241 dot 1; nmi_pending at 241 dot 2 (ctrl bit7 && !vbl_suppressed); status cleared 261 dot 2; sprite-0 hit 0x40 cleared 240 dot 0; $2002 read at 241 dot 1 clears flag + sets vbl_suppressed; write() 0x0 fires NMI immediately on bit7-enable with flag set (transition only).
- $2005/$2006: write_toggle alternates high/low; scroll in Ppu.scroll (addr stays for $2007). render_background: scroll + (ctrl&0x03)*0x1000 base, wraps eff_x/eff_y, nametable_index mirroring. render_background/render_sprites: bit = 7 - (x % 8) (% 4 was the bug). $2007 never goes through mapper.ppu_write; $4014 copies 256 bytes + resets oam_addr; $2004 wraps at oam_addr.

## Commands
- ./verify.sh (check+test+evidence gate); ./scripts/check.sh (failures only); cargo test --workspace
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]
- sh scripts/evidence.sh (300-frame mario.nes, evidence.min ratchet — never lower); scripts/mario.sh

## Conventions
- One function/edit per increment; investigate then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- cargo clippy NOT clean (bad_bit_mask + warnings) — informational only, never gate.
- openloop increments too big → timeouts/"thrashing"/output-limit truncation; keep to one function/edit, investigate first.

## Known gaps / dead ends
- blargg instr_test 9/16 (01,02,10-16); failing 03-immediate, 04-zero_page, 06-absolute, 08-ind_x, 09-ind_y; 05/07 timeout. nestest 8991/8991.
- ppu_vbl_nmi 4/10 (01-04); failing 05-nmi_timing (NMI ~1-2 instr early, firing dot 1 vs expected dot 2), 06-suppression (dot-1 read clears flag but NMI still fires lines 05-06), 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire at 261 dot 0/1 while flag set), 08-nmi_off_timing (tick dot-2 fires before disable write at dot 2/3), 09/10-even_odd (max_dot/even_frame toggle at >=262 suspect).
- mario.nes (2x16KB PRG, 1x8KB CHR): tree decodes it as mapper 0 (cartridge.rs:60 = (flags6>>4)|(flags7&0xF0)) → 5 distinct colours, gate evidence.min=1, NOT a title screen. Standard iNES formula (flags7<<4)|(flags6>>4) = 32/IremG101 (7 colours pre-fix); IremG101 cpu_read (mapper/mod.rs, bank_size 0x2000, off & 0x1fff) reads the reset vector out-of-bounds → CPU starts at PC=0. Correct fix: bank_size 0x4000, last-bank offset 0x2000+(addr-0xe000), mask 0x3fff. Mapper formula choice unresolved (mapper-0 passes gate but is wrong per QA note).
