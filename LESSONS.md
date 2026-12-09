# CaveNES playbook

## Where things live
- crates/nes-core/src/console.rs: bus routing; $2007 write -> palette (addr>=0x3F00) else nametable (0x2000+addr); step() = 1 CPU instr + PPU cycles*3 ticks; render at scanline 240/dot 0 (console.rs:218); render_background (eff_x=(x+scroll_x)%256, bit=7-(eff_x%8), nametable_base=(ctrl&0x03)*0x1000, nametable_index mirroring); render_sprites (sprite_base=0x1000 when ctrl&0x10, bit=7-(pixel_idx%8), mask bit1, size ctrl bit2, priority ctrl bit5, flip bits, palette 4+p*4+pixel, sprite-0 hit -> status 0x40); $4014 OAM DMA (256B, resets oam_addr); $2004 writes at oam_addr, wraps.
- crates/nes-core/src/ppu/mod.rs: write() 0x0 immediate-fire (ctrl bit7 enabled while VBL flag set -> nmi_pending); separate scroll_toggle/addr_toggle for $2005/$2006; tick(): VBL flag @241 dot1, nmi_pending @241 dot10 (ctrl bit7 && !vbl_suppressed), status cleared @261 dot2, sprite-0 hit cleared @240 dot0, max_dot=340 when !even_frame && mask&0x08 else 341, even_frame toggles >=262; read() $2002 @241 dot1 clears flag + sets vbl_suppressed.
- crates/nes-core/src/cartridge.rs:60: mapper = (data[6]>>4)|(data[7]&0xF0) — mario.nes loads as mapper 0 (flagged WRONG vs standard iNES formula (flags7<<4)|(flags6>>4)=32; honest flag in COMPATIBILITY.md). Do NOT "fix" without recording the evidence change (7 -> 5 colours).
- crates/nes-core/src/mapper/mod.rs: mappers 0/1/2/3/4/7/32 (IremG101=32, static). IremG101: cpu_read bank_size=0x2000/mask 0x1fff (8KB banks — mario.nes is 2x16KB, so reset vector reads 0); cpu_write 0xB000-0xBFFF indexes chr_banks via (addr&0x0fff)>>10 (1KB banks); ppu_read addr>>10.
- crates/nes-cli/src/main.rs: --frames/--screenshot/--press btn@frame (held 5fr)/--tui/--tui-once/--wav; frame loop breaks when PPU wraps scanline 240->0 after seeing scanline>=240 (saw_pre); write_ppm drops the &0x0f mask (palette 6-bit); draw_frame still masks &0x0f (stale).
- crates/nes-desktop/src/main.rs: keyboard via console.set_button (arrows, Z=B, X=A, Enter=Start, Right Shift=Select); SDL2 audio; palette mask &0x0f at :83 (stale).
- Tests (crates/nes-core/tests/): nestest (8991/8991); blargg 15/16 (only 07-abs_xy fails: 9C SYA abs,X / 9E SXA abs,Y); ppu_vbl_nmi 5/10 (PASSING=01-05); cpu_ops, mapper_irq, ppu_scroll (writes $2005 twice: high+low, asserts 0x0808). Harness: ROM -> step -> $6001..$6003 == DE B0 61, $6000 (0=pass, 0x80/0x81=running, else fail); add to PASSING only after it passes.

## Commands
- ./verify.sh (cargo check + test + evidence gate); ./scripts/check.sh (failures only); cargo test --workspace.
- sh scripts/evidence.sh: 300-frame mario.nes (Start@90), distinct-colour gate; evidence.min is a ratchet (currently 1), never lower it.
- cargo run -p nes-cli -- <rom> [--frames N] [--screenshot out.ppm] [--press btn@frame] [--tui] [--tui-once] [--wav out.wav]; scripts/mario.sh.
- cargo test -p nes-core --test ppu_vbl_nmi -- --nocapture (per-test detail); --test blargg for the 15/16 check.

## Conventions
- One function/edit per increment; investigate first (record exact failing line/dot in NOTES.md), then fix; commit verified increments; NOTES.md = history, this file = playbook.
- cargo clippy NOT clean — informational only, never a gate. Keep increments small.
- Render-time rasterizer fixes are inert if scroll is 0 at render; verify with a real frame (sh scripts/evidence.sh) before claiming a fix.
- Render happens at scanline 240/dot 0; a fix that changes state earlier in the frame still needs the frame to be re-checked.

## Known gaps / dead ends
- blargg 15/16 (only 07-abs_xy); ppu_vbl_nmi 5/10: 06-suppression (lines 05-06 still NMI), 07-nmi_on_timing (early NMI from write() 0x0 immediate-fire @261 dot0/1 while flag set — NOT tick dot-10; do NOT remove the immediate-fire path blindly), 08-nmi_off_timing, 09/10-even_odd (max_dot/even_frame toggle @>=262 suspect).
- mario.nes: evidence gate green at 8 distinct colours (required >= 1; ACCEPTANCE wants 7) — NOT a title screen (milestones 2/3 unmet). CLI mask fixed; TUI/desktop still mask 0x0f.
- right@120 inert: game stuck in wait loop 0xc077-0xd712 (zp $20 never set; JSR target 0xd328 right-shifts a 4-byte timer at $0500-$0503, never zp $20); milestone 4 unmet.
- NMI DOES fire in the CLI run (traced: NMI set @241 dot10 -> handler pc 0xd5e1->0xc07d).
- mapper 32/IremG101 static mapping is NOT mario's actual mapper (mario loads as mapper 0); the 8KB PRG bank size also mismatches mario's 2x16KB PRG (reset vector reads 0). Either path needs a recorded evidence change before "fixing".
