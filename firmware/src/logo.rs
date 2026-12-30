#![no_std]

// ============================================================================
// EIOS Clean Solid Vector-Block Logo ("NO OS !") - Zero ASCII Dashes
// Repository: https://github.com
// ============================================================================

const EIOS_ORANGE: u32 = 0x00FF6B00; // Vibrant solid orange
const BG_BLACK: u32    = 0x00000000; // Pure black background

// Solid 5x7 pixel glyphs (1 = filled orange block, 0 = background)
const GLYPH_N: [u8; 7] = [
    0b10001,
    0b11001,
    0b10101,
    0b10011,
    0b10001,
    0b10001,
    0b10001,
];

const GLYPH_O: [u8; 7] = [
    0b01110,
    0b10001,
    0b10001,
    0b10001,
    0b10001,
    0b10001,
    0b01110,
];

const GLYPH_S: [u8; 7] = [
    0b01111,
    0b10000,
    0b10000,
    0b01110,
    0b00001,
    0b00001,
    0b11110,
];

const GLYPH_BANG: [u8; 7] = [
    0b01100,
    0b01100,
    0b01100,
    0b01100,
    0b01100,
    0b00000,
    0b01100,
];

fn fill_block(fb: *mut u32, pitch: usize, x: usize, y: usize, w: usize, h: usize, color: u32) {
    for dy in 0..h {
        for dx in 0..w {
            unsafe {
                fb.add((y + dy) * pitch + (x + dx)).write_volatile(color);
            }
        }
    }
}

fn draw_solid_glyph(
    fb: *mut u32,
    pitch: usize,
    start_x: usize,
    start_y: usize,
    scale: usize,
    glyph: &[u8; 7],
    color: u32,
) {
    for (row, &bits) in glyph.iter().enumerate() {
        for col in 0..5 {
            if (bits >> (4 - col)) & 1 == 1 {
                fill_block(
                    fb,
                    pitch,
                    start_x + col * scale,
                    start_y + row * scale,
                    scale,
                    scale,
                    color,
                );
            }
        }
    }
}

/// Renders the centered, solid orange "NO OS !" logo on a pure black screen
pub fn render_clean_no_os_logo(fb: *mut u32, width: usize, height: usize, pitch: usize) {
    // 1. Clear framebuffer to pure black
    fill_block(fb, pitch, 0, 0, width, height, BG_BLACK);

    // 2. Calculate scale and center coordinates
    let scale = 14;
    let letter_w = 5 * scale;
    let gap = 2 * scale;
    let space = 4 * scale;

    // Total width: N + O + [space] + O + S + [space] + !
    let total_width = (letter_w * 5) + (gap * 3) + (space * 2);
    let total_height = 7 * scale;

    let mut cursor_x = (width.saturating_sub(total_width)) / 2;
    let start_y = (height.saturating_sub(total_height)) / 2;

    // 3. Draw each character as a clean, solid geometric block
    draw_solid_glyph(fb, pitch, cursor_x, start_y, scale, &GLYPH_N, EIOS_ORANGE);
    cursor_x += letter_w + gap;

    draw_solid_glyph(fb, pitch, cursor_x, start_y, scale, &GLYPH_O, EIOS_ORANGE);
    cursor_x += letter_w + space;

    draw_solid_glyph(fb, pitch, cursor_x, start_y, scale, &GLYPH_O, EIOS_ORANGE);
    cursor_x += letter_w + gap;

    draw_solid_glyph(fb, pitch, cursor_x, start_y, scale, &GLYPH_S, EIOS_ORANGE);
    cursor_x += letter_w + space;

    draw_solid_glyph(fb, pitch, cursor_x, start_y, scale, &GLYPH_BANG, EIOS_ORANGE);
}
