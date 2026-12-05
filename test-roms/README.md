# Test ROMs

Freely distributed NES accuracy test ROMs, vendored from
https://github.com/christopherpow/nes-test-roms (master). Commercial ROMs go in
`roms/` (gitignored) and must never be committed.

| Path | Author | Checks | Result |
|---|---|---|---|
| `nestest.nes` + `nestest.log` | kevtris | CPU, incl. unofficial opcodes | Start PC at `$C000`, compare trace line by line with `nestest.log` |
| `instr_test-v5/*.nes` | blargg | Every 6502 instruction | `$6000` status (see below) |
| `cpu_timing_test/cpu_timing_test.nes` | blargg | Instruction cycle counts | Screen only (no `$6000`) |
| `ppu_vbl_nmi/*.nes` | blargg | VBlank flag / NMI timing | `$6000` status |
| `apu_test/*.nes` | blargg | Length counter, IRQ, DMC | `$6000` status |

All single ROMs are mapper 0 (NROM).

blargg `$6000` protocol: `$6001-$6003` = `DE B0 61` once the test is running;
`$6000` = `$80` while running, `$81` = reset requested, otherwise the final
result code (`$00` = pass). A zero-terminated text message starts at `$6004`.
Each directory's `readme.txt` is the upstream documentation.
