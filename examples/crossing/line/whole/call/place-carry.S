// @ref LLP 0049.019.007#carry-words-in-preserved-registers
.text
.p2align 4
.globl _gold_place
_gold_place:
    stp x29,x30,[sp,#-16]!
    mov x29,sp
    mov x17,x3
    mov x16,x7
    bl _gold_fit
    mov x1,x17
    mov x3,x16
    ldp x29,x30,[sp],#16
    mov x0,x2
    lsr x2,x8,#32
    add x4,x6,#8
    b _gold_hit
