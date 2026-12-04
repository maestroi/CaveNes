# NEXT_TASK
- Task: hardware test ROMs / APU output.
- Files: crates/nes-core/src/apu/mod.rs, crates/nes-cli/src/main.rs
- State: PPU background+sprites+palette done; nametables+mirroring done; controller shift-register done; CPU unofficial dups removed; Mm3 IRQ wired; APU compact channels (no audio output).
- Next: wire APU output (or defer), run hardware test ROMs.
- Verify: cargo check --workspace && cargo test --workspace
