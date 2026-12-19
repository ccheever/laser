.text
.p2align 4
.globl _elm_charge
_elm_charge:
    stp x29,x30,[sp,#-16]!
    mov x29,sp
    bl _elm_feed
    mov x0,x2
    mov x1,x3
#ifdef VIA_REGISTER
    mov x2,x6
#else
    ldr w2,[x5]
#endif
    add x3,x5,#8
    ldp x29,x30,[sp],#16
    b _elm_fare
