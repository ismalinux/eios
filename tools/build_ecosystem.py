#!/usr/bin/env python3
import os, struct, zlib

def write_eios_bin(path, magic, opcodes, payload=b""):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    body = bytes(opcodes) + payload
    crc = struct.pack("<I", zlib.crc32(body))
    data = magic + struct.pack("<H", len(body)) + body + crc
    with open(path, "wb") as f:
        f.write(data)

MAGIC_EMOD = b"\x89EMD\x0D\x0A\x1A\x0A"
MAGIC_ECFG = b"\x89ECF\x0D\x0A\x1A\x0A"
MAGIC_EOF  = b"\x89EOF\x0D\x0A\x1A\x0A"
MAGIC_ETI  = b"\x89ETI\x0D\x0A\x1A\x0A"

folders = [
    ("drivers_emod/storage", "drv_storage", ".emod", MAGIC_EMOD, [0x10, 0x50, 0x01]),
    ("drivers_emod/video",   "drv_video",   ".emod", MAGIC_EMOD, [0x10, 0x50, 0x02]),
    ("drivers_emod/input",   "drv_input",   ".emod", MAGIC_EMOD, [0x10, 0x50, 0x03]),
    ("drivers_emod/network", "drv_network", ".emod", MAGIC_EMOD, [0x10, 0x50, 0x04]),
    ("drivers_emod/bus",     "drv_bus",     ".emod", MAGIC_EMOD, [0x10, 0x50, 0x05]),
    ("profiles_cfg/intel",   "cfg_intel",   ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("profiles_cfg/amd",     "cfg_amd",     ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("profiles_cfg/arm64",   "cfg_arm64",   ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("profiles_cfg/riscv64", "cfg_riscv64", ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("profiles_cfg/eios_ui", "cfg_eios_ui", ".ecfg", MAGIC_ECFG, [0x10, 0x20, 0x30]),
    ("apps_eti/system",      "sys_util",    ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("apps_eti/diag",        "diag_tool",   ".eti",  MAGIC_ETI,  [0x10, 0x20, 0x30]),
    ("runtime_eof/core",     "rt_core",     ".eof",  MAGIC_EOF,  [0x10, 0x50, 0x10]),
    ("runtime_eof/graphics", "rt_gfx",      ".eof",  MAGIC_EOF,  [0x10, 0x50, 0x20]),
]

total = 0
for folder, prefix, ext, magic, ops in folders:
    for i in range(1, 101):  # Esattamente 100 file per cartella
        filename = f"{folder}/{prefix}_{i:03d}{ext}"
        payload = f"{prefix}_{i:03d}".encode("utf-8")
        write_eios_bin(filename, magic, ops, payload)
        total += 1
    print(f"[OK] {folder:<24} -> 100 files created")

print(f"\n[DONE] Total EIOS system files generated: {total} (100 per folder)")
