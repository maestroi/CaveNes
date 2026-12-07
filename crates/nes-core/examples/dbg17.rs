fn main() {
    for name in ["05-zp_xy", "07-abs_xy"] {
        let rom = std::fs::read(format!("test-roms/instr_test-v5/{}.nes", name)).unwrap();
        let cart = nes_core::Cartridge::from_bytes(&rom).unwrap();
        let mut c = nes_core::Console::new(&cart).unwrap();
        let mut found = false;
        for i in 0..5_000_000 {
            c.step();
            if i % 29780 == 0 {
                let sig = [c.read(0x6001), c.read(0x6002), c.read(0x6003)];
                if sig == [0xDE, 0xB0, 0x61] {
                    let status = c.read(0x6000);
                    if status != 0x80 && status != 0x81 {
                        println!("{}: step {} status={:#04x}", name, i, status);
                        found = true;
                        break;
                    }
                }
            }
        }
        if !found { println!("{}: timeout", name); }
    }
}
