// @ref LLP 0002.003#34-producers — [inferred] independent assembler cross-check.
.text
.p2align 2
.globl _laser_ident_step2
_laser_ident_step2:
  ldr q8, Llow
  ldr q9, Lhigh
  movi v10.16b, #15
  movi v11.16b, #0
  movi v12.16b, #15
  movi v13.16b, #3
  movi v14.16b, #96
  movi v15.16b, #16
.macro classify input, output
  and v3.16b, \input\().16b, v10.16b
  ushr v4.16b, \input\().16b, #4
  tbl v3.16b, {v8.16b}, v3.16b
  tbl v4.16b, {v9.16b}, v4.16b
  and \output\().16b, v3.16b, v4.16b
.endm
.macro advance
  not v2.16b, v2.16b
  shrn v24.8b, v2.8h, #4
  fmov x5, d24
  rbit x5, x5
  clz x5, x5
  lsr x5, x5, #2
  add x1, x1, x5
.endm
.macro spaceblock
  add x6, x0, x1
  ldr q0, [x6]
  classify v0, v2
  and v2.16b, v2.16b, v14.16b
  cmeq v2.16b, v2.16b, v11.16b
  not v2.16b, v2.16b
  advance
.endm
.macro identblock
  add x6, x0, x1
  ldr q0, [x6]
  add x6, x6, #16
  ldr q1, [x6]
  ext v7.16b, v0.16b, v1.16b, #1
  classify v0, v5
  classify v7, v6
  and v6.16b, v6.16b, v13.16b
  cmeq v6.16b, v6.16b, v11.16b
  not v6.16b, v6.16b
  and v2.16b, v5.16b, v12.16b
  cmeq v2.16b, v2.16b, v11.16b
  not v2.16b, v2.16b
  and v3.16b, v5.16b, v15.16b
  cmeq v3.16b, v3.16b, v11.16b
  not v3.16b, v3.16b
  and v3.16b, v3.16b, v6.16b
  orr v2.16b, v2.16b, v3.16b
  advance
.endm
  mov x5, #32
LspaceHead:
  cmp x5, #32
  b.ne Lstarts
  spaceblock
  cmp x5, #16
  b.ne LspaceBack
  spaceblock
  add x5, x5, #16
LspaceBack:
  b LspaceHead
Lstarts:
  add x6, x0, x1
  ldr q0, [x6]
  classify v0, v2
  movi v6.16b, #11
  and v2.16b, v2.16b, v6.16b
  umov w8, v2.b[0]
  mov x9, #0
  mov x10, #1
  cmp x8, #0
  csel x9, x9, x10, eq
  cmp x9, #0
  b.eq Lreturn
  mov x7, x1
  mov x5, #32
LidentHead:
  cmp x5, #32
  b.ne Lemit
  identblock
  cmp x5, #16
  b.ne LidentBack
  identblock
  add x5, x5, #16
LidentBack:
  b LidentHead
Lemit:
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
Lreturn:
  ret
Llow:
  .byte 38,7,7,7,7,7,7,7,7,71,3,1,1,17,1,9
Lhigh:
  .byte 64,0,48,4,1,10,1,2,0,0,0,0,0,0,0,0
