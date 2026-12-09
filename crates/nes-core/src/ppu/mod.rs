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
    pub even_frame: bool,
    pub vbl_suppressed: bool,
    pub scroll_toggle: bool,
    pub addr_toggle: bool,
    pub scroll: u16,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            cycles: 0, scanline: 0, dot: 0,
            ctrl: 0, mask: 0, status: 0, addr: 0,
            oam: vec![0u8; 256], oam_addr: 0,
            framebuffer: vec![0u8; 256 * 240],
            nmi_pending: false,
            even_frame: true,
            vbl_suppressed: false,
            scroll_toggle: false,
            addr_toggle: false,
            scroll: 0,
        }
    }

    pub fn reset(&mut self) {
        self.cycles = 0; self.scanline = 0; self.dot = 0;
        self.ctrl = 0; self.mask = 0; self.status = 0; self.addr = 0;
        self.oam = vec![0u8; 256]; self.oam_addr = 0;
        self.framebuffer = vec![0u8; 256 * 240];
        self.nmi_pending = false;
        self.even_frame = true;
        self.vbl_suppressed = false;
        self.scroll_toggle = false;
        self.addr_toggle = false;
        self.scroll = 0;
    }

    pub fn nmi_line(&self) -> bool { self.nmi_pending }

    pub fn read(&mut self, addr: u16) -> u8 {
        match addr & 0x0007 {
            0x2 => {
                let v = self.status;
                // Reading $2002 at the exact set dot suppresses the flag set
                if self.scanline == 241 && self.dot == 1 {
                    self.nmi_pending = false;
                    self.vbl_suppressed = true;
                    self.status &= !0x80;
                    return v & !0x80;
                }
                self.status &= !0x80;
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
            0x0 => {
                let was_enabled = self.ctrl & 0x80 != 0;
                self.ctrl = val;
                if val & 0x80 != 0 && !was_enabled && self.status & 0x80 != 0 {
                    self.nmi_pending = true;
                }
            }
            0x1 => { self.mask = val; }
            0x2 => {}
            0x3 => { self.oam_addr = val; }
            0x4 => {
                self.oam[self.oam_addr as usize] = val;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            }
            0x5 => {
                if !self.scroll_toggle {
                    self.scroll = (self.scroll & 0x00ff) | ((val as u16) << 8);
                } else {
                    self.scroll = (self.scroll & 0x7f00) | (val as u16);
                }
                self.scroll_toggle = !self.scroll_toggle;
            }
            0x6 => {
                if !self.addr_toggle {
                    self.addr = (self.addr & 0x00ff) | ((val as u16) << 8);
                } else {
                    self.addr = (self.addr & 0x7f00) | (val as u16);
                }
                self.addr_toggle = !self.addr_toggle;
            }
            0x7 => {} // handled by console
            _ => {}
        }
    }

    pub fn tick(&mut self) {
        self.cycles += 1;
        self.dot += 1;
        if self.dot == 1 && self.scanline == 241 {
            // VBL flag set at scanline 241 dot 1
            self.status |= 0x80;
            self.vbl_suppressed = false;
        }
        if self.dot == 10 && self.scanline == 241 {
            if self.ctrl & 0x80 != 0 && !self.vbl_suppressed {
                self.nmi_pending = true;
            }
        }
        let max_dot = if !self.even_frame && self.mask & 0x08 != 0 { 340 } else { 341 };
        if self.dot >= max_dot {
            self.dot = 0;
            self.scanline += 1;
            if self.scanline >= 262 {
                self.scanline = 0;
                self.even_frame = !self.even_frame;
            }
        }
        if self.dot == 2 && self.scanline == 261 {
            self.status &= !0x80;
        }
        if self.dot == 0 && self.scanline == 240 {
            self.status &= !0x40;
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
