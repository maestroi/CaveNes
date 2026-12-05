Added blargg instr_test-v5 harness (crates/nes-core/tests/blargg.rs) + ratchet.
- .gitignore: removed `test-roms/` line; downloaded 16 ROMs to test-roms/instr_test-v5/ (hashes verified).
- Harness: loads ROM, steps up to 60*29780, checks $6001-$6003 == DE B0 61 every 29780 steps, reads $6000 status (0=pass, 0x80/0x81=running, else fail with $6004 text).
- Result: 0/16 pass — all time out; CPU is broken (nestest 36/8991; 01-basics pc oscillates E77D-E782). PASSING list is empty.
- Do NOT fix emulator in this task; next task should fix CPU (nestest mismatch at line 37, STA $01 P mismatch) then re-run blargg ratchet.
