//! CPU execute logic.

use super::{Cpu, Status};
use crate::console::Console;

impl Cpu {
    pub(crate) fn read_imm(&mut self, console: &mut Console) -> u8 {
        let v = console.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    pub(crate) fn read_abs_addr(&mut self, console: &mut Console) -> u16 {
        let lo = console.read(self.pc);
        let hi = console.read(self.pc.wrapping_add(1));
        self.pc = self.pc.wrapping_add(2);
        lo as u16 | (hi as u16) << 8
    }

    pub(crate) fn read_zp(&mut self, console: &mut Console, addr: u8) -> u8 {
        console.read(addr as u16)
    }

    pub(crate) fn read_zp_x(&mut self, console: &mut Console, addr: u8) -> u8 {
        let a = addr.wrapping_add(self.x);
        console.read(a as u16)
    }

    pub(crate) fn read_zp_y(&mut self, console: &mut Console, addr: u8) -> u8 {
        let a = addr.wrapping_add(self.y);
        console.read(a as u16)
    }

    pub(crate) fn read_abs(&mut self, console: &mut Console, addr: u16) -> u8 {
        console.read(addr)
    }

    pub(crate) fn read_abs_x(&mut self, console: &mut Console, addr: u16) -> u8 {
        let a = addr.wrapping_add(self.x as u16);
        console.read(a)
    }

    pub(crate) fn read_abs_y(&mut self, console: &mut Console, addr: u16) -> u8 {
        let a = addr.wrapping_add(self.y as u16);
        console.read(a)
    }

    pub(crate) fn read_ind(&mut self, console: &mut Console, addr: u16) -> u8 {
        let lo = console.read(addr);
        let hi = console.read(addr.wrapping_add(1));
        let target = lo as u16 | (hi as u16) << 8;
        console.read(target)
    }

    pub(crate) fn read_ind_x(&mut self, console: &mut Console, addr: u8) -> u8 {
        let a = addr.wrapping_add(self.x);
        let lo = console.read(a as u16);
        let hi = console.read(a.wrapping_add(1) as u16);
        let target = lo as u16 | (hi as u16) << 8;
        console.read(target)
    }

    pub(crate) fn read_ind_y(&mut self, console: &mut Console, addr: u8) -> u8 {
        let lo = console.read(addr as u16);
        let hi = console.read(addr.wrapping_add(1) as u16);
        let target = lo as u16 | (hi as u16) << 8;
        let a = target.wrapping_add(self.y as u16);
        console.read(a)
    }

    pub(crate) fn write_zp(&mut self, console: &mut Console, addr: u8, val: u8) {
        console.write(addr as u16, val);
    }

    pub(crate) fn write_zp_x(&mut self, console: &mut Console, addr: u8, val: u8) {
        let a = addr.wrapping_add(self.x);
        console.write(a as u16, val);
    }

    pub(crate) fn write_zp_y(&mut self, console: &mut Console, addr: u8, val: u8) {
        let a = addr.wrapping_add(self.y);
        console.write(a as u16, val);
    }

    pub(crate) fn write_abs(&mut self, console: &mut Console, addr: u16, val: u8) {
        console.write(addr, val);
    }

    pub(crate) fn write_abs_x(&mut self, console: &mut Console, addr: u16, val: u8) {
        let a = addr.wrapping_add(self.x as u16);
        console.write(a, val);
    }

    pub(crate) fn write_abs_y(&mut self, console: &mut Console, addr: u16, val: u8) {
        let a = addr.wrapping_add(self.y as u16);
        console.write(a, val);
    }

    pub(crate) fn write_ind_x(&mut self, console: &mut Console, addr: u8, val: u8) {
        let a = addr.wrapping_add(self.x);
        let lo = console.read(a as u16);
        let hi = console.read(a.wrapping_add(1) as u16);
        let target = lo as u16 | (hi as u16) << 8;
        console.write(target, val);
    }

    pub(crate) fn write_ind_y(&mut self, console: &mut Console, addr: u8, val: u8) {
        let lo = console.read(addr as u16);
        let hi = console.read(addr.wrapping_add(1) as u16);
        let target = lo as u16 | (hi as u16) << 8;
        let a = target.wrapping_add(self.y as u16);
        console.write(a, val);
    }

    pub(crate) fn page_cross(&self, addr: u16, offset: u16) -> bool {
        (addr & 0xff00) != ((addr.wrapping_add(offset)) & 0xff00)
    }

    pub(crate) fn adc(&mut self, v: u8, _console: &mut Console) {
        let carry = if self.status.carry { 1u16 } else { 0 };
        let sum = self.a as u16 + v as u16 + carry;
        self.status.carry = sum > 0xff;
        self.status.overflow = (!(self.a ^ v) & (self.a ^ sum as u8) & 0x80) != 0;
        self.a = sum as u8;
        self.set_zn(self.a);
    }

    pub(crate) fn and(&mut self, v: u8, _console: &mut Console) {
        self.a &= v;
        self.set_zn(self.a);
    }

    pub(crate) fn ora(&mut self, v: u8, _console: &mut Console) {
        self.a |= v;
        self.set_zn(self.a);
    }

    pub(crate) fn eor(&mut self, v: u8, _console: &mut Console) {
        self.a ^= v;
        self.set_zn(self.a);
    }

    pub(crate) fn sbc(&mut self, v: u8, _console: &mut Console) {
        let carry = if self.status.carry { 0u16 } else { 1 };
        let diff = self.a as i16 - v as i16 - carry as i16;
        self.status.carry = diff >= 0;
        self.status.overflow = (self.a ^ v) & (self.a ^ diff as u8) & 0x80 != 0;
        self.a = diff as u8;
        self.set_zn(self.a);
    }

    pub(crate) fn cmp(&mut self, v: u8, _console: &mut Console) {
        let diff = self.a as i16 - v as i16;
        self.status.carry = diff >= 0;
        self.set_zn(diff as u8);
    }

    pub(crate) fn dec(&mut self, v: u8, _console: &mut Console) -> u8 {
        let r = v.wrapping_sub(1);
        self.set_zn(r);
        r
    }

    pub(crate) fn inc(&mut self, v: u8, _console: &mut Console) -> u8 {
        let r = v.wrapping_add(1);
        self.set_zn(r);
        r
    }

    pub(crate) fn asl(&mut self, v: u8, _console: &mut Console) -> u8 {
        let r = v << 1;
        self.status.carry = v & 0x80 != 0;
        self.set_zn(r);
        r
    }

    pub(crate) fn lsr(&mut self, v: u8, _console: &mut Console) -> u8 {
        let r = v >> 1;
        self.status.carry = v & 0x01 != 0;
        self.set_zn(r);
        r
    }

    pub(crate) fn rol(&mut self, v: u8, _console: &mut Console) -> u8 {
        let carry = if self.status.carry { 1u8 } else { 0 };
        let r = (v << 1) | carry;
        self.status.carry = v & 0x80 != 0;
        self.set_zn(r);
        r
    }

    pub(crate) fn ror(&mut self, v: u8, _console: &mut Console) -> u8 {
        let carry = if self.status.carry { 0x80 } else { 0 };
        let r = (v >> 1) | carry;
        self.status.carry = v & 0x01 != 0;
        self.set_zn(r);
        r
    }

    pub(crate) fn branch(&mut self, _console: &mut Console, offset: i8, taken: bool) -> u8 {
        let mut cycles = 2u8;
        if taken {
            self.pc = self.pc.wrapping_add(offset as u16);
            cycles = 3;
        }
        cycles
    }
}

impl Cpu {
    pub fn execute(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let mut cycles;
        match opcode {
            // ADC
            0x69 => { let v = self.read_imm(console); cycles = 2; self.adc(v, console); }
            0x65 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.adc(v, console); }
            0x75 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.adc(v, console); }
            0x6d => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.adc(v, console); }
            0x7d => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.adc(v, console); }
            0x79 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.adc(v, console); }
            0x61 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.adc(v, console); }
            0x71 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.adc(v, console); }
            // SBC
            0xeb => { let v = self.read_imm(console); cycles = 2; self.sbc(v, console); }
            0xe9 => { let v = self.read_imm(console); cycles = 2; self.sbc(v, console); }
            0xe5 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.sbc(v, console); }
            0xf5 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.sbc(v, console); }
            0xed => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.sbc(v, console); }
            0xfd => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.sbc(v, console); }
            0xf9 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.sbc(v, console); }
            0xe1 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.sbc(v, console); }
            0xf1 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.sbc(v, console); }
            // AND
            0x29 => { let v = self.read_imm(console); cycles = 2; self.and(v, console); }
            0x25 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.and(v, console); }
            0x35 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.and(v, console); }
            0x2d => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.and(v, console); }
            0x3d => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.and(v, console); }
            0x39 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.and(v, console); }
            0x21 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.and(v, console); }
            0x31 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.and(v, console); }
            // ORA
            0x09 => { let v = self.read_imm(console); cycles = 2; self.ora(v, console); }
            0x05 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.ora(v, console); }
            0x15 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.ora(v, console); }
            0x0d => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.ora(v, console); }
            0x1d => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.ora(v, console); }
            0x19 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.ora(v, console); }
            0x01 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.ora(v, console); }
            0x11 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.ora(v, console); }
            // EOR
            0x49 => { let v = self.read_imm(console); cycles = 2; self.eor(v, console); }
            0x45 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.eor(v, console); }
            0x55 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.eor(v, console); }
            0x4d => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.eor(v, console); }
            0x5d => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.eor(v, console); }
            0x59 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.eor(v, console); }
            0x41 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.eor(v, console); }
            0x51 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.eor(v, console); }
            // CMP
            0xc9 => { let v = self.read_imm(console); cycles = 2; self.cmp(v, console); }
            0xc5 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.cmp(v, console); }
            0xd5 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.cmp(v, console); }
            0xcd => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.cmp(v, console); }
            0xdd => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.cmp(v, console); }
            0xd9 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.cmp(v, console); }
            0xc1 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.cmp(v, console); }
            0xd1 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.cmp(v, console); }
            _ => { cycles = self.execute_more(opcode, console); }
        }
        cycles
    }
}

