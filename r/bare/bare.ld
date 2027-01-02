/* A program with nothing under it: what runs, what stays as it is and what changes, each on pages of its own. Nothing else is loaded, and not the head of the file either, which ld.lld puts at 0x200000 unless it is told what there is. */
PHDRS { code PT_LOAD FLAGS(5); fixed PT_LOAD FLAGS(4); data PT_LOAD FLAGS(6); }
SECTIONS {
    . = BEGINS;
    .text : { *(.text .text.*) } :code
    . = ALIGN(4096);
    .rodata : { *(.rodata .rodata.* .data.rel.ro .data.rel.ro.*) } :fixed
    . = ALIGN(4096);
    .data : { *(.data .data.*) } :data
    .bss : { *(.bss .bss.* COMMON) } :data
}
