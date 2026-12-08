//! CaveNes core: cycle-accurate NES emulation.

pub mod apu;
pub mod cartridge;
pub mod console;
pub mod controller;
pub mod cpu;
pub mod mapper;
pub mod palette;
pub mod ppu;

pub use console::Console;
pub use palette::PALETTE;
pub use cartridge::{Cartridge, CartridgeError, Mirroring};
pub use controller::{Button, Controller};
