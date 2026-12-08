//! Controller input.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Controller {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub start: bool,
    pub select: bool,
    pub strobe: bool,
    pub shift: u8,
}

impl Default for Controller {
    fn default() -> Self {
        Self { up: false, down: false, left: false, right: false, a: false, b: false, start: false, select: false, strobe: false, shift: 0 }
    }
}

impl Controller {
    pub fn new() -> Self { Self::default() }

    pub fn write(&mut self, val: u8) {
        self.strobe = val & 0x01 != 0;
        if self.strobe {
            self.shift = 0;
        }
    }

    pub fn read(&mut self) -> u8 {
        if self.strobe {
            // Strobe high: report current A button state.
            return if self.a { 0x01 } else { 0x00 };
        }
        let bits = [
            self.a, self.b, self.select, self.start,
            self.up, self.down, self.left, self.right,
        ];
        let bit = if self.shift < 8 { bits[self.shift as usize] } else { true };
        self.shift = self.shift.wrapping_add(1);
        if bit { 0x01 } else { 0x00 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button { A, B, Select, Start, Up, Down, Left, Right }

impl Controller {
    pub fn set(&mut self, button: Button, pressed: bool) {
        match button {
            Button::A => self.a = pressed,
            Button::B => self.b = pressed,
            Button::Select => self.select = pressed,
            Button::Start => self.start = pressed,
            Button::Up => self.up = pressed,
            Button::Down => self.down = pressed,
            Button::Left => self.left = pressed,
            Button::Right => self.right = pressed,
        }
    }
}
