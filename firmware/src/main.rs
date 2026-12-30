#![no_std]
#![no_main]
pub mod cursor;
pub mod font_sans;
pub mod panic_kernel;
pub mod panic_no_os;
pub mod tab_main;
pub mod tab_personalized;
pub mod tab_reset;
pub mod tab_security;
pub mod tab_shell;

use panic_kernel::{render_kernel_panic, KernelPanicInfo};
use panic_no_os::render_no_os_screen;
use tab_main::render_main;
use tab_personalized::{render_personalized, PersonalizedState};
use tab_reset::{render_reset, ResetManager};
use tab_security::{render_security, SecurityPolicy};
use tab_shell::{render_shell, EfiShellState};
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::{Key, ScanCode};
use uefi::runtime::ResetType;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    let gop_h = boot::get_handle_for_protocol::<GraphicsOutput>().unwrap();
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_h).unwrap();
    let (w, h, p, fb) = (gop.current_mode_info().resolution().0, gop.current_mode_info().resolution().1, gop.current_mode_info().stride(), gop.frame_buffer().as_mut_ptr() as *mut u32);
    let (mut tab, mut sec, mut pers, mut sh, mut rm, mut kpanic, mut dirty) = (0usize, SecurityPolicy::new(), PersonalizedState::new(), EfiShellState::new(), ResetManager::new(), false, true);

    loop {
        if dirty {
            if kpanic { render_kernel_panic(fb, p, w, h, &KernelPanicInfo::new("0xE105_CRC32_FAIL", "boot/vmlin.eti", "Kernel signature mismatch.")); }
            else if pers.is_system_broken() { render_no_os_screen(fb, p, w, h); }
            else if sh.active { render_shell(fb, p, w, h, &sh); }
            else {
                for dy in 0..h { for dx in 0..w { unsafe { fb.add(dy * p + dx).write_volatile(if dx < 250 { 0x00F3F3F3 } else { 0x001A1C20 }); } } }
                font_sans::draw_sans(fb, p, w, h, 24, 24, 2, "EIOS EUF", 0x001A1C20);
                let menu = ["Main", "Security", "Personalized", "EFI Shell", "Reset"];
                for (i, it) in menu.iter().enumerate() { font_sans::draw_sans(fb, p, w, h, 24, 110 + i * 44, 1, it, if i == tab { 0x00FF6B00 } else { 0x001A1C20 }); }
                font_sans::draw_sans(fb, p, w, h, 290, 30, 2, menu[tab], 0x001A1C20);
                match tab {
                    0 => render_main(fb, p, w, h, sec.secure_boot),
                    1 => render_security(fb, p, w, h, &sec),
                    2 => render_personalized(fb, p, w, h, &pers),
                    3 => font_sans::draw_sans(fb, p, w, h, 290, 100, 1, "Press [ENTER] to open FS0:\\> EFI Shell", 0x00FF6B00),
                    _ => render_reset(fb, p, w, h, &rm),
                }
            }
            dirty = false;
        }
        if let Ok(Some(key)) = system::with_stdin(|stdin| stdin.read_key()) {
            if kpanic || pers.is_system_broken() {
                if let Key::Printable(ch) = key { if u16::from(ch) == 82 || u16::from(ch) == 114 { runtime::reset(ResetType::COLD, Status::SUCCESS, None); } }
                if let Key::Special(ScanCode::DELETE) = key { runtime::reset(ResetType::COLD, Status::SUCCESS, None); }
            } else if sh.active {
                if let Key::Special(ScanCode::ESCAPE) = key { sh.active = false; dirty = true; }
                else if let Key::Printable(ch) = key {
                    let c = u16::from(ch);
                    if c == 13 { if sh.execute() == 2 { runtime::reset(ResetType::COLD, Status::SUCCESS, None); } dirty = true; }
                    else if c == 8 && sh.cmd_len > 0 { sh.cmd_len -= 1; dirty = true; }
                    else if (32..=126).contains(&c) && sh.cmd_len < 46 { sh.cmd_buf[sh.cmd_len] = c as u8; sh.cmd_len += 1; dirty = true; }
                }
            } else {
                match key {
                    Key::Special(ScanCode::UP) if tab > 0 => { tab -= 1; dirty = true; }
                    Key::Special(ScanCode::DOWN) if tab < 4 => { tab += 1; dirty = true; }
                    Key::Printable(ch) => {
                        let c = u16::from(ch);
                        if tab == 1 && (c == 85 || c == 117) { sec.usb_storage_lock = !sec.usb_storage_lock; dirty = true; }
                        else if tab == 2 && (c == 65 || c == 97) { pers.is_admin = !pers.is_admin; pers.selected_idx = if pers.is_admin { 2 } else { 0 }; dirty = true; }
                        else if tab == 2 && (c == 88 || c == 120) {
                            if pers.selected_idx == 0 { pers.user_app_exists = false; pers.selected_idx = 1; }
                            else if pers.selected_idx == 1 { pers.user_cfg_exists = false; }
                            else if pers.selected_idx == 2 && pers.is_admin { pers.vmlin_exists = false; }
                            else if pers.selected_idx == 3 && pers.is_admin { pers.cfrgf_exists = false; }
                            dirty = true;
                        } else if c == 80 || c == 112 { kpanic = true; dirty = true; }
                        else if c == 13 {
                            if tab == 1 { sec.secure_boot = !sec.secure_boot; }
                            else if tab == 2 { pers.selected_idx = (pers.selected_idx + 1) % if pers.is_admin { 4 } else { 2 }; }
                            else if tab == 3 { sh.active = true; }
                            else if tab == 4 { rm.execute_reset(); }
                            dirty = true;
                        }
                    }
                    _ => {}
                }
            }
        }
        boot::stall(5_000);
    }
}