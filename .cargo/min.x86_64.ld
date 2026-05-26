/* One RX PT_LOAD: headers + code packed with minimal file alignment. */
OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

PHDRS
{
    load PT_LOAD FILEHDR PHDRS FLAGS(5); /* PF_R | PF_X */
}

SECTIONS
{
    . = 0x10000 + SIZEOF_HEADERS;

    .text : ALIGN(1) {
        *(.text .text.*)
        *(.rodata .rodata.*)
    } :load

    /DISCARD/ : {
        *(.comment)
        *(.note*)
        *(.eh_frame*)
        *(.eh_frame_hdr)
        *(.llvm_addrsig)
        *(.gnu*)
    }
}
