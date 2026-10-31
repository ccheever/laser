// [inferred] Unverified prototype. x0=src, x1=n, x2=index, x3=unused scratch.
// n <= 64 MiB; src has n+64 readable bytes; index has n+1 u32 slots.
// @ref LLP 0002.003.002#3-decisions — J3: measure provable-form words before proof.
// Escape arithmetic follows simdjson 5.0.4 (Apache-2.0 OR MIT),
// src/generic/stage1/json_escape_scanner.h; UTF-8 lookup follows the proved
// showcase/utf8/arm-d/validate.s (simdutf authors, MIT OR Apache-2.0).
// Copyright 2018-2025 The simdjson authors; Copyright 2021 The simdutf authors.
// Permission notices: LICENSE-MIT.simdjson and LICENSE-MIT.simdutf beside this file.
// No SP, calls, x18/x19-x29, or v8-v15. Only index stores; scratch unused.
.text
.p2align 4

// [inferred] ADDP is outside the pinned model. Compress four boolean vectors
// through supported shifts, narrowing and disjoint ORs. Each byte becomes
// one bit, in increasing address order. v4-v7 and v27 are scratch.
.macro bitmask out
  shrn v4.8b, v4.8h, #7
  shrn v5.8b, v5.8h, #7
  shrn v6.8b, v6.8h, #7
  shrn v7.8b, v7.8h, #7
  and v4.16b, v4.16b, v29.16b
  and v5.16b, v5.16b, v29.16b
  and v6.16b, v6.16b, v29.16b
  and v7.16b, v7.16b, v29.16b
  ext v5.16b, v4.16b, v5.16b, #8
  orr v4.16b, v4.16b, v5.16b
  ext v7.16b, v6.16b, v7.16b, #8
  orr v6.16b, v6.16b, v7.16b
  shl v5.8h, v4.8h, #6
  orr v4.16b, v4.16b, v5.16b
  shrn v4.8b, v4.8h, #6
  shl v7.8h, v6.8h, #6
  orr v6.16b, v6.16b, v7.16b
  shrn v6.8b, v6.8h, #6
  ext v6.16b, v4.16b, v6.16b, #8
  orr v4.16b, v4.16b, v6.16b
  shl v5.8h, v4.8h, #4
  orr v4.16b, v4.16b, v5.16b
  shrn v4.8b, v4.8h, #4
  umov \out, v4.d[0]
.endm

.macro utfcheck input, previous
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

.macro classify input, out
  and \out\().16b, \input\().16b, v19.16b
  tbl \out\().16b, {v31.16b}, \out\().16b
  orr v27.16b, \input\().16b, v28.16b
  cmeq \out\().16b, \out\().16b, v27.16b
  cmhi v27.16b, v28.16b, \input\().16b
  bic \out\().16b, \out\().16b, v27.16b
.endm

.macro whitespace input, out
  and \out\().16b, \input\().16b, v19.16b
  tbl \out\().16b, {v30.16b}, \out\().16b
  cmeq \out\().16b, \out\().16b, \input\().16b
.endm

.macro stage1 name, folded
.globl \name
\name:
  mov x5, x2
  mov x4, #0
  mov x6, #0
  mov x7, #0
  mov x8, #0
  movi v29.16b, #3
  ldr q19, Lnibble
  ldr q30, Lwhitespace
  ldr q31, Loperators
.if \folded
  ldr q16, Lbyte1high
  ldr q17, Lbyte1low
  ldr q18, Lbyte2high
  ldr q20, Le0
  ldr q21, Lf0
  ldr q22, L80
  ldr q23, Lmax
  movi v24.16b, #0
  movi v25.16b, #0
  movi v26.16b, #0
.endif
  cbz x1, Lreject\@
