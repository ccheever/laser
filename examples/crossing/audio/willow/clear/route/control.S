// @ref LLP 0049.017.010.003#moving-machine-control-flow
// Literal spelling of the independent author's replacement.
.text
.p2align 5
.globl _gold_clear
_gold_clear:
    cmp w1, #65536
    b.hi Lreject
    cbz w1, Lreject
    mov w3, #31
    and w3, w1, w3
    cbz w3, Lready
Lreject:
    mov w3, #-1
    b Lreturn
Lready:
    dup v0.4s, w3
Lwrite:
    stp q0, q0, [x0]
    stp q0, q0, [x0, #32]
    stp q0, q0, [x0, #64]
    stp q0, q0, [x0, #96]
    add x0, x0, #128
    subs w1, w1, #32
    b.ne Lwrite
Lreturn:
    str w3, [x2]
    mov w0, #0
    ret
