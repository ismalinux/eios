# EIOS — Extensible Unified Firmware (`EUF` / `ETI`)

**EIOS** is a modern, modular firmware architecture written in **Rust (`#![no_std]`)** for contemporary platforms (2015–2030), with legacy **Assembly** support for historical and transitional architectures (1800–2014).

## File Format Specifications

| Extension | Full Name | Era / Target | Description |
| :--- | :--- | :--- | :--- |
| **`.euf`** | *Extensible Unified Firmware* | Core Firmware | Main ROM image containing the EIOS Clean-style graphical Setup UI, Dual-Boot manager, and recovery tools. |
| **`.eti`** | *Executable Target Image* | Applications | Native executables, shells, and diagnostic tools (`ETI\x01` binary header). |
| **`.emcfg`** / **`.ecfg`** | *Electrical Modern Configuration* | **2015 – 2030** | Primary configuration for modern x86_64/ARM64/RISC-V hardware (PCIe, NVMe, ACPI). |
| **`.encfg`** | *Electrical Non-UEFI Configuration* | **1999 – 2014** | Transitional PC configuration (PCI, AGP, SATA/IDE, CMOS NVRAM). |
| **`.pcfg`** | *Personal Computer Configuration* | **1975 – 1998** | Early home & personal computers (8/16-bit, ISA bus). |
| **`.mcfg`** | *Mechanical Configuration* | **1800 – 1974** | Mechanical, electromechanical, and early mainframe architectures. |

## Recovery & No-OS Handler
If `.emcfg`/`.ecfg` or `.eti` images are missing or corrupted, `eios.euf` enters a controlled halt state and renders the high-contrast orange **`NO OS !`** recovery screen. Press **`Ctrl + Alt + F4`** to trigger a hardware reset.

## License
Open-source firmware project — [https://github.com](https://github.com)
