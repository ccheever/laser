// @ref LLP 0049.019.004#carry-a-proof-across-schedules
.text
.p2align 5
.globl _gold_clear
_gold_clear:
    mov w7, w1
    cbz w7, Lbad
    cmp w7, #65536
    b.hi Lbad
    mov w7, #31
    and w7, w1, w7
    cbnz w7, Lbad
    dup v5.4s, w7
Ltile:
    subs w1, w1, #16
    stp q5, q5, [x0]
    add x0, x0, #64
    stp q5, q5, [x0, #-32]
    b.ne Ltile
Lexit:
    str w7, [x2]
    mov w0, #0
    ret
Lbad:
    mov w7, #-1
    b Lexit
