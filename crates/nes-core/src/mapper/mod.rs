//! Cartridge mappers.

use crate::cartridge::{Cartridge, Mirroring};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Mapper {
    Nrom(Nrom),
    Mm1(Mm1),
    UxRom(UxRom),
    CnRom(CnRom),
    Mm3(Mm3),
    AxRom(AxRom),
    IremG101(IremG101),
}

impl Mapper {
    pub fn from_cartridge(cart: &Cartridge) -> Result<Self, crate::cartridge::CartridgeError> {
        let prg_ram_size = cart.prg_ram_size.max(8 * 1024);
        let chr_ram_size = cart.chr_ram_size.max(8 * 1024);
        let mapper = match cart.mapper {
            0 => Mapper::Nrom(Nrom {
                prg_rom: cart.prg_rom.clone(),
                chr_rom: cart.chr_rom.clone(),
                prg_ram: vec![0u8; prg_ram_size],
                chr_ram: vec![0u8; chr_ram_size],
                mirroring: cart.mirroring,
            }),
            1 => Mapper::Mm1(Mm1::new(cart)),
            2 => Mapper::UxRom(UxRom::new(cart)),
            3 => Mapper::CnRom(CnRom::new(cart)),
            4 => Mapper::Mm3(Mm3::new(cart)),
            7 => Mapper::AxRom(AxRom::new(cart)),
            32 => Mapper::IremG101(IremG101::new(cart)),
            m => return Err(crate::cartridge::CartridgeError::UnsupportedMapper(m)),
        };
        Ok(mapper)
    }

    pub fn mirroring(&self) -> Mirroring {
        match self {
            Mapper::Nrom(m) => m.mirroring,
            Mapper::Mm1(m) => m.mirroring,
            Mapper::UxRom(m) => m.mirroring,
            Mapper::CnRom(m) => m.mirroring,
            Mapper::Mm3(m) => m.mirroring,
            Mapper::AxRom(m) => m.mirroring,
            Mapper::IremG101(m) => m.mirroring,
        }
    }

    pub fn set_mirroring(&mut self, m: Mirroring) {
        match self {
            Mapper::Nrom(x) => x.mirroring = m,
            Mapper::Mm1(x) => x.mirroring = m,
            Mapper::UxRom(x) => x.mirroring = m,
            Mapper::CnRom(x) => x.mirroring = m,
            Mapper::Mm3(x) => x.mirroring = m,
            Mapper::AxRom(x) => x.mirroring = m,
            Mapper::IremG101(x) => x.mirroring = m,
        }
    }

    pub fn cpu_read(&mut self, addr: u16) -> u8 {
        match self {
            Mapper::Nrom(m) => m.cpu_read(addr),
            Mapper::Mm1(m) => m.cpu_read(addr),
            Mapper::UxRom(m) => m.cpu_read(addr),
            Mapper::CnRom(m) => m.cpu_read(addr),
            Mapper::Mm3(m) => m.cpu_read(addr),
            Mapper::AxRom(m) => m.cpu_read(addr),
            Mapper::IremG101(m) => m.cpu_read(addr),
        }
    }

    pub fn cpu_write(&mut self, addr: u16, val: u8) {
        match self {
            Mapper::Nrom(m) => m.cpu_write(addr, val),
            Mapper::Mm1(m) => m.cpu_write(addr, val),
            Mapper::UxRom(m) => m.cpu_write(addr, val),
            Mapper::CnRom(m) => m.cpu_write(addr, val),
            Mapper::Mm3(m) => m.cpu_write(addr, val),
            Mapper::AxRom(m) => m.cpu_write(addr, val),
            Mapper::IremG101(m) => m.cpu_write(addr, val),
        }
    }

    pub fn ppu_read(&mut self, addr: u16) -> u8 {
        match self {
            Mapper::Nrom(m) => m.ppu_read(addr),
            Mapper::Mm1(m) => m.ppu_read(addr),
            Mapper::UxRom(m) => m.ppu_read(addr),
            Mapper::CnRom(m) => m.ppu_read(addr),
            Mapper::Mm3(m) => m.ppu_read(addr),
            Mapper::AxRom(m) => m.ppu_read(addr),
            Mapper::IremG101(m) => m.ppu_read(addr),
        }
    }

    pub fn ppu_write(&mut self, addr: u16, val: u8) {
        match self {
            Mapper::Nrom(m) => m.ppu_write(addr, val),
            Mapper::Mm1(m) => m.ppu_write(addr, val),
            Mapper::UxRom(m) => m.ppu_write(addr, val),
            Mapper::CnRom(m) => m.ppu_write(addr, val),
            Mapper::Mm3(m) => m.ppu_write(addr, val),
            Mapper::AxRom(m) => m.ppu_write(addr, val),
            Mapper::IremG101(m) => m.ppu_write(addr, val),
        }
    }