impl Cpu {
    pub fn execute_more(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let mut cycles;
        match opcode {
            // LDA
            0xa9 => { let v = self.read_imm(console); cycles = 2; self.a = v; self.set_zn(self.a); }
            0xa5 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.a = v; self.set_zn(self.a); }
            0xb5 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.a = v; self.set_zn(self.a); }
            0xad => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.a = v; self.set_zn(self.a); }
            0xbd => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.a = v; self.set_zn(self.a); }
            0xb9 => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.a = v; self.set_zn(self.a); }
            0xa1 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.a = v; self.set_zn(self.a); }
            0xb1 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.a = v; self.set_zn(self.a); }
            // LDX
            0xa2 => { let v = self.read_imm(console); cycles = 2; self.x = v; self.set_zn(self.x); }
            0xa6 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.x = v; self.set_zn(self.x); }
            0xb6 => { let addr = self.read_imm(console); let v = self.read_zp_y(console, addr); cycles = 4; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } self.x = v; self.set_zn(self.x); }
            0xae => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.x = v; self.set_zn(self.x); }
            0xbe => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } self.x = v; self.set_zn(self.x); }
            // LDY
            0xa0 => { let v = self.read_imm(console); cycles = 2; self.y = v; self.set_zn(self.y); }
            0xa4 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; self.y = v; self.set_zn(self.y); }
            0xb4 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } self.y = v; self.set_zn(self.y); }
            0xac => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } self.y = v; self.set_zn(self.y); }
            0xbc => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } self.y = v; self.set_zn(self.y); }
            // STA
            0x85 => { let addr = self.read_imm(console); self.write_zp(console, addr, self.a); cycles = 3; }
            0x95 => { let addr = self.read_imm(console); self.write_zp_x(console, addr, self.a); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x8d => { let addr = self.read_abs_addr(console); self.write_abs(console, addr, self.a); cycles = 4; }
            0x9d => { let addr = self.read_abs_addr(console); self.write_abs_x(console, addr, self.a); cycles = 5; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0x99 => { let addr = self.read_abs_addr(console); self.write_abs_y(console, addr, self.a); cycles = 5; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            0x81 => { let addr = self.read_imm(console); self.write_ind_x(console, addr, self.a); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x91 => { let addr = self.read_imm(console); self.write_ind_y(console, addr, self.a); cycles = 6; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            // STX
            0x86 => { let addr = self.read_imm(console); self.write_zp(console, addr, self.x); cycles = 3; }
            0x96 => { let addr = self.read_imm(console); self.write_zp_y(console, addr, self.x); cycles = 4; }
            0x8e => { let addr = self.read_abs_addr(console); self.write_abs(console, addr, self.x); cycles = 4; }
            // STY
            0x84 => { let addr = self.read_imm(console); self.write_zp(console, addr, self.y); cycles = 3; }
            0x8c => { let addr = self.read_abs_addr(console); self.write_abs(console, addr, self.y); cycles = 4; }
            0x94 => { let addr = self.read_imm(console); self.write_zp_x(console, addr, self.y); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            _ => { cycles = self.execute_more2(opcode, console); }
        }
        cycles
    }
}

impl Cpu {
    pub fn execute_more2(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let cycles;
        match opcode {
            // Stack
            0x48 => { self.push(console, self.a); cycles = 3; }
            0x08 => { self.push(console, self.status.to_byte() | 0x30); cycles = 3; }
            0x68 => { self.a = self.pull(console); self.set_zn(self.a); cycles = 4; }
            0x28 => { self.status = Status::from_byte(self.pull(console)); self.status.brk = false; self.status.unused = true; cycles = 4; }
            0x40 => { self.status = Status::from_byte(self.pull(console)); self.status.brk = false; self.status.unused = true; self.pc = self.pull(console) as u16 | (self.pull(console) as u16) << 8; cycles = 6; }
            0x60 => { let lo = self.pull(console); let hi = self.pull(console); self.pc = lo as u16 | (hi as u16) << 8; self.pc = self.pc.wrapping_add(1); cycles = 6; }
            // Transfers
            0x98 => { self.a = self.y; self.set_zn(self.a); cycles = 2; }
            0x8a => { self.a = self.x; self.set_zn(self.a); cycles = 2; }
            0xaa => { self.x = self.a; self.set_zn(self.x); cycles = 2; }
            0xa8 => { self.y = self.a; self.set_zn(self.y); cycles = 2; }
            0xba => { self.x = self.sp; self.set_zn(self.x); cycles = 2; }
            0x9a => { self.sp = self.x; cycles = 2; }
            // Branches
            0x10 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, !self.status.negative); }
            0x30 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, self.status.negative); }
            0x50 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, !self.status.overflow); }
            0x70 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, self.status.overflow); }
            0x90 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, !self.status.carry); }
            0xB0 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, self.status.carry); }
            0xD0 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, !self.status.zero); }
            0xF0 => { let offset = self.read_imm(console) as i8; cycles = self.branch(console, offset, self.status.zero); }
            // Jumps
            0x4c => { let addr = self.read_abs_addr(console); self.pc = addr; cycles = 3; }
            0x6c => { let addr = self.read_abs_addr(console); let lo = console.read(addr); let hi = console.read((addr & 0xFF00) | ((addr.wrapping_add(1)) & 0x00FF)); self.pc = lo as u16 | (hi as u16) << 8; cycles = 6; }
            // Flags
            0x18 => { self.status.carry = false; cycles = 2; }
            0x38 => { self.status.carry = true; cycles = 2; }
            0x58 => { self.status.irq_disable = false; cycles = 2; }
            0xb8 => { self.status.overflow = false; cycles = 2; }
            0x78 => { self.status.irq_disable = true; cycles = 2; }
            0xd8 => { self.status.decimal = false; cycles = 2; }
            0xf8 => { self.status.decimal = true; cycles = 2; }
            // NOP
            0xea => { cycles = 2; }
            0x1a => { cycles = 2; }
            0x3a => { cycles = 2; }
            0x5a => { cycles = 2; }
            0x7a => { cycles = 2; }
            0xda => { cycles = 2; }
            0xfa => { cycles = 2; }
            // Inc/Dec
            0xe8 => { self.x = self.x.wrapping_add(1); self.set_zn(self.x); cycles = 2; }
            0xc8 => { self.y = self.y.wrapping_add(1); self.set_zn(self.y); cycles = 2; }
            0xca => { self.x = self.x.wrapping_sub(1); self.set_zn(self.x); cycles = 2; }
            0x88 => { self.y = self.y.wrapping_sub(1); self.set_zn(self.y); cycles = 2; }
            // BIT
            0x24 => { let addr = self.read_imm(console); let m = self.read_zp(console, addr); self.status.zero = (self.a & m) == 0; self.status.negative = m & 0x80 != 0; self.status.overflow = m & 0x40 != 0; cycles = 3; }
            0x2c => { let addr = self.read_abs_addr(console); let m = self.read_abs(console, addr); self.status.zero = (self.a & m) == 0; self.status.negative = m & 0x80 != 0; self.status.overflow = m & 0x40 != 0; cycles = 4; }
            _ => { cycles = self.execute_more3(opcode, console); }
        }
        cycles
    }
}

