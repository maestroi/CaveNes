//! 2A03 APU (stub).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Apu {
    pub cycles: u64,
}

impl Apu {
    pub fn new() -> Self { Self { cycles: 0 } }
    pub fn reset(&mut self) {}
    pub fn tick(&mut self) {}
    pub fn read(&mut self, _addr: u16) -> u8 { 0 }
    pub fn write(&mut self, _addr: u16, _val: u8) {}
    pub fn irq_line(&self) -> bool { false }
}
