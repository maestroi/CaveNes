# CaveNES architecture
- Console owns Cpu, Ppu, Apu, Mapper, Controller. Bus routing in console.rs.
- CPU: 2A03 (6502), execute.rs dispatches opcode -> cycles. step.rs handles interrupts.
- PPU: 2C02 stub (registers/framebuffer not yet implemented).
- APU: 2A03 stub.
- Mapper: enum over Nrom/Mm1/UxRom/CnRom/Mm3/AxRom; cpu_read/write + ppu_read/write.
- Controller: simple button state, no shift-register timing yet.
- Console::step: cpu.step, ppu.tick, apu.tick, mapper.tick, wire mapper IRQ.
