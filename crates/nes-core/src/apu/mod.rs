//! 2A03 APU (minimal).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Apu {
    pub cycles: u64,
    pub regs: [u8; 32], // 0x4000-0x401f
    pub irq_line: bool,
}

impl Apu {
    pub fn new() -> Self {
        Self { cycles: 0, regs: [0u8; 32], irq_line: false }
    }
    pub fn reset(&mut self) {
        self.cycles = 0;
        self.regs = [0u8; 32];
        self.irq_line = false;
    }
    pub fn tick(&mut self) {
        self.cycles += 1;
    }
    pub fn read(&mut self, addr: u16) -> u8 {
        if addr == 0x4015 {
            let v = self.regs[0x15];
            self.irq_line = false;
            v
        } else {
            0
        }
    }
    pub fn write(&mut self, addr: u16, val: u8) {
        if addr >= 0x4000 && addr <= 0x4015 {
            self.regs[(addr - 0x4000) as usize] = val;
        }
    }
    pub fn irq_line(&self) -> bool { self.irq_line }
}