Lloop\@:
  add x15, x0, x4
  ldr q0, [x15]
  ldr q1, [x15, #16]
  ldr q2, [x15, #32]
  ldr q3, [x15, #48]
  sub x3, x1, x4
  mov x9, #-1
  cmp x3, #64
  b.hs Lblock\@
// [inferred] Spaces replace arbitrary padding for both the JSON and UTF-8
// scans. The index mask still discards every position >=n.
  mov x15, #64
  sub x15, x15, x3
  lsr x9, x9, x15
  ldr q4, Lindex0
  ldr q5, Lindex1
  ldr q6, Lindex2
  ldr q7, Lindex3
  dup v27.16b, w3
  cmhi v4.16b, v27.16b, v4.16b
  cmhi v5.16b, v27.16b, v5.16b
  cmhi v6.16b, v27.16b, v6.16b
  cmhi v7.16b, v27.16b, v7.16b
  movi v28.16b, #32
  bic v27.16b, v28.16b, v4.16b
  and v0.16b, v0.16b, v4.16b
  orr v0.16b, v0.16b, v27.16b
  bic v27.16b, v28.16b, v5.16b
  and v1.16b, v1.16b, v5.16b
  orr v1.16b, v1.16b, v27.16b
  bic v27.16b, v28.16b, v6.16b
  and v2.16b, v2.16b, v6.16b
  orr v2.16b, v2.16b, v27.16b
  bic v27.16b, v28.16b, v7.16b
  and v3.16b, v3.16b, v7.16b
  orr v3.16b, v3.16b, v27.16b
Lblock\@:
.if \folded
  orr v4.16b, v0.16b, v1.16b
  orr v5.16b, v2.16b, v3.16b
  orr v4.16b, v4.16b, v5.16b
  umaxv b4, v4.16b
  fmov w15, s4
  tbnz w15, #7, Lunicode\@
  orr v25.16b, v25.16b, v26.16b
  b Ljson\@
Lunicode\@:
  utfcheck v0, v24
  utfcheck v1, v0
  utfcheck v2, v1
  utfcheck v3, v2
  cmhi v26.16b, v3.16b, v23.16b
  orr v24.16b, v3.16b, v3.16b
Ljson\@:
.endif
  movi v28.16b, #34
  cmeq v4.16b, v0.16b, v28.16b
  cmeq v5.16b, v1.16b, v28.16b
  cmeq v6.16b, v2.16b, v28.16b
  cmeq v7.16b, v3.16b, v28.16b
  orr v27.16b, v4.16b, v5.16b
  orr v28.16b, v6.16b, v7.16b
  orr v27.16b, v27.16b, v28.16b
  umaxv b27, v27.16b
  fmov w10, s27
  cbz w10, Lbackslashes\@
  bitmask x10
Lbackslashes\@:
  movi v28.16b, #92
  cmeq v4.16b, v0.16b, v28.16b
  cmeq v5.16b, v1.16b, v28.16b
  cmeq v6.16b, v2.16b, v28.16b
  cmeq v7.16b, v3.16b, v28.16b
  orr v27.16b, v4.16b, v5.16b
  orr v28.16b, v6.16b, v7.16b
  orr v27.16b, v27.16b, v28.16b
  umaxv b27, v27.16b
  fmov w11, s27
  cbz w11, Lnoescape\@
  bitmask x11
// [inferred] Simdjson's subtract-and-XOR escape carry, including malformed
// backslashes outside strings. The no-backslash path consumes the old carry.
  cbz x11, Lnoescape\@
  bic x15, x11, x7
  lsl x16, x15, #1
  orr x16, x16, #0xaaaaaaaaaaaaaaaa
  sub x16, x16, x15
  eor x16, x16, #0xaaaaaaaaaaaaaaaa
  orr x15, x11, x7
  eor x15, x15, x16
  and x7, x16, x11
  lsr x7, x7, #63
  bic x10, x10, x15
  b Lquotes\@
Lnoescape\@:
  bic x10, x10, x7
  mov x7, #0
Lquotes\@:
  cbnz x10, Lprefix\@
  cbnz x6, Linsideonly\@
  b Lclassify\@
Lprefix\@:
// [inferred] Six supported XOR shifts substitute for carryless multiply.
  eor x15, x10, x10, lsl #1
  eor x15, x15, x15, lsl #2
  eor x15, x15, x15, lsl #4
  eor x15, x15, x15, lsl #8
  eor x15, x15, x15, lsl #16
  eor x15, x15, x15, lsl #32
  eor x6, x6, x15
Lclassify\@:
  movi v28.16b, #32
  classify v0, v4
  classify v1, v5
  classify v2, v6
  classify v3, v7
  bitmask x12
  whitespace v0, v4
  whitespace v1, v5
  whitespace v2, v6
  whitespace v3, v7
  bitmask x13
  cbz x6, Lscalar\@
  movi v28.16b, #32
  cmhi v4.16b, v28.16b, v0.16b
  cmhi v5.16b, v28.16b, v1.16b
  cmhi v6.16b, v28.16b, v2.16b
  cmhi v7.16b, v28.16b, v3.16b
  orr v27.16b, v4.16b, v5.16b
  orr v28.16b, v6.16b, v7.16b
  orr v27.16b, v27.16b, v28.16b
  umaxv b27, v27.16b
  fmov w14, s27
  cbz w14, Lcontrols\@
  bitmask x14
Lcontrols\@:
  and x14, x14, x6
  cbnz x14, Lreject\@
Lscalar\@:
  orr x13, x13, x12
  mvn x13, x13
  bic x15, x13, x10
  orr x16, x8, x15, lsl #1
  lsr x8, x15, #63
  bic x13, x13, x16
  orr x12, x12, x13
  eor x15, x6, x10
  bic x12, x12, x15
  and x12, x12, x9
  asr x6, x6, #63
  cbz x12, Lnext\@
  rbit x12, x12
  mov x14, #0x7fffffffffffffff
Lextract\@:
  clz x13, x12
  lsr x15, x14, x13
  and x12, x12, x15
  add w13, w13, w4
  str w13, [x2]
  cbz x12, Lemit1\@
  clz x13, x12
  lsr x15, x14, x13
  and x12, x12, x15
  add w13, w13, w4
  str w13, [x2, #4]
  cbz x12, Lemit2\@
  clz x13, x12
  lsr x15, x14, x13
  and x12, x12, x15
  add w13, w13, w4
  str w13, [x2, #8]
  cbz x12, Lemit3\@
  clz x13, x12
  lsr x15, x14, x13
  and x12, x12, x15
  add w13, w13, w4
  str w13, [x2, #12]
  add x2, x2, #16
  cbnz x12, Lextract\@
  b Lnext\@
Lemit3\@:
  add x2, x2, #12
  b Lnext\@
Lemit2\@:
  add x2, x2, #8
  b Lnext\@
Lemit1\@:
  add x2, x2, #4
  b Lnext\@
Linsideonly\@:
// [inferred] No unescaped quote in a block wholly inside a string: only
// raw controls and UTF-8 can fail. No index or scalar-predecessor is visible.
  movi v28.16b, #32
  cmhi v4.16b, v28.16b, v0.16b
  cmhi v5.16b, v28.16b, v1.16b
  cmhi v6.16b, v28.16b, v2.16b
  cmhi v7.16b, v28.16b, v3.16b
  orr v4.16b, v4.16b, v5.16b
  orr v6.16b, v6.16b, v7.16b
  orr v4.16b, v4.16b, v6.16b
  umaxv b4, v4.16b
  fmov w14, s4
  cbnz w14, Lreject\@
Lnext\@:
  add x4, x4, #64
  cmp x4, x1
  b.lo Lloop\@
  cbnz x6, Lreject\@
.if \folded
  orr v25.16b, v25.16b, v26.16b
  umaxv b4, v25.16b
  fmov w15, s4
  cbnz w15, Lreject\@
.endif
  cmp x2, x5
  b.eq Lreject\@
  str w1, [x2]
  sub x0, x2, x5
  lsr x0, x0, #2
  ret
Lreject\@:
  mov x0, #-1
  ret
.endm

stage1 _json_stage1, 1
.p2align 4
// [inferred] Only for the separate UTF-8-pass ablation; not a tier-(ii) arm alone.
stage1 _json_stage1_index, 0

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
Lwhitespace:
  .byte 32,255,255,255,255,255,255,255,255,9,10,255,255,13,255,255
Loperators:
  .byte 0,0,0,0,0,0,0,0,0,0,58,123,44,125,0,0
Lindex0:
  .byte 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15
Lindex1:
  .byte 16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
Lindex2:
  .byte 32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47
Lindex3:
  .byte 48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63
