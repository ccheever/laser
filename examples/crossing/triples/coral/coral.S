// Darwin arm64. Inputs x0/w1 and x2/w3. Outputs x0/x1.
// All integers accumulated in 64-bit registers, with wraparound.
// Darwin passes each Slice.len in the low word of its register.
.text
// 0xaaaaaaab = -0x55555555 is the modular inverse of 3. The image
// of 0,3,...,UINT32_MAX under multiplication is 0..0x55555555.
.macro validate
    mov     w4, #0x55555555
    mneg    w5, w1, w4
    cmp     w1, w3
    ccmp    w5, w4, #2, eq
    b.hi    Linvalid
    cbz     w1, Lempty
.endm

// Inlined plain(a[0..3], b[0..3]). Caller proved both sizes >= 3.
// Independent scalar products can run beside the NEON suffix.
.macro triple
    ldp     w4, w5, [x0]
    ldp     w6, w7, [x2]
    ldr     w8, [x0, #8]
    ldr     w9, [x2, #8]
    umull   x10, w4, w6
    umull   x11, w5, w7
    umull   x12, w8, w9
    add     x10, x10, x11
    add     x12, x10, x12
.endm

// Consume 16 words. Four independent low halves and four high halves.
.macro block low, high, off, off2
    ldp     q16, q17, [x0, #\off]
    ldp     q20, q21, [x2, #\off]
    ldp     q18, q19, [x0, #\off2]
    ldp     q22, q23, [x2, #\off2]
    \low    v0.2d, v16.2s, v20.2s
    \high   v1.2d, v16.4s, v20.4s
    \low    v2.2d, v17.2s, v21.2s
    \high   v3.2d, v17.4s, v21.4s
    \low    v4.2d, v18.2s, v22.2s
    \high   v5.2d, v18.4s, v22.4s
    \low    v6.2d, v19.2s, v23.2s
    \high   v7.2d, v19.4s, v23.4s
.endm

.p2align 6
.globl _coral_score
_coral_score:
    validate
    triple
    // Inlined plain(a[3..len], b[3..len]) + 4 * first.
    // Empty suffix has known result 0.
    lsl     x12, x12, #2
    subs    w1, w1, #3
    b.eq    Lscalar
    add     x0, x0, #12
    add     x2, x2, #12
    // Peel one word for a multiple-of-four original length. Restore
    // original vector alignment, keeping 64-byte lines intact.
    tbz     w1, #0, Lworker
    ldr     w4, [x0], #4
    ldr     w5, [x2], #4
    sub     w1, w1, #1
    umaddl  x12, w4, w5, x12
    b       Lworker

Linvalid:
    mov     x0, #4
    mov     x1, #0
    ret
Lempty:
    mov     x0, #0
    mov     x1, #0
    ret

.p2align 5
.globl _coral_plain
_coral_plain:
    validate
    cmp     w1, #3
    b.ne    Lplain_many
    triple
Lscalar:
    mov     x0, #0
    mov     x1, x12
    ret
Lplain_many:
    mov     x12, #0
Lworker:
    // Consume low 1..3 residual words from the end in scalar registers.
    // Preserve w1 until the vector bound is set. UXTW before scaling.
    tst     w1, #3
    b.eq    Lvector
    and     w6, w1, #0xfffffffc
    add     x4, x0, w6, uxtw #2
    add     x5, x2, w6, uxtw #2
    tbz     w1, #1, Lodd
    ldp     w6, w7, [x4], #8
    ldp     w8, w9, [x5], #8
    umull   x10, w6, w8
    umaddl  x12, w7, w9, x12
    add     x12, x12, x10
    tbz     w1, #0, Lvector
Lodd:
    ldr     w6, [x4]
    ldr     w7, [x5]
    umaddl  x12, w6, w7, x12
Lvector:
    subs    w3, w1, #16
    b.lo    Lshort
    block   umull, umull2, 0, 32
    add     x0, x0, #64
    add     x2, x2, #64
    subs    w3, w3, #32
    b.lo    Lleft
.p2align 5
Lloop:
    block   umlal, umlal2, 0, 32
    block   umlal, umlal2, 64, 96
    add     x0, x0, #128
    add     x2, x2, #128
    subs    w3, w3, #32
    b.hs    Lloop
Lleft:
    // w3 underflowed by 32. Its low five bits still encode the tail.
    tbz     w3, #4, Lfold
    block   umlal, umlal2, 0, 32
    add     x0, x0, #64
    add     x2, x2, #64
Lfold:
    add     v0.2d, v0.2d, v4.2d
    add     v1.2d, v1.2d, v5.2d
    add     v2.2d, v2.2d, v6.2d
    add     v3.2d, v3.2d, v7.2d
Ltail:
    tbz     w1, #3, Lfold4
    ldp     q16, q17, [x0], #32
    ldp     q20, q21, [x2], #32
    umlal   v0.2d, v16.2s, v20.2s
    umlal2  v1.2d, v16.4s, v20.4s
    umlal   v2.2d, v17.2s, v21.2s
    umlal2  v3.2d, v17.4s, v21.4s
Lfold4:
    add     v0.2d, v0.2d, v2.2d
    add     v1.2d, v1.2d, v3.2d
    tbz     w1, #2, Lsum
    ldr     q16, [x0]
    ldr     q20, [x2]
    umlal   v0.2d, v16.2s, v20.2s
    umlal2  v1.2d, v16.4s, v20.4s
Lsum:
    add     v0.2d, v0.2d, v1.2d
    addp    d0, v0.2d
    fmov    x4, d0
    mov     x0, #0
    add     x1, x4, x12
    ret
Lshort:
    cmp     w1, #4
    b.lo    Lscalar
    movi    v0.2d, #0
    movi    v1.2d, #0
    movi    v2.2d, #0
    movi    v3.2d, #0
    b       Ltail

// Alternative score = ordinary full dot + 3 * DC. Keep both streams
// at their original alignment and use 16 independent accumulation chains.
.macro block_b low, high
    ldp     q24, q25, [x0, #64]
    ldp     q28, q29, [x2, #64]
    ldp     q26, q27, [x0, #96]
    ldp     q30, q31, [x2, #96]
    \low    v16.2d, v24.2s, v28.2s
    \high   v17.2d, v24.4s, v28.4s
    \low    v18.2d, v25.2s, v29.2s
    \high   v19.2d, v25.4s, v29.4s
    \low    v20.2d, v26.2s, v30.2s
    \high   v21.2d, v26.4s, v30.4s
    \low    v22.2d, v27.2s, v31.2s
    \high   v23.2d, v27.4s, v31.4s
.endm

// Like block, but with v16-v23 still live for block_b.
.macro block_a low, high
    ldp     q24, q25, [x0]
    ldp     q28, q29, [x2]
    ldp     q26, q27, [x0, #32]
    ldp     q30, q31, [x2, #32]
    \low    v0.2d, v24.2s, v28.2s
    \high   v1.2d, v24.4s, v28.4s
    \low    v2.2d, v25.2s, v29.2s
    \high   v3.2d, v25.4s, v29.4s
    \low    v4.2d, v26.2s, v30.2s
    \high   v5.2d, v26.4s, v30.4s
    \low    v6.2d, v27.2s, v31.2s
    \high   v7.2d, v27.4s, v31.4s
.endm

.p2align 6
.globl _coral_tuned
_coral_tuned:
    validate
    triple
    cmp     w1, #3
    b.eq    Ltuned_only_dc
    add     x12, x12, x12, lsl #1
    cmp     w1, #32
    b.lo    Lworker
    and     w6, w1, #3
    cbz     w6, Ltuned_vector
    cmp     w6, #3
    b.ne    Lworker
    // Last triple (word count is 3 mod 4). Overlap scalar work
    // with vector calculation without loading any bytes beyond len.
    sub     w1, w1, #3
    add     x4, x0, w1, uxtw #2
    add     x5, x2, w1, uxtw #2
    ldp     w6, w7, [x4]
    ldp     w8, w9, [x5]
    ldr     w10, [x4, #8]
    ldr     w11, [x5, #8]
    umull   x6, w6, w8
    umull   x7, w7, w9
    umaddl  x12, w10, w11, x12
    add     x6, x6, x7
    add     x12, x12, x6
Ltuned_vector:
    block_a umull, umull2
    block_b umull, umull2
    add     x0, x0, #128
    add     x2, x2, #128
    subs    w3, w1, #64
    b.lo    Ltuned_finish
.p2align 6
Ltuned_loop:
    block_a umlal, umlal2
    block_b umlal, umlal2
    add     x0, x0, #128
    add     x2, x2, #128
    subs    w3, w3, #32
    b.hs    Ltuned_loop
Ltuned_finish:
    add     v0.2d, v0.2d, v16.2d
    add     v1.2d, v1.2d, v17.2d
    add     v2.2d, v2.2d, v18.2d
    add     v3.2d, v3.2d, v19.2d
    add     v4.2d, v4.2d, v20.2d
    add     v5.2d, v5.2d, v21.2d
    add     v6.2d, v6.2d, v22.2d
    add     v7.2d, v7.2d, v23.2d
    b       Lleft
Ltuned_only_dc:
    lsl     x12, x12, #2
    b       Lscalar
