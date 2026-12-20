    // Check scratch before touching either view. Ignore the high scalar halves.
    cmp     w1, w3
    b.hi    LFloEnd
    cmp     w1, #8
    b.lo    LFloSmall

    // Pages of 8 to 63 words use an overlapping final block.
    cmp     w1, #64
    b.hs    LFloLarge
    movi    v30.16b, #0
    dup     v29.4s, w4

    // v7 sums complete blocks independently of the page origin.
    movi    v7.4s, #0
    movi    v31.4s, #1

    // v28, v27, v26 contain trailing runs of 3, 2 and 1 unit coefficients.
    ext     v28.16b, v30.16b, v31.16b, #12
    ext     v27.16b, v30.16b, v31.16b, #8
    ext     v26.16b, v30.16b, v31.16b, #4

    // Save the last eight original pairs before the forward stores.
    sub     w8, w1, #8
    add     x6, x0, w8, uxtw #2
    add     x7, x2, w8, uxtw #2
    ldp     q16, q17, [x6]
    ldp     q18, q19, [x7]
    add     v16.4s, v16.4s, v18.4s
    add     v17.4s, v17.4s, v19.4s

    // Let r = length mod 8. The variable shift uses the low six bits.
    // The low 8-r bytes stay set. Widen and sum exactly the overlapping widths.
    mov     x10, #-1
    lsl     w9, w1, #3
    lsr     x10, x10, x9
    fmov    d22, x10
    sxtl    v22.8h, v22.8b
    sxtl2   v23.4s, v22.8h
    sxtl    v22.4s, v22.4h
    and     v18.16b, v22.16b, v16.16b
    and     v19.16b, v23.16b, v17.16b
    add     v18.4s, v18.4s, v19.4s
    addp    v20.4s, v18.4s, v18.4s
    addp    v20.4s, v20.4s, v20.4s

    // Scan each half in descending lane order so each source lane is still original.
    // The three MLAs give a, a+b, a+b+c, a+b+c+d with wrapping word arithmetic.
    mov     v24.16b, v16.16b
    mla     v24.4s, v26.4s, v24.s[2]
    mla     v24.4s, v27.4s, v24.s[1]
    mla     v24.4s, v28.4s, v24.s[0]
    mov     v25.16b, v17.16b
    mla     v25.4s, v26.4s, v25.s[2]
    mla     v25.4s, v27.4s, v25.s[1]
    mla     v25.4s, v28.4s, v25.s[0]
    mla     v25.4s, v31.4s, v24.s[3]

    // Subtract the overlap. Both halves are now relative to the end of the full blocks.
    sub     v24.4s, v24.4s, v20.4s
    sub     v25.4s, v25.4s, v20.4s
    lsr     w1, w1, #3

    // v29 carries the coordinate. Each block total is independent of that carry.
LFloShort:
    ldp     q0, q1, [x0]
    ldp     q2, q3, [x2]
    add     v0.4s, v0.4s, v2.4s
    add     v1.4s, v1.4s, v3.4s
    stp     q0, q1, [x0], #32
    mla     v0.4s, v26.4s, v0.s[2]
    mla     v0.4s, v27.4s, v0.s[1]
    mla     v0.4s, v28.4s, v0.s[0]
    mla     v1.4s, v26.4s, v1.s[2]
    mla     v1.4s, v27.4s, v1.s[1]
    mla     v1.4s, v28.4s, v1.s[0]
    mla     v1.4s, v31.4s, v0.s[3]
    add     v0.4s, v0.4s, v29.4s
    add     v2.4s, v1.4s, v29.4s
    mla     v29.4s, v31.4s, v1.s[3]
    stp     q0, q2, [x2], #32
    mla     v7.4s, v31.4s, v1.s[3]
    subs    w1, w1, #1
    b.ne    LFloShort

    // The overlapping bytes receive the same values, including when r is zero.
    stp     q16, q17, [x6]
    add     v6.4s, v25.4s, v7.4s
    add     v24.4s, v24.4s, v29.4s
    add     v25.4s, v25.4s, v29.4s
    stp     q24, q25, [x7]

    // Only one scalar add of the incoming origin lies on the result chain.
    mov     w8, v6.s[3]
    add     w4, w4, w8
    str     w4, [x5]
    mov     w0, #0
    ret

    // Scalar path for zero through seven widths and the tails of larger pages.
