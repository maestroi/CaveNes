# NEXT_TASK
- Task: PPU rendering (background + sprites).
- Files: crates/nes-core/src/ppu/mod.rs, console.rs
- State: PPU registers/tick/NMI wired; CHR read/write via mapper; controller shift-register done; CPU unofficial dups removed.
- Next: implement background rendering into framebuffer (tile fetch via mapper CHR, palette, nametable select).
- Verify: cargo check --workspace && cargo test --workspace
