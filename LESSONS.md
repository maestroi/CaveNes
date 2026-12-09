# CaveNES playbook (small model)

## Where things live
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1; NMI @241 dot10 (ctrl&0x80 && !vbl_suppressed); status 0x40 cleared @240 dot0; VBL cleared @261 dot2; max_dot=340 odd-frame-with-render (mask&0x08) else 341; even_frame toggles @262. write(): $2005/$2006 scroll via scroll_toggle ($2007 addr via addr_toggle); immediate NMI on 0x80-enable transition while VBL flag set (keep — 04-nmi_control needs it; 07-nmi_on_timing fails because of it). read(): $2002 @241 dot1 clears flag + sets vbl_suppressed.
- crates/nes-core/src/console.rs — bus routing, step(), render_background (base (ctrl&0x03)*0x0800) / render_sprites (mask bit1, size bit2, priority bit5, flip bits, palette 4+palette*4+pixel, sprite0 hit→status 0x40), $4014 OAM DMA (copies 256B, resets oam_addr), $2007 (palette if addr>=0x3F00 else nametable), nametable_index mirroring (Vertical: 0x2000/0x2800→nt0, 0x2400/0x2C00→nt1).
- crates/nes-core/src/cartridge.rs — mapper = (data[6]>>4)|(data[7]&0xF0); mario.nes (flags 01/02) = mapper 0 (NROM). mapper 32 (IremG101, static) exists, unused.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32.
- crates/nes-core/src/cpu/execute.rs:541/543 — 0x9c/0x9e arms implement SHY/SHX (write_abs_x/y, never read memory, never set A/X); should be SYA/SXA abs,X/abs,Y (blargg 07-abs_xy).
- crates/nes-cli/src/main.rs — flags; --press btn@frame held 5 frames; TUI masks &0x0f (known gap); run loop breaks at PPU scanline wrap.
- tests/ (crates/nes-core/tests/): blargg 15/16 (only 07-abs_xy), ppu_vbl_nmi 5/10 (06-10 fail), nestest 8991/8991, cpu_ops, mapper_irq, ppu_scroll, fixtures/.

## Commands
- ./verify.sh — the gate: cargo check --workspace + cargo test --workspace + scripts/evidence.sh. sh scripts/check.sh — failures only.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90) distinct-colour gate; evidence.min=7, never lower. Green != real render.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture (and --test blargg) — read real failures, not just the ratchet.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.

## Conventions
- One function/edit per increment; investigate first, record exact failing line/dot in NOTES.md, then fix + verify + commit. NOTES.md = per-increment history (do not duplicate it here).
- Tiny increments — big ones thrash/timeout; investigate-only increments are fine.
- cargo clippy NOT a gate; pre-existing dead_code warning in nes-core. COMPATIBILITY.md is the honest record; trust the tree over the doc.

## Dead ends / known gaps
- ppu_vbl_nmi 06-10 fail: 06-suppression (lines 05-06 NMI despite vbl_suppressed); 07-nmi_on_timing line 05 (early NMI from write() immediate-fire @261 dot0/1 while VBL flag still set — not by removing immediate-fire); 08-nmi_off_timing lines 05-06 (disable races dot-10 NMI); 09/10-even_odd (max_dot/even_frame in tick()).
- mario.nes never exits boot wait loop 0xc077-0xd712: start@90 delivered (4016 reads, ~20/frame frames 90-94) but inert — no emulator path sets the $0500-$0503 flag; milestones 2/3/4 unmet. right@120 inert (cmp IDENTICAL, 0 diff). 300-frame frame = 8 distinct colours (gray/red field, not a title screen).
- nes-desktop compile-checked only (no display headless); nes-cli TUI renders blank for mario.nes.
