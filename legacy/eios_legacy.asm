; ============================================================================
; EIOS Legacy BIOS Firmware (16-Bit Real Mode - .encfg / .lcfg Era)
; Repository: https://github.com
; ============================================================================
BITS 16
ORG 0x7C00

legacy_start:
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7C00
    sti

    mov ax, 0x0003
    int 0x10

    mov si, banner
    call print_str

.wait_key:
    mov ah, 0x00
    int 0x16
    cmp al, 13          ; Enter -> Reboot
    je .reboot
    jmp .wait_key

.reboot:
    mov al, 0xFE
    out 0x64, al
    jmp 0xFFFF:0x0000

print_str:
    lodsb
    test al, al
    jz .done
    mov ah, 0x0E
    mov bl, 0x07
    int 0x10
    jmp print_str
.done:
    ret

banner db "============================================================", 13, 10
       db " EIOS Legacy BIOS Mode (.encfg 1999-2014 / .lcfg 1800-1998) ", 13, 10
       db "============================================================", 13, 10, 13, 10
       db " [OK] Legacy 16-Bit Real Mode Initialized", 13, 10
       db " [OK] Searching for vmlinuz.encfg / vmlinuz.lcfg...", 13, 10, 13, 10
       db " Press ENTER to reset Legacy system.", 13, 10, 0

times 510 - ($ - $$) db 0
dw 0xAA55
