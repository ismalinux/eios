#!/usr/bin/env python3
import os, sys, struct, zlib

REVERSE_OPCODES = {
    0x10: "ERA_MODERN",
    0x11: "ERA_LEGACY",
    0x20: "UI_EIOS_CLEAN_LIGHT",
    0x21: "UI_EIOS_CLEAN_DARK",
    0x30: "DUALBOOT_ON",
    0x31: "DUALBOOT_OFF",
    0x50: "EIOF_RUNTIME_ACTIVE",
    0xFF: "PANIC_NO_OS",
}

def is_eiof_installed():
    return (
        os.path.exists("/usr/local/bin/eiof")
        or os.path.exists(os.path.expanduser("~/.eiof"))
        or os.environ.get("EIOF_INSTALLED") == "1"
    )

def inspect_file(filepath):
    if is_eiof_installed():
        print("[EIOS SECURITY LOCK] EIOF is installed on this system.")
        print("Access blocked: .euf / .ecfg / .eof files cannot be opened in external editors.")
        sys.exit(1)

    with open(filepath, "rb") as f:
        raw = f.read()

    magic = raw[:8]
    if magic == b"\x89EUF\x0D\x0A\x1A\x0A":
        ftype = "EUF (Extensible Unified Firmware)"
    elif magic == b"\x89ECF\x0D\x0A\x1A\x0A":
        ftype = "ECFG (Electrical Modern Configuration)"
    elif magic == b"\x89EOF\x0D\x0A\x1A\x0A":
        ftype = "EOF (EIOS Object / Runtime File)"
    else:
        print("[ERROR] Unknown binary signature.")
        sys.exit(1)

    length = struct.unpack("<H", raw[8:10])[0]
    bytecode = raw[10:10+length]
    stored_crc = struct.unpack("<I", raw[10+length:14+length])[0]
    calc_crc = zlib.crc32(bytecode)

    print("============================================================")
    print(" EIOS INSPECTOR [READ-ONLY MODE - EIOF NOT INSTALLED]")
    print("============================================================")
    print(f" File      : {filepath}")
    print(f" Type      : {ftype}")
    print(f" Integrity : {'VALID (CRC32 OK)' if stored_crc == calc_crc else 'CORRUPTED'}")
    print("------------------------------------------------------------")

    i = 0
    while i < len(bytecode):
        op = bytecode[i]
        if op in REVERSE_OPCODES:
            print(f"  {REVERSE_OPCODES[op]}")
            i += 1
        elif op == 0x40:
            name_len = bytecode[i + 1]
            encoded = bytecode[i + 2 : i + 2 + name_len]
            decoded = bytes([b ^ 0xA5 for b in encoded]).decode("utf-8", errors="replace")
            print(f"  BOOT_TARGET {decoded}")
            i += 2 + name_len
        else:
            print(f"  OPCODE_HEX (0x{op:02X})")
            i += 1

    print("============================================================")
    print(" [READ-ONLY] Editing disabled. Install EIOF to lock/execute.")

if __name__ == "__main__":
    inspect_file(sys.argv[1])
