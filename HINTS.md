## R2a (and anything about the mapper or a black picture)
Facts checked by hand, do not re-derive them:
- roms/mario.nes header bytes 6 and 7 are 0x01 and 0x02, so it is mapper 0 (NROM). IremG101 / mapper 32 is NOT used by this ROM; do not touch mapper/mod.rs for it.
- The only correct mapper formula is `(data[6] >> 4) as u16 | (data[7] & 0xF0) as u16` (crates/nes-core/src/cartridge.rs:60). Check that line first: if it reads `data[7] << 4`, it is wrong (gives 32) and must be restored. Never change it back.
- After that, R1 says nametables and palette stay all zero although the game runs 300 frames. So the question is whether the CPU writes to $2006/$2007 ever reach `console.nametables` and `console.palette` (see Console::write and Console::read in console.rs, and how PPU address writes are handled in ppu/mod.rs). Prove it by printing the first few $2007 writes (address and value) in a throwaway eprintln, then fix what you find in one edit.
- Evidence rule: a fix is only done when `sh scripts/evidence.sh` reports more colours than before. Paste the before and after lines.

## T1-parked (Tier 2 parked)
Tier 1 is NOT met, and Tier 2 is parked. GOAL.md says accuracy work (blargg ppu_vbl_nmi, instr_test, cpu_timing, apu) starts only after Tier 1 is verified. The evidence gate (>= N distinct colours) passes on a broken frame: a real render of roms/mario.nes after 300 frames with Start at frame 90 shows platform shapes on a red dithered noise background, not a title screen or level 1-1. Do not plan, pick up or re-add Tier 2 or blargg timing items, and do not re-add the blocked ones as new approaches. Plan only Tier 1 work. Judge the rendered frame honestly (inspect the real pixels or tiles; a colour count proves nothing) and find the cause yourself.

## T1-m23b.1

Root cause (console.rs:122-130, `nametable_index` Vertical arm):
the increment text (`offset & 0x1fff` -> `offset & 0x0fff`) is STALE. The landed code is already correct for 2KB Vertical mirroring:

```rust
// Vertical: 0x2000/0x2800 -> nt0; 0x2400/0x2C00 -> nt1 (2KB tables).
let i = offset & 0x0fff;
if (i >= 0x400 && i < 0x800) || i >= 0xc00 { 0x800 + (i & 0x3ff) } else { i & 0x3ff }
```

It maps offset 0x000-0x3ff -> 0..0x3ff; 0x400-0x7ff -> 0x800..0xbff; 0x800-0xbff -> 0..0x3ff; 0xc00-0xfff -> 0x800..0xbff. This is the correct 2KB Vertical mapping; DO NOT re-apply the increment's stale text. The game's populated region (ppu.addr=0x2800 -> nametable_write(0x4800)) lands at idx 0..0x3ff and stays readable by render_background (ctrl=0x90 -> base 0). Do NOT touch render_background base (that is T1-m23b.2, next increment) or mapper/mod.rs.

No emulator edit makes the frame a title screen. After 300 frames (start@90): ctrl=0x90, mask=0x1e, scroll=0x0000, nametable_nz=973 (all in idx 0..0x3ff), palette_nz=32, oam_nz=253 (62 sprites at y=0xf4, all off-screen), top tile 0x24 with CHR rows verified identical to ROM. The game never exits the boot/attract wait loop 0xc077-0xd712 (pc=0xc077 at frame 299; zp $20 set by NMI handler 0xc0a7 but re-cleared by the boot routine 0xc051; loop exit flag in the $0500-$0503 right-shift chain never lands). This is game-side, not an emulator bug.

Exact verify command (both must pass; record the before/after lines):
```
cargo test -p nes-core
sh scripts/evidence.sh
```
Expected: all test suites ok (ppu_scroll + ppu_vbl_nmi pass); `evidence: 8 distinct colours in the mario frame (required >= 7)`, exit 0 — unchanged, NOT >8. Do NOT lower evidence.min (ratchet).

Do NOT mark T1-m23b.1 met without a real title-screen render: the frame census stays 8 triples (006800 x19885, e4e4e4 x14501, fc0000 x13596, 000000 x13437, +4 rare) — a dithered gray/red/black field, not a title screen. Milestones 2/3 remain unmet and honestly unclaimed.

Pitfalls / dead ends (do not repeat):
(a) plain `offset & 0x0fff` mask (attempts 1/3) — sends the game's 0x2800 write to idx 0x800, which render never reads -> frame goes empty;
(b) `offset & 0x03ff` — aliases all four halves onto nt0 (last-write-wins);
(c) render_background base `(ctrl & 0x03) * 0x1000` -> `* 0x0800` is the NEXT increment (T1-m23b.2), not this one;
(d) do not touch mapper/mod.rs (mario.nes is mapper 0/NROM);
(e) ppu_scroll / Horizontal arm untouched;
(f) no unmasked formula (e.g. `0x400 + offset`) — computes idx 0x2c00 for this address and panics (vec is 4096 bytes).
