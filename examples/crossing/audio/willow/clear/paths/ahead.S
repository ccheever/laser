// @ref LLP 0049.019.004#carry-a-proof-across-schedules
.text
.p2align 5
.globl _gold_clear
_gold_clear:
    mov w15, #31
    cmp w1, #65536
    b.hi Lbad
    cbz w1, Lbad
    and w15, w1, w15
    cbnz w15, Lbad
    dup v17.4s, w15
Ltile:
    add x0, x0, #128
    stp q17, q17, [x0, #-128]
    stp q17, q17, [x0, #-96]
    stp q17, q17, [x0, #-64]
    stp q17, q17, [x0, #-32]
    subs w1, w1, #32
    cbnz w1, Ltile
Lexit:
    str w15, [x2]
    mov w0, #0
    ret
Lbad:
    mov w15, #-1
    b Lexit
