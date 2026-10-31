// [inferred] Unverified copy-and-scan leaf, matching the fixed lane interface.
// x0=src, x1=pos just after opening quote/escape, x2=limit, x3=dst.
// Returns position of first quote, backslash or control, or limit if none.
// The stopping vector can write <=16 bytes beyond the returned prefix;
// the caller supplies 64 bytes of slack. Reads extend <=15 bytes past limit.
// @ref LLP 0002.003.002#3-decisions — J3's vector string leaf.
.text
.p2align 4
.globl _json_string_scan
_json_string_scan:
  movi v1.16b, #34
  movi v2.16b, #92
  movi v3.16b, #32
  cmp x1, x2
  b.hs Llimit
Lscan:
  add x4, x0, x1
  ldr q0, [x4]
  str q0, [x3]
  cmeq v4.16b, v0.16b, v1.16b
  cmeq v5.16b, v0.16b, v2.16b
  cmhi v6.16b, v3.16b, v0.16b
  orr v4.16b, v4.16b, v5.16b
  orr v4.16b, v4.16b, v6.16b
  shrn v4.8b, v4.8h, #4
  umov x4, v4.d[0]
  cbnz x4, Lfound
  add x1, x1, #16
  add x3, x3, #16
  cmp x1, x2
  b.lo Lscan
Llimit:
  mov x0, x2
  ret
Lfound:
  rbit x4, x4
  clz x4, x4
  add x1, x1, x4, lsr #2
  cmp x1, x2
  csel x0, x1, x2, lo
  ret
