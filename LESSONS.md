# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing; step() = 1 CPU instr + 3 PPU ticks/cycle; render at scanline 240 dot 0. render_background: ppu.scroll (x=&0x1f, y=>>8), nametable_base=(ctrl&0x03)*0x1000, eff_x/eff_y wrapped (%256/%240), bit=7-(eff_x%8). render_sprites: mask bit1, size bit2 (0x04), priority bit5 (0x20), sprite-0 hit -> status 0x40; bit=7-(pixel_idx%8). $4014 OAM DMA (256B, resets oam_addr); $2007 writes -> palette (addr>=0x3F00) else nametable; $2002 read clears VBL.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL 0x80 @241 dot1; nmi_pending @241 dot10 (ctrl&0x80 && !vbl_suppressed); 0x80 cleared @261 dot2; 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @>=262. write() 0x0 immediate NMI fire (bit7 newly enabled + VBL flag set) — keep; 04-nmi_control depends on it. $2002 read @241 dot1: clears VBL, sets vbl_suppressed. $2005/$2006: scroll_toggle/addr_toggle; scroll field separate from addr.
- crates/nes-core/src/cartridge.rs:60 — mapper formula `(data[6]>>4)|(data[7]&0xF0)` — correct for mario.nes (mapper 0); do NOT change to standard `(data[7]<<4)|(data[6]>>4)` (would give 32). HINTS.md R2a.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101, static, no bank switching). Mapper 32 not used by mario.nes.
- crates/nes-core/src/palette.rs — PALETTE (64 RGB), shared by CLI/desktop.
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks on PPU wrap to 0 after seeing >=240; write_ppm uses PALETTE unmasked; draw_frame (TUI) masks &0x0f.
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg 15/16 real (only 07-abs_xy fails; PASSING=9 understates); ppu_vbl_nmi 5/10 real (PASSING=01-05; 06-10 fail); ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min=1 (ACCEPTANCE wants 7) — ratchet, never lower.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures; ratchet PASSING excludes failing tests, so green verify.sh does NOT mean tests pass.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- Big increments time out (thrashing / output-limit / compactions) — keep increments tiny; investigate-only increments are fine.
- cargo clippy NOT a gate (warnings only); unused `read_ind`, unused `tracing-subscriber` in nes-desktop are pre-existing.

## Dead ends / known gaps
- 06-suppression: lines 05-06 still NMI (flag read back set but no NMI expected); vbl_suppressed path incomplete. 07-nmi_on_timing: line 05 early NMI from write() 0x0 immediate-fire (enable at @261 dot0/1 while VBL flag set; clears @261 dot2) — not tick dot10; do not remove immediate-fire. 08-nmi_off_timing: enable @240 dot313/314, disable @241 dot2/3; not investigated since dot-10 fix — still fails. 09/10-even_odd: max_dot/even_frame suspect.
- Milestone 4 (frames differ) NOT met: start@90 vs start@90+right@120 identical (0 differing bytes); right@120 inert. NOT a wait-loop problem — the boot wait loop 0xc077-0xd712 exits ~850x/frame via NMI-set zp $20 (NMI handler 0xc0a0-0xc0bf does STY $20 at 0xc0a7; boot routine clears at 0xc051). Cause of right@120 inertness unidentified. Earlier "zp $20 never set" notes are stale.
- mario.nes renders partial (8 distinct colours, not a title screen; scroll=0 inert; nametable/palette/oam populated). Milestones 2/3 unmet.
- COMPATIBILITY.md kept honest (5/10 ppu, 15/16 blargg, evidence.min=1); ratchets understate blargg — read --nocapture, not PASSING.