    pub fn irq_line(&self) -> bool {
        match self {
            Mapper::Mm3(m) => m.irq_line(),
            _ => false,
        }
    }

    pub fn tick(&mut self) {
        if let Mapper::Mm3(m) = self {
            m.tick();
        }
    }

    pub fn reset(&mut self) {
        if let Mapper::Mm3(m) = self {
            m.reset();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nrom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
}

impl Nrom {
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x6000 {
            0 // CPU RAM handled by bus
        } else if addr < 0x8000 {
            let offset = (addr - 0x6000) as usize;
            if offset < self.prg_ram.len() {
                self.prg_ram[offset]
            } else {
                0
            }
        } else {
            let offset = (addr - 0x8000) as usize % self.prg_rom.len();
            self.prg_rom[offset]
        }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr >= 0x6000 && addr < 0x8000 {
            let offset = (addr - 0x6000) as usize;
            if offset < self.prg_ram.len() {
                self.prg_ram[offset] = val;
            }
        }
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            if (addr as usize) < self.chr_rom.len() {
                self.chr_rom[addr as usize]
            } else if (addr as usize) < self.chr_ram.len() {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mm1 {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
    pub shift_reg: u8,
    pub shift_count: u8,
    pub prg_bank: u8,
    pub chr_bank: u8,
    pub chr_mode: bool, // false = 4K, true = 8K
    pub prg_mode: bool, // false = 32K, true = 16K
}

impl Mm1 {
    fn new(cart: &Cartridge) -> Self {
        Self {
            prg_rom: cart.prg_rom.clone(),
            chr_rom: cart.chr_rom.clone(),
            prg_ram: vec![0u8; cart.prg_ram_size.max(8 * 1024)],
            chr_ram: vec![0u8; cart.chr_ram_size.max(8 * 1024)],
            mirroring: cart.mirroring,
            shift_reg: 0,
            shift_count: 0,
            prg_bank: 0,
            chr_bank: 0,
            chr_mode: false,
            prg_mode: false,
        }
    }
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x8000 {
            if addr >= 0x6000 {
                let offset = (addr - 0x6000) as usize;
                if offset < self.prg_ram.len() {
                    return self.prg_ram[offset];
                }
            }
            return 0;
        }
        let offset = (addr - 0x8000) as usize;
        let bank = if self.prg_mode {
            // 16K mode: bank 0 = 16K, bank 1 = 16K
            if offset < 0x4000 { self.prg_bank } else { 0 }
        } else {
            // 32K mode: bank 0 = 32K, bank 1 = 32K
            if offset < 0x8000 { self.prg_bank } else { 0 }
        };
        let bank_size = if self.prg_mode { 0x4000 } else { 0x8000 };
        let bank_offset = offset % bank_size;
        let idx = bank as usize * bank_size + bank_offset;
        if idx < self.prg_rom.len() { self.prg_rom[idx] } else { 0 }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x8000 {
            if addr >= 0x6000 {
                let offset = (addr - 0x6000) as usize;
                if offset < self.prg_ram.len() {
                    self.prg_ram[offset] = val;
                }
            }
            return;
        }
        // MMC1 register writes on 0x8000-0xFFFF
        self.shift_reg = (self.shift_reg << 1) | (val & 1);
        self.shift_count += 1;
        if self.shift_count == 5 {
            self.shift_count = 0;
            let reg = self.shift_reg >> 3;
            let val = self.shift_reg & 0x1f;
            match reg {
                0 => {
                    self.chr_bank = val & 0x0f;
                    self.chr_mode = val & 0x10 != 0;
                }
                1 => {
                    self.prg_bank = val & 0x0f;
                    self.prg_mode = val & 0x10 != 0;
                }
                2 => {
                    self.mirroring = if val & 1 != 0 { Mirroring::Vertical } else { Mirroring::Horizontal };
                }
                _ => {}
            }
            self.shift_reg = 0;
        }
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            let bank_size = if self.chr_mode { 0x2000 } else { 0x1000 };
            let idx = self.chr_bank as usize * bank_size + addr as usize;
            if idx < self.chr_rom.len() {
                self.chr_rom[idx]
            } else if addr < self.chr_ram.len() as u16 {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UxRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
    pub prg_bank: u8,
}

impl UxRom {
    fn new(cart: &Cartridge) -> Self {
        Self {
            prg_rom: cart.prg_rom.clone(),
            chr_rom: cart.chr_rom.clone(),
            prg_ram: vec![0u8; cart.prg_ram_size.max(8 * 1024)],
            chr_ram: vec![0u8; cart.chr_ram_size.max(8 * 1024)],
            mirroring: cart.mirroring,
            prg_bank: 0,
        }
    }
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x8000 {
            return 0;
        }
        let offset = (addr - 0x8000) as usize;
        let idx = self.prg_bank as usize * 0x8000 + offset;
        if idx < self.prg_rom.len() { self.prg_rom[idx] } else { 0 }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr >= 0x8000 {
            let offset = (addr - 0x8000) as usize;
            if offset < self.prg_ram.len() {
                self.prg_ram[offset] = val;
            }
            return;
        }
        self.prg_bank = val;
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            if addr < self.chr_rom.len() as u16 {
                self.chr_rom[addr as usize]
            } else if addr < self.chr_ram.len() as u16 {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CnRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
    pub chr_bank: u8,
}

impl CnRom {
    fn new(cart: &Cartridge) -> Self {
        Self {
            prg_rom: cart.prg_rom.clone(),
            chr_rom: cart.chr_rom.clone(),
            prg_ram: vec![0u8; cart.prg_ram_size.max(8 * 1024)],
            chr_ram: vec![0u8; cart.chr_ram_size.max(8 * 1024)],
            mirroring: cart.mirroring,
            chr_bank: 0,
        }
    }
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x8000 {
            return 0;
        }
        let offset = (addr - 0x8000) as usize;
        if offset < self.prg_rom.len() { self.prg_rom[offset] } else { 0 }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr >= 0x8000 {
            let offset = (addr - 0x8000) as usize;
            if offset < self.prg_ram.len() {
                self.prg_ram[offset] = val;
            }
            return;
        }
        self.chr_bank = val;
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            let idx = self.chr_bank as usize * 0x2000 + addr as usize;
            if idx < self.chr_rom.len() {
                self.chr_rom[idx]
            } else if addr < self.chr_ram.len() as u16 {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mm3 {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
    pub prg_bank: u8,
    pub chr_bank: u8,
    pub irq_counter: u16,
    pub irq_reload: u16,
    pub irq_enabled: bool,
    pub irq_line: bool,
    pub irq_counter_reload: bool,
}

impl Mm3 {
    fn new(cart: &Cartridge) -> Self {
        Self {
            prg_rom: cart.prg_rom.clone(),
            chr_rom: cart.chr_rom.clone(),
            prg_ram: vec![0u8; cart.prg_ram_size.max(8 * 1024)],
            chr_ram: vec![0u8; cart.chr_ram_size.max(8 * 1024)],
            mirroring: cart.mirroring,
            prg_bank: 0,
            chr_bank: 0,
            irq_counter: 0,
            irq_reload: 0,
            irq_enabled: false,
            irq_line: false,
            irq_counter_reload: false,
        }
    }
    fn reset(&mut self) {
        self.irq_counter = 0;
        self.irq_reload = 0;
        self.irq_enabled = false;
        self.irq_line = false;
        self.irq_counter_reload = false;
    }
    fn tick(&mut self) {
        if self.irq_enabled && self.irq_counter > 0 {
            self.irq_counter -= 1;
            if self.irq_counter == 0 {
                self.irq_line = true;
            }
        }
    }
    fn irq_line(&self) -> bool {
        self.irq_line
    }
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x8000 {
            return 0;
        }
        let offset = (addr - 0x8000) as usize;
        let idx = self.prg_bank as usize * 0x8000 + offset;
        if idx < self.prg_rom.len() { self.prg_rom[idx] } else { 0 }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x8000 {
            if addr >= 0x6000 {
                let offset = (addr - 0x6000) as usize;
                if offset < self.prg_ram.len() {
                    self.prg_ram[offset] = val;
                }
            }
            return;
        }
        match addr & 0x0f {
            0x00 => {
                self.prg_bank = val & 0x0f;
                self.irq_counter_reload = true;
            }
            0x01 => {
                self.chr_bank = val & 0x0f;
            }
            0x02 => {
                self.mirroring = if val & 1 != 0 { Mirroring::Vertical } else { Mirroring::Horizontal };
            }
            0x03 => {
                self.irq_reload = val as u16;
                self.irq_counter_reload = true;
            }
            0x04 => {
                self.irq_enabled = val & 1 != 0;
                if self.irq_enabled && self.irq_counter_reload {
                    self.irq_counter = self.irq_reload;
                    self.irq_counter_reload = false;
                }
            }
            0x05 => {
                self.irq_line = false;
            }
            _ => {}
        }
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            let idx = self.chr_bank as usize * 0x2000 + addr as usize;
            if idx < self.chr_rom.len() {
                self.chr_rom[idx]
            } else if addr < self.chr_ram.len() as u16 {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
    pub prg_bank: u8,
    pub chr_bank: u8,
}

impl AxRom {
    fn new(cart: &Cartridge) -> Self {
        Self {
            prg_rom: cart.prg_rom.clone(),
            chr_rom: cart.chr_rom.clone(),
            prg_ram: vec![0u8; cart.prg_ram_size.max(8 * 1024)],
            chr_ram: vec![0u8; cart.chr_ram_size.max(8 * 1024)],
            mirroring: cart.mirroring,
            prg_bank: 0,
            chr_bank: 0,
        }
    }
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x8000 {
            return 0;
        }
        let offset = (addr - 0x8000) as usize;
        let idx = self.prg_bank as usize * 0x8000 + offset;
        if idx < self.prg_rom.len() { self.prg_rom[idx] } else { 0 }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x8000 {
            if addr >= 0x6000 {
                let offset = (addr - 0x6000) as usize;
                if offset < self.prg_ram.len() {
                    self.prg_ram[offset] = val;
                }
            }
            return;
        }
        match addr & 0x0f {
            0x00 => {
                self.prg_bank = val & 0x0f;
            }
            0x01 => {
                self.chr_bank = val & 0x0f;
            }
            0x02 => {
                self.mirroring = if val & 1 != 0 { Mirroring::Vertical } else { Mirroring::Horizontal };
            }
            _ => {}
        }
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            let idx = self.chr_bank as usize * 0x2000 + addr as usize;
            if idx < self.chr_rom.len() {
                self.chr_rom[idx]
            } else if addr < self.chr_ram.len() as u16 {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IremG101 {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub prg_ram: Vec<u8>,
    pub chr_ram: Vec<u8>,
    pub mirroring: Mirroring,
    pub prg_bank0: u8,
    pub prg_bank1: u8,
    pub prg_mode: bool,
    pub chr_banks: [u8; 8],
}

impl IremG101 {
    fn new(cart: &Cartridge) -> Self {
        Self {
            prg_rom: cart.prg_rom.clone(),
            chr_rom: cart.chr_rom.clone(),
            prg_ram: vec![0u8; cart.prg_ram_size.max(8 * 1024)],
            chr_ram: vec![0u8; cart.chr_ram_size.max(8 * 1024)],
            mirroring: cart.mirroring,
            prg_bank0: 0,
            prg_bank1: 0,
            prg_mode: false,
            chr_banks: [0; 8],
        }
    }
    fn cpu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x8000 {
            if addr >= 0x6000 {
                let offset = (addr - 0x6000) as usize;
                if offset < self.prg_ram.len() {
                    return self.prg_ram[offset];
                }
            }
            return 0;
        }
        let bank_size = 0x2000usize;
        let last_bank = (self.prg_rom.len() / bank_size).saturating_sub(1) as u8;
        let second_last = last_bank.saturating_sub(1);
        let (bank, off) = match addr {
            0x8000..=0x9fff => {
                if self.prg_mode { (second_last, addr - 0x8000) } else { (self.prg_bank0, addr - 0x8000) }
            }
            0xa000..=0xbfff => (self.prg_bank1, addr - 0xa000),
            0xc000..=0xdfff => {
                if self.prg_mode { (self.prg_bank0, addr - 0xc000) } else { (second_last, addr - 0xc000) }
            }
            _ => (last_bank, addr - 0xe000),
        };
        let idx = bank as usize * bank_size + (off & 0x1fff) as usize;
        if idx < self.prg_rom.len() { self.prg_rom[idx] } else { 0 }
    }
    fn cpu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x8000 {
            if addr >= 0x6000 {
                let offset = (addr - 0x6000) as usize;
                if offset < self.prg_ram.len() {
                    self.prg_ram[offset] = val;
                }
            }
            return;
        }
        match addr {
            0x8000..=0x8fff => self.prg_bank0 = val & 0x0f,
            0x9000..=0x9fff => {
                self.mirroring = if val & 1 != 0 { Mirroring::Horizontal } else { Mirroring::Vertical };
                self.prg_mode = val & 2 != 0;
            }
            0xa000..=0xafff => self.prg_bank1 = val & 0x0f,
            0xb000..=0xbfff => {
                let idx = ((addr & 0x0fff) >> 10) as usize;
                if idx < 8 { self.chr_banks[idx] = val & 0xff; }
            }
            _ => {}
        }
    }
    fn ppu_read(&mut self, addr: u16) -> u8 {
        if addr < 0x2000 {
            let bank = self.chr_banks[(addr >> 10) as usize] as usize;
            let idx = bank * 0x400 + (addr & 0x03ff) as usize;
            if idx < self.chr_rom.len() {
                self.chr_rom[idx]
            } else if (addr as usize) < self.chr_ram.len() {
                self.chr_ram[addr as usize]
            } else {
                0
            }
        } else {
            0
        }
    }
    fn ppu_write(&mut self, addr: u16, val: u8) {
        if addr < 0x2000 && addr < self.chr_ram.len() as u16 {
            self.chr_ram[addr as usize] = val;
        }
    }
}
