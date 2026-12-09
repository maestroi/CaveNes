# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: bus routing; $2007 write -> palette (addr>=0x3F00) else nametable; render at scanline 240 dot 0 in step(); render_background (eff_x=(x+scroll_x)%256, bit=7-(eff_x%8), nametable_index mirroring); render_sprites (bit=7-(pixel_idx%8), flip bits, priority behind bg where bg==0, palette 4+p*4+pixel); $4014 OAM DMA (256B, resets oam_addr); set_button; sprite-0 hit -> status 0x40 (cleared at scanline 240 dot 0).
- crates/nes-core/src/ppu/mod.rs: write() (0x0 immediate-fire on bit7-enable transition while VBL flag set — known 07-nmi_on_timing source; separate scroll_toggle/addr_toggle for 0x5/0x6; 0x4 wraps at oam_addr); tick() (VBL flag @241 dot1; nmi_pending @241 dot2 if ctrl bit7 && !vbl_suppressed; status cleared @261 dot2; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @>=262); read() $2002 @241 dot1 clears flag + sets vbl_suppressed.
- crates/nes-core/src/mapper/mod.rs: mappers 0/1/2/3/4/7/32 (IremG101=32). IremG101 cpu_read bank_size 0x2000, last-bank off 0x1fff; ppu_read CHR 1KB banks (bank*0x400).
- crates/nes-core/src/cartridge.rs: mapper = (data[6]>>4)|(data[7]&0xF0) → mario.nes loads as mapper 0/NROM (standard iNES formula gives 32; unresolved — do NOT "fix" it).
- crates/nes-cli/src/main.rs: --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; write_ppm drops the &0x0f mask; draw_frame still masks &0x0f (stale).
- crates/nes-desktop/src/main.rs: keyboard (arrows/Z=B/X=A/Enter=Start/Right Shift=Select) via console.set_button; palette mask &0x0f at :83 (stale).
- crates/nes-core/tests: nestest (8991/8991), blargg (ratchet PASSING = 9 names, understates; 15/16 pass, only 07-abs_xy fails), cpu_ops, mapper_irq, ppu_scroll, ppu_vbl_nmi (ratchet PASSING = 01-04; 05-10 fail). Harness: ROM -> step -> $6001..$6003 == DE B0 61, $6000 (0=pass, 0x80/0x81=running, else fail); add to PASSING only after it passes.

## Commands
- ./verify.sh (cargo check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min is a ratchet, never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments; NOTES.md = history, this file = playbook.
- cargo clippy NOT clean — informational only, never a gate.
- Keep increments small — oversized openloop increments -> timeouts/thrash/output-limit truncation.
- Render is scroll-independent at render time (scroll=0 at scanline 240 dot 0); fixes that only matter when scroll!=0 are inert for the picture.

## Known gaps / dead ends
- nestest 8991/8991; blargg 15/16 (only 07-abs_xy, code 0x01, 9C SYA abs,X / 9E SXA abs,Y); ppu_vbl_nmi 4/10; APU: no harness, not run.
- ppu_vbl_nmi failing: 05-nmi_timing (NMI ~1-2 instr early, tick dot-2 path); 06-suppression (lines 05-06 still NMI); 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire at 261 dot 0/1 while flag set — not tick dot-2); 08-nmi_off_timing (tick dot-2 fires before disable write @dot 2/3); 09/10-even_odd (max_dot/even_frame toggle @>=262 suspect).
- mario.nes renders 6 distinct colours, NOT a title screen (milestones 2/3 unmet; evidence.min=1). CLI mask fixed; TUI/desktop still mask 0x0f.
- Do NOT blindly switch IremG101 bank_size 0x2000->0x4000: last-bank offset must become 0x2000+(addr-0xe000), mask 0x3fff, else reset vector drops (evidence 7->1).
- Do NOT remove the write() 0x0 immediate-fire path without verifying 07-nmi_on_timing — investigate the exact fire path first.
