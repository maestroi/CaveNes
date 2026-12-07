# PLAN — NES emulator increments

Goal: all hardware test ROMs pass AND desktop renders a real game.
One increment per session. Verify with `./scripts/check.sh` (prints only failures). Commit if green.

- [x] 1. Desktop render fix: framebuffer stores palette indices (0-31); main.rs reads `palette[(idx*2).min(31)]` — wrong. Use `palette[idx] & 0x0f`. Verify mario.nes renders.
- [ ] 2. PPU vbl/NMI failures (test-roms/ppu_vbl_nmi): 01-vbl_basics (#5 $2002 mirror), 02-vbl_set_time (#1), 04-nmi_control (#3), 05-nmi_timing (#1), 06-suppression (#1), 07-nmi_on_timing (#1), 08-nmi_off_timing (#1), 09-even_odd_frames (#3), 10-even_odd_timing (#2). Fix $2002 mirror + NMI timing; 03-vbl_clear_time already passes.
- [ ] 3. APU failures (test-roms/apu_test): 1-len_ctr (#3), 2-len_table (#1), 3-irq_flag (#4), 4-jitter (#3), 5-len_timing (#3), 6-irq_flag_timing (#3), 7-dmc_basics (#2), 8-dmc_rates (timeout). Fix length counter, IRQ flag, DMC.
- [ ] 4. CPU blargg failures (test-roms/instr_test-v5): 03-immediate (6B ARR #n), 04-zero_page (E7 ISC z), 06-absolute (EF ISC abs), 08-ind_x (E3 ISC (z,X)), 09-ind_y (F3 ISC (z),Y), 05-zp_xy/07-abs_xy timeouts.
- [ ] 5. cpu_timing_test: screen-only ROM, no $6000 status — add a screen-based check or document deferral.
- [ ] 6. Desktop: verify mario.nes renders a real game (screenshot/manual check), update COMPATIBILITY.md with real results.

Rules: one increment per session. If tests fail, stop and report — do not paper over.
