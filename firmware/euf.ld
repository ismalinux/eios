OUTPUT_FORMAT("binary")
ENTRY(eios_main)
SECTIONS {
    . = 0x10000;
    .header : { KEEP(*(.euf_header)) }
    .text   : { KEEP(*(.text.eios_main)) *(.text*) }
    .rodata : { *(.rodata*) }
    .data   : { *(.data*) }
    .bss    : { *(.bss*) }
}
