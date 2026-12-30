#!/usr/bin/env python3
import os, struct, zlib

def write_eios_bin(path, magic, opcodes, payload=b""):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    body = bytes(opcodes) + payload
    crc = struct.pack("<I", zlib.crc32(body))
    data = magic + struct.pack("<H", len(body)) + body + crc
    with open(path, "wb") as f:
        f.write(data)

MAGIC_ETI  = b"\x89ETI\x0D\x0A\x1A\x0A"
MAGIC_ECFG = b"\x89ECF\x0D\x0A\x1A\x0A"
MAGIC_LCFG = b"\x89LCF\x0D\x0A\x1A\x0A"

# ============================================================================
# 1. Popola app/ con sottocartelle piene di .eti, .ecfg e .lcfg (100 file/folder)
# ============================================================================
app_folders = [
    ("app/system_apps",    "sys_app",     ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("app/network_apps",   "net_app",     ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("app/security_apps",  "sec_app",     ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("app/recovery_apps",  "rec_app",     ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("app/eios_ui_apps",   "ui_app",      ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("app/modern_ecfg",    "app_modern",  ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("app/dualboot_ecfg",  "boot_modern", ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("app/legacy_lcfg",    "app_legacy",  ".lcfg", MAGIC_LCFG, [0x11, 0x20, 0x31]),
    ("app/hardware_lcfg",  "hw_legacy",   ".lcfg", MAGIC_LCFG, [0x11, 0x20, 0x31]),
]

app_total = 0
for folder, prefix, ext, magic, ops in app_folders:
    for i in range(1, 101): # 100 file per ogni sottocartella di app/
        path = f"{folder}/{prefix}_{i:03d}{ext}"
        payload = f"{prefix}_{i:03d}".encode("utf-8")
        write_eios_bin(path, magic, ops, payload)
        app_total += 1
    print(f"[APP] {folder:<22} -> 100 files ({ext})")

# ============================================================================
# 2. Popola srs/ con 100 file sorgente Rust (#![no_std]) organizzati per modulo
# ============================================================================
srs_modules = [
    ("srs/core",     "kernel_mod",   25),
    ("srs/drivers",  "driver_mod",   25),
    ("srs/ui",       "eios_ui_mod",  25),
    ("srs/security", "security_mod", 25),
]

srs_total = 0
for folder, prefix, count in srs_modules:
    os.makedirs(folder, exist_ok=True)
    for i in range(1, count + 1):
        mod_name = f"{prefix}_{i:03d}"
        file_path = f"{folder}/{mod_name}.rs"
        rust_code = f"""#![no_std]

// ============================================================================
// EIOS System Rust Module: {mod_name}
// Repository: https://github.com
// ============================================================================

#[repr(C)]
pub struct ModuleDescriptor_{i:03d} {{
    pub id: u32,
    pub era_flags: u8,
    pub active: bool,
}}

impl ModuleDescriptor_{i:03d} {{
    pub const fn new() -> Self {{
        Self {{
            id: {i},
            era_flags: 0x04, // Modern ECFG / Legacy LCFG compatible
            active: true,
        }}
    }}

    pub fn verify_crc(&self, magic: &[u8; 4]) -> bool {{
        magic == b"ECFG" || magic == b"LCFG" || magic == b"ETI\\x01"
    }}
}}
"""
        with open(file_path, "w") as f:
            f.write(rust_code)
        srs_total += 1
    print(f"[SRS] {folder:<22} -> {count} Rust (.rs) files")

print(f"\n[COMPLETE] Created {app_total} files in app/ (.eti, .ecfg, .lcfg) and {srs_total} Rust files in srs/")
