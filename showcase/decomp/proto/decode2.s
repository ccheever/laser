// [inferred] Unverified strict independent LZ4 block decoder. See BOLD.md.
// @ref LLP 0002.003#34-producers — hand-written words, audited before proof funding
// Copy shapes derive from LZ4 1.10.0 LZ4_decompress_generic (BSD-2-Clause).
// Copyright (c) 2011-2020, Yann Collet. License: LICENSE.lz4.
// x0=src, x1=n, x2=dst, x3=cap; w0=count or -1. x4=dst base,
// x5=last match start (base before any match), x16/17=shortcut limits.
// x6=token, x7=run length, x8=offset, x9=match, x10/11=run ends.
.text
.p2align 4
.globl _lz4_block_decode2
_lz4_block_decode2:
  // The ABI contract caps both sizes at 1 GiB, including direct C callers.
  mov x12, #0x40000000
  cmp x1, x12
  b.hi Lfail
  cmp x3, x12
  b.hi Lfail
  cbz x1, Lfail
  cbz x3, Lempty
  mov x4, x2
  mov x5, x2
  sub x16, x1, #17
  cmp x1, #17
  csel x16, x16, xzr, hs
  add x16, x0, x16
  sub x17, x3, #32
  cmp x3, #32
  csel x17, x17, xzr, hs
  add x17, x2, x17
  add x1, x0, x1
  add x3, x2, x3
Ltoken:
  ldrb w6, [x0], #1
  lsr w7, w6, #4
  cmp w7, #15