impl Cpu {
    pub fn execute_more3(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let mut cycles;
        match opcode {
            // INC
            0xe6 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.inc(v, console); self.write_zp(console, addr, r); cycles = 5; }
            0xf6 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.inc(v, console); self.write_zp_x(console, addr, r); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xee => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.inc(v, console); self.write_abs(console, addr, r); cycles = 6; }
            0xfe => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.inc(v, console); self.write_abs_x(console, addr, r); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // DEC
            0xc6 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.dec(v, console); self.write_zp(console, addr, r); cycles = 5; }
            0xd6 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.dec(v, console); self.write_zp_x(console, addr, r); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xce => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.dec(v, console); self.write_abs(console, addr, r); cycles = 6; }
            0xde => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.dec(v, console); self.write_abs_x(console, addr, r); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // ASL
            0x0a => { self.a = self.asl(self.a, console); cycles = 2; }
            0x06 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.asl(v, console); self.write_zp(console, addr, r); cycles = 5; }
            0x16 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.asl(v, console); self.write_zp_x(console, addr, r); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x0e => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.asl(v, console); self.write_abs(console, addr, r); cycles = 6; }
            0x1e => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.asl(v, console); self.write_abs_x(console, addr, r); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // LSR
            0x4a => { self.a = self.lsr(self.a, console); cycles = 2; }
            0x46 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.lsr(v, console); self.write_zp(console, addr, r); cycles = 5; }
            0x56 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.lsr(v, console); self.write_zp_x(console, addr, r); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x4e => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.lsr(v, console); self.write_abs(console, addr, r); cycles = 6; }
            0x5e => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.lsr(v, console); self.write_abs_x(console, addr, r); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // ROL
            0x2a => { self.a = self.rol(self.a, console); cycles = 2; }
            0x26 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.rol(v, console); self.write_zp(console, addr, r); cycles = 5; }
            0x36 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.rol(v, console); self.write_zp_x(console, addr, r); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x2e => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.rol(v, console); self.write_abs(console, addr, r); cycles = 6; }
            0x3e => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.rol(v, console); self.write_abs_x(console, addr, r); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // ROR
            0x6a => { self.a = self.ror(self.a, console); cycles = 2; }
            0x66 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.ror(v, console); self.write_zp(console, addr, r); cycles = 5; }
            0x76 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.ror(v, console); self.write_zp_x(console, addr, r); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x6e => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.ror(v, console); self.write_abs(console, addr, r); cycles = 6; }
            0x7e => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.ror(v, console); self.write_abs_x(console, addr, r); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // CPX
            0xe0 => { let v = self.read_imm(console); cycles = 2; let diff = self.x as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); }
            0xe4 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; let diff = self.x as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); }
            0xec => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } let diff = self.x as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); }
            // CPY
            0xc0 => { let v = self.read_imm(console); cycles = 2; let diff = self.y as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); }
            0xc4 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); cycles = 3; let diff = self.y as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); }
            0xcc => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); cycles = 4; if self.page_cross(addr, 0) { cycles += 1; } let diff = self.y as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); }
            // JSR
            0x20 => { let addr = self.read_abs_addr(console); let ret = self.pc.wrapping_sub(1); self.push(console, (ret >> 8) as u8); self.push(console, ret as u8); self.pc = addr; cycles = 6; }
            // BRK
            0x00 => { self.push(console, (self.pc.wrapping_add(1) >> 8) as u8); self.push(console, self.pc.wrapping_add(1) as u8); self.push(console, self.status.to_byte() | 0x30); self.status.brk = false; self.status.unused = true; self.status.irq_disable = true; self.pc = console.read(0xfffe) as u16 | (console.read(0xffff) as u16) << 8; cycles = 7; }
            _ => { cycles = self.execute_more4(opcode, console); }
        }
        cycles
    }
}

