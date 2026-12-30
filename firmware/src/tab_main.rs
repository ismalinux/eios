// ============================================================================
// EIOS / EUF Module 1: Main System & Hardware Overview Tab
// Repository: https://github.com
// ============================================================================

use crate::font_sans::draw_sans;

pub struct MainHardwareInfo {
    pub firmware_ver: &'static str,
    pub cpu_arch: &'static str,
    pub memory_mb: usize,
    pub kernel_path: &'static str,
    pub config_path: &'static str,
    pub legacy_path: &'static str,
}

impl MainHardwareInfo {
    pub const fn default_enterprise() -> Self {
        Self {
            firmware_ver: "eios.euf v1.0.0 Enterprise (64-Bit UEFI)",
            cpu_arch: "x86_64 Long Mode (ACPI / APIC Active)",
            memory_mb: 512,
            kernel_path: "boot/vmlin.eti",
            config_path: "boot/cfrgf.ecfg (Modern 2015-2030)",
            legacy_path: "legacy/eios_legacy.bin (.encfg / .lcfg)",
        }
    }
}

fn draw_kv(fb: *mut u32, p: usize, w: usize, h: usize, y: usize, key: &str, val: &str, hi: bool) {
    draw_sans(fb, p, w, h, 290, y, 1, key, 0x005C626E);
    draw_sans(fb, p, w, h, 500, y, 1, val, if hi { 0x00FF6B00 } else { 0x001A1C20 });
}

pub fn render_main(fb: *mut u32, p: usize, w: usize, h: usize, sec: bool) {
    let info = MainHardwareInfo::default_enterprise();

    draw_sans(fb, p, w, h, 290, 92, 1, "Hardware & Platform Specifications", 0x001A1C20);
    draw_kv(fb, p, w, h, 122, "System Firmware", info.firmware_ver, false);
    draw_kv(fb, p, w, h, 150, "Processor Mode", info.cpu_arch, false);
    draw_kv(fb, p, w, h, 178, "System Memory", "512 MB DDR5 ECC Verified", false);
    draw_kv(fb, p, w, h, 206, "Primary Kernel", info.kernel_path, false);
    draw_kv(fb, p, w, h, 234, "Active Config", info.config_path, false);
    draw_kv(fb, p, w, h, 262, "Legacy Engine", info.legacy_path, false);

    for dx in 290..w.saturating_sub(40) {
        unsafe { fb.add(295 * p + dx).write_volatile(0x00E0E0E0); }
    }

    draw_sans(fb, p, w, h, 290, 312, 1, "Security & Provisioning Status", 0x001A1C20);
    draw_kv(fb, p, w, h, 340, "Secure Boot", if sec { "Enabled (Enforced)" } else { "Disabled (Developer Mode)" }, true);
    draw_kv(fb, p, w, h, 368, "Fleet Asset ID", "CORP-NODE-2026-X64", false);
    draw_kv(fb, p, w, h, 396, "Repository", "https://github.com", true);
}
