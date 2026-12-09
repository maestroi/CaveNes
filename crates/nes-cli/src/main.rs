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
    /// Draw the framebuffer in the terminal (ANSI 24-bit, half-blocks) and read keys
    #[arg(long)]
    tui: bool,
    /// Print one frame to stdout and exit
    #[arg(long)]
    tui_once: bool,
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
        let mut saw_pre = false;
        loop {
            console.step();
            if cli.wav.is_some() {
                let s = console.apu.output_sample().clamp(-1.0, 1.0);
                samples.push((s * 32767.0) as i16);
            }
            if console.ppu.scanline >= 240 { saw_pre = true; }
            if saw_pre && console.ppu.scanline == 0 && console.ppu.dot == 0 { break; }
        }
    }
    if let Some(path) = cli.wav {
        write_wav(&path, &samples, 1_789_773);
    }
    if cli.tui {
        run_tui(&mut console);
        return;
    }
    if cli.tui_once {
        let (rows, cols) = terminal_size();
        draw_frame(&console, cols, rows);
        return;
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
        let (r, g, b) = nes_core::PALETTE[pal_byte as usize];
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

fn run_tui(console: &mut nes_core::Console) {
    let _ = std::process::Command::new("stty").args(["raw", "-echo"]).status();
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = std::process::Command::new("stty").args(["sane"]).status();
        }
    }
    let _restore = Restore;

    let (rows, cols) = terminal_size();
    let (tx, rx) = std::sync::mpsc::channel::<u8>();
    std::thread::spawn(move || {
        use std::io::Read;
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 64];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    for &b in &buf[..n] {
                        let _ = tx.send(b);
                    }
                }
                Err(_) => break,
            }
        }
        let _ = tx.send(0x1b); // stdin closed: quit
    });

    let mut pending: Vec<u8> = Vec::new();
    let mut quit = false;
    let mut held: Vec<nes_core::controller::Button> = Vec::new();
    while !quit {
        while let Ok(b) = rx.try_recv() {
            pending.push(b);
            if pending.len() == 1 && pending[0] == 0x1b {
                // wait briefly for the rest of an escape sequence
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(30);
                while pending.len() < 3 && std::time::Instant::now() < deadline {
                    match rx.recv_timeout(std::time::Duration::from_millis(5)) {
                        Ok(b) => pending.push(b),
                        Err(_) => break,
                    }
                }
            }
            if pending.len() >= 3 && pending[0] == 0x1b && pending[1] == b'[' {
                let key = pending[2];
                pending.clear();
                match key {
                    b'A' => toggle(console, &mut held, nes_core::controller::Button::Up),
                    b'B' => toggle(console, &mut held, nes_core::controller::Button::Down),
                    b'C' => toggle(console, &mut held, nes_core::controller::Button::Right),
                    b'D' => toggle(console, &mut held, nes_core::controller::Button::Left),
                    _ => {}
                }
                continue;
            }
            let b = pending.remove(0);
            match b {
                b'q' | 0x1b => quit = true,
                b'z' => toggle(console, &mut held, nes_core::controller::Button::B),
                b'x' => toggle(console, &mut held, nes_core::controller::Button::A),
                b's' => toggle(console, &mut held, nes_core::controller::Button::Select),
                b'\r' => toggle(console, &mut held, nes_core::controller::Button::Start),
                _ => {}
            }
        }
        for btn in [nes_core::controller::Button::Up, nes_core::controller::Button::Down, nes_core::controller::Button::Left, nes_core::controller::Button::Right, nes_core::controller::Button::A, nes_core::controller::Button::B, nes_core::controller::Button::Select, nes_core::controller::Button::Start] {
            console.set_button(btn, held.contains(&btn));
        }
        draw_frame(console, cols, rows);
        std::thread::sleep(std::time::Duration::from_millis(16));
        let mut saw_pre = false;
        loop {
            console.step();
            if console.ppu.scanline >= 240 { saw_pre = true; }
            if saw_pre && console.ppu.scanline == 0 && console.ppu.dot == 0 { break; }
        }
    }
}

fn toggle(console: &mut nes_core::Console, held: &mut Vec<nes_core::controller::Button>, btn: nes_core::controller::Button) {
    if let Some(i) = held.iter().position(|&b| b == btn) {
        held.remove(i);
    } else {
        held.push(btn);
    }
    console.set_button(btn, held.contains(&btn));
}

fn terminal_size() -> (usize, usize) {
    let out = std::process::Command::new("stty").args(["size"]).output();
    if let Ok(o) = out {
        if let Ok(s) = String::from_utf8(o.stdout) {
            let mut it = s.split_whitespace();
            if let (Some(r), Some(c)) = (it.next(), it.next()) {
                if let (Ok(r), Ok(c)) = (r.parse::<usize>(), c.parse::<usize>()) {
                    if r > 0 && c > 0 {
                        return (r, c);
                    }
                }
            }
        }
    }
    (24, 80)
}

fn draw_frame(console: &nes_core::Console, cols: usize, rows: usize) {
    let fb = &console.ppu.framebuffer;
    let pal = &console.palette;
    let mut out = String::with_capacity(cols * rows * 40);
    out.push_str("\x1b[H");
    for r in 0..rows {
        for c in 0..cols {
            let px = (c * 256 / cols).min(255);
            let top_py = (r * 2 * 240 / (rows * 2)).min(239);
            let bot_py = ((r * 2 + 1) * 240 / (rows * 2)).min(239);
            let top = nes_core::PALETTE[(pal[fb[top_py * 256 + px] as usize] & 0x0f) as usize];
            let bot = nes_core::PALETTE[(pal[fb[bot_py * 256 + px] as usize] & 0x0f) as usize];
            out.push_str(&format!("\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m\u{2580}", top.0, top.1, top.2, bot.0, bot.1, bot.2));
        }
        out.push_str("\x1b[0m\r\n");
    }
    print!("{out}");
    use std::io::Write;
    let _ = std::io::stdout().flush();
}
