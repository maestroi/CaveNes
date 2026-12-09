## R2a (and anything about the mapper or a black picture)
Facts checked by hand, do not re-derive them:
- roms/mario.nes header bytes 6 and 7 are 0x01 and 0x02, so it is mapper 0 (NROM). IremG101 / mapper 32 is NOT used by this ROM; do not touch mapper/mod.rs for it.
- The only correct mapper formula is `(data[6] >> 4) as u16 | (data[7] & 0xF0) as u16` (crates/nes-core/src/cartridge.rs:60). Check that line first: if it reads `data[7] << 4`, it is wrong (gives 32) and must be restored. Never change it back.
- After that, R1 says nametables and palette stay all zero although the game runs 300 frames. So the question is whether the CPU writes to $2006/$2007 ever reach `console.nametables` and `console.palette` (see Console::write and Console::read in console.rs, and how PPU address writes are handled in ppu/mod.rs). Prove it by printing the first few $2007 writes (address and value) in a throwaway eprintln, then fix what you find in one edit.
- Evidence rule: a fix is only done when `sh scripts/evidence.sh` reports more colours than before. Paste the before and after lines.

## T1-parked (Tier 2 parked)
Tier 1 is NOT met, and Tier 2 is parked. GOAL.md says accuracy work (blargg ppu_vbl_nmi, instr_test, cpu_timing, apu) starts only after Tier 1 is verified. The evidence gate (>= N distinct colours) passes on a broken frame: a real render of roms/mario.nes after 300 frames with Start at frame 90 shows platform shapes on a red dithered noise background, not a title screen or level 1-1. Do not plan, pick up or re-add Tier 2 or blargg timing items, and do not re-add the blocked ones as new approaches. Plan only Tier 1 work. Judge the rendered frame honestly (inspect the real pixels or tiles; a colour count proves nothing) and find the cause yourself.

## T1-m23b.1

Root cause (console.rs:122-129, `nametable_index` Vertical arm):
the landed fix is
```rust
let i = offset & 0x0fff; if i >= 0x800 { i - 0x800 } else { i }
```
which is NOT correct NES Vertical mirroring for 2KB nametables. It maps 0x2400-0x27ff (offset 0x400-0x7ff) and 0x2c00-0x2fff (offset 0xc00-0xfff) BOTH into idx 0x400-0x7ff (nt0's upper half), instead of 0x2400/0x2c00 -> nt1 (idx 0x800-0xbff). 0x2000/0x2800 -> nt0 is right, everything else is wrong. The increment text (`offset & 0x1fff` -> `offset & 0x0fff`) is stale: the landed Vertical arm already contains `0x0fff`; a plain `offset & 0x0fff` (what attempts 1/3 applied) is wrong and sends the game's populated region to idx 0x800, which render never reads.

Exact edit — replace the Vertical arm only:
```rust
// Vertical: 0x2000/0x2800 -> nt0 (idx 0..0x3ff); 0x2400/0x2c00 -> nt1 (idx 0x800..0xbff)
crate::cartridge::Mirroring::Vertical => {
    let i = offset & 0x0fff;
    if (i >= 0x400 && i < 0x800) || i >= 0xc00 { 0x800 + (i & 0x3ff) } else { i & 0x3ff }
},
```
This gives: offset 0x000-0x3ff -> 0..0x3ff; 0x400-0x7ff -> 0x800..0xbff; 0x800-0xbff -> 0..0x3ff; 0xc00-0xfff -> 0x800..0xbff. Correct for 2KB Vertical mirroring. Do NOT also touch render_background (T1-m23b.2 is the next increment, not this one), do NOT touch mapper/mod.rs.

CRITICAL pitfall: the game writes ppu.addr=0x2800 (nametable_write(0x4800), console.rs:85) -> offset 0x2800, which is OUT of the valid 4KB nametable range. The `i & 0x0fff` mask first collapses it to 0x0800, and the `(i >= 0x400 && i < 0x800) || i >= 0xc00` test then fails -> idx = 0x0800 & 0x3ff = 0. So the game's populated region stays at idx 0..0x3ff and render (reads idx 0..0x3ff) keeps reading it. Do NOT replace the mask with a bare `offset & 0x0fff` (attempts 1/3) — the game's writes land at idx 0x800 and the frame goes empty; do NOT use an unmasked correct-mapping formula (e.g. `0x400 + offset`) — it computes idx 0x2c00 for this address and panics (vec is 4096 bytes).

Verify: `cargo test -p nes-core` (expect all suites ok; ppu_scroll passes because it uses Horizontal mirroring, not Vertical) then `sh scripts/evidence.sh` (expect `evidence: 8 distinct colours ... (required >= 7)`, unchanged — the frame must not go empty; tile 0x24's CHR row 0 is transparent so 8 colours is expected). Do NOT lower evidence.min.

Dead ends from NOTES.md to avoid: (a) plain `offset & 0x0fff` mask — rejected twice (attempts 1, 3); (b) `offset & 0x03ff` — rejected (aliases all four halves onto nt0, last-write-wins); (c) render_background base edit `(ctrl & 0x03) * 0x1000` -> `* 0x0800` is the NEXT increment (T1-m23b.2), not this one; (d) do not touch mapper/mod.rs (mapper 0/NROM for mario.nes); (e) ppu_scroll/Horizontal arm untouched.
