# COMPATIBILITY
- CPU instruction tests: NOT RUN
- PPU tests: NOT RUN
- APU tests: NOT RUN
- Mapper tests: NOT RUN

## Conformance
- nestest: 36/8991 log lines match (crates/nes-core/tests/nestest.rs)
- blargg instr_test-v5 singles: 0/16 pass (crates/nes-core/tests/blargg.rs) — none pass; all 16 time out (CPU stuck in a loop early, e.g. 01-basics pc oscillates E77D-E782)
