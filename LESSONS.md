# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: bus routing; $2007 → palette (addr>=0x3F00) else nametable (never mapper.ppu_write); render_background (console.rs:131, bit=7-(x%8), tile via eff_x=(x+scroll_x)%256), render_sprites (console.rs:156, pixel_idx%8, priority behind-bg where bg==0, palette 4+p*4+pixel), $4014 OAM DMA (256B, resets oam_addr), controller. Renders at scanline 0 dot 0 → scroll always 0 at render time.
- crates/nes-core/src/ppu/mod.rs: tick() (VBL flag @241 dot1 + vbl_suppressed=false; nmi_pending @241 dot2 if ctrl bit7 && !vbl_suppressed; status cleared @261 dot2; sprite0-hit 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @>=262). write() (0x0 immediate-fire: bit7 enable transition + flag set → nmi_pending; 0x5/0x6 separate scroll_toggle/addr_toggle; 0x4 wraps at oam_addr). read() ($2002 @241 dot1: clears flag, sets vbl_suppressed).
- crates/nes-core/src/mapper/mod.rs: mappers 0/1/2/3/4/7/32 (IremG101=32); ppu_read CHR 1KB banks (idx=addr>>10, bank*0x400); IremG101 cpu_read PRG bank_size 0x2000 (8KB), off & 0x1fff — wrong for 16KB-bank ROMs (reset vector OOB → PC=0).
- crates/nes-core/src/cartridge.rs:60: mapper = (data[6]>>4)|(data[7]&0xF0) → mario.nes loads as mapper 0/NROM (standard iNES (data[7]<<4)|(data[6]>>4) → 32; flagged by QA, unresolved).
- crates/nes-cli/src/main.rs: --frames/--screenshot/--press btn@frame (held 5 fr)/--tui/--tui-once/--wav; write_ppm: 6-bit palette, mask dropped. TUI draw_frame (:231) and nes-desktop (crates/nes-desktop/src/main.rs:83) still mask & 0x0f — stale.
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
- ppu_vbl_nmi still failing: 05-nmi_timing (NMI ~1-2 instr early, fires @241 dot1/dot2 path); 06-suppression (dot-1 read clears flag + sets vbl_suppressed but lines 05-06 still NMI); 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire at 261 dot 0/1 while flag set — tick dot-2 not the source; fix NOT applied); 08-nmi_off_timing (tick dot-2 fires before disable write @dot 2/3); 09/10-even_odd (max_dot/even_frame toggle @>=262 suspect).
- mario.nes renders 6 colours, NOT a title screen. First named layer (render_background eff_x bit) was inert — scroll=0 at render time. Real remaining layers: palette mask (fixed in CLI only), and the render is still partial.
- Do NOT blindly switch IremG101 bank_size 0x2000→0x4000: last-bank offset must become 0x2000+(addr-0xe000) with mask 0x3fff, else reset vector drops (evidence 7→1).
- Do NOT "fix" cartridge.rs:60 to the standard iNES formula without checking: it was applied once, dropped evidence 7→5, QA flagged the mapper-0 premise as wrong. Mapper-0 path is what renders; unresolved.
- nes-desktop keyboard: [redacted] Z=B, X=A, Enter=Start, Right Shift=Select. 60 fps pacing present.
