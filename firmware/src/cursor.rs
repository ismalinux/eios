
// Clean 16x22 Black Arrow Cursor with 1px White Outline (1:1 Native Resolution)
const CURSOR_SHAPE: [&[u8; 16]; 22] = [
    b"B...............",
    b"BB..............",
    b"BKB.............",
    b"BKKB............",
    b"BKKKB...........",
    b"BKKKKB..........",
    b"BKKKKKB.........",
    b"BKKKKKKB........",
    b"BKKKKKKKB.......",
    b"BKKKKKKKKB......",
    b"BKKKKKKKKKB.....",
    b"BKKKKKKKKKKB....",
    b"BKKKKKKBBBBBB...",
    b"BKKKBKKB........",
    b"BKKB.BKKB.......",
    b"BKB..BKKB.......",
    b"BB....BKKB......",
    b"B.....BKKB......",
    b".......BKKB.....",
    b".......BKKB.....",
    b"........BB......",
    b"................",
];

pub fn draw_arrow_cursor(fb: *mut u32, pitch: usize, wm: usize, hm: usize, mx: usize, my: usize) {
    for (r, row) in CURSOR_SHAPE.iter().enumerate() {
        for (c, &px) in row.iter().enumerate() {
            let screen_x = mx + c;
            let screen_y = my + r;
            if screen_x < wm && screen_y < hm {
                let color = match px {
                    b'K' => 0x00111111, // Nero pieno
                    b'B' => 0x00FFFFFF, // Contorno bianco nitido 1px
                    _ => continue,
                };
                unsafe {
                    fb.add(screen_y * pitch + screen_x).write_volatile(color);
                }
            }
        }
    }
}
