//! SDL2 desktop frontend.

use clap::Parser;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::rect::Rect;
use sdl2::video::Window;
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(name = "cavenes-desktop", about = "SDL2 NES emulator")]
struct Cli {
    /// Path to a .nes ROM
    rom: String,
    /// Window scale factor
    #[arg(short, long, default_value_t = 3)]
    scale: u32,
}

// Standard NES 64-color palette (RGB).
const PALETTE: [(u8, u8, u8); 64] = [
    (0x00, 0x00, 0x00), (0x00, 0x00, 0xFC), (0x00, 0xFC, 0x00), (0x00, 0xFC, 0xFC),
    (0xFC, 0x00, 0x00), (0xFC, 0x00, 0xFC), (0xFC, 0xA8, 0x00), (0xFC, 0xFC, 0xFC),
    (0xA4, 0xA4, 0xA4), (0x00, 0x00, 0xBC), (0x00, 0xDC, 0x00), (0x00, 0xCC, 0xCC),
    (0xDC, 0x00, 0x00), (0xDC, 0x00, 0xCC), (0xDC, 0xCC, 0x00), (0xE4, 0xE4, 0xE4),
    (0x00, 0x00, 0x00), (0x08, 0x30, 0xA4), (0x00, 0x68, 0x00), (0x00, 0x60, 0x60),
    (0xA4, 0x00, 0x00), (0xA4, 0x00, 0xA4), (0xA4, 0x78, 0x00), (0xA4, 0xA4, 0xA4),
    (0x54, 0x54, 0x54), (0x00, 0x00, 0xDC), (0x00, 0xAC, 0x00), (0x00, 0xAC, 0xAC),
    (0xDC, 0x00, 0x00), (0xDC, 0x00, 0xDC), (0xDC, 0xDC, 0x00), (0xFC, 0xFC, 0xFC),
    (0x00, 0x00, 0x00), (0x18, 0x18, 0xA4), (0x00, 0x78, 0x00), (0x00, 0x78, 0x78),
    (0xB8, 0x00, 0x00), (0xB8, 0x00, 0xB8), (0xB8, 0xB8, 0x00), (0xB8, 0xB8, 0xB8),
    (0x6C, 0x6C, 0x6C), (0x00, 0x00, 0xFC), (0x00, 0xFC, 0x00), (0x00, 0xFC, 0xFC),
    (0xFC, 0x00, 0x00), (0xFC, 0x00, 0xFC), (0xFC, 0xFC, 0x00), (0xFC, 0xFC, 0xFC),
    (0x00, 0x00, 0x00), (0x24, 0x24, 0xFC), (0x00, 0x84, 0x00), (0x00, 0x84, 0x84),
    (0xF8, 0x00, 0x00), (0xF8, 0x00, 0xF8), (0xF8, 0xF8, 0x00), (0xF8, 0xF8, 0xF8),
    (0x7C, 0x7C, 0x7C), (0x00, 0x00, 0xFC), (0x00, 0xFC, 0x00), (0x00, 0xFC, 0xFC),
    (0xFC, 0x00, 0x00), (0xFC, 0x00, 0xFC), (0xFC, 0xFC, 0x00), (0xFC, 0xFC, 0xFC),
];

fn main() {
    let cli = Cli::parse();
    let data = std::fs::read(&cli.rom).expect("failed to read ROM");
    let cart = nes_core::Cartridge::from_bytes(&data).expect("failed to parse ROM");
    let mut console = nes_core::Console::new(&cart).expect("failed to create console");

    let sdl = sdl2::init().expect("SDL init failed");
    let video = sdl.video().expect("video init failed");
    let scale = cli.scale.max(1);
    let window: Window = video
        .window("CaveNes", 256 * scale, 240 * scale)
        .position_centered()
        .build()
        .expect("window failed");
    let mut canvas = window.renderer().build().expect("renderer failed");
    let mut texture = canvas
        .create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, (256, 240))
        .expect("texture failed");

    let mut event_pump = sdl.event_pump().expect("event pump failed");
    let mut running = true;
    let mut frame_start = Instant::now();

    while running {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => running = false,
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => running = false,
                Event::KeyDown { keycode: Some(k), .. } => set_key(&mut console, k, true),
                Event::KeyUp { keycode: Some(k), .. } => set_key(&mut console, k, false),
                _ => {}
            }
        }

        for _ in 0..29780 {
            console.step();
        }

        // Build RGB24 buffer from framebuffer + palette.
        let mut buf = vec![0u8; 256 * 240 * 3];
        for (i, &idx) in console.ppu.framebuffer.iter().enumerate() {
            let pal_byte = console.palette[((idx as usize) * 2).min(31)];
            let color_idx = (pal_byte & 0x0f) as usize;
            let (r, g, b) = PALETTE[color_idx.min(63)];
            buf[i * 3] = r;
            buf[i * 3 + 1] = g;
            buf[i * 3 + 2] = b;
        }
        texture.update(None, &buf, 256 * 3).expect("texture update failed");
        canvas.clear();
        canvas.copy(&texture, None, Some(Rect::new_unwrap(0, 0, 256 * scale, 240 * scale)));
        canvas.present();

        let elapsed = frame_start.elapsed();
        let target = Duration::from_micros(16_666);
        if elapsed < target {
            std::thread::sleep(target - elapsed);
        }
        frame_start = Instant::now();
    }
}

fn set_key(console: &mut nes_core::Console, key: Keycode, down: bool) {
    let c = &mut console.controller;
    match key {
        Keycode::Up => c.up = down,
        Keycode::Down => c.down = down,
        Keycode::Left => c.left = down,
        Keycode::Right => c.right = down,
        Keycode::Z => c.a = down,
        Keycode::X => c.b = down,
        Keycode::Return => c.start = down,
        Keycode::Backspace => c.select = down,
        _ => {}
    }
}
