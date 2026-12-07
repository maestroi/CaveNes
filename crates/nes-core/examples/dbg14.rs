fn main() {
    let rom = std::fs::read("test-roms/instr_test-v5/05-zp_xy.nes").unwrap();
    let cart = nes_core::Cartridge::from_bytes(&rom).unwrap();
    let mut c = nes_core::Console::new(&cart).unwrap();
    let mut out = String::new();
    for i in 0..200000 {
        let pc = c.cpu.pc;
        let op = c.read(pc);
        c.step();
        if i > 199600 {
            out.push_str(&format!("step {} pc={:04X} op={:02X} sp={:02X} a={:02X} x={:02X} y={:02X}\n", i, pc, op, c.cpu.sp, c.cpu.a, c.cpu.x, c.cpu.y));
        }
    }
    std::fs::write("/tmp/opencode/dbg14.log", out).unwrap();
}
