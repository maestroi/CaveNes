# NEXT_TASK
- Task: APU (2A03) implementation.
- Files: crates/nes-core/src/apu/mod.rs
- State: PPU background+sprites+palette done; nametables+mirroring done; controller shift-register done; CPU unofficial dups removed; Mm3 IRQ wired.
- Next: implement 2A03 APU (triangle/square/noise/DMC) or at least register handling + tick.
- Verify: cargo check --workspace && cargo test --workspace
