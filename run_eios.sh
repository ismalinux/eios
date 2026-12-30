#!/usr/bin/env bash
set -e
cargo build --release --package eios-firmware --target x86_64-unknown-uefi
mkdir -p esp/EFI/BOOT
cp target/x86_64-unknown-uefi/release/eios_firmware.efi eios.euf
cp eios.euf esp/EFI/BOOT/BOOTX64.EFI
qemu-system-x86_64 -vga virtio -m 512M -bios /usr/share/ovmf/OVMF.fd -drive format=raw,file=fat:rw:esp
