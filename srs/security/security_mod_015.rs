#![no_std]

// ============================================================================
// EIOS System Rust Module: security_mod_015
// Repository: https://github.com
// ============================================================================

#[repr(C)]
pub struct ModuleDescriptor_015 {
    pub id: u32,
    pub era_flags: u8,
    pub active: bool,
}

impl ModuleDescriptor_015 {
    pub const fn new() -> Self {
        Self {
            id: 15,
            era_flags: 0x04, // Modern ECFG / Legacy LCFG compatible
            active: true,
        }
    }

    pub fn verify_crc(&self, magic: &[u8; 4]) -> bool {
        magic == b"ECFG" || magic == b"LCFG" || magic == b"ETI\x01"
    }
}
