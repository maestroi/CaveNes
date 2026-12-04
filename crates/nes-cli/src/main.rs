//! Headless CaveNes CLI.

use clap::Parser;

#[derive(Parser)]
#[command(name = "cavenes", about = "Headless NES emulator")]
struct Cli {
    /// Path to a .nes ROM
    rom: String,
    /// Number of frames to run
    #[arg(short, long, default_value_t = 1)]
    frames: u32,
}

fn main() {
    let cli = Cli::parse();
    let data = std::fs::read(&cli.rom).expect("failed to read ROM");
    let cart = nes_core::Cartridge::from_bytes(&data).expect("failed to parse ROM");
    let mut console = nes_core::Console::new(&cart).expect("failed to create console");
    for _ in 0..cli.frames {
        console.run(29780);
    }
    println!("ran {} frame(s), cpu cycles = {}", cli.frames, console.cpu.cycles);
}
