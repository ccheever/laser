// @ref LLP 0049.006#proposal — independent copy for timing only.
// The driver compares every linked leaf word to the K query.
// Darwin Arm64 public entry (data, n, cut), caller supplies a valid
// exclusive slice. TAIL changes the private convention as well.
#ifdef FLAT
#define TAIL
#define ENTRY _flat_count
#define LEAF _flat_body
#define LIMIT _flat_end
#elif defined(TAIL)
#define ENTRY _tail_count
#define LEAF _tail_body
#define LIMIT _tail_end
#endif
#ifdef TAIL
#define TMP x3
#define LEFT x8
#define OUT x0
#else
#define LEFT x0
#define OUT x4
#ifdef SHARED
#define ENTRY _one_count
#define LEAF _one_body
#define LIMIT _one_end
#define TMP x3
#else
#define ENTRY _two_counts
#define LEAF _two_body
#define LIMIT _two_end
#define TMP x7
#endif
#endif
.text
.p2align 6
#ifdef FLAT
// Same leaf alignment as TAIL. Enter seven words earlier.
.space 36
#endif
.globl ENTRY
ENTRY:
  mov w1, w1
  cmp x2, x1
  b.hi Lbad
  sub w3, w1, w2
  add x1, x0, x2, lsl #3
#ifdef SHARED
  umin w2, w2, w3
#endif
#ifdef TAIL
  mov x8, x0
#ifndef FLAT
  b LEAF
#endif
#else
  stp x29, x30, [sp, #-16]!
  mov x29, sp
  bl LEAF
  mov x0, x4
  ldp x29, x30, [sp], #16
  ret
#endif
#ifndef FLAT
Lbad:
  mov w0, #2
  ret
.p2align 6
#endif
.globl LEAF, LIMIT
LEAF:
  mov x9, #3
  mov x12, #7
  lsr w2, w2, #0
#ifndef SHARED
  lsr w3, w3, #0
#endif
  cbz x2, Ldone
Lloop:
#ifndef SHARED
  cbz x3, Ldone
#endif
  ldr x5, [LEFT]
  ldr x6, [x1]
  cbz x6, Lfail
  eor x9, x9, x5
  add TMP, x12, x6
  add x12, TMP, x9
  str x12, [LEFT], #8
  str x9, [x1], #8
#ifndef SHARED
  subs x3, x3, #1
#endif
  subs x2, x2, #1
  b.ne Lloop
Ldone:
  mov OUT, #1
  ret
Lfail:
  mov OUT, #0
  ret
LIMIT:
#ifdef FLAT
Lbad:
  mov w0, #2
  ret
#endif
