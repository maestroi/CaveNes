fn main() {
    let rom = std::fs::read("test-roms/instr_test-v5/05-zp_xy.nes").unwrap();
    let cart = nes_core::Cartridge::from_bytes(&rom).unwrap();
    let mut c = nes_core::Console::new(&cart).unwrap();
    for i in 0..200000 {
        let pc = c.cpu.pc;
        let op = c.read(pc);
        c.step();
        if i > 150000 && i % 200 == 0 {
            println!("step {} pc={:04X} op={:02X} sp={:02X} a={:02X} x={:02X} y={:02X}", i, pc, op, c.cpu.sp, c.cpu.a, c.cpu.x, c.cpu.y);
        }
    }
}
