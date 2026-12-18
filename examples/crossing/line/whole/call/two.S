.text
.p2align 5
.globl _gold_clamp
_gold_clamp:
    cmp w0,w1
    csel w0,w0,w1,ls
    str w0,[x2]
    mov w0,#0
    ret
.p2align 4
.globl _gold_two
_gold_two:
    stp x29,x30,[sp,#-16]!
    mov x29,sp
    bl _gold_clamp
    add x9,x2,#4
    ldr w0,[x2,#0]
    mov x1,x9
    ldp x29,x30,[sp],#16
    b _gold_parity
.p2align 4
.globl _gold_parity
_gold_parity:
    mov w8,#1
    and w0,w0,w8
    str w0,[x1]
    mov w0,#0
    ret
