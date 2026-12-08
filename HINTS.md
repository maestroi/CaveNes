## R2a (and anything about the mapper or a black picture)
Facts checked by hand, do not re-derive them:
- roms/mario.nes header bytes 6 and 7 are 0x01 and 0x02, so it is mapper 0 (NROM). IremG101 / mapper 32 is NOT used by this ROM; do not touch mapper/mod.rs for it.
- The only correct mapper formula is `(data[6] >> 4) as u16 | (data[7] & 0xF0) as u16` (crates/nes-core/src/cartridge.rs:60). Check that line first: if it reads `data[7] << 4`, it is wrong (gives 32) and must be restored. Never change it back.
- After that, R1 says nametables and palette stay all zero although the game runs 300 frames. So the question is whether the CPU writes to $2006/$2007 ever reach `console.nametables` and `console.palette` (see Console::write and Console::read in console.rs, and how PPU address writes are handled in ppu/mod.rs). Prove it by printing the first few $2007 writes (address and value) in a throwaway eprintln, then fix what you find in one edit.
- Evidence rule: a fix is only done when `sh scripts/evidence.sh` reports more colours than before. Paste the before and after lines.

## T1-parked (Tier 2 parked)
Tier 1 is NOT met, and Tier 2 is parked. GOAL.md says accuracy work (blargg ppu_vbl_nmi, instr_test, cpu_timing, apu) starts only after Tier 1 is verified. The evidence gate (>= N distinct colours) passes on a broken frame: a real render of roms/mario.nes after 300 frames with Start at frame 90 shows platform shapes on a red dithered noise background, not a title screen or level 1-1. Do not plan, pick up or re-add Tier 2 or blargg timing items, and do not re-add the blocked ones as new approaches. Plan only Tier 1 work. Judge the rendered frame honestly (inspect the real pixels or tiles; a colour count proves nothing) and find the cause yourself.
