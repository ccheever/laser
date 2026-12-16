# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hwblind73.txt, SHA-256 1f0decc8e7452f141e6199b1e6a7fbff8ae56ee71f83b1356e32ad5f904ce39b

## Part 1: Review (packet only)

The packet has no Rust reference, K source or timings, and the parser is truncated (the `Op` enum and helpers are missing). So this challenges what the comparison must show, not numbers I have seen.

**Challenges to the Rust comparison**

- **Provenance:** the hashed binary resolves through `laser-k-beam.rK6JVp/..` into the sibling `laser-k-port-idioms` tree. Confirm that this is the frozen compiler that produced the measured code.
- **Contract parity:**
  - `initial` returns `u64::MAX` for both length mismatch and nonzero `incoming|after`, which collides with a legitimate all-ones OR of `uses`. A Rust reference using `zip` (which truncates), indexing (which panics) or `Option` computes a different function.
  - `swaps` validates everything before mutating and rejects odd lengths. Rust `a.swap(i,j)` panics midway, at one-pass cost.
- **Codegen asymmetry:** `initial` is scalar, one word per iteration with three loads and two branches. LLVM may unroll or vectorise the reference, or be blocked by the early exit, so the result measures lowering rather than K. Report per-size results (call overhead dominates small n) and pin opt-level, target-cpu, panic strategy, `black_box` and noinline.

**Faster K route, same guarantees**

- **`initial`:** defer the validity test to the end. The validity test is pure and the fault result is a constant, so the early exit is unobservable.
  1. Keep the length checks first.
  2. Run a 4-word body with `ldp q,q,[x],#32` on each stream, which the encoder already accepts.
  3. `orr` into two vector accumulators (one for `uses`, one for `incoming|after`), with one `subs`/`b.ne` per block.
  4. Run the existing scalar loop for `len & 3`.
  5. `umov` both lanes, fold, and do one `cbnz`.

  Reads stay in bounds, cursors stop one past the end, and the return value is identical for every input. The cost is that invalid inputs no longer exit early; test per block if they are common.
- **`swaps`:** validate with `ldp w6,w7,[x4],#8`, two compares per iteration. This halves loop overhead and keeps all-or-nothing behaviour. Zero-extend `w3` once after the `cbz`.

## Part 2: Holdout — LEB128 varint batch decode

```
machine arm64 varints:
  bind x0 = base(src)
  bind w1 = len(src)
  bind x2 = base(out)
  bind w3 = len(out)
  returns x4
  start:
    lsr w1, w1, #0
    lsr w3, w3, #0
    mov x4, #0
    mov x5, #127
    mov x10, #63
    mov x11, #2
    cbz x1, done
  next:
    cbz x3, invalid
    mov x6, #0
    mov x7, #0
  more:
    ldrb w8, [x0], #1
    sub x1, x1, #1
    and x9, x8, x5
    lsl x9, x9, x7
    orr x6, x6, x9
    tbz w8, #7, emit
    cbz x1, invalid
    add x7, x7, #7
    cmp w7, w10
    b.lo more
    ldrb w8, [x0], #1
    sub x1, x1, #1
    cmp w8, w11
    b.hs invalid
    lsl x9, x8, x7
    orr x6, x6, x9
  emit:
    str x6, [x2], #8
    add x4, x4, #1
    sub x3, x3, #1
    cbnz x1, next
  done:
    ret
  invalid:
    mov x4, #0
    sub x4, x4, #1
    ret
```

**K signature** (the K surface syntax was not in the packet, so adjust the spelling of the edit marker if needed):

`fn varints(src: Slice[u8], out: edit Slice[u64]) -> u64`

**Specification**

- **Function:** decode `src` as consecutive unsigned LEB128 integers, little-endian 7-bit groups with bit 7 as the continuation flag. Store each value in `out` in order.
- **Success:** return the number of values decoded when `src` is consumed exactly. Empty `src` returns 0.
- **Failure:** return `u64::MAX` (never a valid count) when:
  - a byte with the continuation flag set is the last byte of `src` (truncated);
  - a value reaches a tenth byte that is not `0x00` or `0x01` (overflows 64 bits, or runs past ten bytes);
  - bytes remain but `out` is full.
- **State on failure:** `out[0..k)` holds the `k` values completed before the fault, and nothing else is written.
- **Overlong encodings:** accepted, so `80 00` decodes to 0.
- **Shifts:** amounts are only 0, 7, …, 63 and never reach 64.

**Tests worth having**

- `FF×9 01` decodes to `u64::MAX` with return 1; `FF×9 02` is invalid.
- `80×9 00` decodes to 0; `80×10 00` is invalid.
- A lone `80` is invalid.
- `out` exactly full at the end of `src` succeeds; one extra byte fails.
- A naive Rust `<<` panics at shift 63 or above, and wrapping shifts silently accept an eleventh byte.
