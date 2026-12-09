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
                        let a = self.ppu.addr;
                        if a >= 0x3F00 {
                            self.palette[(a - 0x3F00) as usize] = val;
                        } else {
                            self.nametable_write(0x2000 + a, val);
                        }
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
            // Vertical: 0x2000/0x2800 -> nt0; 0x2400/0x2C00 -> nt1 (2KB tables).
            crate::cartridge::Mirroring::Vertical => {
                let i = offset & 0x0fff;
                if (i >= 0x400 && i < 0x800) || i >= 0xc00 { 0x800 + (i & 0x3ff) } else { i & 0x3ff }
            },
            crate::cartridge::Mirroring::FourScreen => offset & 0x1fff,
        }
    }

    pub fn render_background(&mut self) {
        if self.ppu.mask & 0x08 == 0 {
            return;
        }
        let nametable_base = (self.ppu.ctrl & 0x03) as u16 * 0x0800;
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
                let bit = 7 - (eff_x % 8);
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
        let mut sprite0_hit = false;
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
                let sprite_base = if self.ppu.ctrl & 0x10 != 0 { 0x1000 } else { 0 };
                let tile_addr = sprite_base + tile_idx * 16 + tile_row * 2;
                let lo = self.mapper.ppu_read(tile_addr);
                let hi = self.mapper.ppu_read(tile_addr + 1);
                for dx in 0..8 {
                    let sx = x + dx as i16;
                    if sx < 0 || sx >= 256 { continue; }
                    let sx = sx as u16;
                    let pixel_idx = if flip_h { 7 - dx } else { dx };
                    let bit = 7 - (pixel_idx % 8);
                    let pixel = ((lo >> bit) & 1) | ((hi >> bit) & 1) << 1;
                    if pixel == 0 { continue; }
                    let bg = self.ppu.framebuffer[(scanline * 256 + sx) as usize];
                    if i == 0 && bg != 0 { sprite0_hit = true; }
                    if !sprites_in_front && bg != 0 { continue; }
                    let palette_idx = 4 + palette * 4 + pixel;
                    self.ppu.framebuffer[(scanline * 256 + sx) as usize] = palette_idx;
                }
            }
        }
        if sprite0_hit { self.ppu.status |= 0x40; }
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
        if self.ppu.scanline == 240 && self.ppu.dot == 0 {
            self.render_background();
            self.render_sprites();
        }
    }

    pub fn set_button(&mut self, button: crate::controller::Button, pressed: bool) {
        self.controller.set(button, pressed);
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
    fn controller_strobe_and_serial_read() {
        use crate::controller::Button;
        let mut c = console();
        c.set_button(Button::A, true);
        c.set_button(Button::Start, true);
        c.set_button(Button::Right, true);
        c.write(0x4016, 1);
        assert_eq!(c.read(0x4016), 0x01); // strobe high: A
        c.write(0x4016, 0);
        let seq: Vec<u8> = (0..8).map(|_| c.read(0x4016)).collect();
        assert_eq!(seq, vec![0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01]);
        c.write(0x4016, 1);
        assert_eq!(c.read(0x4016), 0x01); // strobe high again: A still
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

#[cfg(test)]
mod sprite_tests {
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

    fn set_chr(c: &mut Console, tile: u8, rows: [(u8, u8); 8]) {
        match &mut c.mapper {
            Mapper::Nrom(m) => {
                for (r, (lo, hi)) in rows.iter().enumerate() {
                    m.chr_rom[tile as usize * 16 + r * 2] = *lo;
                    m.chr_rom[tile as usize * 16 + r * 2 + 1] = *hi;
                }
            }
            _ => panic!("expected Nrom"),
        }
    }

    #[test]
    fn render_sprites_flip_priority_palette() {
        let mut c = console();
        // tile 0: row 0 all pixels 1, rest 0 (flip_v test)
        set_chr(&mut c, 0, [(0xFF, 0x00), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
        // tile 1: row 0 bit 4 set (flip_h test: dx=0 reads bit 4 with flip, bit 7 without)
        set_chr(&mut c, 1, [(0x10, 0x00), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
        c.ppu.mask = 0x02;
        c.ppu.ctrl = 0;
        for i in 0..64 { c.ppu.oam[i * 4] = 0xFF; }

        // flip_h: no flip -> pixel at dx 3; flip_h -> pixel at dx 4
        c.ppu.oam[0..4].copy_from_slice(&[0, 1, 0x00, 0]);
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[3], 5);
        assert_eq!(c.ppu.framebuffer[7], 0);
        c.ppu.framebuffer.fill(0);
        c.ppu.oam[0..4].copy_from_slice(&[0, 1, 0x40, 0]);
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[4], 5);
        assert_eq!(c.ppu.framebuffer[0], 0);

        // flip_v: no flip -> pixel at y=0; flip_v -> pixel at y=7
        c.ppu.framebuffer.fill(0);
        c.ppu.oam[0..4].copy_from_slice(&[0, 0, 0x00, 0]);
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[0], 5);
        assert_eq!(c.ppu.framebuffer[7 * 256], 0);
        c.ppu.framebuffer.fill(0);
        c.ppu.oam[0..4].copy_from_slice(&[0, 0, 0x80, 0]);
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[0], 0);
        assert_eq!(c.ppu.framebuffer[7 * 256], 5);

        // priority: bg pixel set, sprites behind (ctrl=0) -> not drawn; in front (ctrl=0x20) -> drawn
        c.ppu.framebuffer.fill(0);
        c.ppu.framebuffer[0] = 5;
        c.ppu.oam[0..4].copy_from_slice(&[0, 0, 0x02, 0]);
        c.ppu.ctrl = 0;
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[0], 5);
        c.ppu.ctrl = 0x20;
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[0], 13);

        // palette: attrs palette=2 -> palette_idx = 4 + 8 + 1 = 13
        c.ppu.framebuffer.fill(0);
        c.ppu.oam[0..4].copy_from_slice(&[0, 0, 0x02, 0]);
        c.render_sprites();
        assert_eq!(c.ppu.framebuffer[0], 13);
    }

    #[test]
    fn sprite0_hit_sets_status_bit6() {
        let mut c = console();
        set_chr(&mut c, 0, [(0xFF, 0x00), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0), (0, 0)]);
        c.ppu.mask = 0x02;
        c.ppu.ctrl = 0;
        for i in 0..64 { c.ppu.oam[i * 4] = 0xFF; }
        c.ppu.framebuffer[0] = 5; // opaque bg
        c.ppu.oam[0..4].copy_from_slice(&[0, 0, 0x00, 0]);
        c.render_sprites();
        assert_eq!(c.ppu.status & 0x40, 0x40);
        // no overlap -> no hit
        c.ppu.status = 0;
        c.ppu.framebuffer.fill(0);
        c.render_sprites();
        assert_eq!(c.ppu.status & 0x40, 0);
    }

    #[test]
    fn sprite0_hit_cleared_on_pre_render_line() {
        let mut c = console();
        c.ppu.status = 0x40;
        c.ppu.scanline = 239;
        c.ppu.dot = 340;
        c.ppu.tick(); // -> scanline 240 dot 0
        assert_eq!(c.ppu.status & 0x40, 0);
    }
}
