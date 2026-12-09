# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing + render. step() (l.202): 1 CPU instr + 3 PPU ticks/cycle + APU/mapper tick; NMI wired from ppu.nmi_line(); render fires at scanline 240 dot 0. render_background (l.131): scroll_x=scroll&0x1f, scroll_y=(scroll>>8)&0x1f, nametable_base=(ctrl&0x03)*0x1000, eff_x/y wrapped %256/%240, bit=7-(eff_x%8). render_sprites (l.156): mask bit1, size bit2 (0x04), priority bit5 (0x20), sprite_base=0x1000 when ctrl&0x10, sprite-0 hit → status 0x40. $4014 OAM DMA (256B, resets oam_addr); $2007 writes → palette (addr>=0x3F00) else nametable (0x2000+addr).
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1 (reset vbl_suppressed); NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); 0x80 cleared @261 dot2; 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @scanline>=262. write() 0x0: immediate NMI when bit7 newly enabled + VBL flag set (keep — 04-nmi_control depends on it). $2002 read @241 dot1 clears flag + sets vbl_suppressed. $2005/$2006 have separate scroll_toggle/addr_toggle latches (scroll separate field from addr).
- crates/nes-core/src/cartridge.rs:60 — mapper=(data[6]>>4)|(data[7]&0xF0) = 0 for mario.nes (flags6=0x01/flags7=0x02). Do NOT "fix" to standard formula (gives 32/IremG101 — broken, unimplemented).
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101, static, no bank switching); not used by mario.nes; do not touch.
- crates/nes-core/src/palette.rs — PALETTE (64 RGB), shared by CLI/desktop.
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks on PPU wrap to 0 after seeing scanline>=240 (saw_pre flag); write_ppm uses PALETTE unmasked; draw_frame masks &0x0f.
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg 15/16 real (only 07-abs_xy fails; PASSING=9 understates); ppu_vbl_nmi 5/10 (01-05 pass; 06-10 fail); ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min=7 (ratchet, never lower). Green ≠ real render.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures; ratchet PASSING excludes failing tests, so green verify.sh does NOT mean tests pass.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record exact failing line/dot in NOTES.md, then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- Keep increments tiny — big ones thrash/timeout/output-limit; investigate-only increments are fine.
- cargo clippy NOT a gate (warnings only); pre-existing unused read_ind / tracing-subscriber warnings.
- COMPATIBILITY.md kept honest (blargg 15/16, ppu 5/10, mario 8 colours); it still says evidence.min=1 — trust the tree (7), not the doc.

## Dead ends / known gaps
- PPU 06-suppression fails (lines 05-06 NMI despite suppression; vbl_suppressed path incomplete). 07-nmi_on_timing fails line 05 (early NMI from write() 0x0 immediate-fire at 261 dot0/1 while VBL flag still set, clears @261 dot2 — do NOT remove immediate-fire). 08-nmi_off_timing fails lines 05-06 (enable @240 dot313/314, disable @241 dot2/3; tick dot10 fires before the disable). 09/10-even_odd fail (max_dot/even_frame logic in tick()).
- Milestone 4 (frames differ) BLOCKED: right@120 inert — start@90 vs start@90+right@120 identical (184335 bytes, 0 diff); start@90 vs no-press differ 1178. Wait loop 0xc077-0xd712 exits only when zp $20 != 0; no emulator path sets it (JSR target 0xd328-0xd342 shifts $0500-$0503 timer; STA $20 only clears). Do not chase.
- Milestones 2/3 (title screen / level 1-1) NOT met: 300-frame frame = 8 distinct colours (gray/red/green dither, not a title screen); scroll=0 at render time so scroll-path fixes are inert; evidence gate passing proves nothing.
