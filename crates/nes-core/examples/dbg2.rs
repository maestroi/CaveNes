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
                if status != 0x80 && status != 0x81 {
                    println!("step {} status {:#04x}", i, status);
                    let mut s = String::new();
                    for j in 0..200 {
                        let b = c.read(0x6004 + j);
                        if b == 0 { break; }
                        s.push(b as char);
                    }
                    println!("text: {}", s);
                    return;
                }
            }
        }
    }
    println!("no signal");
}
