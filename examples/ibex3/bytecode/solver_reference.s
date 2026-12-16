// @ref LLP 0046.044.000#experiment — frozen handwritten benchmark.
// Darwin ABI. The first eight arguments arrive in x0 through x7.
.text
.p2align 2
.globl _reference_solve
_reference_solve:
    ldp x8, x9, [sp]
    ldp x10, x11, [sp, #16]
    ldr x12, [sp, #32]
    cmp w7, w9
    b.ne Linvalid
    cmp w7, w10
    b.ne Linvalid
    cmp w7, w11
    b.ne Linvalid
    cmp w7, w12
    b.ne Linvalid
    add x9, x6, #1
    cbz x9, Linvalid
    tbnz w7, #0, Linvalid
    tbnz w7, #1, Linvalid
    tbnz w8, #0, Linvalid
    lsr w7, w7, #0
    lsr w8, w8, #0
    mov x9, #0
    mov x10, #0
    add x11, x0, x9
    cbz x7, Lrows_done

  Lvalidate_rows:
    ldp w12, w13, [x11], #8
    ldp w14, w15, [x11], #8
    cmn w12, #1
    b.eq Lcheck_second
    tbnz w12, #0, Linvalid
    tbnz w12, #1, Linvalid
    cmp w12, w7
    b.hs Linvalid
  Lcheck_second:
    cmn w13, #1
    b.eq Lcheck_range
    tbnz w13, #0, Linvalid
    tbnz w13, #1, Linvalid
    cmp w13, w7
    b.hs Linvalid
  Lcheck_range:
    cmp w14, w10
    b.ne Linvalid
    cmp w15, w14
    b.lo Linvalid
    cmp w8, w15
    b.lo Linvalid
    tbnz w15, #0, Linvalid
    lsr w10, w15, #0
    add x9, x9, #4
    cmp w9, w7
    b.ne Lvalidate_rows
  Lrows_done:
    cmp w10, w8
    b.ne Linvalid
    cbz x8, Lclean
    mov x9, #0
    add x11, x1, x9
  Lvalidate_edges:
    ldr w12, [x11], #8
    tbnz w12, #0, Linvalid
    tbnz w12, #1, Linvalid
    cmp w12, w7
    b.hs Linvalid
    subs x8, x8, #2
    b.ne Lvalidate_edges

  Lclean:
    movi v2.16b, #0
    movi v3.16b, #0
    cbz x7, Lready
    movi v20.16b, #0
    mov x9, #0
  Lscan:
    add x10, x3, x9, lsl #3
    add x11, x4, x9, lsl #3
    add x12, x5, x9, lsl #3
    ldp q4, q5, [x10]
    ldp q6, q7, [x11]
    ldp q16, q17, [x12]
    orr v2.16b, v2.16b, v4.16b
    orr v3.16b, v3.16b, v5.16b
    orr v6.16b, v6.16b, v16.16b
    orr v7.16b, v7.16b, v17.16b
    orr v20.16b, v20.16b, v6.16b
    orr v20.16b, v20.16b, v7.16b
    add x9, x9, #4
    cmp w9, w7
    b.ne Lscan
    umov x11, v20.d[0]
    umov x12, v20.d[1]
    orr x11, x11, x12
    cbnz x11, Linvalid

  Lready:
    mov x8, #0
    cbz x6, Lexhausted
  Lpass:
    add x8, x8, #1
    lsr w9, w7, #0
    cbz x9, Lconverged
    movi v0.16b, #0
    movi v1.16b, #0
  Lrow:
    sub x9, x9, #4
    add x10, x0, x9, lsl #2
    ldp w11, w12, [x10], #8
    ldp w13, w14, [x10]
    add x10, x9, #4
    cmp w11, w10
    b.eq Lright
    cmn w11, #1
    b.eq Lno_left
    add x10, x4, x11, lsl #3
    ldp q0, q1, [x10]
    b Lright
  Lno_left:
    movi v0.16b, #0
    movi v1.16b, #0
  Lright:
    cmn w12, #1
    b.eq Lkill
    add x10, x4, x12, lsl #3
    ldp q6, q7, [x10]
    orr v0.16b, v0.16b, v6.16b
    orr v1.16b, v1.16b, v7.16b
  Lkill:
    add x10, x2, x9, lsl #3
    ldp q4, q5, [x10]
    bic v4.16b, v0.16b, v4.16b
    bic v5.16b, v1.16b, v5.16b
    cmp w13, w14
    b.ne Lhandler
  Lcommit:
    add x10, x3, x9, lsl #3
    add x11, x5, x9, lsl #3
    add x12, x4, x9, lsl #3
    ldp q6, q7, [x10]
    ldp q16, q17, [x11]
    orr v0.16b, v4.16b, v6.16b
    orr v1.16b, v5.16b, v7.16b
    eor v16.16b, v16.16b, v4.16b
    eor v17.16b, v17.16b, v5.16b
    stp q4, q5, [x11]
    stp q0, q1, [x12]
    orr v2.16b, v2.16b, v16.16b
    orr v3.16b, v3.16b, v17.16b
    cbnz x9, Lrow
    orr v2.16b, v2.16b, v3.16b
    umov x11, v2.d[0]
    umov x12, v2.d[1]
    orr x11, x11, x12
    cbz x11, Lconverged
    eor x10, x8, x6
    cbz x10, Lexhausted
    movi v2.16b, #0
    movi v3.16b, #0
    b Lpass
  Lconverged:
    orr x0, x8, x8
    ret
  Lexhausted:
    mov x0, #0
    ret
  Linvalid:
    mov x0, #0
    sub x0, x0, #1
    ret

  Lhandler:
    add x10, x1, x13, lsl #2
    ldp w11, w12, [x10]
    add x10, x4, x11, lsl #3
    ldp q16, q17, [x10]
    mov x10, #1
    lsl x10, x10, x12
    lsr w11, w12, #6
    cbz w11, Llane0
    subs x11, x11, #1
    b.eq Llane1
    subs x11, x11, #1
    b.eq Llane2
    subs x11, x11, #1
    b.ne Lmerge
    umov x15, v17.d[1]
    bic x15, x15, x10
    ins v17.d[1], x15
    b Lmerge
  Llane0:
    umov x15, v16.d[0]
    bic x15, x15, x10
    ins v16.d[0], x15
    b Lmerge
  Llane1:
    umov x15, v16.d[1]
    bic x15, x15, x10
    ins v16.d[1], x15
    b Lmerge
  Llane2:
    umov x15, v17.d[0]
    bic x15, x15, x10
    ins v17.d[0], x15
  Lmerge:
    orr v4.16b, v4.16b, v16.16b
    orr v5.16b, v5.16b, v17.16b
    add x13, x13, #2
    cmp w13, w14
    b.ne Lhandler
    b Lcommit
