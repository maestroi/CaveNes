# COMPATIBILITY
- CPU instruction tests: blargg instr_test-v5 (crates/nes-core/tests/blargg.rs)
- PPU tests: RUN (test-roms/ppu_vbl_nmi) — 1/10 pass
- APU tests: NOT RUN (test-roms/apu_test) — no harness; 0/8 pass
- Mapper tests: NOT RUN

## Conformance
- nestest: 8991/8991 log lines match (crates/nes-core/tests/nestest.rs)
- blargg instr_test-v5 singles: 9/16 pass (crates/nes-core/tests/blargg.rs): 01-basics, 02-implied, 10-branches, 11-stack, 12-jmp_jsr, 13-rts, 14-rti, 15-brk, 16-special — remaining failures: 03-immediate (6B ARR #n), 04-zero_page (E7 ISC z), 06-absolute (EF ISC abs), 08-ind_x (E3 ISC (z,X)), 09-ind_y (F3 ISC (z),Y), 05-zp_xy/07-abs_xy timeout

## Hardware test ROMs (test-roms/, run via $6000 protocol)
- cpu_timing_test: timeout (screen-only ROM, no $6000 status)
- ppu_vbl_nmi: 03-vbl_clear_time passes; 01-vbl_basics (#5 $2002 mirror), 02-vbl_set_time (#1), 04-nmi_control (#3), 05-nmi_timing (#1), 06-suppression (#1), 07-nmi_on_timing (#1), 08-nmi_off_timing (#1), 09-even_odd_frames (#3), 10-even_odd_timing (#2) fail
- apu_test: 1-len_ctr (#3), 2-len_table (#1), 3-irq_flag (#4), 4-jitter (#3), 5-len_timing (#3), 6-irq_flag_timing (#3), 7-dmc_basics (#2) fail; 8-dmc_rates timeout

## Tier 1 (playable mario.nes) — 2026-12-08
- mario.nes loads (mapper 32 IremG101, static PRG/CHR, no bank switching) and runs 300 frames (~33.7M cycles).
- Renders: NOT a real game — 300-frame screenshot has 1 distinct colour (blank/near-black). Title screen / level 1-1 scenery NOT achieved.
- Playable: NO — no visible game output; controller input wired (--press, desktop keyboard) but nothing renders.
- Not working: mapper 32 bank switching (static mapping only); PPU/CPU accuracy gaps above.
