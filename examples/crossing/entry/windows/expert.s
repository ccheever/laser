    cmp w1, w3
    b.hi LTwiDone
LTwiSized:
    cmp w1, #8
    b.lo LTwiSmall
    cmp w1, #24
    b.hs LTwiLarge
    ldp q0, q1, [x0]
    ldp q2, q3, [x2]
    sub w6, w1, #8
    sbfx x7, x1, #4, #1
    add x8, x0, x6, lsl #2
    add x9, x2, x6, lsl #2
    sub x10, x0, x7, lsl #5
    sub x11, x2, x7, lsl #5
    lsl w12, w1, #3
    mov x13, #-1
    ldp q16, q17, [x8]
    ldp q18, q19, [x9]
    lsr x13, x13, x12
    fmov d6, x13
    dup v7.4s, w7
    ldp q20, q21, [x10]
    ldp q22, q23, [x11]
    sshll v6.8h, v6.8b, #0
    add v4.4s, v0.4s, v2.4s
    add v5.4s, v1.4s, v3.4s
    add v24.4s, v0.4s, v1.4s
    sub v0.4s, v0.4s, v2.4s
    sub v1.4s, v1.4s, v3.4s
    sshll2 v25.4s, v6.8h, #0
    sshll v6.4s, v6.4h, #0
    stp q4, q5, [x0]
    stp q0, q1, [x2]
    and v26.16b, v20.16b, v7.16b
    and v27.16b, v21.16b, v7.16b
    add v4.4s, v20.4s, v22.4s
    add v5.4s, v21.4s, v23.4s
    sub v20.4s, v20.4s, v22.4s
    sub v21.4s, v21.4s, v23.4s
    bic v2.16b, v16.16b, v6.16b
    bic v3.16b, v17.16b, v25.16b
    add v26.4s, v26.4s, v27.4s
    add v2.4s, v2.4s, v3.4s
    stp q4, q5, [x10]
    stp q20, q21, [x11]
    add v0.4s, v24.4s, v26.4s
    add v4.4s, v16.4s, v18.4s
    add v5.4s, v17.4s, v19.4s
    sub v16.4s, v16.4s, v18.4s
    sub v17.4s, v17.4s, v19.4s
    add v0.4s, v0.4s, v2.4s
    stp q4, q5, [x8]
    stp q16, q17, [x9]
LTwiReduce:
    addv s0, v0.4s
    fmov w6, s0
    add w4, w4, w6
LTwiDone:
    str w4, [x5]
    mov w0, #0
    ret
LTwiSmall:
    cmp w1, #4
    b.lo LTwiTiny
    ubfiz w6, w1, #2, #2
    ldr q0, [x0]
    ldr q1, [x2]
    lsl w7, w1, #4
    mov x8, #-1
    ldr q2, [x0, x6]
    ldr q3, [x2, x6]
    lsr x8, x8, x7
    fmov d6, x8
    add v4.4s, v0.4s, v1.4s
    sub v5.4s, v0.4s, v1.4s
    sshll v6.4s, v6.4h, #0
    add v7.4s, v2.4s, v3.4s
    sub v3.4s, v2.4s, v3.4s
    str q4, [x0]
    str q5, [x2]
    bic v2.16b, v2.16b, v6.16b
    add v0.4s, v0.4s, v2.4s
    str q7, [x0, x6]
    str q3, [x2, x6]
    b LTwiReduce
LTwiOne:
    ldr w6, [x0]
    ldr w7, [x2]
    add w4, w4, w6
    add w8, w6, w7
    sub w6, w6, w7
    str w8, [x0]
    str w6, [x2]
    b LTwiDone
LTwiLarge:
    fmov s28, w4
    movi v29.4s, #0
    movi v30.4s, #0
    movi v31.4s, #0
    cmp w1, #32
    b.lo LTwiHalf
LTwiLoop:
    ldp q0, q1, [x0]
    ldp q4, q5, [x2]
    ldp q2, q3, [x0, #32]
    ldp q6, q7, [x2, #32]
    add v28.4s, v28.4s, v0.4s
    add v29.4s, v29.4s, v1.4s
    add v16.4s, v0.4s, v4.4s
    add v17.4s, v1.4s, v5.4s
    sub v0.4s, v0.4s, v4.4s
    sub v1.4s, v1.4s, v5.4s
    add v30.4s, v30.4s, v2.4s
    add v31.4s, v31.4s, v3.4s
    add v18.4s, v2.4s, v6.4s
    add v19.4s, v3.4s, v7.4s
    sub v2.4s, v2.4s, v6.4s
    sub v3.4s, v3.4s, v7.4s
    stp q16, q17, [x0]
    stp q0, q1, [x2]
    stp q18, q19, [x0, #32]
    stp q2, q3, [x2, #32]
    add x0, x0, #64
    add x2, x2, #64
    sub w1, w1, #16
LTwiHalf:
    ldp q0, q1, [x0]
    ldp q4, q5, [x2]
    ldp q2, q3, [x0, #32]
    ldp q6, q7, [x2, #32]
    add v28.4s, v28.4s, v0.4s
    add v29.4s, v29.4s, v1.4s
    add v16.4s, v0.4s, v4.4s
    add v17.4s, v1.4s, v5.4s
    sub v0.4s, v0.4s, v4.4s
    sub v1.4s, v1.4s, v5.4s
    add v30.4s, v30.4s, v2.4s
    add v31.4s, v31.4s, v3.4s
    add v18.4s, v2.4s, v6.4s
    add v19.4s, v3.4s, v7.4s
    sub v2.4s, v2.4s, v6.4s
    sub v3.4s, v3.4s, v7.4s
    stp q16, q17, [x0]
    stp q0, q1, [x2]
    stp q18, q19, [x0, #32]
    stp q2, q3, [x2, #32]
    add x0, x0, #64
    add x2, x2, #64
    sub w1, w1, #16
    cmp w1, #32
    b.hs LTwiLoop
    tbnz w1, #4, LTwiHalf
    add v28.4s, v28.4s, v29.4s
    add v30.4s, v30.4s, v31.4s
    add v28.4s, v28.4s, v30.4s
    addv s28, v28.4s
    fmov w4, s28
    cbz w1, LTwiDone
    cmp w1, #1
    b.eq LTwiOne
    b LTwiSized
LTwiTiny:
    cbz w1, LTwiDone
    sub w6, w1, #1
    lsr w7, w6, #1
    ldr w8, [x0]
    ldr w9, [x2]
    ldr w10, [x0, x6, lsl #2]
    ldr w11, [x2, x6, lsl #2]
    ldr w12, [x0, x7, lsl #2]
    ldr w13, [x2, x7, lsl #2]
    cmp w1, #2
    add w4, w4, w8
    csel w14, w10, wzr, hs
    csel w15, w12, wzr, hi
    add w4, w4, w14
    add w4, w4, w15
    add w14, w8, w9
    sub w8, w8, w9
    add w15, w10, w11
    sub w10, w10, w11
    add w9, w12, w13
    sub w12, w12, w13
    str w14, [x0]
    str w8, [x2]
    str w15, [x0, x6, lsl #2]
    str w10, [x2, x6, lsl #2]
    str w9, [x0, x7, lsl #2]
    str w12, [x2, x7, lsl #2]
    b LTwiDone
