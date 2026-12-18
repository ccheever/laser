.text
.p2align 5
.globl _hand_apply
_hand_apply:
    cmp     w1, w3
    b.ne    Linvalid
    tbnz    w1, #0, Linvalid
    cbz     w1, Ldone
    dup     v0.2d, x4
    dup     v1.2d, x5
    lsr     w3, w1, #4
    cbz     w3, Ltail

.p2align 5
Lloop:
    ldp     q2, q3, [x0]
    ldp     q4, q5, [x0, #32]
    ldp     q6, q7, [x0, #64]
    ldp     q16, q17, [x0, #96]
    add     x0, x0, #128

    add     v2.4s, v2.4s, v0.4s
    add     v3.4s, v3.4s, v0.4s
    add     v4.4s, v4.4s, v0.4s
    add     v5.4s, v5.4s, v0.4s
    eor     v2.16b, v2.16b, v1.16b
    eor     v3.16b, v3.16b, v1.16b
    add     v6.4s, v6.4s, v0.4s
    add     v7.4s, v7.4s, v0.4s
    eor     v4.16b, v4.16b, v1.16b
    eor     v5.16b, v5.16b, v1.16b
    stp     q2, q3, [x2]
    add     v16.4s, v16.4s, v0.4s
    add     v17.4s, v17.4s, v0.4s
    eor     v6.16b, v6.16b, v1.16b
    eor     v7.16b, v7.16b, v1.16b
    stp     q4, q5, [x2, #32]
    eor     v16.16b, v16.16b, v1.16b
    eor     v17.16b, v17.16b, v1.16b
    stp     q6, q7, [x2, #64]
    stp     q16, q17, [x2, #96]
    add     x2, x2, #128
    subs    w3, w3, #1
    b.ne    Lloop

    tst     w1, #14
    b.eq    Ldone

Ltail:
    tbz     w1, #3, Lfour
    ldp     q2, q3, [x0]
    ldp     q4, q5, [x0, #32]
    add     x0, x0, #64
    add     v2.4s, v2.4s, v0.4s
    add     v3.4s, v3.4s, v0.4s
    add     v4.4s, v4.4s, v0.4s
    add     v5.4s, v5.4s, v0.4s
    eor     v2.16b, v2.16b, v1.16b
    eor     v3.16b, v3.16b, v1.16b
    eor     v4.16b, v4.16b, v1.16b
    eor     v5.16b, v5.16b, v1.16b
    stp     q2, q3, [x2]
    stp     q4, q5, [x2, #32]
    add     x2, x2, #64

Lfour:
    tbz     w1, #2, Ltwo
    ldp     q2, q3, [x0], #32
    add     v2.4s, v2.4s, v0.4s
    add     v3.4s, v3.4s, v0.4s
    eor     v2.16b, v2.16b, v1.16b
    eor     v3.16b, v3.16b, v1.16b
    stp     q2, q3, [x2], #32

Ltwo:
    tbz     w1, #1, Ldone
    ldr     q2, [x0]
    add     v2.4s, v2.4s, v0.4s
    eor     v2.16b, v2.16b, v1.16b
    str     q2, [x2]

Ldone:
    str     w1, [x6]
    mov     w0, wzr
    ret

Linvalid:
    str     wzr, [x6]
    mov     w0, wzr
    ret
