#![no_std]

// ============================================================================
// EIOS / EUF Modern Bootstrap Engine (UEFI GOP & OS Hand-off)
// Repository: https://github.com
// ============================================================================

use crate::font::render_no_os_footer;
use crate::logo::render_clean_no_os_logo;

#[repr(C)]
pub struct BootInfo {
    pub framebuffer_addr: *mut u32,
    pub width: usize,
    pub height: usize,
    pub pitch: usize,
    pub cfg_era: u8, // 0x01=.mcfg, 0x02=.pcfg, 0x03=.encfg, 0x04=.emcfg/.ecfg
}

/// Validates modern configuration (.emcfg / .ecfg) and transfers control to the OS
pub fn eios_bootstrap(boot_info: &BootInfo, cfg_data: &[u8], target_image: &[u8]) -> ! {
    if cfg_data.len() < 8 {
        trigger_no_os_halt(boot_info);
    }

    let magic = &cfg_data[0..4];
    if magic != b"ECFG" && magic != b"EMCF" {
        trigger_no_os_halt(boot_info);
    }

    if target_image.len() < 4 || &target_image[0..3] != b"ETI" {
        trigger_no_os_halt(boot_info);
    }

    unsafe {
        let os_entry: extern "C" fn(*const BootInfo) -> ! =
            core::mem::transmute(target_image.as_ptr().add(4));
        os_entry(boot_info as *const BootInfo);
    }
}

/// Halts bootstrap safely and renders the solid orange "NO OS !" screen + corner text
pub fn trigger_no_os_halt(boot_info: &BootInfo) -> ! {
    render_clean_no_os_logo(
        boot_info.framebuffer_addr,
        boot_info.width,
        boot_info.height,
        boot_info.pitch,
    );

    render_no_os_footer(
        boot_info.framebuffer_addr,
        boot_info.height,
        boot_info.pitch,
    );

    crate::wait_for_reboot_shortcut();
}
