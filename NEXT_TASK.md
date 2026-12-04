# NEXT_TASK
- Task: APU (2A03) full implementation.
- Files: crates/nes-core/src/apu/mod.rs
- State: PPU background+sprites+palette done; nametables+mirroring done; controller shift-register done; CPU unofficial dups removed; Mm3 IRQ wired; APU minimal (registers + IRQ).
- Next: implement 2A03 channels (triangle/square/noise/DMC) or defer to hardware test ROMs.
- Verify: cargo check --workspace && cargo test --workspace
