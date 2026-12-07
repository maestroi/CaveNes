use nes_core::{Cartridge, mapper::Mapper};

fn mm3_mapper() -> Mapper {
    let mut img = Vec::new();
    img.extend_from_slice(b"NES");
    img.push(0x1A);
    img.push(2); // PRG banks
    img.push(1); // CHR banks
    img.push(0x40); // flags6: mapper 4
    img.push(0); // flags7
    img.extend_from_slice(&[0u8; 8]);
    img.extend_from_slice(&[0u8; 32 * 1024]);
    img.extend_from_slice(&[0u8; 8 * 1024]);
    let cart = Cartridge::from_bytes(&img).unwrap();
    Mapper::from_cartridge(&cart).unwrap()
}

#[test]
fn mm3_irq_fires_after_reload_and_enable() {
    let mut m = mm3_mapper();
    assert!(!m.irq_line());
    m.cpu_write(0x8000, 0x02); // 0x02: mirroring (no-op for IRQ)
    m.cpu_write(0x8003, 0x02); // reload = 2
    m.cpu_write(0x8004, 0x01); // enable
    m.tick();
    assert!(!m.irq_line());
    m.tick();
    assert!(m.irq_line());
    m.cpu_write(0x8005, 0x00); // clear IRQ
    assert!(!m.irq_line());
}

#[test]
fn mm3_irq_disabled_does_not_fire() {
    let mut m = mm3_mapper();
    m.cpu_write(0x8003, 0x01);
    m.cpu_write(0x8004, 0x00); // disable
    m.tick();
    assert!(!m.irq_line());
}
