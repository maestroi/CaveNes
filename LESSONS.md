# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing + render. step() = 1 CPU instr + 3 PPU ticks/cycle; render_background (l.131): ppu.scroll (x=&0x1f, y=>>8), nametable_base=(ctrl&0x03)*0x1000, eff_x/eff_y wrapped %256/%240, bit=7-(x%8); render_sprites (l.156): mask bit1, size bit2 (0x04), priority bit5 (0x20), sprite-0 hit -> status 0x40; $4014 OAM DMA (256B, resets oam_addr); $2007 writes -> palette (addr>=0x3F00) else nametable.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL 0x80 @241 dot1; nmi_pending @241 dot10 (ctrl&0x80 && !vbl_suppressed); 0x80 cleared @261 dot2; 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @>=262. write() 0x0 immediate NMI fire (bit7 newly enabled + VBL flag set) — keep; 04-nmi_control depends on it. $2002 read @241 dot1: clears VBL, sets vbl_suppressed. $2005/$2006: scroll_toggle/addr_toggle; scroll field separate from addr.
- crates/nes-core/src/cartridge.rs:60 — mapper formula `(data[6]>>4)|(data[7]&0xF0)` — correct for mario.nes (mapper 0); do NOT change to standard `(data[7]<<4)|(data[6]>>4)` (gives 32, breaks load). HINTS.md R2a.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101, static, no bank switching); not used by mario.nes — do not touch for it.
- crates/nes-core/src/palette.rs — PALETTE (64 RGB), shared by CLI/desktop.
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks on PPU wrap to 0; write_ppm uses PALETTE unmasked; draw_frame masks &0x0f.
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg 15/16 real (only 07-abs_xy fails; PASSING=9 understates); ppu_vbl_nmi 5/10 real (PASSING=01-05); ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min=7 (ACCEPTANCE wants 7); ratchet, never lower.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures; ratchet PASSING excludes failing tests, so green verify.sh does NOT mean tests pass.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- Keep increments tiny — big ones thrash/output-limit/compact; investigate-only increments are fine.
- cargo clippy NOT a gate (warnings only); unused `read_ind`, unused `tracing-subscriber` in nes-desktop are pre-existing.

## Dead ends / known gaps
- 06-suppression fails (lines 05-06 NMI despite suppression): vbl_suppressed path incomplete. 07-nmi_on_timing: line 05 early NMI from write() 0x0 immediate-fire (enable @261 dot0/1 while VBL flag set; clears @261 dot2) — not tick dot10; do not remove immediate-fire. 08-nmi_off_timing: enable @240 dot313/314, disable @241 dot2/3; tick dot-10 fires before the disable — still fails. 09/10-even_odd: max_dot/even_frame suspect (09: odd frame should skip 1 clock when mask&0x08).
- Milestone 4 (frames differ) NOT met: right@120 inert, frames identical (0 differing bytes; start@90 vs no-press differ 1178). Earlier "zp $20 never set / stuck in wait loop" note is STALE — NMI handler 0xc0a0-0xc0bf does STY $20 @0xc0a7 (~850 NMI/frame), loop exits. Cause of right@120 inertness unidentified.
- Milestones 2/3 NOT met: 300-frame frame = 8 distinct colours (gray/red/green dither, not a title screen); scroll=0 so inert. evidence.min=7 passes the colour gate but proves nothing — inspect pixels, not the count.
- mapper 32/IremG101 is NOT used by mario.nes (mapper 0 per cartridge.rs:60) — do not add it as a fix; do not touch mapper/mod.rs for it.
- COMPATIBILITY.md kept honest (5/10 ppu, 15/16 blargg, evidence.min=7); ratchets understate blargg — read --nocapture, not PASSING.
