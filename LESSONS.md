# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: bus routing; $2007 writes → palette (>=0x3F00) else nametable (never mapper.ppu_write); render_background (console.rs:149, bit = 7-(x%8), tile via eff_x), render_sprites (console.rs:187, pixel_idx%8), $4014 OAM DMA (256 B, resets oam_addr), controller. Renders at scanline 0 dot 0 (scroll=0 then).
- crates/nes-core/src/ppu/mod.rs: tick() (VBL 0x80 @241 dot1; nmi_pending @241 dot2 if ctrl bit7 && !vbl_suppressed; status cleared @261 dot2; sprite0-hit 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @>=262). write() ($2000 immediate-fire: bit7 enable + flag set → nmi_pending; $2005/$2006 share write_toggle; $2004 wraps). read() ($2002 @241 dot1: clears flag + sets vbl_suppressed). Ppu.scroll separate from addr.
- crates/nes-core/src/mapper/mod.rs: 0/1/2/3/4/7/32 (IremG101=32); ppu_read/cpu_write CHR 1KB banks (idx addr>>10, bank*0x400); cpu_read PRG bank_size 0x2000 (8KB), off & 0x1fff — wrong for mario's 2x16KB banks.
- crates/nes-core/src/cartridge.rs:60: mapper = (flags6>>4)|(flags7&0xF0) → mapper 0 (standard iNES = (flags7<<4)|(flags6>>4) → 32; flagged wrong in QA, unresolved).
- crates/nes-cli/src/main.rs: --frames/--screenshot/--press btn@frame (held 5 fr)/--tui/--tui-once/--wav. write_ppm: palette mask dropped (6-bit palette); nes-desktop's mask (main.rs:83) NOT fixed.
- Tests: crates/nes-core/tests (nestest, blargg, cpu_ops, mapper_irq, ppu_scroll, ppu_vbl_nmi). Harness: ROM → step → $6001..$6003 == DE B0 61, $6000 (0=pass, 0x80/0x81=running, else fail); per-file PASSING const — add only after it passes.

## Commands
- ./verify.sh (check+test+evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate (evidence.min, ratchet — never lower).
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate then fix; commit verified increments; NOTES.md = history, this file = playbook.
- cargo clippy NOT clean — informational only, never a gate.
- openloop increments too big → timeouts/thrash/output-limit truncation; keep to one function/edit, investigate first.

## Known gaps / dead ends
- nestest 8991/8991. blargg 9/16 (01,02,10-16; fail 03-immediate, 04-zero_page, 06-absolute, 08-ind_x, 09-ind_y; 05/07 timeout). ppu_vbl_nmi 4/10 (01-04 pass). APU: no harness, not run.
- ppu_vbl_nmi failures: 05-nmi_timing (NMI ~1-2 instr early, fires @241 dot1); 06-suppression (dot-1 read clears flag, NMI still fires); 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire at 261 dot 0/1 while flag set — not tick dot-2); 08-nmi_off_timing (tick dot-2 fires before disable write @dot 2/3); 09/10-even_odd (max_dot/even_frame toggle @>=262 suspect).
- mario.nes (2x16KB PRG, 1x8KB CHR): renders 6 colours, NOT a title screen. First named layer (render_background x%8 eff_x bit) is INERT — scroll=0 at render time. Known real bugs: $2005/$2006 share write_toggle (real NES: separate latches); IremG101 cpu_read 8KB banks vs 16KB PRG → reset vector OOB (CPU starts PC=0).
- Do NOT blindly switch IremG101 bank_size 0x2000→0x4000: last-bank offset must become 0x2000+(addr-0xe000) with mask 0x3fff, else reset vector drops (evidence 7→1).
- Do NOT "fix" cartridge.rs:60 to the standard formula without checking: it was applied, dropped evidence 7→5, and QA flagged the mapper-0 premise as wrong. Mapper-0 path is what renders; unresolved.
- nes-desktop keyboard mapping: arrows, Z=B, X=A, Enter=Start, Right Shift=Select. 60 fps pacing present.
