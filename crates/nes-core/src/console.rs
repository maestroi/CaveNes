//! Console: owns CPU/PPU/APU/Mapper/Controller and routes bus accesses.

use crate::apu::Apu;
use crate::cartridge::Cartridge;
use crate::controller::Controller;
use crate::cpu::Cpu;
use crate::mapper::Mapper;
use crate::ppu::Ppu;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Console {
    pub cpu: Cpu,
    pub ppu: Ppu,
    pub apu: Apu,
    pub mapper: Mapper,
    pub controller: Controller,
}

impl Console {
    pub fn new(cart: &Cartridge) -> Result<Self, crate::cartridge::CartridgeError> {
        let mapper = Mapper::from_cartridge(cart)?;
        let mut console = Self {
            cpu: Cpu::new(),
            ppu: Ppu::new(),
            apu: Apu::new(),
            mapper,
            controller: Controller::new(),
        };
        console.reset();
        Ok(console)
    }

    pub fn reset(&mut self) {
        let reset_vector = self.read(0xfffc) as u16 | (self.read(0xfffd) as u16) << 8;
        self.cpu.reset(reset_vector);
        self.ppu.reset();
        self.apu.reset();
        self.mapper.reset();
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1fff => self.mapper.cpu_read(addr),
            0x2000..=0x3fff => self.ppu.read(addr),
            0x4016 => self.controller.read(),
            0x4017 => 0,
            0x4000..=0x401f => self.apu.read(addr),
            0x4020..=0x5fff => self.mapper.cpu_read(addr),
            0x6000..=0x7fff => 0,
            0x8000..=0xffff => self.mapper.cpu_read(addr),
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1fff => self.mapper.cpu_write(addr, val),
            0x2000..=0x3fff => self.ppu.write(addr, val),
            0x4016 => {},
            0x4017 => {},
            0x4000..=0x401f => self.apu.write(addr, val),
            0x4020..=0x5fff => self.mapper.cpu_write(addr, val),
            0x6000..=0x7fff => {},
            0x8000..=0xffff => self.mapper.cpu_write(addr, val),
        }
    }

    pub fn step(&mut self) {
        let mut cpu = std::mem::replace(&mut self.cpu, Cpu::new());
        cpu.step(self);
        self.cpu = cpu;
        self.ppu.tick();
        self.apu.tick();
        self.mapper.tick();
        // Wire mapper IRQ into CPU
        let irq = self.mapper.irq_line();
        self.cpu.set_irq_line(irq);
    }

    pub fn run(&mut self, cycles: u64) {
        for _ in 0..cycles {
            self.step();
        }
    }
}
