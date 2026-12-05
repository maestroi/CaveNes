//! 2C02 PPU.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ppu {
    pub cycles: u64,
    pub scanline: u16,
    pub dot: u16,
    pub ctrl: u8,
    pub mask: u8,
    pub status: u8,
    pub addr: u16,
    pub oam: Vec<u8>,
    pub oam_addr: u8,
    pub framebuffer: Vec<u8>, // 256*240, palette indices
    pub nmi_pending: bool,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            cycles: 0, scanline: 0, dot: 0,
            ctrl: 0, mask: 0, status: 0, addr: 0,
            oam: vec![0u8; 256], oam_addr: 0,
            framebuffer: vec![0u8; 256 * 240],
            nmi_pending: false,
        }
    }

    pub fn reset(&mut self) {
        self.cycles = 0; self.scanline = 0; self.dot = 0;
        self.ctrl = 0; self.mask = 0; self.status = 0; self.addr = 0;
        self.oam = vec![0u8; 256]; self.oam_addr = 0;
        self.framebuffer = vec![0u8; 256 * 240];
        self.nmi_pending = false;
    }

    pub fn nmi_line(&self) -> bool { self.nmi_pending }

    pub fn read(&mut self, addr: u16) -> u8 {
        match addr & 0x0007 {
            0x2 => {
                let v = self.status;
                self.status &= !0x80; // clear vblank flag on read
                v
            }
            0x7 => 0, // handled by console (needs mapper CHR access)
            _ => 0,
        }
    }

    pub fn advance_addr(&mut self) {
        self.addr = self.addr.wrapping_add(if self.ctrl & 0x04 != 0 { 32 } else { 1 });
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr & 0x0007 {
            0x2000 => { self.ctrl = val; }
            0x2001 => { self.mask = val; }
            0x2002 => {}
            0x2003 => { self.oam_addr = val; }
            0x2004 => {
                if self.oam_addr < 0xff {
                    self.oam[self.oam_addr as usize] = val;
                    self.oam_addr = self.oam_addr.wrapping_add(1);
                }
            }
            0x2005 => {
                self.addr = (self.addr & 0x7f00) | ((val as u16) << 8);
            }
            0x2006 => {
                self.addr = (self.addr & 0x00ff) | ((val as u16) << 8);
            }
            0x2007 => {} // handled by console
            _ => {}
        }
    }

    pub fn tick(&mut self) {
        self.cycles += 1;
        self.dot += 1;
        if self.dot >= 341 {
            self.dot = 0;
            self.scanline += 1;
            if self.scanline == 241 {
                self.status |= 0x80; // vblank
                if self.ctrl & 0x80 != 0 {
                    self.nmi_pending = true;
                }
            }
            if self.scanline == 261 {
                self.status &= !0x80;
            }
            if self.scanline >= 262 {
                self.scanline = 0;
            }
        }
    }

    pub fn clear_nmi(&mut self) { self.nmi_pending = false; }

    pub fn render(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vblank_set_and_cleared_by_read() {
        let mut p = Ppu::new();
        for _ in 0..242 * 341 { p.tick(); }
        assert!(p.read(0x2002) & 0x80 != 0);
        assert!(p.read(0x2002) & 0x80 == 0);
    }

    #[test]
    fn vblank_cleared_at_prerender() {
        let mut p = Ppu::new();
        for _ in 0..262 * 341 { p.tick(); }
        assert!(p.read(0x2002) & 0x80 == 0);
        for _ in 0..242 * 341 { p.tick(); }
        assert!(p.read(0x2002) & 0x80 != 0);
    }
}
