# PLAN — NES emulator increments

One increment per session. Verify with `./scripts/check.sh` (prints only failures). Commit if green.

- [x] 1. Reproduce blargg instr_test-v5 failure (run test, capture pc oscillation)
- [x] 2. Diagnose the stuck loop (find opcode/state)
- [x] 3. Fix it; verify blargg passes
- [ ] 4. nestest: investigate 36/8991 mismatch
- [ ] 5. Fix nestest mismatch
- [ ] 6. APU output wiring (or defer with note)
- [ ] 7. Mapper IRQ wiring verification (Mm1/Mm3)
- [ ] 8. Hardware test ROMs: CPU/PPU/APU
- [ ] 9. Desktop frontend

Rules: one increment per session. If tests fail, stop and report — do not paper over.
