//! SDL2 desktop frontend.

use clap::Parser;
use sdl2::event::Event;
use nes_core::PALETTE;
use sdl2::keyboard::Keycode;
use sdl2::rect::Rect;
use sdl2::video::Window;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use std::sync::{Arc, Mutex};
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



struct ApuSample { current: Arc<Mutex<f32>> }
impl AudioCallback for ApuSample {
    type Channel = f32;
    fn callback(&mut self, out: &mut [f32]) {
        let v = *self.current.lock().unwrap();
        for x in out.iter_mut() { *x = v; }
    }
}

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

    let audio = sdl.audio().expect("audio init failed");
    let current_sample = Arc::new(Mutex::new(0.0f32));
    let audio_device = audio.open_playback(None, AudioSpecDesired { freq: Some(44100), channels: Some(1), samples: None }, |_| ApuSample { current: current_sample.clone() }).expect("audio open failed");
    audio_device.resume();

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

        *current_sample.lock().unwrap() = console.apu.output_sample();

        // Build RGB24 buffer from framebuffer + palette.
        let mut buf = vec![0u8; 256 * 240 * 3];
        for (i, &idx) in console.ppu.framebuffer.iter().enumerate() {
            let pal_byte = console.palette[idx as usize];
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
    use nes_core::controller::Button;
    let button = match key {
        Keycode::Up => Button::Up,
        Keycode::Down => Button::Down,
        Keycode::Left => Button::Left,
        Keycode::Right => Button::Right,
        Keycode::Z => Button::B,
        Keycode::X => Button::A,
        Keycode::Return => Button::Start,
        Keycode::RShift => Button::Select,
        _ => return,
    };
    console.set_button(button, down);
}
