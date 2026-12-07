fn main() {
    let rom = std::fs::read("test-roms/instr_test-v5/07-abs_xy.nes").unwrap();
    let cart = nes_core::Cartridge::from_bytes(&rom).unwrap();
    let mut c = nes_core::Console::new(&cart).unwrap();
    for i in 0..3573600 {
        c.step();
        if i % 29780 == 0 {
            let sig = [c.read(0x6001), c.read(0x6002), c.read(0x6003)];
            if sig == [0xDE, 0xB0, 0x61] {
                let status = c.read(0x6000);
                println!("step {} status {:#04x}", i, status);
                if status != 0x80 && status != 0x81 { return; }
            }
        }
        if i % 100000 == 0 {
            println!("step {} pc {:#06x} status {:#04x}", i, c.cpu.pc, c.cpu.status.to_byte());
        }
    }
    println!("no signal after 200k steps");
}
