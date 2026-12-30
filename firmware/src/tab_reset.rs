use crate::font_sans::draw_sans;
use uefi::prelude::*;
use uefi::runtime::{self, ResetType};

pub struct ResetManager { pub selected_mode: usize }
impl ResetManager {
    pub const fn new() -> Self { Self { selected_mode: 0 } }
    pub fn execute_reset(&self) -> ! {
        match self.selected_mode {
            0 => runtime::reset(ResetType::COLD, Status::SUCCESS, None),
            1 => runtime::reset(ResetType::WARM, Status::SUCCESS, None),
            _ => runtime::reset(ResetType::SHUTDOWN, Status::SUCCESS, None),
        }
    }
}
pub fn render_reset(fb: *mut u32, p: usize, w: usize, h: usize, rm: &ResetManager) {
    draw_sans(fb, p, w, h, 290, 92, 1, "Save Policies & Power Management", 0x001A1C20);
    let modes = ["1. Cold Hardware Reset", "2. Warm System Reboot", "3. ACPI Power Off"];
    for (i, m) in modes.iter().enumerate() {
        draw_sans(fb, p, w, h, 298, 140 + i * 32, 1, m, if i == rm.selected_mode { 0x00FF6B00 } else { 0x001A1C20 });
    }
    draw_sans(fb, p, w, h, 290, 260, 1, "Press [ENTER] to execute power state.", 0x005C626E);
}