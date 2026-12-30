// ============================================================================
// EIOS / EUF Module 4: Classic Orange EFI Shell (FS0:\\>)
// ============================================================================

use crate::font_sans::draw_sans;

pub struct EfiShellState {
    pub active: bool,
    pub cmd_buf: [u8; 48],
    pub cmd_len: usize,
    pub line1: &'static str,
    pub line2: &'static str,
    pub line3: &'static str,
}

impl EfiShellState {
    pub const fn new() -> Self {
        Self {
            active: false,
            cmd_buf: [0; 48],
            cmd_len: 0,
            line1: "EIOS Interactive EFI Shell v1.0 (UEFI 2.10 Compatible)",
            line2: "Mapping table: FS0: Alias(s):HD0a0b:; BLK0: Alias(s):",
            line3: "Essential commands: map | ls | ver | cls | help | reset | exit",
        }
    }

    pub fn execute(&mut self) -> i32 {
        let cmd = &self.cmd_buf[..self.cmd_len];
        let mut res = 0;
        if cmd == b"exit" { self.active = false; res = 1; }
        else if cmd == b"reset" { res = 2; }
        else if cmd == b"cls" { self.line1 = ""; self.line2 = ""; self.line3 = ""; }
        else if cmd == b"help" {
            self.line1 = "Available EIOS Shell Commands:";
            self.line2 = "  map - Device mapping table   |  ls  - List FS0:\\ files";
            self.line3 = "  ver - Firmware version info  |  cls - Clear | reset | exit";
        } else if cmd == b"map" {
            self.line1 = "Device mapping table";
            self.line2 = "  FS0:  - HardDisk - Alias HD0a0b: PciRoot(0x0)/Pci(0x1F,0x2)/HD(1,GPT)";
            self.line3 = "  BLK0: - BlockDevice - Alias (null) PciRoot(0x0)/Pci(0x1F,0x2)";
        } else if cmd == b"ls" {
            self.line1 = "Directory of: FS0:\\";
            self.line2 = "  <DIR> APP   <DIR> SETTINGS   <DIR> ETIC   <DIR> SRS";
            self.line3 = "  eios.euf   boot/vmlin.eti   boot/cfrgf.ecfg   system.eof";
        } else if cmd == b"ver" {
            self.line1 = "EIOS / EUF Enterprise Shell v1.0.0 (64-Bit Long Mode)";
            self.line2 = "Standards: .ecfg / .emcfg (Modern) | .encfg / .lcfg (Legacy)";
            self.line3 = "Repository: https://github.com/ismalinux/eios";
        } else if !cmd.is_empty() {
            self.line1 = "Shell: Unknown command. Type 'help' for essential commands.";
            self.line2 = "";
            self.line3 = "";
        }
        self.cmd_len = 0;
        res
    }
}

pub fn render_shell(fb: *mut u32, p: usize, w: usize, h: usize, sh: &EfiShellState) {
    let (black, orange, white, gray) = (0x00000000, 0x00FF6B00, 0x00F1F3F5, 0x00ADB5BD);
    for dy in 0..h { for dx in 0..w { unsafe { fb.add(dy * p + dx).write_volatile(black); } } }
    draw_sans(fb, p, w, h, 24, 24, 1, "EIOS EFI Shell v1.0 [FS0:\\]", orange);
    draw_sans(fb, p, w, h, 24, 60, 1, sh.line1, white);
    draw_sans(fb, p, w, h, 24, 86, 1, sh.line2, gray);
    draw_sans(fb, p, w, h, 24, 112, 1, sh.line3, gray);
    draw_sans(fb, p, w, h, 24, 156, 1, "FS0:\\>", orange);
    if let Ok(typed) = core::str::from_utf8(&sh.cmd_buf[..sh.cmd_len]) {
        draw_sans(fb, p, w, h, 80, 156, 1, typed, white);
    }
    let cx = 80 + sh.cmd_len * 8;
    for dy in 156..172 { for dx in cx..(cx + 8).min(w) { unsafe { fb.add(dy * p + dx).write_volatile(white); } } }
}
