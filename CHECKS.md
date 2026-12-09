# Ground-truth checks (passing 2026-12-09)
- **evidence gate**: `sh scripts/evidence.sh` — 8 distinct colours in the mario frame, required >= 7 (frame is partial/broken; count gate is not a real render)
- **nestest official opcodes**: `cargo test -p nes-core --test nestest` — 8991/8991 log lines match
- **blargg instr_test-v5 (ratchet)**: `cargo test -p nes-core --test blargg` — ratchet PASSING (01,02,10-16) green; real singles 15/16 (only 07-abs_xy fails)
- **ppu_vbl_nmi (ratchet)**: `cargo test -p nes-core --test ppu_vbl_nmi` — ratchet PASSING (01-05) green; real singles 5/10 (06-10 fail, Tier 2 parked)
