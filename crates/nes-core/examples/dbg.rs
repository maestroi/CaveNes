use nes_core::{Cartridge, Console};
fn main() {
    let rom = std::fs::read("test-roms/instr_test-v5/07-abs_xy.nes").unwrap();
    let cart = Cartridge::from_bytes(&rom).unwrap();
    let mut c = Console::new(&cart).unwrap();
    let mut steps = 0usize;
    while steps < 120 * 29780 {
        let pc = c.cpu.pc;
        let op = c.read(pc);
        if op == 0x9c || op == 0x9e {
            let operand = c.read(pc + 1) as u16 | (c.read(pc + 2) as u16) << 8;
            println!("pc={:#06x} op={:#04x} operand={:#06x} A={:#04x} X={:#04x} Y={:#04x} SP={:#04x}",
                pc, op, operand, c.cpu.a, c.cpu.x, c.cpu.y, c.cpu.sp);
        }
        c.step();
        steps += 1;
        if steps % 29780 == 0 {
            let sig = [c.read(0x6001), c.read(0x6002), c.read(0x6003)];
            if sig == [0xDE, 0xB0, 0x61] {
                let status = c.read(0x6000);
                if status != 0x80 && status != 0x81 {
                    let mut text = String::new();
                    loop {
                        let b = c.read(0x6004 + text.len() as u16);
                        if b == 0 { break; }
                        text.push(b as char);
                        if text.len() > 256 { break; }
                    }
                    println!("status {:#04x} text: {:?}", status, text);
                    for a in 0x2FE..0x302 {
                        println!("  ${:04x} = {:#04x}", a, c.read(a));
                    }
                    println!("  $0102 = {:#04x}", c.read(0x0102));
                    return;
                }
            }
        }
    }
    println!("timeout");
}
