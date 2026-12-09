# COMPATIBILITY
- CPU instruction tests: blargg instr_test-v5 (crates/nes-core/tests/blargg.rs)
- PPU tests: RUN (test-roms/ppu_vbl_nmi) — 4/10 pass
- APU tests: NOT RUN (test-roms/apu_test) — no harness; 0/8 pass
- Mapper tests: NOT RUN

## Conformance
- nestest: 8991/8991 log lines match (crates/nes-core/tests/nestest.rs)
- blargg instr_test-v5 singles: 15/16 pass (crates/nes-core/tests/blargg.rs): 01-basics, 02-implied, 03-immediate, 04-zero_page, 05-zp_xy, 06-absolute, 08-ind_x, 09-ind_y, 10-branches, 11-stack, 12-jmp_jsr, 13-rts, 14-rti, 15-brk, 16-special — only failure: 07-abs_xy (E3/9C SYA abs,X / F3/9E SXA abs,Y, code 0x01). Note: the ratchet PASSING list (9 names) understates the real 15/16 — it asserts only 01,02,10-16.

## Hardware test ROMs (test-roms/, run via $6000 protocol)
- cpu_timing_test: timeout (screen-only ROM, no $6000 status)
- ppu_vbl_nmi: 4/10 pass — 01-vbl_basics, 02-vbl_set_time, 03-vbl_clear_time, 04-nmi_control pass; 05-nmi_timing, 06-suppression, 07-nmi_on_timing, 08-nmi_off_timing, 09-even_odd_frames, 10-even_odd_timing fail
- apu_test: 1-len_ctr (#3), 2-len_table (#1), 3-irq_flag (#4), 4-jitter (#3), 5-len_timing (#3), 6-irq_flag_timing (#3), 7-dmc_basics (#2) fail; 8-dmc_rates timeout

## Tier 1 (playable mario.nes) — 2026-12-08
- mario.nes loads as mapper 0/NROM per the current loader: header flags6=0x01/flags7=0x02 decodes to mapper 32 per the standard iNES formula (flags7<<4)|(flags6>>4) — flagged honestly; the current loader uses (flags6>>4)|(flags7&0xF0) = 0 and does NOT implement mapper 32. Runs 300 frames (~33.7M cycles).
- Renders: NOT a real game — 300-frame screenshot has 6 distinct colours (partial/broken render: gray field with scattered red/green shapes). Title screen / level 1-1 scenery NOT achieved.
- Playable: NO — controller input wired (--press, desktop keyboard) but nothing renders.
- Not working: mapper 32/IremG101 bank switching (static mapper 0 mapping instead); PPU/CPU accuracy gaps above.
