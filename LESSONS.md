# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing; step() = 1 CPU instr + PPU cycles*3 ticks (:202); render_background/render_sprites at scanline 240 dot 0 (pre-render); $4014 OAM DMA (256B, resets oam_addr); $2007 writes -> palette (addr>=0x3F00) else nametable (0x2000+a).
- render_background: ppu.scroll (x=&0x1f, y=(>>8)&0x1f), eff_x/eff_y wrapped (%256/%240), nametable_base=(ctrl&0x03)*0x1000, nametable_index mirroring. render_sprites: mask bit1, size bit2 (0x04), priority bit5 (0x20), 0x10 -> CHR 0x1000 base, flip bits, palette 4+p*4+pixel, sprite-0 hit -> status 0x40.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1 (vbl_suppressed=false), nmi_pending @241 dot10 (ctrl&0x80 && !vbl_suppressed), 0x80 cleared @261 dot2, 0x40 cleared @240 dot0, max_dot=340 when !even_frame && mask&0x08 else 341, even_frame toggles @>=262. write() 0x0: immediate-fire (ctrl bit7 newly enabled + VBL flag set -> nmi_pending) — keep it; 07-nmi_on_timing needs the tick path, not this removal. $2002 read @241 dot1: returns status with VBL cleared, sets vbl_suppressed. $2005/$2006: separate scroll_toggle/addr_toggle latches.
- crates/nes-core/src/cartridge.rs:60 — mapper = (data[6]>>4)|(data[7]&0xF0); mario.nes decodes to 0/NROM (NOT standard-iNES 32). Do not "fix" without recording the evidence change.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101=32, static, 8KB PRG / 1KB CHR banks).
- crates/nes-core/src/palette.rs — PALETTE (64 RGB, shared by CLI/desktop).
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; loop breaks on PPU wrap after seeing >=240 (saw_pre); write_ppm uses PALETTE directly (mask dropped); draw_frame still masks &0x0f (stale); nes-desktop main.rs:83 masks &0x0f (stale).
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg PASSING=9 (01,02,10-16), real 15/16 (only 07-abs_xy fails); ppu_vbl_nmi PASSING=01-05 (06-10 fail); ppu_scroll ($2005 twice: high+low, expects 0x0808); cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min is a ratchet (currently 1; ACCEPTANCE wants 7) — never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh; cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments. NOTES.md = per-increment history; this file = the playbook.
- Big increments time out (thrashing / output-limit / compactions) — keep increments tiny; investigate-only increments are fine.
- cargo clippy NOT clean — informational only, never a gate.
- Render-time fixes are inert when scroll is 0 at render (framebuffer renders at scanline 0/dot 0, before the game sets scroll) — verify with sh scripts/evidence.sh before claiming a fix.

## Known gaps / dead ends
- blargg 15/16 (only 07-abs_xy). ppu_vbl_nmi 5/10: 06-suppression (lines 05-06 still NMI), 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire @261 dot0/1 while VBL flag set — not tick dot10; do NOT remove immediate-fire blindly), 08-nmi_off_timing (tick dot10 fires before disable write @dot2/3), 09/10-even_odd (max_dot/even_frame @>=262 suspect).
- mario.nes: 8 distinct colours (evidence.min=1; ACCEPTANCE wants 7) — NOT a title screen (milestones 2/3 unmet). Render still partial: bit-plane fix applied; latch/render-order layers known inert; render still broken/partial.
- Milestone 4 BLOCKED: right@120 inert — game stuck in wait loop 0xc077-0xd712 (exits only when zp $20 != 0; JSR target 0xd328-0xd342 ROR-shifts the $0500-$0503 carry-chain timer, never zp $20; zp $20 only cleared). No emulator edit can exit it.
- ppu_vbl_nmi ratchet (01-05) and blargg ratchet (9) exclude failing tests — green check.sh does NOT mean the tests pass; read --nocapture.
- COMPATIBILITY.md stale (says ppu 4/10, blargg 9/16) — ratchet is authoritative.
