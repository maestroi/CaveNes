use nes_core::{Cartridge, Console};

fn console_with_chr(chr: &[u8]) -> Console {
    let mut img = Vec::new();
    img.extend_from_slice(b"NES");
    img.push(0x1A);
    img.push(2); // PRG banks
    img.push(1); // CHR banks
    img.push(0);
    img.push(0);
    img.extend_from_slice(&[0u8; 8]);
    let mut prg = vec![0xEAu8; 32 * 1024];
    prg[0x7FFC] = 0x00;
    prg[0x7FFD] = 0x80;
    prg[0x7FFE] = 0x00;
    prg[0x7FFF] = 0x90;
    img.extend_from_slice(&prg);
    img.extend_from_slice(chr);
    let cart = Cartridge::from_bytes(&img).unwrap();
    Console::new(&cart).unwrap()
}

#[test]
fn draws_known_tile_at_scrolled_offset() {
    let mut chr = vec![0u8; 8 * 1024];
    // tile 0 row 0: lo=0x81 -> pixel 1 at x=0 and x=7
    chr[0] = 0x81;
    chr[1] = 0x00;
    // tile 1: all zeros
    // tile 2 row 0: lo=0xFF -> pixel 1 everywhere
    chr[2 * 16] = 0xFF;
    chr[2 * 16 + 1] = 0x00;

    let mut c = console_with_chr(&chr);
    // nametable row 0: tile 0 at col 0, tile 1 at col 1, tile 2 at col 2
    c.nametables[0] = 0;
    c.nametables[1] = 1;
    c.nametables[2] = 2;
    // nametable row 1: tile 2 at col 0
    c.nametables[32] = 2;
    c.nametables[33] = 1;
    c.nametables[34] = 1;
    c.ppu.mask = 0x08; // background on
    c.ppu.ctrl = 0x00; // nametable base 0

    // scroll x=8, y=8 via $2005/$2006 writes
    c.write(0x2005, 0x08);
    c.write(0x2005, 0x08); // scroll low byte (separate latch from addr)
    c.write(0x2006, 0x08);
    assert_eq!(c.ppu.scroll, 0x0808);

    c.render_background();

    // scanline 0: eff_y=8 -> tile_row=1, tile_row_in_tile=0 -> nametable[32]=tile 2
    // x=0: eff_x=8 -> tile_col=1 -> nametable[33]=0 (zeros) -> pixel 0
    assert_eq!(c.ppu.framebuffer[0], 0);
    // x=8: eff_x=16 -> tile_col=2 -> nametable[34]=0 (zeros) -> pixel 0
    assert_eq!(c.ppu.framebuffer[8], 0);
    // x=0 with scroll_x=0 would be tile 0 row 0 (lo=0x81) -> pixel 1; scroll moved us to zeros
    // sanity: without scroll, x=0 would be 1
    c.ppu.scroll = 0;
    c.render_background();
    assert_eq!(c.ppu.framebuffer[0], 1);
}
