#![no_std]

// ============================================================================
// EIOS Dynamic .emcfg / .ecfg Configuration Generator (Rust Native)
// ============================================================================

#[repr(C, packed)]
pub struct EmcfgHeader {
    pub magic: [u8; 4],        // "EMCF" (Electrical Modern Configuration)
    pub version: u8,           // Format version (0x01)
    pub hardware_era: u8,      // 0x04 = Modern (2015-2030)
    pub dualboot_enabled: u8,  // 1 = Enabled, 0 = Disabled
    pub dark_mode: u8,         // 0 = EIOS Clean Light (White), 1 = Dark Mode
    pub target_eti: [u8; 32],  // Default executable name (e.g. "shell.eti")
}

impl EmcfgHeader {
    /// Creates a brand new .emcfg configuration structure in memory
    pub fn create_new(target_name: &str, dualboot: bool, dark_mode: bool) -> Self {
        let mut target_buf = [0u8; 32];
        let bytes = target_name.as_bytes();
        let len = if bytes.len() > 31 { 31 } else { bytes.len() };
        target_buf[..len].copy_from_slice(&bytes[..len]);

        Self {
            magic: *b"EMCF",
            version: 0x01,
            hardware_era: 0x04,
            dualboot_enabled: if dualboot { 1 } else { 0 },
            dark_mode: if dark_mode { 1 } else { 0 },
            target_eti: target_buf,
        }
    }

    /// Serializes the .emcfg header into raw bytes ready to be written to disk/NVRAM
    pub fn as_bytes(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                (self as *const Self) as *const u8,
                core::mem::size_of::<Self>(),
            )
        }
    }
}
