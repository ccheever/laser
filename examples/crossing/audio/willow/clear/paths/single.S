// @ref LLP 0049.019.004#carry-a-proof-across-schedules
.text
.p2align 5
.globl _gold_clear
_gold_clear:
    mov w4, #31
    and w4, w1, w4
    cbnz w4, Lno
    cmp w1, #65536
    b.hi Lno
    cbnz w1, Lzero
Lno:
    mov w4, #-1
    b Lend
Lzero:
    dup v2.4s, w4
Lstore:
    subs w1, w1, #8
    add x0, x0, #32
    stp q2, q2, [x0, #-32]
    cbnz w1, Lstore
Lend:
    str w4, [x2]
    mov w0, #0
    ret
