//! SDL2 desktop frontend (stub).

use clap::Parser;

#[derive(Parser)]
#[command(name = "cavenes-desktop", about = "SDL2 NES emulator")]
struct Cli {
    /// Path to a .nes ROM
    rom: String,
}

fn main() {
    let cli = Cli::parse();
    let data = std::fs::read(&cli.rom).expect("failed to read ROM");
    let cart = nes_core::Cartridge::from_bytes(&data).expect("failed to parse ROM");
    let _console = nes_core::Console::new(&cart).expect("failed to create console");
    println!("desktop frontend not yet implemented");
}
