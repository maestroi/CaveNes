# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing + render. step(): 1 CPU instr + 3 PPU ticks/cycle; render at scanline 240 dot 0 (l.218). render_background (l.132): scroll x=scroll&0x1f, y=(scroll>>8)&0x1f, nametable_base=(ctrl&0x03)*0x1000. render_sprites (l.157): mask bit1, size bit2 (0x04), priority bit5 (0x20), sprite_base=0x1000 when ctrl&0x10, sprite-0 hit → status 0x40. $4014 OAM DMA (256B, resets oam_addr). $2007 → palette (addr>=0x3F00) else nametable. nametable_index: Horizontal offset&0x0fff; Vertical/FourScreen offset&0x1fff (do not "fix").
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1 (vbl_suppressed reset); NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); 0x80 cleared @261 dot2; 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @scanline>=262. write() 0x0: immediate NMI when bit7 newly enabled + VBL flag set — keep (07-nmi_on_timing depends on it). $2002 read @241 dot1 clears flag + sets vbl_suppressed. $2005/$2006: scroll_toggle/addr_toggle latches, scroll separate from addr.
- crates/nes-core/src/cartridge.rs:60 — mapper=(data[6]>>4)|(data[7]&0xF0) = 0 for mario.nes (flags6=0x01/flags7=0x02). Correct iNES formula (data[7]<<4)|(data[6]>>4) = 32 (IremG101), which is NOT what the code computes — known blocker, do not "fix" silently.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32. mapper 0 is what mario.nes actually runs under today.
- crates/nes-core/src/palette.rs — PALETTE (64 RGB), shared by CLI/desktop.
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; loop breaks on PPU wrap to 0 after scanline>=240 (saw_pre flag); write_ppm uses PALETTE unmasked; draw_frame masks &0x0f.
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg PASSING=9 (real ~15/16, only 07-abs_xy fails); ppu_vbl_nmi PASSING=01-05 (06-10 fail); ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min ratchet, never lower. Green ≠ real render.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record exact failing line/dot in NOTES.md, then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- Keep increments tiny — big ones thrash/timeout; investigate-only increments are fine.
- cargo clippy NOT a gate; pre-existing dead_code warning in nes-core.
- COMPATIBILITY.md is stale/inconsistent — trust the tree, not the doc.

## Dead ends / known gaps
- ppu_vbl_nmi 06-10 fail: 06-suppression (lines 05-06 NMI despite vbl_suppressed); 07-nmi_on_timing line 05 (early NMI from write() 0x0 immediate-fire @261 dot0/1 while VBL flag set, clears @261 dot2 — do NOT remove immediate-fire); 08-nmi_off_timing lines 05-06 (enable @240 dot313/314, disable @241 dot2/3, tick dot10 fires first); 09/10-even_odd (max_dot/even_frame in tick()).
- Milestone 4 (frames differ) BLOCKED: right@120 inert — start@90 vs start@90+right@120 identical (184335 bytes, 0 diff). Do not chase.
- Milestones 2/3 (title / level 1-1) NOT met: 300-frame mario frame = 8 distinct colours (partial gray/red field); render reads nametables[0..0x3ff] at base 0 while the game populates 0x2800 — not a cheap fix.
- Tier 1 blocked by mapper 32: mario.nes loads as mapper 0 (wrong formula above); IremG101 static mapping is incomplete (zero writes observed, no nametables/palette written).
