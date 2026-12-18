// @ref LLP 0049.017.010.003#following-values-across-register-choices
.text
.p2align 5
.globl _gold_clear
_gold_clear:
    cbz w1, Lreject
    cmp w1, #65536
    b.hi Lreject
    mov w9, #31
    and w9, w1, w9
    cbnz w9, Lreject
    dup v4.4s, w9
Lwrite:
    subs w1, w1, #32
    stp q4, q4, [x0]
    stp q4, q4, [x0, #32]
    stp q4, q4, [x0, #64]
    stp q4, q4, [x0, #96]
    add x0, x0, #128
    b.ne Lwrite
Lreturn:
    str w9, [x2]
    mov w0, #0
    ret
Lreject:
    mov w9, #-1
    b Lreturn
