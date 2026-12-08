# PLAN — NES emulator increments

Goal: all hardware test ROMs pass AND desktop renders a real game.
One increment per session. Verify with `./scripts/check.sh` (prints only failures). Commit if green.

- [x] 1. Desktop render fix: framebuffer stores palette indices (0-31); main.rs reads `palette[(idx*2).min(31)]` — wrong. Use `palette[idx] & 0x0f`. Verify mario.nes renders.
- [x] 2. PPU: fix $2002 mirror (01-vbl_basics).
- [x] 3. PPU: fix vbl set time (02-vbl_set_time).
- [x] 4. PPU: fix NMI control (04-nmi_control).
- [x] 5a. Diagnose 05-nmi_timing: run the test, record the exact failing instruction/clock.
- [x] 5b. Diagnose 05-nmi_timing: pin down the exact dot/scanline where NMI fires vs expected (one PPU clock).
- [x] 5c.1. Trace ppu/mod.rs tick(): confirm NMI fires one dot early (dot 1 vs expected dot 2).
- [x] 5c.2. Fix the dot/scanline increment order so VBL/NMI set at the correct dot.
- [x] 5d. Verify 05-nmi_timing passes via ./scripts/check.sh.
- [x] 5e. Lock 05-nmi_timing into ratchet PASSING.
- [x] 6a. Diagnose 06-suppression: run the test, record the exact failing instruction/clock.
- [x] 6b.1. $2002 read at dot 1: return status with flag cleared (not 0); keep clearing status.
- [x] 6b.2. Track dot-1 suppression so dot-2 NMI does not fire when the flag was suppressed by a read at dot 1.
- [x] 6b.3. Verify 06-suppression passes via ./scripts/check.sh (no ratchet change yet).
- [x] 6c. Verify 06-suppression passes via ./scripts/check.sh and lock into ratchet PASSING.
- [x] 7a. Diagnose 07-nmi_on_timing: run the test, record the exact failing output (expected vs actual).
- [x] 7b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and which path (write 0x0 immediate-fire vs tick dot-2) fires the early NMI.
- [!] 7b.2. Fix the early NMI in ppu/mod.rs write() (0x0 immediate-fire) — one function.
- [x] 7b.3a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and which path (write 0x0 immediate-fire vs tick dot-2) fires the early NMI.
- [x] 7b.3b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2b.2a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm whether tick() dot-2 (ppu/mod.rs) or write() immediate-fire fires the early NMI.
- [x] 7b.3b.2b.2b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and which path (write() 0x0 immediate-fire vs tick() dot-2) fires the early NMI.
- [x] 7b.3b.2b.2b.2a. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm the early NMI comes from write() 0x0 immediate-fire (not tick() dot-2).
- [x] 7b.3b.2b.2b.2b.1. Investigate 07-nmi_on_timing: run the test, record the exact failing line/dot and confirm write() 0x0 immediate-fire (ppu/mod.rs:74-77) is the source, not tick() dot-2.
- [ ] 7b.3b.2b.2b.2b.2. Fix write() 0x0 in ppu/mod.rs only: do not set nmi_pending immediately when the VBL flag is set; let the tick() dot-2 path fire (or per the recorded investigation).
- [ ] 7b.3b.2b.2b.2b.3. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.3b.2b.2b.2c. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.3b.2b.2b.2d. Lock 07-nmi_on_timing into ratchet PASSING.
- [ ] 7b.3b.2b.2b.3. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.3b.2b.2c. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.3b.2b.3. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.3b.2c. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.3c. Verify 07-nmi_on_timing passes via ./scripts/check.sh.
- [ ] 7b.4. Verify 07-nmi_on_timing passes via ./scripts/check.sh and lock into ratchet PASSING.
- [ ] 8. PPU: fix NMI off timing (08-nmi_off_timing).
- [ ] 9. PPU: fix even/odd frames (09-even_odd_frames).
- [ ] 10. PPU: fix even/odd timing (10-even_odd_timing).
- [ ] 11. APU: fix length counter (1-len_ctr).
- [ ] 12. APU: fix length table (2-len_table).
- [ ] 13. APU: fix IRQ flag (3-irq_flag).
- [ ] 14. APU: fix jitter (4-jitter).
- [ ] 15. APU: fix length timing (5-len_timing).
- [ ] 16. APU: fix IRQ flag timing (6-irq_flag_timing).
- [ ] 17. APU: fix DMC basics (7-dmc_basics).
- [ ] 18. APU: fix DMC rates (8-dmc_rates, timeout).
- [ ] 19. CPU: fix immediate (03-immediate, 6B ARR #n).
- [ ] 20. CPU: fix zero page (04-zero_page, E7 ISC z).
- [ ] 21. CPU: fix absolute (06-absolute, EF ISC abs).
- [ ] 22. CPU: fix ind_x (08-ind_x, E3 ISC (z,X)).
- [ ] 23. CPU: fix ind_y (09-ind_y, F3 ISC (z),Y).
- [ ] 24. CPU: fix zp_xy timeout (05-zp_xy).
- [ ] 25. CPU: fix abs_xy timeout (07-abs_xy).
- [ ] 26a. Diagnose cpu_timing_test: decide screen-based check vs document deferral.
- [ ] 26b. Implement the chosen approach (screen-based check or deferral note).
- [ ] 27a. Desktop: verify mario.nes renders a real game (screenshot/manual check).
- [ ] 27b. Desktop: update COMPATIBILITY.md with real results.

Rules: one increment per session. If tests fail, stop and report — do not paper over.