impl Cpu {
    pub fn execute_more4(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let mut cycles;
        match opcode {
            // SLO: ASL + ORA
            0x07 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.asl(v, console); self.write_zp(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 5; }
            0x17 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.asl(v, console); self.write_zp_x(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x0f => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.asl(v, console); self.write_abs(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 6; }
            0x1f => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.asl(v, console); self.write_abs_x(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0x1b => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); let r = self.asl(v, console); self.write_abs_y(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 7; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            0x03 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); let r = self.asl(v, console); self.write_ind_x(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 8; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x13 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); let r = self.asl(v, console); self.write_ind_y(console, addr, r); self.a = self.a | r; self.set_zn(self.a); cycles = 8; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            // RLA: ROL + AND
            0x27 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.rol(v, console); self.write_zp(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 5; }
            0x37 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.rol(v, console); self.write_zp_x(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x2f => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.rol(v, console); self.write_abs(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 6; }
            0x3f => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.rol(v, console); self.write_abs_x(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0x3b => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); let r = self.rol(v, console); self.write_abs_y(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 7; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            0x23 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); let r = self.rol(v, console); self.write_ind_x(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 8; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x33 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); let r = self.rol(v, console); self.write_ind_y(console, addr, r); self.a = self.a & r; self.set_zn(self.a); cycles = 8; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            // SRE: LSR + EOR
            0x47 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.lsr(v, console); self.write_zp(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 5; }
            0x57 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.lsr(v, console); self.write_zp_x(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x5b => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); let r = self.lsr(v, console); self.write_abs_y(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 7; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            0x43 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); let r = self.lsr(v, console); self.write_ind_x(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 8; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x53 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); let r = self.lsr(v, console); self.write_ind_y(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 8; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            // RRA: ROR + ADC
            0x67 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.ror(v, console); self.write_zp(console, addr, r); self.adc(r, console); cycles = 5; }
            0x77 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.ror(v, console); self.write_zp_x(console, addr, r); self.adc(r, console); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x7b => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); let r = self.ror(v, console); self.write_abs_y(console, addr, r); self.adc(r, console); cycles = 7; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            0x63 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); let r = self.ror(v, console); self.write_ind_x(console, addr, r); self.adc(r, console); cycles = 8; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x73 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); let r = self.ror(v, console); self.write_ind_y(console, addr, r); self.adc(r, console); cycles = 8; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            _ => { cycles = self.execute_more5(opcode, console); }
        }
        cycles
    }
}

