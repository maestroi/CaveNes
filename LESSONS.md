# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing + render. step(): 1 CPU instr + 3 PPU ticks/cycle; render at scanline 240 dot 0 (l.221). render_background: scroll x=scroll&0x1f, y=(scroll>>8)&0x1f, nametable_base=(ctrl&0x03)*0x0800; reads nametables[0..0x3ff] only (game populates 0x2800 -> idx 0..0x3ff). render_sprites: mask bit1, size bit2 (0x04), priority bit5 (0x20), sprite_base=0x1000 when ctrl&0x10, sprite-0 hit -> status 0x40. nametable_index: Horizontal offset&0x0fff; Vertical: i=offset&0x0fff, (i in [0x400,0x800) or i>=0xc00) -> 0x800+(i&0x3ff) else i&0x3ff (correct for this single-region case only); FourScreen offset&0x1fff. $4014 OAM DMA (256B, resets oam_addr). $2007 -> palette (addr>=0x3F00) else nametable.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1 (vbl_suppressed=false); NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); 0x40 cleared @240 dot0; status cleared @261 dot2; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @262. write() 0x0: immediate NMI when bit7 newly enabled + VBL flag set — keep (07-nmi_on_timing depends). $2002 read @241 dot1 clears flag + sets vbl_suppressed. $2005/$2006: scroll_toggle latch, scroll separate from addr.
- crates/nes-core/src/cartridge.rs:60 — mapper=(flags6>>4)|(flags7&0xF0). Standard iNES is (flags7<<4)|(flags6>>4) = 32 for mario.nes (flags6=0x01/flags7=0x02) — NOT what the code computes; mario.nes loads as NROM 0. Known blocker, do not "fix" silently.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32. IremG101 (32) exists with static PRG/CHR mapping but is never selected by the loader (mario.nes -> NROM 0).
- crates/nes-core/src/palette.rs — PALETTE (64 RGB), shared by CLI/desktop.
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; loop breaks on PPU wrap to 0 after scanline>=240.
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg PASSING=9 (real ~15/16, only 07-abs_xy fails); ppu_vbl_nmi PASSING=01-05 (06-10 fail); ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min ratchet, never lower. Green != real render.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record exact failing line/dot in NOTES.md, then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- Keep increments tiny — big ones thrash/timeout; investigate-only increments are fine.
- cargo clippy NOT a gate; pre-existing dead_code warning in nes-core.
- COMPATIBILITY.md is stale/inconsistent — trust the tree, not the doc.

## Dead ends / known gaps
- ppu_vbl_nmi 06-10 fail: 06-suppression (lines 05-06 NMI despite vbl_suppressed); 07-nmi_on_timing line 05 (early NMI from write() 0x0 immediate-fire @261 dot0/1 while VBL flag set, clears @261 dot2 — do NOT remove immediate-fire); 08-nmi_off_timing lines 05-06 (disable races tick dot-10 NMI); 09/10-even_odd (max_dot/even_frame in tick()).
- Milestone 4 (frames differ) BLOCKED: right@120 inert — start@90 vs start@90+right@120 identical (184335 bytes, 0 diff). Do not chase.
- Milestones 2/3 (title / level 1-1) NOT met: 300-frame mario frame = 8 distinct colours (partial gray/red field), not a title screen. Scroll=0, render base=0; not a cheap fix.
- Tier 1 blocked by mapper 32: mario.nes loads as mapper 0 (wrong loader formula above); IremG101 exists but unused.
