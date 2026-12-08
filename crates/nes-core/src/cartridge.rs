//! iNES / NES 2.0 cartridge parsing.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CartridgeError {
    #[error("file too small ({0} bytes)")]
    TooSmall(usize),
    #[error("bad magic: {0:?}")]
    BadMagic(String),
    #[error("unsupported mapper {0}")]
    UnsupportedMapper(u16),
    #[error("invalid cartridge: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mirroring {
    Horizontal,
    Vertical,
    FourScreen,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cartridge {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub mapper: u16,
    pub mirroring: Mirroring,
    pub battery: bool,
    pub prg_ram_size: usize,
    pub chr_ram_size: usize,
    pub nes2: bool,
}

impl Cartridge {
    pub fn from_bytes(data: &[u8]) -> Result<Self, CartridgeError> {
        if data.len() < 16 {
            return Err(CartridgeError::TooSmall(data.len()));
        }
        let magic = &data[0..4];
        if magic == b"NES\x1a" {
            Self::parse_ines(data)
        } else if magic == b"NES2.0" {
            Self::parse_nes2(data)
        } else {
            Err(CartridgeError::BadMagic(String::from_utf8_lossy(magic).into_owned()))
        }
    }

    fn parse_ines(data: &[u8]) -> Result<Self, CartridgeError> {
        let prg_banks = data[4] as usize;
        let chr_banks = data[5] as usize;
        let flags6 = data[6];
        let mirroring = if flags6 & 0x01 != 0 { Mirroring::Vertical } else { Mirroring::Horizontal };
        let battery = flags6 & 0x02 != 0;
        let prg_ram_size = if flags6 & 0x08 != 0 { 8 * 1024 } else { 0 };
        let chr_ram_size = if chr_banks == 0 { 8 * 1024 } else { 0 };
        let mapper = (data[6] >> 4) as u16 | (data[7] & 0xF0) as u16;
        let prg_rom = data[16..16 + prg_banks * 16384].to_vec();
        let chr_rom = data[16 + prg_banks * 16384..].to_vec();
        if prg_rom.len() != prg_banks * 16384 {
            return Err(CartridgeError::Invalid("truncated PRG ROM".into()));
        }
        if chr_banks > 0 && chr_rom.len() != chr_banks * 8192 {
            return Err(CartridgeError::Invalid("truncated CHR ROM".into()));
        }
        Ok(Self {
            prg_rom,
            chr_rom,
            mapper,
            mirroring,
            battery,
            prg_ram_size,
            chr_ram_size,
            nes2: false,
        })
    }

    fn parse_nes2(data: &[u8]) -> Result<Self, CartridgeError> {
        // NES 2.0 header: magic(7), prg_lo(1), prg_hi(1), chr_lo(1), chr_hi(1),
        // flags6(1), flags7(1), flags8(1), flags9(1), prg_ram_lo(1), prg_ram_hi(1),
        // chr_ram_lo(1), chr_ram_hi(1), mapper_lo(1), mapper_hi(1), vs_lo(1), vs_hi(1)
        if data.len() < 20 {
            return Err(CartridgeError::TooSmall(data.len()));
        }
        let prg_banks = data[7] as usize | (data[8] as usize) << 8;
        let chr_banks = data[9] as usize | (data[10] as usize) << 8;
        let flags6 = data[11];
        let flags7 = data[12];
        let flags8 = data[13];
        let flags9 = data[14];
        let prg_ram_size = data[15] as usize | (data[16] as usize) << 8;
        let chr_ram_size = data[17] as usize | (data[18] as usize) << 8;
        let mapper = data[19] as u16 | (data[20] as u16) << 8;
        let mirroring = match flags6 & 0x0f {
            0 => Mirroring::Horizontal,
            1 => Mirroring::Vertical,
            2 => Mirroring::FourScreen,
            _ => Mirroring::Horizontal,
        };
        let battery = flags6 & 0x08 != 0;
        let _ = (flags7, flags8, flags9);
        let prg_rom = data[20..20 + prg_banks * 16384].to_vec();
        let chr_rom = data[20 + prg_banks * 16384..].to_vec();
        if prg_rom.len() != prg_banks * 16384 {
            return Err(CartridgeError::Invalid("truncated PRG ROM".into()));
        }
        if chr_banks > 0 && chr_rom.len() != chr_banks * 8192 {
            return Err(CartridgeError::Invalid("truncated CHR ROM".into()));
        }
        Ok(Self {
            prg_rom,
            chr_rom,
            mapper,
            mirroring,
            battery,
            prg_ram_size,
            chr_ram_size,
            nes2: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ines_header() {
        let mut data = vec![0u8; 16 + 16384 + 8192];
        data[0..4].copy_from_slice(b"NES\x1a");
        data[4] = 1; // 1 PRG bank
        data[5] = 1; // 1 CHR bank
        data[6] = 0x01; // vertical mirror
        let cart = Cartridge::from_bytes(&data).unwrap();
        assert_eq!(cart.mapper, 0);
        assert_eq!(cart.mirroring, Mirroring::Vertical);
        assert_eq!(cart.prg_rom.len(), 16384);
        assert_eq!(cart.chr_rom.len(), 8192);
    }
}
