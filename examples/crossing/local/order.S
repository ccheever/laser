// @ref LLP 0049.006#load-order — match the timing harness slots for
// tail and flat. These two entries have identical addresses modulo
// 64, identical public instructions and the same private convention.
#ifdef RIGHT_FIRST
#define ENTRY _flat_count
#define LEAF _flat_body
#define LIMIT _flat_end
#else
#define ENTRY _tail_count
#define LEAF _tail_body
#define LIMIT _tail_end
#endif
.text
.p2align 6
.space 40
.globl ENTRY, LEAF, LIMIT
ENTRY:
  mov w1, w1
  cmp x2, x1
  b.hi Lbad
  sub w3, w1, w2
  add x1, x0, x2, lsl #3
  umin w2, w2, w3
LEAF:
  mov x9, #3
  mov x12, #7
  lsr w2, w2, #0
  cbz x2, Ldone
Lloop:
#ifndef RIGHT_FIRST
  ldr x5, [x0]
#endif
  ldr x6, [x1]
  cbz x6, Lfail
#ifdef RIGHT_FIRST
  ldr x5, [x0]
#endif
  eor x9, x9, x5
  add x3, x12, x6
  add x12, x3, x9
  str x12, [x0], #8
  str x9, [x1], #8
  subs x2, x2, #1
  b.ne Lloop
Ldone:
  mov x0, #1
  ret
Lfail:
  mov x0, #0
  ret
LIMIT:
Lbad:
  mov w0, #2
  ret
