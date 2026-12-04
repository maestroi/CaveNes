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
}

impl Default for Controller {
    fn default() -> Self {
        Self { up: false, down: false, left: false, right: false, a: false, b: false, start: false, select: false }
    }
}

impl Controller {
    pub fn new() -> Self { Self::default() }

    pub fn read(&self) -> u8 {
        let mut v = 0u8;
        if self.up { v |= 0x01; }
        if self.down { v |= 0x02; }
        if self.left { v |= 0x04; }
        if self.right { v |= 0x08; }
        if self.a { v |= 0x10; }
        if self.b { v |= 0x20; }
        if self.start { v |= 0x40; }
        if self.select { v |= 0x80; }
        v
    }
}
