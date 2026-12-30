// ============================================================================
// EIOS / EUF Module 2: Enterprise Security & Zero-Trust Policy Tab
// Repository: https://github.com
// ============================================================================

use crate::font_sans::draw_sans;

pub struct SecurityPolicy {
    pub secure_boot: bool,
    pub usb_storage_lock: bool,
    pub eiof_editor_lock: bool,
    pub crc32_enforced: bool,
}

impl SecurityPolicy {
    pub const fn new() -> Self {
        Self {
            secure_boot: true,
            usb_storage_lock: true,
            eiof_editor_lock: true,
            crc32_enforced: true,
        }
    }
}

fn draw_switch(fb: *mut u32, p: usize, w: usize, h: usize, x: usize, y: usize, on: bool) {
    let bg = if on { 0x00FF6B00 } else { 0x00CCCCCC };
    for dy in y..(y + 20).min(h) {
        for dx in x..(x + 44).min(w) {
            unsafe { fb.add(dy * p + dx).write_volatile(bg); }
        }
    }
    let knob = if on { x + 26 } else { x + 3 };
    for dy in (y + 3)..(y + 17).min(h) {
        for dx in knob..(knob + 14).min(w) {
            unsafe { fb.add(dy * p + dx).write_volatile(0x001A1C20); }
        }
    }
    draw_sans(fb, p, w, h, x + 54, y + 2, 1, if on { "Enabled" } else { "Disabled" }, 0x001A1C20);
}

pub fn render_security(fb: *mut u32, p: usize, w: usize, h: usize, pol: &SecurityPolicy) {
    draw_sans(fb, p, w, h, 290, 92, 1, "Corporate Zero-Trust & Firmware Protection", 0x001A1C20);

    draw_sans(fb, p, w, h, 290, 128, 1, "Secure Boot Enforcement", 0x005C626E);
    draw_switch(fb, p, w, h, 510, 126, pol.secure_boot);

    draw_sans(fb, p, w, h, 290, 166, 1, "USB Mass Storage Block", 0x005C626E);
    draw_switch(fb, p, w, h, 510, 164, pol.usb_storage_lock);

    draw_sans(fb, p, w, h, 290, 204, 1, "EIOF External Editor Lock", 0x005C626E);
    draw_switch(fb, p, w, h, 510, 202, pol.eiof_editor_lock);

    draw_sans(fb, p, w, h, 290, 242, 1, "CRC32 Binary Verification", 0x005C626E);
    draw_switch(fb, p, w, h, 510, 240, pol.crc32_enforced);

    draw_sans(fb, p, w, h, 290, 295, 1, if pol.secure_boot {
        "Policy Active: Unsigned .eti and .euf images are blocked."
    } else {
        "Warning: Secure Boot is OFF. Unsigned binaries allowed."
    }, 0x00FF6B00);

    draw_sans(fb, p, w, h, 290, 325, 1, "Controls: [ENTER] Toggle Secure Boot  |  [U] Toggle USB Lock", 0x005C626E);
}
