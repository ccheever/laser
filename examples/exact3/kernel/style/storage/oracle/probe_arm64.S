// QEMU virt, one CPU, no OS. Enable FP and give Rust a stack and
// an aligned result buffer. Write all 96 little-endian bytes to UART0.
.global _start
_start:
    mov x0, #0x300000
    msr cpacr_el1, x0
    isb
    mov x0, #0x41000000
    mov sp, x0
    mov x19, x0
    bl storage_compare
    mov x0, #0x09000000
    mov x1, #96
1:
    ldrb w2, [x19], #1
    str w2, [x0]
    subs x1, x1, #1
    b.ne 1b
    mov x0, #0x18
    adr x1, status
    hlt #0xf000
    .align 3
status:
    .quad 0x20026, 0
