# CaveNES playbook (small model)

## Where things live
- crates/nes-core/src/console.rs — bus routing + step() (render at scanline 240 dot 0) + render_background/render_sprites + $4014 OAM DMA (resets oam_addr) + $2007 (palette addr>=0x3F00 else nametable) + nametable_index (Horizontal: offset&0x0fff; Vertical: 2KB map, 0x2000/0x2800→nt0, 0x2400/0x2C00→nt1).
- console.rs render_background: base (ctrl&0x03)*0x0800, scroll from ppu.scroll (x=scroll&0x1f, y=(scroll>>8)&0x1f), bit=7-(eff_x%8). render_sprites: mask bit1, size bit2 (0x04), priority bit5 (0x20), sprite0 hit→status 0x40.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1; NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); status 0x40 cleared @240 dot0; VBL cleared @261 dot2; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @262. write(): immediate NMI on bit7-enable transition while VBL flag set (04-nmi_control; 07-nmi_on_timing fails because of it); $2005/$2006 via scroll_toggle; $2002 read at 241 dot1 suppresses via vbl_suppressed.
- crates/nes-core/src/cartridge.rs — mapper = (data[6]>>4)|(data[7]&0xF0). mario.nes header flags6=0x01/flags7=0x02 → mapper 0 (NROM), NOT 32. Do NOT "fix" this to give 32; IremG101 (32) exists with static mapping but mario.nes never uses it.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101 static PRG/CHR, never selected).
- crates/nes-cli/src/main.rs — flags; TUI (l.237) masks &0x0f (known gap); --press btn@frame held 5 frames; main/run_tui loop breaks after PPU wraps scanline 0.
- crates/nes-core/tests/ — blargg (PASSING 9 names; real 15/16, only 07-abs_xy fails), nestest (8991/8991), ppu_vbl_nmi (PASSING 01-05; real 5/10, 06-10 fail), ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh — check + test + evidence gate (the gate). ./scripts/check.sh — failures only.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min = 7, never lower. Green != real render.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record exact failing line/dot in NOTES.md, then fix; commit verified increments. NOTES.md = per-increment history; this file = playbook.
- Keep increments tiny — big ones thrash/timeout; investigate-only increments are fine.
- cargo clippy NOT a gate; pre-existing dead_code warning in nes-core. COMPATIBILITY.md is the honest record; trust the tree over the doc.

## Dead ends / known gaps
- ppu_vbl_nmi 06-10 fail: 06-suppression (lines 05-06 NMI despite vbl_suppressed); 07-nmi_on_timing line 05 (early NMI from write() 0x0 immediate-fire @261 dot0/1 while VBL flag set — do NOT remove immediate-fire; fix is elsewhere); 08-nmi_off_timing lines 05-06 (disable races tick dot-10 NMI); 09/10-even_odd (max_dot/even_frame in tick()).
- Milestone 4 BLOCKED: right@120 inert — start@90 vs start@90+right@120 identical (184335 bytes, 0 diff). Game never exits boot wait loop 0xc077-0xd712 (no emulator path sets the $0500-$0503 right-shift flag); NMI fires ~850x/frame and start IS delivered, but no emulator edit exits it.
- Milestones 2/3 NOT met: 300-frame mario frame = 8 distinct colours (partial gray/red/green field, not a title screen). Render layer verified correct; blocker is game-side boot state.