Ltoken_compared:
  b.eq Llit_long
  cmp x0, x16
  ccmp x2, x17, #2, ls
  b.hs Llit_safe
  // The combined margin admits 14 literals, an offset, and 18 match bytes.
  ldp x12, x13, [x0]
  stp x12, x13, [x2]
  add x0, x0, x7
  add x2, x2, x7
  ldrh w8, [x0], #2
  sub x12, x2, x4
  cmp x8, x12
  ccmp x8, #0, #4, ls
  b.eq Lfail
  sub x9, x2, x8
  and x7, x6, #15
  mov x5, x2
  cmp w7, #15
  b.eq Lmatch_long
  add x7, x7, #4
  cmp w8, #8
  b.lo Lshortcut_small
  // x5 keeps the physical store cursor while x2 becomes the next logical end.
  add x2, x2, x7
  // The shortcut margin leaves the next token inside the input. Decode it
  // before the stores; memory transfers preserve the comparison flags.
  ldrb w6, [x0], #1
  lsr w7, w6, #4
  cmp w7, #15
  // Each load follows the preceding store: offsets 8..17 generate history.
  ldr x12, [x9]
  str x12, [x5]
  ldr x13, [x9, #8]
  str x13, [x5, #8]
  ldrh w12, [x9, #16]
  strh w12, [x5, #16]
  b Ltoken_compared
Lshortcut_small:
  add x10, x2, x7
  b Lmatch_small

Llit_long:
  sub x13, x3, x2
Llit_ext:
  cmp x0, x1
  b.hs Lfail
  ldrb w12, [x0], #1
  sub x14, x13, x7
  cmp x7, x13
  b.hi Lfail
  cmp x12, x14
  b.hi Lfail
  add x7, x7, x12
  cmp w12, #255
  b.eq Llit_ext
Llit_safe:
  sub x12, x1, x0
  cmp x7, x12
  b.hi Lfail
  sub x13, x3, x2
  cmp x7, x13
  b.hi Lfail
  add x11, x0, x7
  add x10, x2, x7
  sub x12, x12, x7
  sub x13, x13, x7
  cmp x12, #31
  ccmp x13, #31, #0, hi
  b.ls Llit_exact
Llit_wild32:
  ldr q0, [x0], #16
  ldr q1, [x0], #16
  str q0, [x2], #16
  str q1, [x2], #16
  cmp x2, x10
  b.lo Llit_wild32
  mov x0, x11
  mov x2, x10
  b Loffset
Llit_exact:
  cmp x7, #16
  b.lo Llit_tail8
Llit_exact16:
  ldr q0, [x0], #16
  str q0, [x2], #16
  sub x7, x7, #16
  cmp x7, #16
  b.hs Llit_exact16
Llit_tail8:
  tbz x7, #3, Llit_tail4
  ldr x12, [x0], #8
  str x12, [x2], #8
Llit_tail4:
  tbz x7, #2, Llit_tail2
  ldr w12, [x0], #4
  str w12, [x2], #4
Llit_tail2:
  tbz x7, #1, Llit_tail1
  ldrh w12, [x0], #2
  strh w12, [x2], #2
Llit_tail1:
  tbz x7, #0, Llit_copied
  ldrb w12, [x0], #1
  strb w12, [x2], #1
Llit_copied:
  // The final >=5 test needs only the nibble: long literals are >=15.
  lsr w7, w6, #4
  cmp x0, x1
  b.eq Lfinal
Loffset:
  sub x12, x1, x0
  cmp x12, #2
  b.lo Lfail
  ldrh w8, [x0], #2
  sub x12, x2, x4
  cmp x8, x12
  ccmp x8, #0, #4, ls
  b.eq Lfail
  sub x9, x2, x8
  mov x5, x2
  and x7, x6, #15
  cmp w7, #15
  b.eq Lmatch_long
  add x7, x7, #4
  b Lmatch_ready
Lmatch_long:
  mov x7, #19
  sub x13, x3, x2
Lmatch_ext:
  cmp x0, x1
  b.hs Lfail
  ldrb w12, [x0], #1
  cmp x7, x13
  b.hi Lfail
  sub x14, x13, x7
  cmp x12, x14
  b.hi Lfail
  add x7, x7, x12
  cmp w12, #255
  b.eq Lmatch_ext
Lmatch_ready:
  sub x12, x3, x2
  cmp x7, x12
  b.hi Lfail
  add x10, x2, x7
  sub x12, x12, x7
  cmp x12, #32
  b.lo Lmatch_exact
  cmp w8, #16
  b.lo Lmatch_small
Lmatch_wild32:
  // Two *sequential* 16-byte transfers also handle offsets 16..31.
  ldr q0, [x9], #16
  str q0, [x2], #16
  ldr q1, [x9], #16
  str q1, [x2], #16
  cmp x2, x10
  b.lo Lmatch_wild32
  b Lmatch_done

Lmatch_small:
  sub x12, x3, x10
  cmp x12, #16
  b.lo Lmatch_exact
  cmp w8, #8
  b.hs Lmatch_wild8
  cmp w8, #1
  b.eq Lrepeat1
  cmp w8, #2
  b.eq Lrepeat2
  cmp w8, #4
  b.eq Lrepeat4
  // Offsets 3/5/6/7: seed four bytes in recurrence order, then four
  // initialized bytes. The adjusted distance is 9/10/12/14 respectively.
  ldrb w12, [x9]
  strb w12, [x2]
  ldrb w12, [x9, #1]
  strb w12, [x2, #1]
  ldrb w12, [x9, #2]
  strb w12, [x2, #2]
  ldrb w12, [x9, #3]
  strb w12, [x2, #3]
  cmp w8, #3
  mov x13, #1
  mov x14, #4
  csel x13, x13, x14, eq
  ldr w12, [x9, x13]
  str w12, [x2, #4]
  mov x13, #8
  sub x13, x13, x8
  mov x14, #2
  csel x13, x14, x13, eq
  add x9, x9, x13
  add x2, x2, #8
Lmatch_wild8:
  ldr x12, [x9], #8
  str x12, [x2], #8
  cmp x2, x10
  b.lo Lmatch_wild8
  b Lmatch_done
Lrepeat1:
  ldrb w12, [x9]
  dup v0.16b, w12
  b Lrepeat16
Lrepeat2:
  ldrh w12, [x9]
  orr x12, x12, x12, lsl #16
  orr x12, x12, x12, lsl #32
  ins v0.d[0], x12
  ins v0.d[1], x12
  b Lrepeat16
Lrepeat4:
  ldr w12, [x9]
  orr x12, x12, x12, lsl #32
  ins v0.d[0], x12
  ins v0.d[1], x12
Lrepeat16:
  str q0, [x2], #16
  cmp x2, x10
  b.lo Lrepeat16
  b Lmatch_done

Lmatch_exact:
  cmp w8, #16
  b.lo Lmatch_exact8_test
  sub x7, x10, x2
  cmp x7, #16
  b.lo Lmatch_exact8_test
Lmatch_exact16:
  ldr q0, [x9], #16
  str q0, [x2], #16
  sub x7, x10, x2
  cmp x7, #16
  b.hs Lmatch_exact16
Lmatch_exact8_test:
  cmp w8, #8
  b.lo Lmatch_bytes
  sub x7, x10, x2
  cmp x7, #8
  b.lo Lmatch_bytes
Lmatch_exact8:
  ldr x12, [x9], #8
  str x12, [x2], #8
  sub x7, x10, x2
  cmp x7, #8
  b.hs Lmatch_exact8
Lmatch_bytes:
  cmp x2, x10
  b.hs Lmatch_done
Lmatch_byte:
  ldrb w12, [x9], #1
  strb w12, [x2], #1
  cmp x2, x10
  b.lo Lmatch_byte
Lmatch_done:
  mov x2, x10
  cmp x0, x1
  b.lo Ltoken
Lfail:
  mov w0, #-1
  ret
Lfinal:
  cmp x5, x4
  b.eq Lsuccess
  cmp x7, #5
  b.lo Lfail
  sub x12, x2, x5
  cmp x12, #12
  b.lo Lfail
Lsuccess:
  sub x0, x2, x4
  ret
Lempty:
  cmp x1, #1
  b.ne Lfail
  ldrb w0, [x0]
  cbnz w0, Lfail
  ret
