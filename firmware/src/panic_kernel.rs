use crate::font_sans::draw_sans;
pub struct KernelPanicInfo { pub stop_code: &'static str, pub module_name: &'static str, pub detail_msg: &'static str }
impl KernelPanicInfo {
    pub const fn new(stop_code: &'static str, module_name: &'static str, detail_msg: &'static str) -> Self { Self { stop_code, module_name, detail_msg } }
}
pub fn render_kernel_panic(fb: *mut u32, p: usize, w: usize, h: usize, info: &KernelPanicInfo) {
    for dy in 0..h { for dx in 0..w { unsafe { fb.add(dy * p + dx).write_volatile(0x000B0C0E); } } }
    draw_sans(fb, p, w, h, 36, 40, 2, "EIOS KERNEL PANIC - SYSTEM HALTED", 0x00FF6B00);
    draw_sans(fb, p, w, h, 36, 100, 1, info.stop_code, 0x00FF6B00);
    draw_sans(fb, p, w, h, 36, 130, 1, info.module_name, 0x00FFFFFF);
    draw_sans(fb, p, w, h, 36, 160, 1, info.detail_msg, 0x00F1F3F5);
    draw_sans(fb, p, w, h, 36, h.saturating_sub(42), 1, "Press [R] or [Ctrl+Alt+Del] to reboot | https://github.com/ismalinux/eios", 0x00FF6B00);
}