# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: bus routing; $2007 write -> palette (addr>=0x3F00) else nametable (0x2000+addr); step() ticks PPU cycles*3/step, renders at scanline 240 dot 0 (render_background/render_sprites); render_background (eff_x=(x+scroll_x)%256, bit=7-(eff_x%8), nametable_base=(ctrl&0x03)*0x1000, wraps via nametable_index); render_sprites (sprite_base=0x1000 when ctrl&0x10, bit=7-(pixel_idx%8), mask bit1 enable, size ctrl bit2, priority ctrl bit5, flip bits, palette 4+p*4+pixel, sprite-0 hit -> status 0x40); $4014 OAM DMA (256B, resets oam_addr); $2004 wraps at oam_addr; set_button.
- crates/nes-core/src/ppu/mod.rs: write() 0x0 immediate-fire (ctrl bit7 enable + VBL flag set -> nmi_pending, 07-nmi_on_timing source); separate scroll_toggle/addr_toggle for $2005/$2006; scroll u16 stored alongside addr; tick() VBL flag @241 dot1, nmi_pending @241 dot2 (ctrl bit7 && !vbl_suppressed), status cleared @261 dot2, sprite-0 hit cleared @240 dot0, max_dot=340 when !even_frame && mask&0x08 else 341, even_frame toggles >=262; read() $2002 @241 dot1 clears flag + sets vbl_suppressed.
- crates/nes-core/src/mapper/mod.rs: mappers 0/1/2/3/4/7/32 (IremG101=32, static, bank_size 0x2000).
- crates/nes-core/src/cartridge.rs:60: mapper = (data[6]>>4)|(data[7]&0xF0) (mario.nes -> 0; standard iNES formula gives 32 — flagged, do NOT "fix").
- crates/nes-cli/src/main.rs: --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; write_ppm drops the &0x0f mask (palette is 6-bit); draw_frame still masks &0x0f (stale). Loop runs 29780 console.step()/frame (1 instr/step, ~3.7x too fast; PPU ticks cycles*3/step).
- crates/nes-desktop/src/main.rs: keyboard via console.set_button; SDL2 audio; palette mask &0x0f at :83 (stale).
- crates/nes-core/tests: nestest (8991/8991); blargg (15/16, only 07-abs_xy fails code 0x01 9C SYA abs,X / 9E SXA abs,Y; PASSING=9 names understates); ppu_vbl_nmi (4/10: 01-04 pass; PASSING=01-04); cpu_ops, mapper_irq, ppu_scroll (separate $2005/$2006 toggles), fixtures/. Harness: ROM -> step -> $6001..$6003 == DE B0 61, $6000 (0=pass, 0x80/0x81=running, else fail); add to PASSING only after it passes.

## Commands
- ./verify.sh (cargo check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min is a ratchet, never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments; NOTES.md = history, this file = playbook.
- cargo clippy NOT clean — informational only, never a gate.
- Keep increments small — oversized openloop increments -> timeouts/thrash/output-limit truncation.
- Render is scroll-independent at render time (scroll=0 in the mario run); render-time rasterizer fixes are inert for the picture — verify with a real frame before claiming a fix.

## Known gaps / dead ends
- blargg 15/16 (only 07-abs_xy); ppu_vbl_nmi 4/10 (05-nmi_timing early NMI tick dot-2 path; 06-suppression lines 05-06; 07-nmi_on_timing early NMI write() 0x0 immediate-fire @261 dot 0/1 while flag set — not tick dot-2; 08-nmi_off_timing tick dot-2 fires before disable write @dot 2/3; 09/10-even_odd max_dot/even_frame toggle @>=262 suspect).
- mario.nes renders 8 distinct colours, NOT a title screen (milestones 2/3 unmet; evidence.min=1). CLI mask fixed; TUI/desktop still mask 0x0f.
- CLI runs ~3.7x too many ticks per frame (29780 console.step()/frame, 1 instr/step; PPU ticks cycles*3) — not why right@120 is inert, but real.
- right@120 inert: game stuck in PC loop 0xc077-0xd712 (never exits wait loop; start@90 seen, 1-byte diff; right@120 alone == no-press).
- Do NOT switch IremG101 bank_size 0x2000->0x4000: last-bank offset must become 0x2000+(addr-0xe000), mask 0x3fff, else reset vector drops (evidence 7->1).
- Do NOT remove the write() 0x0 immediate-fire path without verifying 07-nmi_on_timing — investigate the exact fire path first.
- ppu_scroll test now writes $2005 twice (high+low) per latch — single-$2005-write expectations encode the shared-toggle bug.
