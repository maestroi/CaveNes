//! Ricoh 2A03 CPU (MOS 6502-based).

mod execute;
mod step;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub carry: bool,
    pub zero: bool,
    pub irq_disable: bool,
    pub decimal: bool,
    pub brk: bool,
    pub overflow: bool,
    pub negative: bool,
    pub unused: bool,
}

impl Status {
    pub fn new() -> Self {
        Self { carry: false, zero: false, irq_disable: false, decimal: false, brk: false, overflow: false, negative: false, unused: true }
    }
    pub fn to_byte(&self) -> u8 {
        let mut b = 0u8;
        if self.carry { b |= 0x01; }
        if self.zero { b |= 0x02; }
        if self.irq_disable { b |= 0x04; }
        if self.decimal { b |= 0x08; }
        if self.brk { b |= 0x10; }
        if self.overflow { b |= 0x20; }
        if self.negative { b |= 0x40; }
        if self.unused { b |= 0x80; }
        b
    }
    pub fn from_byte(b: u8) -> Self {
        Self {
            carry: b & 0x01 != 0,
            zero: b & 0x02 != 0,
            irq_disable: b & 0x04 != 0,
            decimal: b & 0x08 != 0,
            brk: b & 0x10 != 0,
            overflow: b & 0x20 != 0,
            negative: b & 0x40 != 0,
            unused: b & 0x80 != 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub status: Status,
    pub cycles: u64,
    pub nmi_pending: bool,
    pub irq_pending: bool,
    pub nmi_line: bool,
    pub irq_line: bool,
    pub nmi_delay: u8,
    pub irq_delay: u8,
    pub nmi_inhibit: bool,
    pub irq_inhibit: bool,
    pub nmi_line_prev: bool,
    pub irq_line_prev: bool,
    pub nmi_line_prev_delay: u8,
    pub irq_line_prev_delay: u8,
    pub nmi_line_prev_inhibit: bool,
    pub irq_line_prev_inhibit: bool,
    pub nmi_line_prev_delay_count: u8,
    pub irq_line_prev_delay_count: u8,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            a: 0, x: 0, y: 0, sp: 0xff, pc: 0,
            status: Status::new(),
            cycles: 0,
            nmi_pending: false, irq_pending: false,
            nmi_line: false, irq_line: false,
            nmi_delay: 0, irq_delay: 0,
            nmi_inhibit: false, irq_inhibit: false,
            nmi_line_prev: false, irq_line_prev: false,
            nmi_line_prev_delay: 0, irq_line_prev_delay: 0,
            nmi_line_prev_inhibit: false, irq_line_prev_inhibit: false,
            nmi_line_prev_delay_count: 0, irq_line_prev_delay_count: 0,
        }
    }

    pub fn reset(&mut self, reset_vector: u16) {
        self.pc = reset_vector;
        self.sp = 0xff;
        self.status = Status::new();
        self.status.unused = true;
        self.nmi_pending = false;
        self.irq_pending = false;
        self.nmi_line = false;
        self.irq_line = false;
        self.nmi_delay = 0;
        self.irq_delay = 0;
        self.nmi_inhibit = false;
        self.irq_inhibit = false;
        self.nmi_line_prev = false;
        self.irq_line_prev = false;
        self.nmi_line_prev_delay = 0;
        self.irq_line_prev_delay = 0;
        self.nmi_line_prev_inhibit = false;
        self.irq_line_prev_inhibit = false;
        self.nmi_line_prev_delay_count = 0;
        self.irq_line_prev_delay_count = 0;
    }

    pub fn set_nmi(&mut self) {
        self.nmi_line = true;
    }

    pub fn set_irq(&mut self) {
        self.irq_line = true;
    }

    pub fn clear_nmi(&mut self) {
        self.nmi_line = false;
    }

    pub fn clear_irq(&mut self) {
        self.irq_line = false;
    }

    pub fn set_nmi_line(&mut self, line: bool) {
        self.nmi_line = line;
    }

    pub fn set_irq_line(&mut self, line: bool) {
        self.irq_line = line;
    }
}
