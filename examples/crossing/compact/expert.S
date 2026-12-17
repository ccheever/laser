// Darwin arm64, Apple M5 Ultra. uint64_t expert(uint64_t *data, uint32_t n)
// x2 is the input cursor, x3 the next output address. x0 stays at the base.
// 32-word blocks combine two 16-bit masks. CMTST sees all 64 bits per word.
// Narrow the booleans and interleave each half with the other. The repeated
// weights give each half its own byte of the horizontal sum. No carry crosses.
.arch_extension cssc
.text
.p2align 5
.globl _expert
_expert:
    mov x2,x0
    mov x3,x0
    cmp w1,#16
    b.lo Lsmall
    mov w10,#0xffff
    adrp x4,Lweights@PAGE
    ldr q16,[x4,Lweights@PAGEOFF]
    cmp w1,#32
    b.lo Lloop
.p2align 5
Lwide:
    ldp q0,q1,[x2]
    ldp q2,q3,[x2,#32]
    ldp q4,q5,[x2,#64]
    ldp q6,q7,[x2,#96]
    cmtst v17.2d,v0.2d,v0.2d
    cmtst v18.2d,v1.2d,v1.2d
    cmtst v19.2d,v2.2d,v2.2d
    cmtst v20.2d,v3.2d,v3.2d
    cmtst v21.2d,v4.2d,v4.2d
    cmtst v22.2d,v5.2d,v5.2d
    cmtst v23.2d,v6.2d,v6.2d
    uzp1 v17.4s,v17.4s,v18.4s
    uzp1 v19.4s,v19.4s,v20.4s
    cmtst v18.2d,v7.2d,v7.2d
    uzp1 v21.4s,v21.4s,v22.4s
    uzp1 v23.4s,v23.4s,v18.4s
    uzp1 v17.8h,v17.8h,v19.8h
    uzp1 v21.8h,v21.8h,v23.8h
    xtn v17.8b,v17.8h
    xtn v18.8b,v21.8h
    zip1 v17.16b,v17.16b,v18.16b
    and v17.16b,v17.16b,v16.16b
    addv h17,v17.8h
    umov w6,v17.h[0]
    ldp q24,q25,[x2,#128]
    ldp q26,q27,[x2,#160]
    ldp q28,q29,[x2,#192]
    ldp q30,q31,[x2,#224]
    cmtst v17.2d,v24.2d,v24.2d
    cmtst v18.2d,v25.2d,v25.2d
    cmtst v19.2d,v26.2d,v26.2d
    cmtst v20.2d,v27.2d,v27.2d
    cmtst v21.2d,v28.2d,v28.2d
    cmtst v22.2d,v29.2d,v29.2d
    cmtst v23.2d,v30.2d,v30.2d
    uzp1 v17.4s,v17.4s,v18.4s
    uzp1 v19.4s,v19.4s,v20.4s
    cmtst v18.2d,v31.2d,v31.2d
    uzp1 v21.4s,v21.4s,v22.4s
    uzp1 v23.4s,v23.4s,v18.4s
    uzp1 v17.8h,v17.8h,v19.8h
    uzp1 v21.8h,v21.8h,v23.8h
    xtn v17.8b,v17.8h
    xtn v18.8b,v21.8h
    zip1 v17.16b,v17.16b,v18.16b
    and v17.16b,v17.16b,v16.16b
    addv h17,v17.8h
    umov w8,v17.h[0]
    orr w6,w6,w8,lsl #16
    cmn w6,#1
    b.ne Lwidepack
    // All lanes survive. Store the captured block, even when x2 == x3.
    stp q0,q1,[x3]
    stp q2,q3,[x3,#32]
    stp q4,q5,[x3,#64]
    stp q6,q7,[x3,#96]
    stp q24,q25,[x3,#128]
    stp q26,q27,[x3,#160]
    stp q28,q29,[x3,#192]
    stp q30,q31,[x3,#224]
    add x3,x3,#256
Lwidenext:
    add x2,x2,#256
    sub w1,w1,#32
    cmp w1,#32
    b.hs Lwide
    cmp w1,#16
    b.lo Ltail
// Between 16 and 31 inputs remain, or a final partial block is masked.
Lloop:
    ldp q0,q1,[x2]
    ldp q2,q3,[x2,#32]
    ldp q4,q5,[x2,#64]
    ldp q6,q7,[x2,#96]
    cmtst v17.2d,v0.2d,v0.2d
    cmtst v18.2d,v1.2d,v1.2d
    cmtst v19.2d,v2.2d,v2.2d
    cmtst v20.2d,v3.2d,v3.2d
    cmtst v21.2d,v4.2d,v4.2d
    cmtst v22.2d,v5.2d,v5.2d
    cmtst v23.2d,v6.2d,v6.2d
    uzp1 v17.4s,v17.4s,v18.4s
    uzp1 v19.4s,v19.4s,v20.4s
    cmtst v18.2d,v7.2d,v7.2d
    uzp1 v21.4s,v21.4s,v22.4s
    uzp1 v23.4s,v23.4s,v18.4s
    uzp1 v17.8h,v17.8h,v19.8h
    uzp1 v21.8h,v21.8h,v23.8h
    xtn v17.8b,v17.8h
    xtn v18.8b,v21.8h
    zip1 v17.16b,v17.16b,v18.16b
    and v17.16b,v17.16b,v16.16b
    addv h17,v17.8h
    umov w6,v17.h[0]
    and w6,w6,w10
    add w8,w6,#1
    tst w8,#0xffff
    b.ne Lpack
    // All lanes survive. Store the captured block, even when x2 == x3.
    stp q0,q1,[x3]
    stp q2,q3,[x3,#32]
    stp q4,q5,[x3,#64]
    stp q6,q7,[x3,#96]
    add x3,x3,#128
    add x2,x2,#128
    sub w1,w1,#16
    b Lsmall
Lnext:
    add x2,x2,#128
    sub w1,w1,#16
Ltail:
    cbz w1,Ldone
    // Re-read only an in-bounds suffix and discard previously handled lanes.
    mov w11,#16
    sub w12,w11,w1
    mov w1,w11
    sub x2,x2,x12,lsl #3
    lsl w10,w10,w12
    b Lloop
Lsmall:
    cbz w1,Ldone
Lone:
    ldr x6,[x2],#8
    cbz x6,Lskip
    str x6,[x3],#8
Lskip:
    subs w1,w1,#1
    b.ne Lone
Ldone:
    sub x0,x3,x0
    lsr x0,x0,#3
    ret
// Visit one set bit at a time in source order. All earlier stores were at
// or below their source index, so the selected input is still intact.
Lpack:
    cbz w6,Lnext
Lbit:
    ctz w7,w6
    sub w8,w6,#1
    ldr x9,[x2,x7,lsl #3]
    ands w6,w6,w8
    str x9,[x3],#8
    b.ne Lbit
    b Lnext
Lwidepack:
    cbz w6,Lwidenext
Lwidebit:
    ctz w7,w6
    sub w8,w6,#1
    ldr x9,[x2,x7,lsl #3]
    ands w6,w6,w8
    str x9,[x3],#8
    b.ne Lwidebit
    b Lwidenext
.const
.p2align 4
Lweights:
    .byte 1,1,2,2,4,4,8,8,16,16,32,32,64,64,128,128
