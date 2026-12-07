const NESTEST_BASELINE: usize = 8991;

#[test]
fn nestest_cpu_log() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/nestest.nes")).unwrap();
    let log = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/nestest_log.txt")).unwrap();
    let cart = nes_core::Cartridge::from_bytes(&rom).unwrap();
    let mut c = nes_core::Console::new(&cart).unwrap();
    c.cpu.pc = 0xC000;
    c.cpu.sp = 0xFD;
    c.cpu.status = nes_core::cpu::Status::from_byte(0x24);

    let lines: Vec<&str> = log.lines().collect();
    let total = lines.len();
    let mut matched = 0usize;
    for (i, line) in lines.iter().enumerate() {
        let expected_pc = u16::from_str_radix(&line[0..4], 16).unwrap();
        let get = |key: &str| -> u8 {
            let idx = line.find(key).unwrap() + key.len();
            u8::from_str_radix(&line[idx..idx + 2], 16).unwrap()
        };
        let (ea, ex, ey, ep, esp) = (get("A:"), get("X:"), get("Y:"), get("P:"), get("SP:"));
        let actual_p = c.cpu.status.to_byte();
        if c.cpu.pc != expected_pc || c.cpu.a != ea || c.cpu.x != ex || c.cpu.y != ey || (actual_p & 0xCF) != (ep & 0xCF) || c.cpu.sp != esp {
            eprintln!("mismatch at line {}: expected {}", i + 1, line);
            eprintln!("actual: pc={:04X} A={:02X} X={:02X} Y={:02X} P={:02X} SP={:02X}", c.cpu.pc, c.cpu.a, c.cpu.x, c.cpu.y, actual_p, c.cpu.sp);
            break;
        }
        matched += 1;
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| c.step()));
        if r.is_err() {
            break;
        }
    }
    println!("nestest matched {}/{}", matched, total);
    assert!(matched >= NESTEST_BASELINE);
}
