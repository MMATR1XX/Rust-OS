ENTRY(_start)

SECTIONS
{
    . = 0xffffffff80000000;

    .text : ALIGN(4K) {
        *(.text .text.*)
    }

    .requests_start_marker : ALIGN(8) {
        KEEP(*(.requests_start_marker))
    }

    .requests : ALIGN(8) {
        KEEP(*(.requests))
    }

    .requests_end_marker : ALIGN(8) {
        KEEP(*(.requests_end_marker))
    }

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4K) {
        *(.data .data.*)
    }

    .bss : ALIGN(4K) {
        *(COMMON)
        *(.bss .bss.*)
    }

    /DISCARD/ : {
        *(.eh_frame*)
        *(.comment)
    }
}
