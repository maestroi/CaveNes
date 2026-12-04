# NEXT_TASK
- Task: PPU sprite rendering + palette.
- Files: crates/nes-core/src/console.rs, crates/nes-core/src/ppu/mod.rs
- State: background rendering done; nametables + mirroring done; CHR via mapper; controller shift-register done; CPU unofficial dups removed.
- Next: sprite rendering (OAM, 8x8/8x16, palette) + palette lookup in framebuffer.
- Verify: cargo check --workspace && cargo test --workspace
