const PASSING: &[&str] = &["01-basics", "02-implied", "10-branches", "11-stack", "12-jmp_jsr", "13-rts", "14-rti", "15-brk", "16-special"];

fn run_blargg(path: &str) -> Result<(), String> {
    let rom = std::fs::read(path).map_err(|e| e.to_string())?;
    let cart = nes_core::Cartridge::from_bytes(&rom).map_err(|e| e.to_string())?;
    let mut c = nes_core::Console::new(&cart).map_err(|e| e.to_string())?;
    let mut steps = 0usize;
    while steps < 120 * 29780 {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| c.step()));
        if r.is_err() {
            return Err("panic".to_string());
        }
        steps += 1;
        if steps % 29780 == 0 {
            let sig = [c.read(0x6001), c.read(0x6002), c.read(0x6003)];
            if sig == [0xDE, 0xB0, 0x61] {
                let status = c.read(0x6000);
                if status != 0x80 && status != 0x81 {
                    if status == 0 {
                        return Ok(());
                    }
                    let mut text = String::new();
                    loop {
                        let b = c.read(0x6004 + text.len() as u16);
                        if b == 0 { break; }
                        text.push(b as char);
                        if text.len() > 256 { break; }
                    }
                    return Err(format!("code {:#04x}: {}", status, text));
                }
            }
        }
    }
    Err("timeout".to_string())
}

#[test]
fn instr_test_ratchet() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../test-roms/instr_test-v5/");
    let names = [
        "01-basics", "02-implied", "03-immediate", "04-zero_page", "05-zp_xy",
        "06-absolute", "07-abs_xy", "08-ind_x", "09-ind_y", "10-branches",
        "11-stack", "12-jmp_jsr", "13-rts", "14-rti", "15-brk", "16-special",
    ];
    for n in names {
        let path = format!("{}{}.nes", dir, n);
        let r = run_blargg(&path);
        eprintln!("{}: {:?}", n, r);
    }
    for n in PASSING {
        let path = format!("{}{}.nes", dir, n);
        assert!(run_blargg(&path).is_ok(), "{} should pass", n);
    }
}
