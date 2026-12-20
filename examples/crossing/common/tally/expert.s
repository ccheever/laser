// Darwin AArch64. Inline and two-call expansions share the same two bodies.
// Private convention. x0, w2, x3 stay live. w1 becomes the number of bins.
// x4 = bins. x5 = result. w6 and w7 bound keys above and below if k >= 16.
// Use only volatile GPRs and SIMD registers, never the platform register x18.
.text

.macro block_max
    ldp     q0, q1, [x9, #$0]
    ldp     q2, q3, [x9, #$1]
    umax    v4.4s, v0.4s, v1.4s
    umax    v5.4s, v2.4s, v3.4s
    umax    v4.4s, v4.4s, v5.4s
    umax    v16.4s, v16.4s, v4.4s
.endm

.macro block_bounds
    ldp     q0, q1, [x9, #$0]
    ldp     q2, q3, [x9, #$1]
    umax    v4.4s, v0.4s, v1.4s
    umax    v5.4s, v2.4s, v3.4s
    umin    v6.4s, v0.4s, v1.4s
    umin    v7.4s, v2.4s, v3.4s
    umax    v4.4s, v4.4s, v5.4s
    umin    v6.4s, v6.4s, v7.4s
    umax    v16.4s, v16.4s, v4.4s
    umin    v17.4s, v17.4s, v6.4s
.endm

.macro validate
    subs    w1, w1, w2
    b.lo    8f
    add     x4, x0, w2, uxtw #2
    mov     x5, #0
    cmp     w2, #16
    b.lo    3f

    // Check the first key before doing any substantial reduction.
    ldr     w8, [x0]
    cmp     w8, w1
    b.hs    7f
    movi    v16.4s, #0
    mvni    v17.4s, #0
    sub     x8, x4, #64
    mov     x9, x0

    // Reduce whole 64-key tiles with a single range test, then
    // replay the first failing tile using the precise short loop.
    sub     x10, x4, x9
    cmp     x10, #256
    b.lo    1f
    // If zero is present or two keys already differ by at least 16,
    // zero suffices as a lower bound. Modular wrap can only send a
    // very large difference to the full min/max loop, which is safe.
    ldp     w12, w13, [x0]
    sub     w14, w12, w13
    add     w14, w14, #15
    cmp     w14, #30
    ccmp    w12, #0, #4, ls
    b.ne    14f
    movi    v17.4s, #0
    sub     x11, x4, #256
13:
    block_max 0, 32
    block_max 64, 96
    block_max 128, 160
    block_max 192, 224
    umaxv   s5, v16.4s
    fmov    w10, s5
    cmp     w10, w1
    b.hs    1f
    add     x9, x9, #256
    cmp     x9, x11
    b.ls    13b
    cmp     x9, x4
    b.eq    10f
    cmp     x9, x8
    csel    x9, x9, x8, lo
    b       1f
14:
    sub     x11, x4, #256
12:
    block_bounds 0, 32
    block_bounds 64, 96
    block_bounds 128, 160
    block_bounds 192, 224
    umaxv   s5, v16.4s
    fmov    w10, s5
    cmp     w10, w1
    b.hs    1f
    add     x9, x9, #256
    cmp     x9, x11
    b.ls    12b
    cmp     x9, x4
    b.eq    10f
    cmp     x9, x8
    csel    x9, x9, x8, lo
    // Overlap the last group if necessary. Only extrema are accumulated.
1:
    ldp     q0, q1, [x9]
    ldp     q2, q3, [x9, #32]
    umax    v4.4s, v0.4s, v1.4s
    umax    v5.4s, v2.4s, v3.4s
    umin    v6.4s, v0.4s, v1.4s
    umin    v7.4s, v2.4s, v3.4s
    umax    v4.4s, v4.4s, v5.4s
    umin    v6.4s, v6.4s, v7.4s
    umaxv   s5, v4.4s
    umax    v16.4s, v16.4s, v4.4s
    umin    v17.4s, v17.4s, v6.4s
    fmov    w10, s5
    cmp     w10, w1
    b.hs    2f
    add     x10, x9, #64
    cmp     x9, x8
    b.eq    10f
    cmp     x10, x8
    csel    x9, x10, x8, lo
    b       1b
10:
    umaxv   s0, v16.4s
    uminv   s1, v17.4s
    fmov    w6, s0
    fmov    w7, s1
    b       $0
2:
    // Resolve the first rejecting lane in this group, in input order.
    dup     v4.4s, w1
    cmhs    v0.4s, v0.4s, v4.4s
    cmhs    v1.4s, v1.4s, v4.4s
    cmhs    v2.4s, v2.4s, v4.4s
    cmhs    v3.4s, v3.4s, v4.4s
    uzp1    v0.8h, v0.8h, v1.8h
    uzp1    v2.8h, v2.8h, v3.8h
    uzp1    v0.16b, v0.16b, v2.16b
    fmov    x10, d0
    mov     x11, v0.d[1]
    cmp     x10, #0
    csel    x10, x11, x10, eq
    add     x11, x9, #32
    csel    x9, x11, x9, eq
    rbit    x10, x10
    clz     x10, x10
    sub     x9, x9, x0
    lsr     x9, x9, #2
    add     x9, x9, x10, lsr #3
    b       9f

3:
    cmp     w2, #8
    b.lo    4f
    ldp     q0, q1, [x0]
    ldp     q2, q3, [x4, #-32]
    umax    v0.4s, v0.4s, v1.4s
    umax    v1.4s, v2.4s, v3.4s
    b       5f
4:
    cmp     w2, #4
    b.lo    6f
    ldr     q0, [x0]
    ldur    q1, [x4, #-16]
5:
    umax    v0.4s, v0.4s, v1.4s
    umaxv   s0, v0.4s
    fmov    w8, s0
    cmp     w8, w1
    b.lo    $0
6:
    cbz     w2, $0
    mov     x9, #0
11:
    ldr     w8, [x0, x9, lsl #2]
    cmp     w8, w1
    b.hs    9f
    add     x9, x9, #1
    cmp     w9, w2
    b.lo    11b
    b       $0
7:
    mov     x9, #0
    b       9f
8:
    mov     x5, #0x100000000
    b       $1
9:
    orr     x5, x9, #0x200000000
    b       $1
.endm

.macro inc
    ldr     w15, [x4, $0, uxtw #2]
    add     w15, w15, #1
    str     w15, [x4, $0, uxtw #2]
.endm

.macro count8
    cmeq    $0, v0.16b, $1
    sub     $2, $2, $0
.endm

.macro output_count
    uaddlv  h0, $0
    ldr     w15, [x11, #$1]
    fmov    w16, s0
    add     w15, w15, w16
    str     w15, [x11, #$1]
.endm

.macro update
    mov     x8, x0
    cmp     w2, #32
    b.lo    1f
    subs    w9, w6, w7
    b.eq    6f
    cmp     w9, #15
    b.ls    7f

    // Sample four pairs. This only chooses an update algorithm.
    ldp     q0, q1, [x0]
    uzp1    v2.4s, v0.4s, v1.4s
    uzp2    v3.4s, v0.4s, v1.4s
    cmeq    v4.4s, v2.4s, v3.4s
    addv    s5, v4.4s
    fmov    w10, s5
    cmn     w10, #2
    b.le    13f
1:
    cmp     w2, #8
    b.lo    3f
    sub     x9, x4, #28
2:
    ldp     w10, w11, [x8]
    ldp     w12, w13, [x8, #8]
    inc     w10
    inc     w11
    inc     w12
    inc     w13
    ldp     w10, w11, [x8, #16]
    ldp     w12, w13, [x8, #24]
    inc     w10
    inc     w11
    inc     w12
    inc     w13
    add     x8, x8, #32
    cmp     x8, x9
    b.lo    2b
3:
    tbz     w2, #2, 4f
    ldp     w10, w11, [x8]
    ldp     w12, w13, [x8, #8]
    inc     w10
    inc     w11
    inc     w12
    inc     w13
    add     x8, x8, #16
4:
    tbz     w2, #1, 5f
    ldp     w10, w11, [x8], #8
    inc     w10
    inc     w11
5:
    tbz     w2, #0, $0
    ldr     w10, [x8]
    inc     w10
    b       $0

6:
    ldr     w10, [x4, w7, uxtw #2]
    add     w10, w10, w2
    str     w10, [x4, w7, uxtw #2]
    b       $0

7:
    // Process up to eight bins per pass over complete 16-key groups.
    // Validated span <= 15. Distinct integers in it have distinct low bytes,
    // even across 255 -> 256. Up to 255 hits per byte before widening.
    add     x11, x4, w7, uxtw #2
    add     w10, w7, #1
    dup     v24.16b, w7
    dup     v25.16b, w10
    add     w10, w7, #2
    dup     v26.16b, w10
    add     w10, w7, #3
    dup     v27.16b, w10
    add     w10, w7, #4
    dup     v28.16b, w10
    add     w10, w7, #5
    dup     v29.16b, w10
    add     w10, w7, #6
    dup     v30.16b, w10
    add     w10, w7, #7
    dup     v31.16b, w10
    lsr     w12, w2, #4
8:
    mov     w13, #255
    cmp     w12, w13
    csel    w13, w12, w13, lo
    sub     w12, w12, w13
    movi    v16.16b, #0
    movi    v17.16b, #0
    movi    v18.16b, #0
    movi    v19.16b, #0
    movi    v20.16b, #0
    movi    v21.16b, #0
    movi    v22.16b, #0
    movi    v23.16b, #0
9:
    ldp     q0, q1, [x8]
    ldp     q2, q3, [x8, #32]
    uzp1    v0.8h, v0.8h, v1.8h
    uzp1    v2.8h, v2.8h, v3.8h
    uzp1    v0.16b, v0.16b, v2.16b
    count8  v1.16b, v24.16b, v16.16b
    count8  v2.16b, v25.16b, v17.16b
    count8  v3.16b, v26.16b, v18.16b
    count8  v4.16b, v27.16b, v19.16b
    cmp     w9, #3
    b.ls    12f
    count8  v1.16b, v28.16b, v20.16b
    count8  v2.16b, v29.16b, v21.16b
    count8  v3.16b, v30.16b, v22.16b
    count8  v4.16b, v31.16b, v23.16b
12:
    add     x8, x8, #64
    subs    w13, w13, #1
    b.ne    9b
    output_count v16.16b, 0
    cbz     w9, 10f
    output_count v17.16b, 4
    cmp     w9, #1
    b.eq    10f
    output_count v18.16b, 8
    cmp     w9, #2
    b.eq    10f
    output_count v19.16b, 12
    cmp     w9, #3
    b.eq    10f
    output_count v20.16b, 16
    cmp     w9, #4
    b.eq    10f
    output_count v21.16b, 20
    cmp     w9, #5
    b.eq    10f
    output_count v22.16b, 24
    cmp     w9, #6
    b.eq    10f
    output_count v23.16b, 28
10:
    cbnz    w12, 8b
    cmp     w9, #8
    b.lo    11f
    sub     w9, w9, #8
    add     w7, w7, #8
    mov     x8, x0
    b       7b
11:
    tbz     w2, #3, 3b
    sub     x9, x4, #28
    b       2b

13:
    // Several equal pairs in the sample. Count matches to a local key
    // in a register. Only issue individual increments for nonmatches.
    sub     x9, x4, #60
14:
    ldp     w10, w11, [x8]
    ldr     w13, [x8, #8]
    cmp     w10, w11
    csel    w10, w10, w13, eq
    ldp     q0, q1, [x8]
    ldp     q2, q3, [x8, #32]
    dup     v4.4s, w10
    cmeq    v0.4s, v0.4s, v4.4s
    cmeq    v1.4s, v1.4s, v4.4s
    cmeq    v2.4s, v2.4s, v4.4s
    cmeq    v3.4s, v3.4s, v4.4s
    uzp1    v0.8h, v0.8h, v1.8h
    uzp1    v2.8h, v2.8h, v3.8h
    uzp1    v0.16b, v0.16b, v2.16b
    shrn    v0.8b, v0.8h, #4
    fmov    x11, d0
    mvn     x11, x11
    and     x11, x11, #0x1111111111111111
    mov     w12, #16
    cbz     x11, 16f
    // Each set bit position is the byte offset of one nonmatching key.
15:
    rbit    x13, x11
    clz     x13, x13
    sub     x14, x11, #1
    and     x11, x11, x14
    ldr     w13, [x8, x13]
    inc     w13
    sub     w12, w12, #1
    cbnz    x11, 15b
16:
    add     x8, x8, #64
    ldr     w15, [x4, w10, uxtw #2]
    add     w15, w15, w12
    str     w15, [x4, w10, uxtw #2]
    cmp     x8, x9
    b.lo    14b
    tbz     w2, #3, 3b
    sub     x9, x4, #28
    b       2b
.endm

.p2align 6
.globl _expert
_expert:
    validate Linline_ok, Linline_done
Linline_ok:
    update Linline_done
Linline_done:
    str     x5, [x3]
    mov     w0, #0
    ret

.p2align 6
.globl _expert_calls
_expert_calls:
    stp     x29, x30, [sp, #-16]!
    mov     x29, sp
    bl      Lvalidate
    cbnz    x5, Lreturn
    bl      Lupdate
Lreturn:
    ldp     x29, x30, [sp], #16
    str     x5, [x3]
    mov     w0, #0
    ret

.p2align 5
Lvalidate:
    validate Lchecked, Lchecked
Lchecked:
    ret

.p2align 5
Lupdate:
    update Lupdone
Lupdone:
    ret
