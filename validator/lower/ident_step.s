// @ref LLP 0002.003#34-producers — [inferred] readable twin of the literal Lean image.
.text
.p2align 2
.globl _ident_step_image
_ident_step_image:
constants:
    movi v8.16b, #32
    movi v9.16b, #9
    movi v10.16b, #95
    movi v11.16b, #96
    movi v12.16b, #123
    movi v13.16b, #47
    movi v14.16b, #58
    movi v15.16b, #45
spaceInit:
    movz x5, #16
spaceHead:
    cmp x5, #16
    b.ne starts
spaceBody:
    add x6, x0, x1
    ldr q0, [x6]
    cmeq v2.16b, v0.16b, v8.16b
    cmeq v3.16b, v0.16b, v9.16b
    orr v2.16b, v2.16b, v3.16b
    not v2.16b, v2.16b
    shrn v24.8b, v2.8h, #4
    fmov x5, d24
    rbit x5, x5
    clz x5, x5
    lsr x5, x5, #2
    add x1, x1, x5
spaceBack:
    b spaceHead
starts:
    add x6, x0, x1
    ldrb w8, [x6]
    movz x9, #0
    cmp x8, #95
    b.ne startAlpha
    movz x9, #1
    b startsEnd
startAlpha:
    movz x24, #32
    orr x8, x8, x24
    sub x8, x8, #97
    cmp x8, #25
    b.hi startsEnd
    movz x9, #1
startsEnd:
    cmp x9, #0
    b.eq return
    mov x7, x1
    movz x5, #16
identHead:
    cmp x5, #16
    b.ne emit
identBody:
    add x6, x0, x1
    ldr q0, [x6]
    add x6, x6, #1
    ldr q1, [x6]
    orr v5.16b, v0.16b, v8.16b
    cmhi v2.16b, v5.16b, v11.16b
    cmhi v3.16b, v12.16b, v5.16b
    and v2.16b, v2.16b, v3.16b
    orr v5.16b, v1.16b, v8.16b
    cmhi v6.16b, v5.16b, v11.16b
    cmhi v3.16b, v12.16b, v5.16b
    and v6.16b, v6.16b, v3.16b
    cmhi v3.16b, v0.16b, v13.16b
    cmhi v4.16b, v14.16b, v0.16b
    and v3.16b, v3.16b, v4.16b
    orr v2.16b, v2.16b, v3.16b
    cmeq v3.16b, v0.16b, v10.16b
    orr v2.16b, v2.16b, v3.16b
    cmeq v3.16b, v0.16b, v15.16b
    and v3.16b, v3.16b, v6.16b
    orr v2.16b, v2.16b, v3.16b
    not v2.16b, v2.16b
    shrn v24.8b, v2.8h, #4
    fmov x5, d24
    rbit x5, x5
    clz x5, x5
    lsr x5, x5, #2
    add x1, x1, x5
identBack:
    b identHead
emit:
    lsl x11, x1, #32
    orr x11, x11, x7
    str x11, [x2]
    sub x10, x7, x4
    add x10, x10, #1
    lsl x12, x10, #40
    orr x12, x12, x3
    movz x10, #1, lsl #32
    orr x12, x12, x10
    add x6, x2, #8
    str x12, [x6]
return:
    ret