impl Cpu {
    pub fn execute_more5(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let mut cycles;
        match opcode {
            // ANC: AND + set C as ASL
            0x0b => { let v = self.read_imm(console); self.a = self.a & v; self.status.carry = self.a & 0x80 != 0; self.set_zn(self.a); cycles = 2; }
            0x2b => { let v = self.read_imm(console); self.a = self.a & v; self.status.carry = self.a & 0x80 != 0; self.set_zn(self.a); cycles = 2; }
            0x1f => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); self.a = self.a & v; self.status.carry = self.a & 0x80 != 0; self.set_zn(self.a); cycles = 4; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x2f => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); self.a = self.a & v; self.status.carry = self.a & 0x80 != 0; self.set_zn(self.a); cycles = 4; }
            0x3f => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); self.a = self.a & v; self.status.carry = self.a & 0x80 != 0; self.set_zn(self.a); cycles = 4; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // ALR: AND + LSR
            0x4b => { let v = self.read_imm(console); self.a = self.a & v; self.status.carry = self.a & 0x01 != 0; self.a = self.a >> 1; self.set_zn(self.a); cycles = 2; }
            0x5b => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); self.a = self.a & v; self.status.carry = self.a & 0x01 != 0; self.a = self.a >> 1; self.set_zn(self.a); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // ARR: AND + ROR + V check
            0x6b => { let v = self.read_imm(console); self.a = self.a & v; self.status.carry = self.a & 0x01 != 0; self.a = self.a >> 1; self.status.overflow = (self.a & 0x40) != 0; self.set_zn(self.a); cycles = 2; }
            0x7b => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); self.a = self.a & v; self.status.carry = self.a & 0x01 != 0; self.a = self.a >> 1; self.status.overflow = (self.a & 0x40) != 0; self.set_zn(self.a); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // XAA: AND X + AND oper
            0x8b => { let v = self.read_imm(console); self.a = self.a & v; self.set_zn(self.a); cycles = 2; }
            // AXS: AND X + SBC
            0xcb => { let v = self.read_imm(console); let diff = self.a as i16 - v as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 2; }
            // DCP: DEC + CMP
            0xc7 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.dec(v, console); self.write_zp(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 5; }
            0xd7 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.dec(v, console); self.write_zp_x(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xc3 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); let r = self.dec(v, console); self.write_ind_x(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 8; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xd3 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); let r = self.dec(v, console); self.write_ind_y(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 8; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            // ISC: INC + SBC
            0xe7 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); let r = self.inc(v, console); self.write_zp(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 5; }
            0xf7 => { let addr = self.read_imm(console); let v = self.read_zp_x(console, addr); let r = self.inc(v, console); self.write_zp_x(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xef => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.inc(v, console); self.write_abs(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 6; }
            0xff => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.inc(v, console); self.write_abs_x(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0xe3 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); let r = self.inc(v, console); self.write_ind_x(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 8; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xf3 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); let r = self.inc(v, console); self.write_ind_y(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 8; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            0xfb => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); let r = self.inc(v, console); self.write_abs_y(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 7; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            0x4f => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.lsr(v, console); self.write_abs(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 6; }
            0x5f => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.lsr(v, console); self.write_abs_x(console, addr, r); self.a = self.a ^ r; self.set_zn(self.a); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0x6f => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.ror(v, console); self.write_abs(console, addr, r); self.adc(r, console); cycles = 6; }
            0x7f => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.ror(v, console); self.write_abs_x(console, addr, r); self.adc(r, console); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0xcf => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); let r = self.dec(v, console); self.write_abs(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 6; }
            0xdf => { let addr = self.read_abs_addr(console); let v = self.read_abs_x(console, addr); let r = self.dec(v, console); self.write_abs_x(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 7; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            0xdb => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); let r = self.dec(v, console); self.write_abs_y(console, addr, r); let diff = self.a as i16 - r as i16; self.status.carry = diff >= 0; self.set_zn(diff as u8); cycles = 7; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            _ => { cycles = self.execute_more6(opcode, console); }
        }
        cycles
    }
}

