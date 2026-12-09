# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs — bus routing; step() = 1 CPU instr + 3 PPU ticks/cycle; render at scanline 240 dot 0. render_background: ppu.scroll (x=&0x1f, y=(>>8)&0x1f), nametable_base=(ctrl&0x03)*0x1000, eff_x/eff_y wrapped (%256/%240), background raw pixel 0-3 (no attr palette). render_sprites: mask bit1, size bit2 (0x04), priority bit5 (0x20), 0x10->CHR 0x1000, flip bits, palette 4+p*4+pixel, sprite-0 hit -> status 0x40. $4014 OAM DMA (256B, resets oam_addr); $2007 writes -> palette (addr>=0x3F00) else nametable.
- crates/nes-core/src/ppu/mod.rs — tick(): VBL 0x80 @241 dot1, nmi_pending @241 dot10 (ctrl&0x80 && !vbl_suppressed), 0x80 cleared @261 dot2, 0x40 cleared @240 dot0; max_dot=340 when !even_frame && mask&0x08 else 341; even_frame toggles @>=262. write() 0x0: immediate NMI fire (ctrl bit7 newly enabled + VBL flag set) — KEEP it (04-nmi_control depends); do NOT remove blindly. $2002 read @241 dot1: returns status with VBL cleared, sets vbl_suppressed. $2005/$2006: scroll_toggle/addr_toggle latches; scroll field separate from addr.
- crates/nes-core/src/cartridge.rs:60 — mapper formula `(data[6]>>4)|(data[7]&0xF0)` is non-standard (correct: `(data[6]>>4)|(data[7]<<4)`); mario.nes decodes to mapper 0, should be 32/IremG101. Known bug, unfixed; any fix must record the evidence/colour change.
- crates/nes-core/src/mapper/mod.rs — mappers 0/1/2/3/4/7/32 (IremG101 static, no bank switching).
- crates/nes-core/src/palette.rs — PALETTE (64 RGB), shared by CLI/desktop.
- crates/nes-cli/src/main.rs — --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks on PPU wrap to 0 after seeing >=240; write_ppm uses PALETTE directly; draw_frame masks &0x0f.
- Tests (crates/nes-core/tests/): nestest 8991/8991; blargg 15/16 real (only 07-abs_xy fails; PASSING=9 understates); ppu_vbl_nmi 5/10 real (PASSING=01-05; 06-10 still fail); ppu_scroll, cpu_ops, mapper_irq.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh — 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min ratchet (currently 1; ACCEPTANCE wants 7) — never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture — read real failures; ratchet PASSING excludes failing tests, so green verify.sh does NOT mean tests pass.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments. NOTES.md = per-increment history; this file = the playbook.
- Big increments time out (thrashing / output-limit / compactions) — keep increments tiny; investigate-only increments are fine.
- cargo clippy NOT a gate (warnings only); unused `read_ind`, unused `tracing-subscriber` in nes-desktop are pre-existing.

## Dead ends / known gaps
- 06-suppression: NMI fires at lines 05-06 (expected suppressed). 07-nmi_on_timing: early NMI from write() 0x0 immediate-fire @261 dot0/1 while VBL flag set — NOT tick dot10; keep immediate-fire. 08-nmi_off_timing: tick dot10 fires before disable write @dot2/3. 09/10-even_odd: suspect max_dot/even_frame @>=262.
- mario.nes renders partial (8 distinct colours, not a title screen): cartridge.rs:60 mapper-formula bug + mapper 32 static mapping. Milestones 2/3 unmet.
- Milestone 4 BLOCKED: right@120 inert — game stuck in wait loop 0xc077-0xd712 (exits only when zp $20 != 0; JSR target 0xd328-0xd342 ROR-shifts $0500-$0503 carry-chain timer, never zp $20; zp $20 only cleared). No emulator edit can exit it; start@90 vs start@90+right@120 frames identical.
- COMPATIBILITY.md kept honest (5/10 ppu, 15/16 blargg, evidence.min=1) but ratchets understate blargg (9 locked vs 15/16 real) — read --nocapture, not PASSING.
