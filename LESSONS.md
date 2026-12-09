# CaveNES playbook (small model)

## Where things live
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1; NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); status 0x40 cleared @240 dot0; VBL cleared @261 dot2; max_dot=340 odd-frame-with-render (mask&0x08) else 341; even_frame toggles @262. write(): 0x5/0x6 scroll via scroll_toggle; 0x6 addr via addr_toggle; immediate NMI on 0x80-enable transition while VBL flag set (keep — 04-nmi_control needs it; 07-nmi_on_timing fails because of it). read(): $2002 @241 dot1 clears flag + sets vbl_suppressed.
- crates/nes-core/src/console.rs — bus routing, step(), render_background (base (ctrl&0x03)*0x0800; nametable_index Vertical 2KB; bit = 7-(eff_x%8)), render_sprites (mask bit1, size bit2, priority bit5, flip bits, palette 4+palette*4+pixel, sprite0 hit→status 0x40, sprite_base 0x1000 if ctrl&0x10), $4014 OAM DMA (resets oam_addr), $2007 writes palette (addr>=0x3F00) or nametable (0x2000+addr) — not mapper.ppu_write; render fires at scanline 240 dot 0.
- crates/nes-core/src/cartridge.rs — mapper = (data[6]>>4)|(data[7]&0xF0) — WRONG vs standard iNES formula (data[7]<<4)|(data[6]>>4); mario.nes (flags 01/02) = 0/NROM by current loader, 32/IremG101 by standard. mapper 32 static mapping exists (mapper/mod.rs), unused. Do not "fix" the formula without also fixing mapper 32.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32.
- crates/nes-core/src/cpu/execute.rs — 0x9c arm (541) = SYA abs,X (self.a = read_abs_x, cycles=5 + page_cross); 0x9e arm (543) still SHX (write_abs_y) — blargg 07-abs_xy fails on 9C+9E (and SYA lacks set_zn). Shared abs,X/abs,Y + page_cross helpers are correct.
- crates/nes-cli/src/main.rs — flags; --press btn@frame held 5 frames; loop breaks when PPU wraps scanline 0 after saw_pre>=240; TUI masks &0x0f (known gap; write_ppm fixed, TUI not).
- tests/ (crates/nes-core/tests/): blargg 15/16 (only 07-abs_xy), ppu_vbl_nmi 5/10 (06-10 fail), nestest 8991/8991, cpu_ops, mapper_irq, ppu_scroll, fixtures/.

## Commands
- ./verify.sh — the gate: cargo check --workspace + cargo test --workspace + scripts/evidence.sh.
- sh scripts/check.sh — failures only; sh scripts/evidence.sh — 300-frame mario.nes Start@90 distinct-colour gate (evidence.min=7; ratchet, not a real render).
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture (and --test blargg) — real singles, not just the ratchet PASSING lists (blargg PASSING understates 15/16; ppu PASSING 01-05).
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; sh scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record the exact failing line/dot in NOTES.md, fix + verify + commit. Big increments thrash/timeout — keep them small; investigate-only increments are fine.
- NOTES.md = per-increment history (do not duplicate it here). COMPATIBILITY.md = honest record; trust the tree over the doc.
- cargo clippy NOT a gate; pre-existing dead_code warning in nes-core.

## Dead ends / known gaps
- ppu_vbl_nmi 06-10 fail: 06-suppression (lines 05-06 NMI despite vbl_suppressed); 07-nmi_on_timing line 05 (early NMI from write() immediate-fire @261 dot0/1 while VBL flag still set — not by removing immediate-fire); 08-nmi_off_timing lines 05-06 (disable races tick dot-10 NMI); 09/10-even_odd (max_dot/even_frame in tick()).
- blargg 07-abs_xy: fix 0x9e arm (SXA abs,Y: self.x = read_abs_y) + SYA set_zn.
- mario.nes never exits boot wait loop 0xc077-0xd712 (zp $20 never set nonzero; JSR 0xd328 right-shifts $0500-$0503 timer, never zp $20) — no emulator-side exit. right@120 inert (cmp IDENTICAL, 0 diff bytes); start@90 vs no-press differ. Milestones 2/3/4 unmet. 300-frame frame = 8 colours, partial/broken render, NOT title screen/level 1-1.
- nes-desktop compile-checked only (no display headless); nes-cli TUI renders blank for mario.nes; evidence.min=7 is a count gate, not a real render.
