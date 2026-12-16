.text
.p2align 2
.globl _reference_sweep
_reference_sweep:
    cbz x4, 2f
1:
    ldp q4, q5, [x0, #-32]!
    ldp q6, q7, [x1, #-32]!
    bic v4.16b, v0.16b, v4.16b
    bic v5.16b, v1.16b, v5.16b
    orr v0.16b, v4.16b, v6.16b
    orr v1.16b, v5.16b, v7.16b
    ldp q6, q7, [x3, #-32]!
    stp q0, q1, [x2, #-32]!
    eor v6.16b, v4.16b, v6.16b
    eor v7.16b, v5.16b, v7.16b
    stp q4, q5, [x3]
    orr v2.16b, v2.16b, v6.16b
    orr v3.16b, v3.16b, v7.16b
    subs x4, x4, #1
    b.ne 1b
2:
    ret
