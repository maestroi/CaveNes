# CaveNES playbook (small model)

## Where things live
- crates/nes-core/src/console.rs — bus routing, step(), render_background/render_sprites (mask bit1, size bit2, priority bit5, sprite0 hit→status 0x40), $4014 OAM DMA (resets oam_addr), $2007 (palette if addr>=0x3F00 else nametable), nametable_index mirroring.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1; NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); status 0x40 cleared @240 dot0; VBL cleared @261 dot2; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @262. write(): $2005/$2006 via scroll_toggle; immediate NMI on 0x80-enable transition while VBL flag set (do NOT remove — 04-nmi_control needs it; 07-nmi_on_timing fails because of it). read(): $2002 @241 dot1 clears flag + sets vbl_suppressed.
- crates/nes-core/src/cartridge.rs — mapper = (data[6]>>4)|(data[7]&0xF0). mario.nes header flags6=0x01/flags7=0x02 → mapper 0 (NROM), NOT 32 (standard formula would give 32; IremG101 exists with static mapping but is never selected).
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (32=IremG101, static, unused).
- crates/nes-cli/src/main.rs — flags; --press btn@frame held 5 frames; TUI masks &0x0f (known gap); run loop breaks when PPU wraps to scanline 0.
- crates/nes-core/tests/ — blargg (PASSING 9 names; real 15/16, only 07-abs_xy fails: E3/9C SYA abs,X / F3/9E SXA abs,Y, code 0x01), nestest (8991/8991), ppu_vbl_nmi (PASSING 01-05; real 5/10, 06-10 fail), ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh — check + test + evidence gate (the gate). ./scripts/check.sh — failures only.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90) distinct-colour gate; evidence.min = 7, never lower. Green != real render.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture (and --test blargg) — read real failures, not just the ratchet.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record exact failing line/dot in NOTES.md, fix, then verify; commit verified increments. NOTES.md = per-increment history (do not duplicate); this file = playbook.
- Keep increments tiny — big ones thrash/timeout; investigate-only increments are fine.
- cargo clippy NOT a gate; pre-existing dead_code warning in nes-core. COMPATIBILITY.md is the honest record; trust the tree over the doc.

## Dead ends / known gaps
- ppu_vbl_nmi 06-10 fail: 06-suppression (lines 05-06 NMI despite vbl_suppressed); 07-nmi_on_timing line 05 (early NMI from write() immediate-fire @261 dot0/1 while VBL flag set — fix is not removing immediate-fire); 08-nmi_off_timing lines 05-06 (disable races dot-10 NMI); 09/10-even_odd (max_dot/even_frame in tick()).
- mario.nes (mapper 0): 300-frame frame = 8 distinct colours (gray/red/green field, not a title screen); milestones 2/3/4 NOT met. right@120 inert (start@90 vs start@90+right@120 identical: 184335 bytes, 0 diff) — game never exits boot wait loop 0xc077-0xd712; no emulator-side flag can exit it.
- nes-desktop compile-checked only (no display headless).
