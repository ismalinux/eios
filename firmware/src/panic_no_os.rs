use crate::font_sans::draw_sans;
fn fill_blk(fb: *mut u32, p: usize, w: usize, h: usize, x: usize, y: usize, bw: usize, bh: usize, c: u32) {
    for dy in y..(y + bh).min(h) { for dx in x..(x + bw).min(w) { unsafe { fb.add(dy * p + dx).write_volatile(c); } } }
}
pub fn render_no_os_screen(fb: *mut u32, p: usize, w: usize, h: usize) {
    fill_blk(fb, p, w, h, 0, 0, w, h, 0x00000000);
    let glyphs: [[u8; 7]; 4] = [
        [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        [0b01100, 0b01100, 0b01100, 0b01100, 0b01100, 0b00000, 0b01100],
    ];
    let seq: [usize; 7] = [0, 1, 99, 1, 2, 99, 3];
    let (scale, mut cx, cy) = (12, (w.saturating_sub(540)) / 2, (h.saturating_sub(110)) / 2);
    for &idx in seq.iter() {
        if idx == 99 { cx += 4 * scale; continue; }
        for (r, &bits) in glyphs[idx].iter().enumerate() {
            for c in 0..5 { if (bits >> (4 - c)) & 1 == 1 { fill_blk(fb, p, w, h, cx + c * scale, cy + r * scale, scale, scale, 0x00FF6B00); } }
        }
        cx += 7 * scale;
    }
    draw_sans(fb, p, w, h, 28, h.saturating_sub(68), 1, "Could not found any operating system or EIOS system.", 0x00F1F3F5);
    draw_sans(fb, p, w, h, 28, h.saturating_sub(42), 1, "Please visit https://github.com/ismalinux/eios or press Ctrl+Alt+Del / R to reboot", 0x00FF6B00);
}