LFloSmall:
    cbz     w1, LFloEnd
LFloTiny:
    ldr     w8, [x0]
    ldr     w9, [x2]
    add     w8, w8, w9
    add     w4, w4, w8
    str     w8, [x0], #4
    str     w4, [x2], #4
    subs    w1, w1, #1
    b.ne    LFloTiny
LFloEnd:
    str     w4, [x5]
    mov     w0, #0
    ret

    // Use the longer store alignment path only for large streams.
LFloLarge:
    cmp     w1, #32768
    b.hs    LFloBulk

    // If both arrays are misaligned, process one to three widths to align changes.
LFloOrdinary:
    tst     x2, #12
    b.eq    LFloAligned
    tst     x0, #12
    b.eq    LFloAligned
LFloPeel:
    ldr     w6, [x0]
    ldr     w7, [x2]
    add     w6, w6, w7
    add     w4, w4, w6
    str     w6, [x0], #4
    str     w4, [x2], #4
    sub     w1, w1, #1
    tst     x2, #12
    b.ne    LFloPeel
LFloAligned:
    movi    v30.16b, #0
    dup     v29.4s, w4
    movi    v31.4s, #1
    ext     v28.16b, v30.16b, v31.16b, #12
    ext     v27.16b, v30.16b, v31.16b, #8
    ext     v26.16b, v30.16b, v31.16b, #4
    sub     w1, w1, #8

    // Eight words per iteration. The final MLA alone links successive carries.
