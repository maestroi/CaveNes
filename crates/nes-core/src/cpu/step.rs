//! CPU step logic.

use super::Cpu;
use crate::console::Console;

impl Cpu {
    pub(crate) fn push(&mut self, console: &mut Console, val: u8) {
        console.write(0x0100 | self.sp as u16, val);
        self.sp = self.sp.wrapping_sub(1);
    }

    pub(crate) fn pull(&mut self, console: &mut Console) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        console.read(0x0100 | self.sp as u16)
    }

    pub(crate) fn set_zero(&mut self, val: u8) {
        self.status.zero = val == 0;
    }

    pub(crate) fn set_negative(&mut self, val: u8) {
        self.status.negative = val & 0x80 != 0;
    }

    pub(crate) fn set_zn(&mut self, val: u8) {
        self.set_zero(val);
        self.set_negative(val);
    }

    pub(crate) fn handle_interrupts(&mut self, console: &mut Console) {
        // NMI
        if self.nmi_line && !self.nmi_inhibit {
            self.nmi_inhibit = true;
            self.nmi_delay = 2;
        }
        if self.nmi_delay > 0 {
            self.nmi_delay -= 1;
            if self.nmi_delay == 0 {
                self.nmi_pending = true;
            }
        }
        if self.nmi_pending {
            self.nmi_pending = false;
            self.nmi_inhibit = false;
            self.push(console, (self.pc >> 8) as u8);
            self.push(console, self.pc as u8);
            self.push(console, (self.status.to_byte() & !0x10) | 0x20);
            self.pc = console.read(0xfffa) as u16 | (console.read(0xfffb) as u16) << 8;
            self.status.irq_disable = true;
            self.status.unused = true;
            self.status.brk = false;
            self.cycles += 7;
            return;
        }
        // IRQ
        if self.irq_line && !self.irq_inhibit && !self.status.irq_disable {
            self.irq_inhibit = true;
            self.irq_delay = 2;
        }
        if self.irq_delay > 0 {
            self.irq_delay -= 1;
            if self.irq_delay == 0 {
                self.irq_pending = true;
            }
        }
        if self.irq_pending {
            self.irq_pending = false;
            self.irq_inhibit = false;
            self.push(console, (self.pc >> 8) as u8);
            self.push(console, self.pc as u8);
            self.push(console, (self.status.to_byte() & !0x10) | 0x20);
            self.pc = console.read(0xfffe) as u16 | (console.read(0xffff) as u16) << 8;
            self.status.irq_disable = true;
            self.status.unused = true;
            self.status.brk = false;
            self.cycles += 7;
        }
    }

    pub fn step(&mut self, console: &mut Console) -> u8 {
        self.handle_interrupts(console);
        let opcode = console.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        let cycles = self.execute(opcode, console);
        self.cycles += cycles as u64;
        cycles
    }
}
