#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[link_section = ".eti_header"]
#[no_mangle]
pub static ETI_HEADER: [u8; 8] = [0x89, b'E', b'T', b'I', 0x0D, 0x0A, 0x1A, 0x0A];

#[no_mangle]
pub extern "C" fn eti_main(_boot_ptr: *const u8) -> ! {
    loop {
        unsafe { core::arch::asm!("hlt"); }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
