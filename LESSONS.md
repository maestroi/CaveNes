# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: $2007 writes (palette addr>=0x3F00 else nametable — never mapper.ppu_write), render_background (console.rs:149, bit = 7 - (x % 8), uses eff_x lookup), render_sprites, $4014 OAM DMA (copies 256 bytes, resets oam_addr), controller.
- crates/nes-core/src/ppu/mod.rs: tick() (VBL flag 0x80 at 241 dot 1; nmi_pending at 241 dot 2 if ctrl bit7 && !vbl_suppressed; status cleared 261 dot 2; sprite-0 hit 0x40 cleared 240 dot 0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles at scanline>=262), write() ($2000 immediate-fire: bit7 enable + status VBL set -> nmi_pending; $2005/$2006 share write_toggle; $2004 wraps), read() ($2002 read at 241 dot 1 clears flag + sets vbl_suppressed), scroll in Ppu.scroll (separate from addr, used for $2007).
- crates/nes-core/src/mapper/mod.rs: 0/1/2/3/4/7/32 (IremG101=32; 1KB CHR banks: ppu_read addr>>10, bank*0x400+(addr&0x3ff); cpu_write 0xB000-0xBFFF same 1KB indexing; cpu_read PRG bank_size 0x2000, off & 0x1fff — 8KB banks, wrong for mario's 16KB banks). cartridge.rs:60 mapper formula = (flags6>>4)|(flags7&0xF0) (standard iNES = (flags7<<4)|(flags6>>4)).
- crates/nes-cli/src/main.rs: --frames, --screenshot, --press btn@frame (held 5 frames), --tui/--tui-once, --wav. nes-desktop: SDL2, keyboard wired via console.set_button.
- Tests: crates/nes-core/tests (nestest, blargg, cpu_ops, mapper_irq, ppu_vbl_nmi, ppu_scroll). blargg/ppu_vbl_nmi harness: ROM -> step -> $6001..$6003 == DE B0 61, $6000 (0=pass, 0x80/0x81=running, else fail); PASSING const per file, add only after it passes.

## Commands
- ./verify.sh (check+test+evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]
- sh scripts/evidence.sh (300-frame mario.nes, evidence.min ratchet — never lower it); scripts/mario.sh

## Conventions
- One function/edit per increment; investigate then fix; commit verified increments; NOTES.md = per-increment history (this file = playbook, no history).
- cargo clippy NOT clean — informational only, never a gate.
- openloop increments too big -> timeouts/thrashing/output-limit truncation; keep to one function/edit, investigate first.

## Known gaps / dead ends
- nestest 8991/8991. blargg 9/16 (01,02,10-16 pass; fail 03-immediate, 04-zero_page, 06-absolute, 08-ind_x, 09-ind_y; 05/07 timeout).
- ppu_vbl_nmi 4/10 (01-04 pass). Failing: 05-nmi_timing (NMI ~1-2 instr early, dot 1 vs expected dot 2), 06-suppression (dot-1 read clears flag, NMI still fires), 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire at 261 dot 0/1 while flag set — not tick dot-2), 08-nmi_off_timing (tick dot-2 fires before disable write at dot 2/3), 09/10-even_odd (max_dot/even_frame toggle at >=262 suspect).
- mario.nes (2x16KB PRG, 1x8KB CHR): tree decodes it as mapper 0 (cartridge.rs:60) — wrong; standard formula gives 32/IremG101. Render 5 distinct colours (evidence.min=1), NOT a title screen. Known render bugs: render_background uses x % 8 instead of eff_x % 8 (console.rs:149, scroll_x=9 misaligns); $2005/$2006 share write_toggle (real NES uses separate latches). IremG101 cpu_read 8KB PRG banks vs mario's 16KB -> reset vector OOB, CPU starts at PC=0. Do NOT blindly switch bank_size 0x2000->0x4000: last-bank offset must become 0x2000+(addr-0xe000) with mask 0x3fff, else reset vector drops (1 colour).
- Do NOT "fix" cartridge.rs:60 to standard formula without checking: it was applied and dropped evidence 7->5; flagged wrong in QA. Mapper-0 premise is unresolved.
