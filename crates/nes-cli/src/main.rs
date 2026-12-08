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
    /// Write APU output as a 16-bit PCM WAV (one sample per CPU cycle)
    #[arg(long)]
    wav: Option<String>,
    /// Write the framebuffer after the last frame as a 256x240 binary PPM
    #[arg(long)]
    screenshot: Option<String>,
    /// Press a button for 5 frames: <button>@<frame> (repeatable)
    #[arg(long = "press", value_parser = parse_press)]
    press: Vec<(nes_core::controller::Button, u32)>,
}

fn parse_press(s: &str) -> Result<(nes_core::controller::Button, u32), String> {
    let (b, f) = s.split_once('@').ok_or("expected <button>@<frame>")?;
    let button = match b.to_ascii_lowercase().as_str() {
        "a" => nes_core::controller::Button::A,
        "b" => nes_core::controller::Button::B,
        "select" => nes_core::controller::Button::Select,
        "start" => nes_core::controller::Button::Start,
        "up" => nes_core::controller::Button::Up,
        "down" => nes_core::controller::Button::Down,
        "left" => nes_core::controller::Button::Left,
        "right" => nes_core::controller::Button::Right,
        _ => return Err(format!("unknown button: {b}")),
    };
    let frame: u32 = f.parse().map_err(|_| "bad frame number")?;
    Ok((button, frame))
}

fn main() {
    let cli = Cli::parse();
    let data = std::fs::read(&cli.rom).expect("failed to read ROM");
    let cart = nes_core::Cartridge::from_bytes(&data).expect("failed to parse ROM");
    let mut console = nes_core::Console::new(&cart).expect("failed to create console");
    let mut samples: Vec<i16> = Vec::new();
    for frame in 0..cli.frames {
        for &(btn, start) in &cli.press {
            console.set_button(btn, frame >= start && frame < start + 5);
        }
        for _ in 0..29780 {
            console.step();
            if cli.wav.is_some() {
                let s = console.apu.output_sample().clamp(-1.0, 1.0);
                samples.push((s * 32767.0) as i16);
            }
        }
    }
    if let Some(path) = cli.wav {
        write_wav(&path, &samples, 1_789_773);
    }
    if let Some(path) = cli.screenshot {
        write_ppm(&path, &console);
    }
    println!("ran {} frame(s), cpu cycles = {}", cli.frames, console.cpu.cycles);
}

fn write_ppm(path: &str, console: &nes_core::Console) {
    let mut out = Vec::with_capacity(256 * 240 * 3 + 32);
    out.extend_from_slice(b"P6\n256 240\n255\n");
    for &idx in &console.ppu.framebuffer {
        let pal_byte = console.palette[idx as usize];
        let (r, g, b) = nes_core::PALETTE[(pal_byte & 0x0f) as usize];
        out.extend_from_slice(&[r, g, b]);
    }
    std::fs::write(path, out).expect("failed to write PPM");
}

fn write_wav(path: &str, samples: &[i16], sample_rate: u32) {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, out).expect("failed to write WAV");
}
