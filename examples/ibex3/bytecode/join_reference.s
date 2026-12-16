.text
.p2align 2
.globl _reference_join
_reference_join:
    cbz x5, 3f
1:
    ldp w9, w10, [x4, #-16]!
    cmn w10, #1
    b.eq 2f
    lsr w9, w9, #2
    cmp w9, w7
    b.hs 2f
    add x10, x6, x9, lsl #5
    ldp q16, q17, [x10]
    orr v0.16b, v0.16b, v16.16b
    orr v1.16b, v1.16b, v17.16b
2:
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
    subs x5, x5, #1
    b.ne 1b
3:
    ret
