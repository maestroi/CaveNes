# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: bus routing; step() = 1 CPU instr + PPU cycles*3 ticks (:202); render at scanline 240/dot 0 (:218); render_background (eff_x/eff_y = (x+scroll)%256/%240, nametable_base=(ctrl&0x03)*0x1000, nametable_index mirroring, bit=7-(eff_x%8)); render_sprites (sprite_base=0x1000 when ctrl&0x10, size ctrl bit2, priority ctrl bit5, flip bits, palette 4+p*4+pixel, sprite-0 hit -> status 0x40); $4014 OAM DMA (256B, resets oam_addr); $2004 writes at oam_addr, wraps; $2007 write -> palette (addr>=0x3F00) else nametable.
- crates/nes-core/src/ppu/mod.rs: write() 0x0 immediate-fire (ctrl bit7 newly enabled while VBL flag set -> nmi_pending); separate scroll_toggle/addr_toggle for $2005/$2006; scroll stored separately from addr; read() $2002 @241 dot1 clears flag + sets vbl_suppressed; tick(): VBL flag @241 dot1, nmi_pending @241 dot10 (ctrl&0x80 && !vbl_suppressed), status 0x80 cleared @261 dot2, 0x40 cleared @240 dot0, max_dot=340 when !even_frame && mask&0x08 else 341, even_frame toggles >=262.
- crates/nes-core/src/cartridge.rs:60: mapper = (data[6]>>4)|(data[7]&0xF0) — mario.nes loads as mapper 0 (standard iNES formula (flags7<<4)|(flags6>>4)=32); honest flag in COMPATIBILITY.md. Do NOT "fix" without recording the evidence change.
- crates/nes-core/src/mapper/mod.rs: mappers 0/1/2/3/4/7/32 (IremG101=32, static). IremG101: bank_size=0x2000/mask 0x1fff (8KB banks vs mario's 2x16KB -> reset vector reads 0); cpu_write 0xB000-0xBFFF indexes chr_banks per-1KB; ppu_read addr>>10.
- crates/nes-cli/src/main.rs: --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks on PPU wrap 240->0 after seeing >=240 (saw_pre); write_ppm uses PALETTE directly (no &0x0f mask); draw_frame still masks &0x0f (stale).
- crates/nes-desktop/src/main.rs: keyboard via console.set_button (arrows, Z=B, X=A, Enter=Start, Right Shift=Select); SDL2 audio; palette mask &0x0f at :83 (stale).
- Tests (crates/nes-core/tests/): nestest (8991/8991); blargg 15/16 (only 07-abs_xy fails: 9C SYA abs,X / 9E SXA abs,Y); ppu_vbl_nmi 5/10 (PASSING=01-05); cpu_ops, mapper_irq, ppu_scroll ($2005 twice: high+low, asserts 0x0808). Harness: ROM -> step -> $6001..$6003 == DE B0 61, $6000 (0=pass, else fail); add to PASSING only after it passes.

## Commands
- ./verify.sh (check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh: 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min is a ratchet (currently 1) — never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture (per-test detail); --test blargg for the 15/16 check.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments; NOTES.md = history, LESSONS.md = this playbook.
- cargo clippy NOT clean — informational only, never a gate. Keep increments small.
- Render-time fixes are inert if scroll is 0 at render; verify with a real frame (sh scripts/evidence.sh) before claiming a fix.

## Known gaps / dead ends
- blargg 15/16 (only 07-abs_xy). ppu_vbl_nmi 5/10: 06-suppression (lines 05-06 still NMI), 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire @261 dot0/1 while flag set — NOT tick dot-10; do NOT remove immediate-fire blindly), 08-nmi_off_timing (tick dot-10 fires before disable write @dot2/3), 09/10-even_odd (max_dot/even_frame toggle @>=262 suspect).
- mario.nes: 8 distinct colours (evidence.min=1; ACCEPTANCE wants 7) — NOT a title screen (milestones 2/3 unmet). mapper 32 static mapping is wrong for mario (loads as 0); 8KB PRG banks mismatch 2x16KB. Either path needs a recorded evidence change first.
- Milestone 4 BLOCKED: right@120 inert — game stuck in wait loop 0xc077-0xd712 (exits only when zp $20 != 0; JSR target 0xd328-0xd342 ROR-shifts the $0500-$0503 carry-chain timer, never zp $20; zp $20 only cleared). No emulator edit can exit it.
- NMI DOES fire in the CLI run (traced: @241 dot10 -> handler pc 0xd5e1->0xc07d). CLI loop is frame-bounded (saw_pre), not the old 29780-instr loop.