impl Cpu {
    pub fn execute_more6(&mut self, opcode: u8, console: &mut Console) -> u8 {
        let mut cycles;
        match opcode {
            // LAX: LDA + LDX
            0xa3 => { let addr = self.read_imm(console); let v = self.read_ind_x(console, addr); self.a = v; self.x = v; self.set_zn(self.a); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0xa7 => { let addr = self.read_imm(console); let v = self.read_zp(console, addr); self.a = v; self.x = v; self.set_zn(self.a); cycles = 3; }
            0xab => { let v = self.read_imm(console); self.a = v; self.x = v; self.set_zn(self.a); cycles = 2; }
            0xaf => { let addr = self.read_abs_addr(console); let v = self.read_abs(console, addr); self.a = v; self.x = v; self.set_zn(self.a); cycles = 4; }
            0xb3 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); self.a = v; self.x = v; self.set_zn(self.a); cycles = 5; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            0xb7 => { let addr = self.read_imm(console); let v = self.read_zp_y(console, addr); self.a = v; self.x = v; self.set_zn(self.a); cycles = 4; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            0xbf => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); self.a = v; self.x = v; self.set_zn(self.a); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // SAX: STA + STX
            0x83 => { let addr = self.read_imm(console); self.write_ind_x(console, addr, self.a & self.x); cycles = 6; if self.page_cross(addr as u16, self.x as u16) { cycles += 1; } }
            0x87 => { let addr = self.read_imm(console); self.write_zp(console, addr, self.a & self.x); cycles = 3; }
            0x8f => { let addr = self.read_abs_addr(console); self.write_abs(console, addr, self.a & self.x); cycles = 4; }
            0x97 => { let addr = self.read_imm(console); self.write_zp_y(console, addr, self.a & self.x); cycles = 4; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            // TAS: STA + STX + SP
            0x9b => { let addr = self.read_abs_addr(console); self.write_abs_y(console, addr, self.a & self.x); self.sp = self.a & self.x; cycles = 5; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // LAS: LAX + SP
            0xbb => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); self.a = v; self.x = v; self.sp = v; self.set_zn(self.a); cycles = 4; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // SHY: STY + SP
            0x9c => { let addr = self.read_abs_addr(console); self.write_abs_x(console, addr, self.y); self.sp = self.y; cycles = 5; if self.page_cross(addr, self.x as u16) { cycles += 1; } }
            // SHX: STX + SP
            0x9e => { let addr = self.read_abs_addr(console); self.write_abs_y(console, addr, self.x); self.sp = self.x; cycles = 5; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // AHX: AND X + AND oper
            0x93 => { let addr = self.read_imm(console); let v = self.read_ind_y(console, addr); self.a = self.a & v; self.set_zn(self.a); cycles = 6; if self.page_cross(addr as u16, self.y as u16) { cycles += 1; } }
            0x9f => { let addr = self.read_abs_addr(console); let v = self.read_abs_y(console, addr); self.a = self.a & v; self.set_zn(self.a); cycles = 5; if self.page_cross(addr, self.y as u16) { cycles += 1; } }
            // SKB: 2-byte NOP
            0x80 | 0x82 | 0x89 | 0xc2 | 0xe2 => { self.read_imm(console); cycles = 2; }
            // IGN: read and ignore
            0x0c | 0x1c | 0x3c | 0x5c | 0x7c | 0xdc | 0xfc => { let addr = self.read_abs_addr(console); self.read_abs(console, addr); cycles = 4; }
            0x04 | 0x44 | 0x64 => { let addr = self.read_imm(console); self.read_zp(console, addr); cycles = 3; }
            0x14 | 0x34 | 0x54 | 0x74 | 0xd4 | 0xf4 => { let addr = self.read_imm(console); self.read_zp_x(console, addr); cycles = 4; }
            // 1-byte NOPs
            0x1a | 0x3a | 0x5a | 0x7a | 0xda | 0xea | 0xfa => { cycles = 2; }
            // 2-byte NOPs (official)
            0x02 | 0x12 | 0x22 | 0x32 | 0x42 | 0x52 | 0x62 | 0x72 | 0x92 | 0xb2 | 0xd2 | 0xf2 => { self.read_imm(console); cycles = 2; }
            _ => { cycles = 0; }
        }
        cycles
    }
}
