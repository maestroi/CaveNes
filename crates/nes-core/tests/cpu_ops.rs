use nes_core::{Cartridge, Console};

fn console_with(program: &[u8]) -> Console {
    let mut img = Vec::new();
    img.extend_from_slice(b"NES");
    img.push(0x1A);
    img.push(2); // PRG banks
    img.push(1); // CHR banks
    img.push(0); // flags6
    img.push(0); // flags7
    img.extend_from_slice(&[0u8; 8]);
    let mut prg = vec![0xEAu8; 32 * 1024];
    prg[..program.len()].copy_from_slice(program);
    prg[0x7FFC] = 0x00;
    prg[0x7FFD] = 0x80;
    prg[0x7FFE] = 0x00;
    prg[0x7FFF] = 0x90;
    img.extend_from_slice(&prg);
    img.extend_from_slice(&[0u8; 8 * 1024]);
    let cart = Cartridge::from_bytes(&img).unwrap();
    let mut c = Console::new(&cart).unwrap();
    assert_eq!(c.cpu.pc, 0x8000);
    assert_eq!(c.cpu.sp, 0xFF);
    c
}

#[test]
fn status_layout() {
    let s = nes_core::cpu::Status::from_byte(0xC3);
    assert!(s.negative);
    assert!(s.overflow);
    assert!(s.zero);
    assert!(s.carry);
    assert!(!s.irq_disable);
    let s2 = nes_core::cpu::Status::from_byte(0xE0);
    assert_eq!(s2.to_byte(), 0xE0);
}

#[test]
fn jsr_rts() {
    let mut prog = vec![0xEA; 0x11];
    prog[0..5].copy_from_slice(&[0x20, 0x10, 0x80, 0xA9, 0x42]);
    prog[0x10] = 0x60;
    let mut c = console_with(&prog);
    c.step();
    assert_eq!(c.cpu.pc, 0x8010);
    assert_eq!(c.cpu.sp, 0xFD);
    assert_eq!(c.read(0x01FF), 0x80);
    assert_eq!(c.read(0x01FE), 0x02);
    c.step();
    assert_eq!(c.cpu.pc, 0x8003);
    c.step();
    assert_eq!(c.cpu.a, 0x42);
}

#[test]
fn pha_pla() {
    let mut c = console_with(&[0xA9, 0x37, 0x48, 0xA9, 0x00, 0x68]);
    for _ in 0..4 { c.step(); }
    assert_eq!(c.cpu.a, 0x37);
    assert_eq!(c.cpu.sp, 0xFF);
    assert_eq!(c.read(0x01FF), 0x37);
}

#[test]
fn php_bits() {
    let mut c = console_with(&[0x38, 0x08, 0x68]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.a & 0x31, 0x31);
}

#[test]
fn brk() {
    let mut c = console_with(&[0x00, 0x00]);
    c.step();
    assert_eq!(c.cpu.pc, 0x9000);
    assert_eq!(c.read(0x01FF), 0x80);
    assert_eq!(c.read(0x01FE), 0x02);
    assert_eq!(c.read(0x01FD) & 0x30, 0x30);
    assert!(c.cpu.status.irq_disable);
}

#[test]
fn transfers() {
    let mut c = console_with(&[0xA2, 0x05, 0x8A]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.a, 5);
    let mut c = console_with(&[0xA0, 0x07, 0x98]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.a, 7);
    let mut c = console_with(&[0xA9, 0x09, 0xAA]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.x, 9);
}

#[test]
fn inc_dec() {
    let mut c = console_with(&[0xA2, 0x00, 0xCA]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.x, 0xFF);
    assert!(c.cpu.status.negative);
    let mut c = console_with(&[0xA0, 0x01, 0x88]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.y, 0);
    assert!(c.cpu.status.zero);
    let mut c = console_with(&[0xA2, 0xFF, 0xE8]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.x, 0);
    assert!(c.cpu.status.zero);
    let mut c = console_with(&[0xA0, 0x7F, 0xC8]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.y, 0x80);
    assert!(c.cpu.status.negative);
}

#[test]
fn bit() {
    let mut c = console_with(&[0xA9, 0xC0, 0x85, 0x10, 0xA9, 0x00, 0x24, 0x10]);
    for _ in 0..7 { c.step(); }
    assert!(c.cpu.status.zero);
    assert!(c.cpu.status.negative);
    assert!(c.cpu.status.overflow);
    assert_eq!(c.cpu.a, 0);
}

#[test]
fn adc_overflow_and_clv() {
    let mut c = console_with(&[0xA9, 0x50, 0x69, 0x50, 0xB8]);
    for _ in 0..5 { c.step(); }
    assert_eq!(c.cpu.a, 0xA0);
    assert!(!c.cpu.status.overflow);
    let mut c = console_with(&[0xA9, 0x50, 0x69, 0x50]);
    for _ in 0..3 { c.step(); }
    assert_eq!(c.cpu.a, 0xA0);
    assert!(c.cpu.status.overflow);
    let mut c = console_with(&[0xA9, 0x50, 0x69, 0xD0]);
    for _ in 0..3 { c.step(); }
    assert!(!c.cpu.status.overflow);
}

#[test]
fn cli() {
    let mut c = console_with(&[0x78, 0x58]);
    for _ in 0..2 { c.step(); }
    assert!(!c.cpu.status.irq_disable);
}

#[test]
fn sbc_imm() {
    let mut c = console_with(&[0x38, 0xA9, 0x05, 0xE9, 0x03]);
    for _ in 0..4 { c.step(); }
    assert_eq!(c.cpu.a, 2);
    assert!(c.cpu.status.carry);
}

#[test]
fn stx_zp_y() {
    let mut c = console_with(&[0xA2, 0xAB, 0xA0, 0x02, 0x96, 0x10]);
    for _ in 0..5 { c.step(); }
    assert_eq!(c.read(0x0012), 0xAB);
}

#[test]
fn jmp_ind_page_wrap() {
    let mut c = console_with(&[0xA9, 0x34, 0x8D, 0xFF, 0x02, 0xA9, 0x12, 0x8D, 0x00, 0x02, 0xA9, 0x99, 0x8D, 0x00, 0x03, 0x6C, 0xFF, 0x02]);
    for _ in 0..7 { c.step(); }
    assert_eq!(c.cpu.pc, 0x1234);
}
