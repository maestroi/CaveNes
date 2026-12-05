# COMPATIBILITY
- CPU instruction tests: blargg instr_test-v5 (crates/nes-core/tests/blargg.rs)
- PPU tests: NOT RUN
- APU tests: NOT RUN
- Mapper tests: NOT RUN

## Conformance
- nestest: 6351/8991 log lines match (crates/nes-core/tests/nestest.rs)
- blargg instr_test-v5 singles: 9/16 pass (crates/nes-core/tests/blargg.rs): 01-basics, 02-implied, 10-branches, 11-stack, 12-jmp_jsr, 13-rts, 14-rti, 15-brk, 16-special — remaining failures: 03-immediate (6B ARR #n), 04-zero_page (E7 ISC z), 06-absolute (EF ISC abs), 08-ind_x (E3 ISC (z,X)), 09-ind_y (F3 ISC (z),Y), 05-zp_xy/07-abs_xy timeout
