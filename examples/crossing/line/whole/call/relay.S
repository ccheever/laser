.p2align 4
.globl _gold_cascade
_gold_cascade:
    stp x29,x30,[sp,#-16]!
    mov x29,sp
    bl _gold_clamp
    ldr w0,[x2,#0]
    mov x9,x3
    mov x1,x9
    add x2,x2,#4
    bl _gold_bound
    ldr w0,[x2,#0]
    add x1,x2,#4
    ldp x29,x30,[sp],#16
    b _gold_parity
