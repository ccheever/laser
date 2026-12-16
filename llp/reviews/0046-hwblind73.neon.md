# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hwblind73.txt, SHA-256 1f0decc8e7452f141e6199b1e6a7fbff8ae56ee71f83b1356e32ad5f904ce39b

**Algorithm: Batch Unsigned LEB128 (`u64` Varint) Decoder**

**Exact K signature:**
`fn leb128_decode(src: Slice[u8], edit dst: Slice[u64]) -> u64`

**Plain English specification:**
Decodes a contiguous stream of unsigned 64-bit LEB128 varints from `src` into `dst`. Each varint consumes 1 to 10 bytes from `src`: for the first 9 bytes (shifts `0, 7, ..., 56`), the low 7 bits are shifted left and ORed into the accumulator, continuing while bit 7 is `1`. On a 10th byte (shift `63`), only values `0` or `1` are valid (bit 7 must be `0` and bits `1..6` must be `0`, so the decoded value fits in `u64`; padded encodings up to 10 bytes are accepted). Each completed `u64` is written sequentially to `dst`. If `src` is completely consumed on a varint boundary without overflowing `dst`, returns the number of decoded `u64` values written to `dst` (returning `0` when `src` is empty). Returns `u64::MAX` (`0xffffffffffffffff`) if `dst` runs out of capacity while bytes remain in `src`, if `src` ends mid-varint (truncated), or if a 10th byte is `>= 2` (overflow or >10 bytes). On error, `dst` may contain already-decoded prefix values.

```lsrm
machine arm64 leb128_decode:
  bind x0 = base(src)
  bind w1 = len(src)
  bind x2 = base(dst)
  bind w3 = len(dst)
  returns x4
  start:
    lsr w1, w1, #0
    lsr w3, w3, #0
    mov x4, #0
    mov x5, #127
    mov x6, #63
    mov x7, #2
  next_val:
    cbz x1, done
    cbz x3, invalid
    mov x9, #0
    mov x10, #0
  byte_loop:
    ldrb w8, [x0], #1
    sub x1, x1, #1
    cmp w10, w6
    b.eq last_byte
    and x11, x8, x5
    lsl x11, x11, x10
    orr x9, x9, x11
    tbz w8, #7, emit
    cbz x1, invalid
    add x10, x10, #7
    b byte_loop
  last_byte:
    cmp w8, w7
    b.hs invalid
    lsl x11, x8, x10
    orr x9, x9, x11
  emit:
    str x9, [x2], #8
    sub x3, x3, #1
    add x4, x4, #1
    b next_val
  done:
    ret
  invalid:
    mov x4, #1
    sub x4, x4, #2
    ret
```
