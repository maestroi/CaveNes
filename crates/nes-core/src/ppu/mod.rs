//! 2C02 PPU (stub).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ppu {
    pub cycles: u64,
}

impl Ppu {
    pub fn new() -> Self { Self { cycles: 0 } }
    pub fn reset(&mut self) {}
    pub fn tick(&mut self) {}
    pub fn read(&mut self, _addr: u16) -> u8 { 0 }
    pub fn write(&mut self, _addr: u16, _val: u8) {}
    pub fn nmi_line(&self) -> bool { false }
}
