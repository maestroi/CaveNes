# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing; step() = 1 CPU instr + 3 PPU ticks/cycle; render_background/render_sprites at scanline 240 dot 0 (pre-render); $4014 OAM DMA (256B, resets oam_addr); $2007 writes -> palette (addr>=0x3F00) else nametable.
- render_background: ppu.scroll (x=&0x1f, y=(>>8)&0x1f), eff_x/eff_y wrapped (%256/%240), nametable_base=(ctrl&0x03)*0x1000, 4KB nametables via nametable_index mirroring; background writes raw pixel (0-3) to framebuffer, no attr palette. render_sprites: mask bit1, size bit2 (0x04), priority bit5 (0x20), 0x10 -> CHR 0x1000 base, flip bits, palette 4+p*4+pixel, sprite-0 hit -> status 0x40.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL flag 0x80 @241 dot1, nmi_pending @241 dot10 (ctrl&0x80 && !vbl_suppressed), 0x80 cleared @261 dot2, 0x40 cleared @240 dot0, max_dot=340 when !even_frame && mask&0x08 else 341, even_frame toggles @>=262. write() 0x0: immediate-fire (ctrl bit7 newly enabled + VBL flag set -> nmi_pending) — KEEP it (04-nmi_control depends on it); do NOT remove blindly. $2002 read @241 dot1: returns status with VBL cleared, sets vbl_suppressed. $2005/$2006: separate scroll_toggle/addr_toggle latches (scroll field, not addr).
- crates/nes-core/src/cartridge.rs:60 — mapper formula `(data[6]>>4)|(data[7]&0xF0)` is non-standard; mario.nes decodes to mapper 0 (standard formula gives 32/IremG101). Known bug, not fixed; changing it drops evidence (7->5) — record evidence change.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101=32, static, 8KB PRG / 1KB CHR banks).
- crates/nes-core/src/palette.rs — PALETTE (64 RGB, shared by CLI/desktop).
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks on PPU wrap to 0 after seeing >=240 (saw_pre); write_ppm uses PALETTE directly (mask dropped); draw_frame + nes-desktop still mask &0x0f (stale, harmless).
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg 15/16 real (only 07-abs_xy fails; ratchet PASSING=9); ppu_vbl_nmi 5/10 real (ratchet PASSING=01-05); ppu_scroll; cpu_ops; mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min is a ratchet (currently 1; ACCEPTANCE wants 7) — never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh; cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments. NOTES.md = per-increment history; this file = the playbook.
- Big increments time out (thrashing / output-limit / compactions) — keep increments tiny; investigate-only increments are fine.
- cargo clippy NOT clean — informational only, never a gate.

## Known gaps / dead ends
- blargg 15/16 (only 07-abs_xy). ppu_vbl_nmi 5/10: 06-suppression (lines 05-06 still NMI), 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire @261 dot0/1 while VBL flag set — not tick dot10; keep immediate-fire), 08-nmi_off_timing (tick dot10 fires before disable write @dot2/3), 09/10-even_odd (max_dot/even_frame @>=262 suspect).
- mario.nes renders partial: gray field + scattered red/green clusters (5-6 distinct colours, not a title screen). Known root causes: cartridge.rs:60 mapper formula (non-standard, mario.nes=0 not 32); mapper 32 static mapping stale. Milestone 2/3 not met.
- Milestone 4 BLOCKED: right@120 inert — game stuck in wait loop 0xc077-0xd712 (exits only when zp $20 != 0; JSR target 0xd328-0xd342 ROR-shifts the $0500-$0503 carry-chain timer, never zp $20; zp $20 only cleared). No emulator edit can exit it.
- Ratchets (blargg 9, ppu_vbl_nmi 01-05) exclude failing tests — green check.sh/verify.sh does NOT mean the tests pass; read --nocapture.
- COMPATIBILITY.md stale (ppu 4/10, blargg 9/16) — ratchet is authoritative.
