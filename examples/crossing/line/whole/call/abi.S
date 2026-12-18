// @ref LLP 0049.019.007#revised-experiment
// Independent assembler control. Only compare native results after the
// complete linked interval agrees with the K caller and both K leaves.
.text
.p2align 4
.globl _gold_place
_gold_place:
    stp x29,x30,[sp,#-32]!
    mov x29,sp
    stp w3,w7,[sp,#16]
    bl _gold_fit
#ifdef CLEAR_COUNT
    mov x8,x0
#endif
    ldp w1,w3,[sp,#16]
    ldp x29,x30,[sp],#32
    mov x0,x2
#ifdef RELOAD_COUNT
    ldr w2,[x6,#4]
#else
    lsr x2,x8,#32
#endif
    add x4,x6,#8
    b _gold_hit

// Preserve the caller's nonvolatile bank and check it after return.
// W arguments have nonzero high halves. Distinguish FP from LR.
.p2align 4
.globl _dirty
_dirty:
    stp x29,x30,[sp,#-160]!
    mov x29,sp
    stp x19,x20,[sp,#16]
    stp x21,x22,[sp,#32]
    stp x23,x24,[sp,#48]
    stp x25,x26,[sp,#64]
    stp x27,x28,[sp,#80]
    stp d8,d9,[sp,#96]
    stp d10,d11,[sp,#112]
    stp d12,d13,[sp,#128]
    stp d14,d15,[sp,#144]
    movk x1,#0xdead,lsl #48
    movk x3,#0xfe01,lsl #32
    movk x4,#0x5454,lsl #48
    movk x5,#0xbeef,lsl #32
    movk x7,#0xfeed,lsl #48
    mov x8,#-1
    mov x10,#0x5151
    movi v0.16b,#89
    movi v31.16b,#11
    bl _gold_place
    cmp sp,x29
    b.ne Lwrong
    ldp x9,x10,[sp,#16]
    cmp x9,x19
    ccmp x10,x20,#0,eq
    ldp x9,x10,[sp,#32]
    ccmp x9,x21,#0,eq
    ccmp x10,x22,#0,eq
    ldp x9,x10,[sp,#48]
    ccmp x9,x23,#0,eq
    ccmp x10,x24,#0,eq
    ldp x9,x10,[sp,#64]
    ccmp x9,x25,#0,eq
    ccmp x10,x26,#0,eq
    ldp x9,x10,[sp,#80]
    ccmp x9,x27,#0,eq
    ccmp x10,x28,#0,eq
    b.ne Lwrong
    ldp q0,q1,[sp,#96]
    ldp q2,q3,[sp,#128]
    zip1 v4.2d,v8.2d,v9.2d
    zip1 v5.2d,v10.2d,v11.2d
    zip1 v6.2d,v12.2d,v13.2d
    zip1 v7.2d,v14.2d,v15.2d
    eor v0.16b,v0.16b,v4.16b
    eor v1.16b,v1.16b,v5.16b
    eor v2.16b,v2.16b,v6.16b
    eor v3.16b,v3.16b,v7.16b
    orr v0.16b,v0.16b,v1.16b
    orr v2.16b,v2.16b,v3.16b
    orr v0.16b,v0.16b,v2.16b
    umaxv b0,v0.16b
    fmov w9,s0
    cbnz w9,Lwrong
    ldp x29,x30,[sp],#160
    ret
Lwrong:
    brk #1
