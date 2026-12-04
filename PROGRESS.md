# PROGRESS
- Workspace compiles; 1 unit test passes (cartridge parse).
- CPU: official + unofficial opcodes; dead dups removed.
- PPU: registers, tick (3x CPU), NMI, CHR via mapper, nametables + mirroring, background+sprite rendering, palette storage.
- APU: minimal (registers + IRQ wiring). Controller: shift-register timing done.
- Mappers 0/1/2/3/4/7 partial; Mm3 IRQ wired.
- Latest commit: 3f33ee0
