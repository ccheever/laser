    cmp     w1, w3
    b.hi    LchallengeDone
    add     w4, w4, w1
    cmp     w1, #32
    b.hs    LchallengeWide

LchallengeTail:
    cmp     w1, #4
    b.lo    LchallengeSmall
    sub     w6, w1, #4
    ldr     q0, [x0]
    ldr     q1, [x2]
    ubfiz   w7, w6, #2, #3
    and     w8, w7, #16
    lsl     w9, w7, #1
    mov     x10, #-1
    ldr     q2, [x0, x8]
    ldr     q3, [x2, x8]
    lsl     x10, x10, x9
    ldr     q4, [x0, x7]
    ldr     q5, [x2, x7]
    fmov    d7, x10
    sub     v16.4s, v1.4s, v0.4s
    cmeq    v0.4s, v0.4s, v1.4s
    sub     v17.4s, v3.4s, v2.4s
    cmeq    v2.4s, v2.4s, v3.4s
    sshll   v7.8h, v7.8b, #0
    sub     v18.4s, v5.4s, v4.4s
    cmeq    v4.4s, v4.4s, v5.4s
    str     q1, [x0]
    str     q16, [x2]
    uzp1    v0.8h, v0.8h, v2.8h
    str     q3, [x0, x8]
    str     q17, [x2, x8]
    add     x0, x0, x7
    add     x2, x2, x7
    xtn     v4.4h, v4.4s
    bic     v0.16b, v0.16b, v7.16b
    str     q5, [x0], #16
    str     q18, [x2], #16
    subs    w6, w6, #8
    b.lo    LchallengeReduceTail

LchallengeEight:
    ldp     q1, q2, [x0]
    ldp     q3, q5, [x2]
    subs    w6, w6, #8
    sub     v16.4s, v3.4s, v1.4s
    cmeq    v1.4s, v1.4s, v3.4s
    sub     v17.4s, v5.4s, v2.4s
    cmeq    v2.4s, v2.4s, v5.4s
    stp     q3, q5, [x0], #32
    stp     q16, q17, [x2], #32
    uzp1    v1.8h, v1.8h, v2.8h
    add     v4.8h, v4.8h, v1.8h
    b.hs    LchallengeEight

LchallengeReduceTail:
    add     v0.8h, v0.8h, v4.8h
    addv    h0, v0.8h
    smov    w6, v0.h[0]
    add     w4, w4, w6

LchallengeDone:
    str     w4, [x5]
    mov     w0, wzr
    ret

LchallengeSmall:
    cbz     w1, LchallengeDone
    sub     w6, w1, #1
    lsr     w7, w1, #1
    ldr     w8, [x0]
    ldr     w9, [x2]
    ldr     w10, [x0, x6, lsl #2]
    ldr     w11, [x2, x6, lsl #2]
    ldr     w12, [x0, x7, lsl #2]
    ldr     w13, [x2, x7, lsl #2]
    sub     w8, w9, w8
    sub     w10, w11, w10
    sub     w12, w13, w12
    str     w9, [x0]
    str     w8, [x2]
    cmp     w8, #1
    sbc     w4, w4, wzr
    str     w11, [x0, x6, lsl #2]
    str     w10, [x2, x6, lsl #2]
    cmp     w1, #2
    ccmp    w10, #1, #2, hs
    sbc     w4, w4, wzr
    str     w13, [x0, x7, lsl #2]
    str     w12, [x2, x7, lsl #2]
    cmp     w1, #3
    ccmp    w12, #1, #2, hs
    sbc     w4, w4, wzr
    str     w4, [x5]
    mov     w0, wzr
    ret

LchallengeWide:
    movi    v28.4s, #0
    movi    v29.4s, #0
    movi    v30.4s, #0
    movi    v31.4s, #0

LchallengeLoop:
    ldp     q0, q1, [x0]
    ldp     q16, q17, [x2]
    ldp     q2, q3, [x0, #32]
    ldp     q18, q19, [x2, #32]
    ldp     q4, q5, [x0, #64]
    ldp     q20, q21, [x2, #64]
    ldp     q6, q7, [x0, #96]
    ldp     q22, q23, [x2, #96]
    sub     v24.4s, v16.4s, v0.4s
    cmeq    v0.4s, v0.4s, v16.4s
    sub     v25.4s, v17.4s, v1.4s
    cmeq    v1.4s, v1.4s, v17.4s
    stp     q16, q17, [x0]
    sub     v26.4s, v18.4s, v2.4s
    cmeq    v2.4s, v2.4s, v18.4s
    sub     v27.4s, v19.4s, v3.4s
    cmeq    v3.4s, v3.4s, v19.4s
    stp     q18, q19, [x0, #32]
    stp     q24, q25, [x2]
    add     v28.4s, v28.4s, v0.4s
    add     v29.4s, v29.4s, v1.4s
    stp     q26, q27, [x2, #32]
    add     v30.4s, v30.4s, v2.4s
    add     v31.4s, v31.4s, v3.4s
    sub     v24.4s, v20.4s, v4.4s
    cmeq    v4.4s, v4.4s, v20.4s
    sub     v25.4s, v21.4s, v5.4s
    cmeq    v5.4s, v5.4s, v21.4s
    stp     q20, q21, [x0, #64]
    sub     v26.4s, v22.4s, v6.4s
    cmeq    v6.4s, v6.4s, v22.4s
    sub     v27.4s, v23.4s, v7.4s
    cmeq    v7.4s, v7.4s, v23.4s
    stp     q22, q23, [x0, #96]
    stp     q24, q25, [x2, #64]
    add     v28.4s, v28.4s, v4.4s
    add     v29.4s, v29.4s, v5.4s
    stp     q26, q27, [x2, #96]
    add     v30.4s, v30.4s, v6.4s
    add     v31.4s, v31.4s, v7.4s
    sub     w1, w1, #32
    add     x0, x0, #128
    add     x2, x2, #128
    cmp     w1, #32
    b.hs    LchallengeLoop
    add     v28.4s, v28.4s, v29.4s
    add     v30.4s, v30.4s, v31.4s
    add     v28.4s, v28.4s, v30.4s
    addv    s28, v28.4s
    fmov    w6, s28
    add     w4, w4, w6
    cbnz    w1, LchallengeTail
    str     w4, [x5]
    mov     w0, wzr
    ret
