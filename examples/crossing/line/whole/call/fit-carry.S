// Darwin arm64. Cumulative ends in committed line words.
// x0:w1 advances, x2:w3 line, w4 used, w5 limit, x6 result.
// No use of SP, x18, callee-saved registers or persistent metadata.
.text
.p2align 5
.globl _gold_fit
_gold_fit:
    // Valid iff C <= 2^20 and used <= C. Failure forces HI.
    cmp w3, #256, lsl #12
    ccmp w4, w3, #2, ls
    b.hi Lbadfit
    sub w3, w3, w4
    cmp w3, w1
    csel w7, w3, w1, lo
    add x3, x2, w4, uxtw #2
    mov x8, #0
    cbz w4, Lnew
    ldur w8, [x3, #-4]
Lnew:
    // x8 is the current width, x3 the next destination.
    // Reserve 24 words in w7 before loading any part of a block.
    subs w7, w7, #24
    b.lo Lsmall
    // TBL selects [zero, zero, lane0, lane0] as 32-bit lanes.
    mov w1, #0x0100
    movk w1, #0x0302, lsl #16
    mov x4, #-1
    dup v31.4s, w1
    mov v31.d[0], x4
.p2align 5
Lbig:
    // Each 12-word group puts eight lanes through NEON and four
    // through scalar adds. Compute a full block before any stores.
    ldp q0, q1, [x0]
    ldp q2, q3, [x0,#48]
    ldp w9, w10, [x0, #32]
    ldp w11, w12, [x0, #40]
    ldp w13, w14, [x0, #80]
    ldp w15, w4, [x0, #88]
    // Exact pair sums. Add horizontally to get both eight-word
    // totals in x1 in turn. Each fits in 35 bits.
    uaddlp v4.2d, v0.4s
    uaddlp v5.2d, v1.4s
    uaddlp v6.2d, v2.4s
    uaddlp v7.2d, v3.4s
    add v16.2d, v4.2d, v5.2d
    add v17.2d, v6.2d, v7.2d
    addp d16, v16.2d
    addp d17, v17.2d
    fmov x1, d16
    // x12 and x4 are the exact end widths at positions 12 and 24.
    add x1, x1, x8
    add x10, x9, x10
    add x12, x11, x12
    add x9, x1, x9
    add x10, x1, x10
    add x11, x10, x11
    add x12, x10, x12
    fmov x1, d17
    add x1, x1, x12
    add x14, x13, x14
    add x4, x15, x4
    add x13, x1, x13
    add x14, x1, x14
    add x15, x14, x15
    add x4, x14, x4
    // Unsigned monotonicity proves every prefix and intermediate
    // fits u32 if the total (at most 25*(2^32-1)) fits the limit.
    cmp x4, w5, uxtw
    b.hi Lretry
    // For [a,b,c,d], interleave [a,a+b,c,c+d] with TRN1 then
    // add [0,0,a+b,a+b]. Only validated lane values can escape.
    trn1 v0.4s, v0.4s, v4.4s
    trn1 v1.4s, v1.4s, v5.4s
    trn1 v2.4s, v2.4s, v6.4s
    trn1 v3.4s, v3.4s, v7.4s
    tbl v4.16b, {v4.16b}, v31.16b
    tbl v5.16b, {v5.16b}, v31.16b
    tbl v6.16b, {v6.16b}, v31.16b
    tbl v7.16b, {v7.16b}, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    // Add preceding ends to the local vector prefixes.
    dup v29.4s, w8
    dup v28.4s, w12
    add v0.4s, v0.4s, v29.4s
    add v2.4s, v2.4s, v28.4s
    dup v6.4s, v0.s[3]
    dup v7.4s, v2.s[3]
    add v1.4s, v1.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    mov x8, x4
    stp q0, q1, [x3]
    stp w9, w10, [x3, #32]
    stp w11, w12, [x3, #40]
    stp q2, q3, [x3, #48]
    stp w13, w14, [x3, #80]
    stp w15, w4, [x3, #88]
    add x3, x3, #96
    add x0, x0, #96
    subs w7, w7, #24
    b.hs Lbig
Lsmall:
    // w7 contains remainder - 24. Adding 20 reserves four
    // if and only if carry is set (remainder >= 4).
    adds w7, w7, #20
    b.lo Ltiny
Lfour:
    ldp w9, w10, [x0]
    ldp w11, w12, [x0, #8]
    add x10, x9, x10
    add x12, x11, x12
    add x9, x8, x9
    add x10, x8, x10
    add x11, x10, x11
    add x12, x10, x12
    cmp x12, w5, uxtw
    b.hi Ltiny
    mov x8, x12
    stp w9, w10, [x3]
    stp w11, w12, [x3, #8]
    add x3, x3, #16
    add x0, x0, #16
    subs w7, w7, #4
    b.hs Lfour
Ltiny:
    // Restore four. At most three incremental stores can succeed.
    adds w7, w7, #4
    b.eq Ldone
Ltail:
    ldr w9, [x0], #4
    add x9, x8, x9
    cmp x9, w5, uxtw
    b.hi Ldone
    str w9, [x3], #4
    mov x8, x9
    subs w7, w7, #1
    b.ne Ltail
Ldone:
    // Word count << 32 is byte distance << 30.
    sub x3, x3, x2
    orr x8, x8, x3, lsl #30
    str x8, [x6]
    mov w0, #0
    ret
Lbadfit:
    mov x8, #-1
    str x8, [x6]
    mov w0, #0
    ret
Lretry:
    // This 24-word block definitely fails, so replay only these
    // words with the first four already reserved in the count.
    mov w7, #20
    b Lfour
