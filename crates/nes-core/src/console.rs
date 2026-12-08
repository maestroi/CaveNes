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
    pub nametables: Vec<u8>, // 4KB: 2x2KB nametables
    pub palette: Vec<u8>, // 32 bytes: 0x3F00-0x3FFF
    pub ram: Vec<u8>,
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
            nametables: vec![0u8; 4096],
            palette: vec![0u8; 32],
            ram: vec![0u8; 2048],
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
            0x0000..=0x1fff => self.ram[(addr & 0x07ff) as usize],
            0x2000..=0x3fff => {
                if addr < 0x3000 && (addr & 0x0007) < 8 {
                    if addr & 0x0007 == 0x07 {
                        let v = self.mapper.ppu_read(self.ppu.addr);
                        self.ppu.advance_addr();
                        v
                    } else {
                        self.ppu.read(addr)
                    }
                } else if addr >= 0x3F00 {
                    self.palette[(addr - 0x3F00) as usize]
                } else {
                    self.nametable_read(addr)
                }
            }
            0x4016 => self.controller.read(),
            0x4017 => 0,
            0x4000..=0x401f => self.apu.read(addr),
            0x4020..=0x5fff => self.mapper.cpu_read(addr),
            0x6000..=0x7fff => self.mapper.cpu_read(addr),
            0x8000..=0xffff => self.mapper.cpu_read(addr),
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1fff => self.ram[(addr & 0x07ff) as usize] = val,
            0x2000..=0x3fff => {
                if addr < 0x3000 && (addr & 0x0007) < 8 {
                    if addr & 0x0007 == 0x07 {
                        self.mapper.ppu_write(self.ppu.addr, val);
                        self.ppu.advance_addr();
                    } else {
                        self.ppu.write(addr, val);
                    }
                } else if addr >= 0x3F00 {
                    self.palette[(addr - 0x3F00) as usize] = val;
                } else {
                    self.nametable_write(addr, val);
                }
            }
            0x4014 => {
                for i in 0..256u16 {
                    self.ppu.oam[i as usize] = self.ram[((val as u16) << 8 | i) as usize & 0x07ff];
                }
                self.ppu.oam_addr = 0;
            }
            0x4016 => self.controller.write(val),
            0x4017 => {},
            0x4000..=0x401f => self.apu.write(addr, val),
            0x4020..=0x5fff => self.mapper.cpu_write(addr, val),
            0x6000..=0x7fff => self.mapper.cpu_write(addr, val),
            0x8000..=0xffff => self.mapper.cpu_write(addr, val),
        }
    }

    fn nametable_read(&mut self, addr: u16) -> u8 {
        let idx = self.nametable_index(addr);
        self.nametables[idx]
    }

    fn nametable_write(&mut self, addr: u16, val: u8) {
        let idx = self.nametable_index(addr);
        self.nametables[idx] = val;
    }

    fn nametable_index(&self, addr: u16) -> usize {
        let offset = (addr - 0x2000) as usize;
        match self.mapper.mirroring() {
            crate::cartridge::Mirroring::Horizontal => offset & 0x0fff,
            crate::cartridge::Mirroring::Vertical => offset & 0x1fff,
            crate::cartridge::Mirroring::FourScreen => offset & 0x1fff,
        }
    }

    pub fn render_background(&mut self) {
        if self.ppu.mask & 0x08 == 0 {
            return;
        }
        let nametable_base = (self.ppu.ctrl & 0x03) as u16 * 0x1000;
        let scroll_x = self.ppu.scroll & 0x1f;
        let scroll_y = (self.ppu.scroll >> 8) & 0x1f;
        for scanline in 0..240u16 {
            let eff_y = (scanline + scroll_y) % 240;
            let tile_row = eff_y / 8;
            let tile_row_in_tile = eff_y % 8;
            for x in 0..256u16 {
                let eff_x = (x + scroll_x) % 256;
                let tile_col = eff_x / 8;
                let tile_idx = self.nametables[self.nametable_index(0x2000 + nametable_base + tile_row * 32 + tile_col)] as u16;
                let tile_addr = tile_idx * 16 + tile_row_in_tile * 2;
                let lo = self.mapper.ppu_read(tile_addr);
                let hi = self.mapper.ppu_read(tile_addr + 1);
                let bit = 7 - (x % 4);
                let pixel = ((lo >> bit) & 1) | ((hi >> bit) & 1) << 1;
                self.ppu.framebuffer[(scanline * 256 + x) as usize] = pixel;
            }
        }
    }

    pub fn render_sprites(&mut self) {
        if self.ppu.mask & 0x02 == 0 {
            return;
        }
        let sprite_size = if self.ppu.ctrl & 0x04 != 0 { 16 } else { 8 };
        let sprites_in_front = self.ppu.ctrl & 0x20 != 0;
        for i in 0..64 {
            let base = i * 4;
            let y = self.ppu.oam[base] as i16;
            let tile = self.ppu.oam[base + 1] as u16;
            let attrs = self.ppu.oam[base + 2];
            let x = self.ppu.oam[base + 3] as i16;
            let flip_h = attrs & 0x40 != 0;
            let flip_v = attrs & 0x80 != 0;
            let palette = (attrs & 0x03) as u8;
            let height = sprite_size;
            for dy in 0..height {
                let scanline = y + dy as i16;
                if scanline < 0 || scanline >= 240 { continue; }
                let scanline = scanline as u16;
                let tile_row = if flip_v { (height - 1 - dy) % 8 } else { dy % 8 };
                let tile_idx = if sprite_size == 16 && dy >= 8 { tile + 1 } else { tile };
                let tile_addr = tile_idx * 16 + tile_row * 2;
                let lo = self.mapper.ppu_read(tile_addr);
                let hi = self.mapper.ppu_read(tile_addr + 1);
                for dx in 0..8 {
                    let sx = x + dx as i16;
                    if sx < 0 || sx >= 256 { continue; }
                    let sx = sx as u16;
                    let pixel_idx = if flip_h { 7 - dx } else { dx };
                    let bit = 7 - (pixel_idx % 4);
                    let pixel = ((lo >> bit) & 1) | ((hi >> bit) & 1) << 1;
                    if pixel == 0 { continue; }
                    let bg = self.ppu.framebuffer[(scanline * 256 + sx) as usize];
                    if !sprites_in_front && bg != 0 { continue; }
                    let palette_idx = 4 + palette * 4 + pixel;
                    self.ppu.framebuffer[(scanline * 256 + sx) as usize] = palette_idx;
                }
            }
        }
    }

    pub fn step(&mut self) {
        let mut cpu = std::mem::replace(&mut self.cpu, Cpu::new());
        let cycles = cpu.step(self);
        self.cpu = cpu;
        for _ in 0..cycles * 3 {
            self.ppu.tick();
        }
        self.apu.tick();
        self.mapper.tick();
        // Wire mapper IRQ into CPU
        let irq = self.mapper.irq_line() || self.apu.irq_line();
        self.cpu.set_irq_line(irq);
        // Wire PPU NMI into CPU
        let nmi = self.ppu.nmi_line();
        self.cpu.set_nmi_line(nmi);
        if nmi { self.ppu.clear_nmi(); }
        if self.ppu.scanline == 0 && self.ppu.dot == 0 {
            self.render_background();
            self.render_sprites();
        }
    }

    pub fn run(&mut self, cycles: u64) {
        for _ in 0..cycles {
            self.step();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn console() -> Console {
        let mut img = Vec::new();
        img.extend_from_slice(b"NES");
        img.push(0x1A);
        img.push(2);
        img.push(1);
        img.push(0);
        img.push(0);
        img.extend_from_slice(&[0u8; 8]);
        let mut prg = vec![0xEAu8; 32 * 1024];
        prg[0x7FFC] = 0x00;
        prg[0x7FFD] = 0x80;
        prg[0x7FFE] = 0x00;
        prg[0x7FFF] = 0x90;
        img.extend_from_slice(&prg);
        img.extend_from_slice(&vec![0u8; 8 * 1024]);
        let cart = Cartridge::from_bytes(&img).unwrap();
        Console::new(&cart).unwrap()
    }

    #[test]
    fn oam_dma_copies_256_bytes_and_resets_addr() {
        let mut c = console();
        for i in 0..256u16 {
            c.ram[i as usize] = (i & 0xff) as u8;
        }
        c.ppu.oam_addr = 0x42;
        c.write(0x4014, 0x00);
        assert_eq!(c.ppu.oam_addr, 0);
        for i in 0..256u16 {
            assert_eq!(c.ppu.oam[i as usize], (i & 0xff) as u8);
        }
    }
}
