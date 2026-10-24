// @ref LLP 0002.003#34-producers — [inferred] lookup4 port in structured Arm64 words; proof follows separately.
// Derived from simdutf 9.3.2 (MIT OR Apache-2.0), utf8_lookup4_algorithm.h.
// Copyright 2021 The simdutf authors. License: ../vendor/simdutf/LICENSE-MIT.
// See ALGORITHM.md for the byte model and NOTES.md for measurements/model coverage.
// x0 = src, x1 = n; w0 = boolean. No stores, stack, calls, or callee-save clobbers.
.text
.p2align 4
.globl _utf8_validate
_utf8_validate:
  ldr q16, Lbyte1high
  ldr q17, Lbyte1low
  ldr q18, Lbyte2high
  ldr q19, Lnibble
  ldr q20, Le0
  ldr q21, Lf0
  ldr q22, L80
  ldr q23, Lmax
  movi v24.16b, #0
  movi v25.16b, #0
  movi v26.16b, #0

.macro check input, previous
  ext v4.16b, \previous\().16b, \input\().16b, #15
  ext v5.16b, \previous\().16b, \input\().16b, #14
  ext v6.16b, \previous\().16b, \input\().16b, #13
  ushr v7.16b, v4.16b, #4
  and v4.16b, v4.16b, v19.16b
  tbl v7.16b, {v16.16b}, v7.16b
  tbl v4.16b, {v17.16b}, v4.16b
  ushr v27.16b, \input\().16b, #4
  tbl v27.16b, {v18.16b}, v27.16b
  and v4.16b, v4.16b, v7.16b
  and v4.16b, v4.16b, v27.16b
  cmhs v5.16b, v5.16b, v20.16b
  cmhs v6.16b, v6.16b, v21.16b
  eor v5.16b, v5.16b, v6.16b
  and v5.16b, v5.16b, v22.16b
  eor v4.16b, v4.16b, v5.16b
  orr v25.16b, v25.16b, v4.16b
.endm

  and x3, x1, #0xffffffffffffffc0
  add x3, x0, x3
  and x1, x1, #63
  cmp x0, x3
  b.eq Ltail
// The ASCII arm has its own latch to avoid an extra branch on every ASCII block.
Lloop:
  ldr q0, [x0]
  ldr q1, [x0, #16]
  ldr q2, [x0, #32]
  ldr q3, [x0, #48]
  orr v4.16b, v0.16b, v1.16b
  orr v5.16b, v2.16b, v3.16b
  orr v4.16b, v4.16b, v5.16b
  umaxv b4, v4.16b
  fmov w2, s4
  tbnz w2, #7, Lnonascii
  orr v25.16b, v25.16b, v26.16b
  add x0, x0, #64
  cmp x0, x3
  b.lo Lloop
  b Ltail
Lnonascii:
  check v0, v24
  check v1, v0
  check v2, v1
  check v3, v2
  cmhi v26.16b, v3.16b, v23.16b
  orr v24.16b, v3.16b, v3.16b
Ladvance:
  add x0, x0, #64
  cmp x0, x3
  b.lo Lloop
Ltail:
  ldr q0, [x0]
  ldr q1, [x0, #16]
  ldr q2, [x0, #32]
  ldr q3, [x0, #48]
  ldr q28, Lindex0
  ldr q29, Lindex1
  ldr q30, Lindex2
  ldr q31, Lindex3
  dup v4.16b, w1
  cmhi v28.16b, v4.16b, v28.16b
  cmhi v29.16b, v4.16b, v29.16b
  cmhi v30.16b, v4.16b, v30.16b
  cmhi v31.16b, v4.16b, v31.16b
  and v0.16b, v0.16b, v28.16b
  and v1.16b, v1.16b, v29.16b
  and v2.16b, v2.16b, v30.16b
  and v3.16b, v3.16b, v31.16b
  check v0, v24
  check v1, v0
  check v2, v1
  check v3, v2
  cmhi v26.16b, v3.16b, v23.16b
  orr v25.16b, v25.16b, v26.16b
  umaxv b4, v25.16b
  fmov w2, s4
  cmp w2, #0
  cset w0, eq
  ret

.p2align 4
Lbyte1high:
  .byte 2,2,2,2,2,2,2,2,128,128,128,128,33,1,21,73
Lbyte1low:
  .byte 231,163,131,131,139,203,203,203,203,203,203,203,203,219,203,203
Lbyte2high:
  .byte 1,1,1,1,1,1,1,1,230,174,186,186,1,1,1,1
Lnibble:
  .fill 16,1,15
Le0:
  .fill 16,1,224
Lf0:
  .fill 16,1,240
L80:
  .fill 16,1,128
Lmax:
  .byte 255,255,255,255,255,255,255,255,255,255,255,255,255,239,223,191
Lindex0:
  .byte 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
Lindex1:
  .byte 16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
Lindex2:
  .byte 32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47
Lindex3:
  .byte 48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63
