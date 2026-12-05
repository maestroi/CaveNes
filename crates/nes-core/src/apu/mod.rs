//! 2A03 APU (compact).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Apu {
    pub cycles: u64,
    pub regs: [u8; 32], // 0x4000-0x401f
    pub irq_line: bool,
    // triangle
    tri_phase: u8,
    tri_timer: u16,
    tri_reload: u16,
    tri_enabled: bool,
    // square
    sq: [Square; 2],
    // noise
    noise_shift: u16,
    noise_timer: u16,
    noise_reload: u16,
    noise_enabled: bool,
    noise_mode: u8,
    // dmc
    dmc_enabled: bool,
    dmc_timer: u16,
    dmc_sample_rate: u16,
    dmc_output: u8,
    dmc_irq_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Square {
    phase: u8,
    timer: u16,
    reload: u16,
    enabled: bool,
    duty: u8,
    volume: u8,
}

impl Square {
    fn new() -> Self {
        Self { phase: 0, timer: 0, reload: 0, enabled: false, duty: 0, volume: 0 }
    }
}

impl Apu {
    pub fn new() -> Self {
        Self {
            cycles: 0,
            regs: [0u8; 32],
            irq_line: false,
            tri_phase: 0,
            tri_timer: 0,
            tri_reload: 0,
            tri_enabled: false,
            sq: [Square::new(), Square::new()],
            noise_shift: 0x7fff,
            noise_timer: 0,
            noise_reload: 0,
            noise_enabled: false,
            noise_mode: 0,
            dmc_enabled: false,
            dmc_timer: 0,
            dmc_sample_rate: 0,
            dmc_output: 0,
            dmc_irq_enabled: false,
        }
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
    pub fn tick(&mut self) {
        self.cycles += 1;
        // triangle
        if self.tri_enabled && self.tri_timer > 0 {
            self.tri_timer -= 1;
            if self.tri_timer == 0 {
                self.tri_phase = (self.tri_phase + 1) % 32;
                self.tri_timer = self.tri_reload;
            }
        }
        // squares
        for s in self.sq.iter_mut() {
            if s.enabled && s.timer > 0 {
                s.timer -= 1;
                if s.timer == 0 {
                    s.phase = (s.phase + 1) % 8;
                    s.timer = s.reload;
                }
            }
        }
        // noise
        if self.noise_enabled && self.noise_timer > 0 {
            self.noise_timer -= 1;
            if self.noise_timer == 0 {
                let bit = self.noise_shift & 1;
                self.noise_shift >>= 1;
                if bit != 0 {
                    self.noise_shift ^= 0x8005;
                }
                self.noise_timer = self.noise_reload;
            }
        }
        // dmc
        if self.dmc_enabled && self.dmc_timer > 0 {
            self.dmc_timer -= 1;
            if self.dmc_timer == 0 {
                self.dmc_output = 0;
                if self.dmc_irq_enabled {
                    self.irq_line = true;
                }
            }
        }
    }
    pub fn read(&mut self, addr: u16) -> u8 {
        if addr == 0x4015 {
            let v = self.regs[0x15];
            self.irq_line = false;
            v
        } else {
            0
        }
    }
    pub fn write(&mut self, addr: u16, val: u8) {
        if addr < 0x4000 || addr > 0x4015 { return; }
        self.regs[(addr - 0x4000) as usize] = val;
        match addr {
            0x4000 => {
                self.tri_reload = ((self.regs[0x00] as u16 & 0x0f) << 8) | self.regs[0x01] as u16;
                self.tri_enabled = val & 0x80 != 0;
                self.tri_phase = 0;
                self.tri_timer = self.tri_reload;
            }
            0x4001 => {
                self.tri_reload = ((self.regs[0x00] as u16 & 0x0f) << 8) | self.regs[0x01] as u16;
                self.tri_enabled = val & 0x80 != 0;
                self.tri_phase = 0;
                self.tri_timer = self.tri_reload;
            }
            0x4002 => {
                self.sq[0].reload = ((val as u16 & 0x0f) << 8) | self.regs[0x03] as u16;
                self.sq[0].duty = (val >> 6) & 0x03;
                self.sq[0].enabled = val & 0x08 != 0;
                self.sq[0].volume = (val >> 4) & 0x07;
                self.sq[0].phase = 0;
                self.sq[0].timer = self.sq[0].reload;
            }
            0x4003 => {
                self.sq[0].reload = ((self.regs[0x02] as u16 & 0x0f) << 8) | val as u16;
            }
            0x4004 => {
                self.sq[1].reload = ((val as u16 & 0x0f) << 8) | self.regs[0x05] as u16;
                self.sq[1].duty = (val >> 6) & 0x03;
                self.sq[1].enabled = val & 0x08 != 0;
                self.sq[1].volume = (val >> 4) & 0x07;
                self.sq[1].phase = 0;
                self.sq[1].timer = self.sq[1].reload;
            }
            0x4005 => {
                self.sq[1].reload = ((self.regs[0x04] as u16 & 0x0f) << 8) | val as u16;
            }
            0x4006 => {
                self.noise_reload = ((val as u16 & 0x0f) << 8) | self.regs[0x07] as u16;
                self.noise_mode = (val >> 6) & 0x03;
                self.noise_enabled = val & 0x08 != 0;
                self.noise_timer = self.noise_reload;
            }
            0x4007 => {
                self.noise_reload = ((self.regs[0x06] as u16 & 0x0f) << 8) | val as u16;
            }
            0x4008 => {
                self.dmc_enabled = val & 0x80 != 0;
                self.dmc_irq_enabled = val & 0x40 != 0;
                self.dmc_sample_rate = ((val as u16 & 0x0f) << 8) | self.regs[0x09] as u16;
                self.dmc_timer = self.dmc_sample_rate;
            }
            0x4009 => {
                self.dmc_sample_rate = ((self.regs[0x08] as u16 & 0x0f) << 8) | val as u16;
            }
            0x4010 => {
                self.dmc_enabled = val & 0x80 != 0;
                self.dmc_irq_enabled = val & 0x40 != 0;
                self.dmc_sample_rate = ((val as u16 & 0x0f) << 8) | self.regs[0x09] as u16;
                self.dmc_timer = self.dmc_sample_rate;
            }
            0x4011 => {
                self.dmc_sample_rate = ((self.regs[0x10] as u16 & 0x0f) << 8) | val as u16;
            }
            0x4015 => {
                self.irq_line = val & 0x01 != 0;
            }
            _ => {}
        }
    }
    pub fn irq_line(&self) -> bool { self.irq_line }
}

const PULSE_DUTY: [[u8; 8]; 4] = [[0,1,0,0,0,0,0,0], [0,1,1,0,0,0,0,0], [0,1,1,1,1,0,0,0], [1,0,0,1,1,1,1,1]];
const TRI_SEQ: [u8; 32] = [15,14,13,12,11,10,9,8,7,6,5,4,3,2,1,0, 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15];

impl Apu {
    pub fn output_sample(&self) -> f32 {
        let mut p = 0.0;
        for s in self.sq.iter() {
            let v = if s.enabled && PULSE_DUTY[(s.duty & 3) as usize][(s.phase & 7) as usize] == 1 {
                s.volume as f32
            } else {
                0.0
            };
            p += v;
        }
        let t = if self.tri_enabled { TRI_SEQ[(self.tri_phase % 32) as usize] as f32 } else { 0.0 };
        let n = if self.noise_enabled && self.noise_shift & 1 == 0 { 15.0 } else { 0.0 };
        let d = self.dmc_output as f32;
        let pulse_out = if p == 0.0 { 0.0 } else { 95.88 / (8128.0 / p + 100.0) };
        let tnd_out = if t + n + d == 0.0 { 0.0 } else { 159.79 / (1.0 / (t / 8227.0 + n / 12241.0 + d / 22638.0) + 100.0) };
        pulse_out + tnd_out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence() {
        assert_eq!(Apu::new().output_sample(), 0.0);
    }

    #[test]
    fn pulse1_sounding() {
        let mut a = Apu::new();
        a.write(0x4002, 0xF8);
        let s = a.output_sample();
        assert!(s > 0.0 && s <= 1.0);
    }
}