LFloLoop:
    ldr     q0, [x0]
    ldr     q1, [x0, #16]
    ldp     q2, q3, [x2]
    add     v0.4s, v0.4s, v2.4s
    add     v1.4s, v1.4s, v3.4s
    stp     q0, q1, [x0], #32
    mla     v0.4s, v26.4s, v0.s[2]
    mla     v0.4s, v27.4s, v0.s[1]
    mla     v0.4s, v28.4s, v0.s[0]
    mla     v1.4s, v26.4s, v1.s[2]
    mla     v1.4s, v27.4s, v1.s[1]
    mla     v1.4s, v28.4s, v1.s[0]
    mla     v1.4s, v31.4s, v0.s[3]
    add     v0.4s, v0.4s, v29.4s
    add     v2.4s, v1.4s, v29.4s
    mla     v29.4s, v31.4s, v1.s[3]
    stp     q0, q2, [x2]
    add     x2, x2, #32
    subs    w1, w1, #8
    b.hs    LFloLoop
    add     w1, w1, #8
    mov     w4, v29.s[3]
    cbnz    w1, LFloTiny
    str     w4, [x5]
    mov     w0, #0
    ret

    // Equal offsets modulo 16 can share the ordinary loop. For unequal offsets,
    // process four to seven words to align changes and seed the delayed width store.
LFloBulk:
    eor     w6, w0, w2
    tst     w6, #12
    b.eq    LFloOrdinary
    neg     w6, w2
    ubfx    w6, w6, #2, #2
    add     w6, w6, #4
    sub     w1, w1, w6
LFloHead:
    ldr     w7, [x0]
    ldr     w8, [x2]
    add     w7, w7, w8
    str     w7, [x0], #4
    add     w4, w4, w7
    str     w4, [x2], #4
    subs    w6, w6, #1
    b.ne    LFloHead

    // The four preceding words are inside the processed prefix.
    ldur    q7, [x0, #-16]
    movi    v30.16b, #0
    dup     v29.4s, w4
    movi    v31.4s, #1
    ext     v28.16b, v30.16b, v31.16b, #12
    ext     v27.16b, v30.16b, v31.16b, #8
    ext     v26.16b, v30.16b, v31.16b, #4

    // x6 trails x0 by d words, d in 1..3. Store d preceding updated widths, then
    // 8-d new ones. Retain the new high half in v7 for the next aligned store.
    and     x6, x0, #0xfffffffffffffff0
    and     w7, w0, #12
    sub     w1, w1, #8
    cmp     w7, #8
    b.eq    LFloSlide2
    b.hi    LFloSlide3

    // EXT takes an immediate. The three copies differ only by the lane shift.
LFloSlide1:
    ldr     q0, [x0]
    ldr     q1, [x0, #16]
    ldp     q2, q3, [x2]
    add     v0.4s, v0.4s, v2.4s
    add     v1.4s, v1.4s, v3.4s
    ext     v5.16b, v7.16b, v0.16b, #12
    ext     v6.16b, v0.16b, v1.16b, #12
    mov     v7.16b, v1.16b
    stp     q5, q6, [x6], #32
    mla     v0.4s, v26.4s, v0.s[2]
    mla     v0.4s, v27.4s, v0.s[1]
    mla     v0.4s, v28.4s, v0.s[0]
    mla     v1.4s, v26.4s, v1.s[2]
    mla     v1.4s, v27.4s, v1.s[1]
    mla     v1.4s, v28.4s, v1.s[0]
    mla     v1.4s, v31.4s, v0.s[3]
    add     v0.4s, v0.4s, v29.4s
    add     v2.4s, v1.4s, v29.4s
    mla     v29.4s, v31.4s, v1.s[3]
    stp     q0, q2, [x2], #32
    add     x0, x0, #32
    subs    w1, w1, #8
    b.hs    LFloSlide1
    b       LFloBulkEnd
LFloSlide2:
    ldr     q0, [x0]
    ldr     q1, [x0, #16]
    ldp     q2, q3, [x2]
    add     v0.4s, v0.4s, v2.4s
    add     v1.4s, v1.4s, v3.4s
    ext     v5.16b, v7.16b, v0.16b, #8
    ext     v6.16b, v0.16b, v1.16b, #8
    mov     v7.16b, v1.16b
    stp     q5, q6, [x6], #32
    mla     v0.4s, v26.4s, v0.s[2]
    mla     v0.4s, v27.4s, v0.s[1]
    mla     v0.4s, v28.4s, v0.s[0]
    mla     v1.4s, v26.4s, v1.s[2]
    mla     v1.4s, v27.4s, v1.s[1]
    mla     v1.4s, v28.4s, v1.s[0]
    mla     v1.4s, v31.4s, v0.s[3]
    add     v0.4s, v0.4s, v29.4s
    add     v2.4s, v1.4s, v29.4s
    mla     v29.4s, v31.4s, v1.s[3]
    stp     q0, q2, [x2], #32
    add     x0, x0, #32
    subs    w1, w1, #8
    b.hs    LFloSlide2
    b       LFloBulkEnd
LFloSlide3:
    ldr     q0, [x0]
    ldr     q1, [x0, #16]
    ldp     q2, q3, [x2]
    add     v0.4s, v0.4s, v2.4s
    add     v1.4s, v1.4s, v3.4s
    ext     v5.16b, v7.16b, v0.16b, #4
    ext     v6.16b, v0.16b, v1.16b, #4
    mov     v7.16b, v1.16b
    stp     q5, q6, [x6], #32
    mla     v0.4s, v26.4s, v0.s[2]
    mla     v0.4s, v27.4s, v0.s[1]
    mla     v0.4s, v28.4s, v0.s[0]
    mla     v1.4s, v26.4s, v1.s[2]
    mla     v1.4s, v27.4s, v1.s[1]
    mla     v1.4s, v28.4s, v1.s[0]
    mla     v1.4s, v31.4s, v0.s[3]
    add     v0.4s, v0.4s, v29.4s
    add     v2.4s, v1.4s, v29.4s
    mla     v29.4s, v31.4s, v1.s[3]
    stp     q0, q2, [x2], #32
    add     x0, x0, #32
    subs    w1, w1, #8
    b.hs    LFloSlide3

    // Flush the delayed widths. All four words are in the final complete block.
LFloBulkEnd:
    stur    q7, [x0, #-16]
    add     w1, w1, #8
    mov     w4, v29.s[3]
    cbnz    w1, LFloTiny
    str     w4, [x5]
    mov     w0, #0
    ret
