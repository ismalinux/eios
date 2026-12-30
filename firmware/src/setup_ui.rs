#![no_std]

// ============================================================================
// EIOS / EUF EIOS Clean-Style Graphical Setup UI (Light & Dark Mode)
// Repository: https://github.com
// ============================================================================

use crate::bootstrap::BootInfo;
use crate::font::draw_string;
use crate::{Theme, EIOS_CLEAN_DARK, EIOS_CLEAN_LIGHT};

pub struct SetupState {
    pub active_tab: usize,
    pub is_dark_mode: bool,
    pub dualboot_enabled: bool,
    pub secure_euf_check: bool,
    pub repair_status: &'static str,
}

impl SetupState {
    pub const fn new() -> Self {
        Self {
            active_tab: 0,
            is_dark_mode: false, // Default: Clean Light Theme (EIOS Clean style)
            dualboot_enabled: true,
            secure_euf_check: true,
            repair_status: "Ready - No issues detected in .emcfg / .ecfg",
        }
    }
}

fn fill_rect(fb: *mut u32, pitch: usize, x: usize, y: usize, w: usize, h: usize, color: u32) {
    for dy in 0..h {
        for dx in 0..w {
            unsafe {
                fb.add((y + dy) * pitch + (x + dx)).write_volatile(color);
            }
        }
    }
}

fn fill_rounded_rect(
    fb: *mut u32,
    pitch: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    r: usize,
    color: u32,
) {
    fill_rect(fb, pitch, x + r, y, w - 2 * r, h, color);
    fill_rect(fb, pitch, x, y + r, w, h - 2 * r, color);

    for dy in 0..r {
        for dx in 0..r {
            let dist_sq = (r - dx) * (r - dx) + (r - dy) * (r - dy);
            if dist_sq <= r * r {
                unsafe {
                    fb.add((y + dy) * pitch + (x + dx)).write_volatile(color);
                    fb.add((y + dy) * pitch + (x + w - 1 - dx)).write_volatile(color);
                    fb.add((y + h - 1 - dy) * pitch + (x + dx)).write_volatile(color);
                    fb.add((y + h - 1 - dy) * pitch + (x + w - 1 - dx)).write_volatile(color);
                }
            }
        }
    }
}

fn draw_toggle_switch(fb: *mut u32, pitch: usize, x: usize, y: usize, enabled: bool, theme: &Theme) {
    let track = if enabled { theme.accent } else { theme.toggle_off };
    fill_rounded_rect(fb, pitch, x, y, 52, 26, 13, track);

    let knob_x = if enabled { x + 28 } else { x + 4 };
    fill_rounded_rect(fb, pitch, knob_x, y + 4, 18, 18, 9, 0x00FFFFFF);
}

/// Renders the full EIOS Clean-style graphical firmware settings screen
pub fn render_setup_screen(boot: &BootInfo, state: &SetupState) {
    let theme = if state.is_dark_mode { &EIOS_CLEAN_DARK } else { &EIOS_CLEAN_LIGHT };
    let fb = boot.framebuffer_addr;
    let pitch = boot.pitch;

    // 1. Main background (Clean White #FFFFFF or Dark #141619)
    fill_rect(fb, pitch, 0, 0, boot.width, boot.height, theme.bg_main);

    // 2. Left Sidebar (#F3F3F3)
    let sidebar_w = 310;
    fill_rect(fb, pitch, 0, 0, sidebar_w, boot.height, theme.sidebar_bg);
    fill_rect(fb, pitch, sidebar_w, 0, 1, boot.height, theme.border);

    // Header badge in sidebar
    fill_rounded_rect(fb, pitch, 24, 28, 36, 36, 6, theme.accent);
    draw_string(fb, pitch, 72, 38, 2, "EIOS / EUF", theme.text_primary);

    // Sidebar Navigation Tabs
    let tabs = [
        "PC Information",
        "Dual-Boot Manager",
        "System Repair",
        "Security & EUF",
        "Appearance",
        "Exit & Reboot",
    ];

    for (i, label) in tabs.iter().enumerate() {
        let tab_y = 110 + i * 54;
        if i == state.active_tab {
            fill_rounded_rect(fb, pitch, 14, tab_y, sidebar_w - 28, 44, 6, theme.bg_main);
            fill_rect(fb, pitch, 14, tab_y + 8, 4, 28, theme.accent);
        }
        draw_string(fb, pitch, 34, tab_y + 14, 2, label, theme.text_primary);
    }

    // 3. Main Content Panel
    let content_x = sidebar_w + 48;
    let content_w = boot.width.saturating_sub(sidebar_w + 96);

    draw_string(fb, pitch, content_x, 42, 3, tabs[state.active_tab], theme.text_primary);
    fill_rect(fb, pitch, content_x, 82, content_w, 1, theme.border);

    match state.active_tab {
        0 => {
            // PC Information
            fill_rounded_rect(fb, pitch, content_x, 110, content_w, 140, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 132, 2, "Firmware Image : eios.euf (Extensible Unified Firmware)", theme.text_primary);
            draw_string(fb, pitch, content_x + 24, 164, 2, "Active Config  : boot.emcfg / boot.ecfg (2015-2030)", theme.text_primary);
            draw_string(fb, pitch, content_x + 24, 196, 2, "Repository     : https://github.com", theme.accent);
        }
        1 => {
            // Dual-Boot Manager
            fill_rounded_rect(fb, pitch, content_x, 110, content_w, 72, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 138, 2, "Enable Multi-OS Dual-Boot Menu (.eti / EFI)", theme.text_primary);
            draw_toggle_switch(fb, pitch, content_x + content_w - 80, 133, state.dualboot_enabled, theme);

            fill_rounded_rect(fb, pitch, content_x, 200, content_w, 120, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 224, 2, "1. EIOS Primary Shell (shell.eti) [Default]", theme.accent);
            draw_string(fb, pitch, content_x + 24, 258, 2, "2. Secondary OS Target (os_boot.eti)", theme.text_primary);
        }
        2 => {
            // System Repair & Diagnostics
            fill_rounded_rect(fb, pitch, content_x, 110, content_w, 130, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 134, 2, "Automatic .emcfg / .ecfg & .euf Integrity Repair", theme.text_primary);
            draw_string(fb, pitch, content_x + 24, 174, 2, state.repair_status, theme.accent);
        }
        3 => {
            // Security & EUF Verification
            fill_rounded_rect(fb, pitch, content_x, 110, content_w, 72, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 138, 2, "Strict .euf & .eti Header Validation", theme.text_primary);
            draw_toggle_switch(fb, pitch, content_x + content_w - 80, 133, state.secure_euf_check, theme);
        }
        4 => {
            // Appearance (Light / Dark Switch)
            fill_rounded_rect(fb, pitch, content_x, 110, content_w, 72, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 138, 2, "Dark Mode Theme (Off = Clean EIOS Clean White)", theme.text_primary);
            draw_toggle_switch(fb, pitch, content_x + content_w - 80, 133, state.is_dark_mode, theme);
        }
        _ => {
            // Exit & Reboot
            fill_rounded_rect(fb, pitch, content_x, 110, content_w, 90, 8, theme.card_bg);
            draw_string(fb, pitch, content_x + 24, 144, 2, "Press ENTER to save .emcfg and reboot system", theme.accent);
        }
    }
}
