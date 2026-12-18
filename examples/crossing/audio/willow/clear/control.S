// @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
// Literal assembler comparison for clear.lsrm. Mach-O, Arm64.
.text
.p2align 5
.globl _gold_clear
_gold_clear:
    cbz w1, Lreject
    cmp w1, #65536
    b.hi Lreject
    mov w3, #31
    and w3, w1, w3
    cbnz w3, Lreject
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
Lreject:
    mov w3, #-1
    b Lreturn
