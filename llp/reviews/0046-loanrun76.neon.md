# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/loanrun76.txt, SHA-256 4b6ffeacd86964393c7fa7d8483e3b1eda2410bc54544e6c8b3da3ca211fed52

**1. Noncircularity**
The simultaneous induction in `pathFields` is **noncircular**. It recurses structurally on `Justified ix p f`, whose only constructor `push` strictly shrinks the path (`e::p` to `p`). While `Run.flagsZero` assumes `Justified ix p (.tested l)`, `Justified` is purely syntactic and defined prior to `Run`; `flagsZero` never invokes `Run.inv` or `pathFields`.

**2. False or fragile `Run` premises**
- **Stride-2 counters falsify `Run.dec`:** The separate clock checker permits downward counters of stride 1 or 2, yet `Run.dec` requires `left l p = left l (e::p) + 1`, and `paid` validates only one `.pending l r` per decrement. Because C checks `clock * stride == length` and `Run.start` sets `left = total`, a real stride-2 decrement (`SUBS #2`) violates `Run.dec` (and would skip checking every second record). Either restrict `l.clock` to stride 1 or generalize `dec`/`paid`.
- **`Run.stay` conflicts with `Run.start`:** `Run.stay` only guards `e.s.dec ≠ l.clock` and `writes ... l.scan = false`, omitting `e.pc ≠ l.init` and non-`dec` writes to `l.clock`. If `l.init` normalizes/writes `l.clock`, both `stay` (`left l (e::p) = left l p`) and `start` (`left l (e::p) = total l`) fire—unrealizable unless `left l p` already equaled `total l`.
- **Width mismatch in `flagsZero` and `zero`:** `emptyEdge` masks bit 31 (`0x7e000000`), and `.tested` only checks bit 29 (`S`). If 32-bit `CBZ Wt` or `SUBS Wt` runs on a 64-bit `total ≥ 2^32`, `Wt = 0` or `Z = 1` can hold while `left l p ≠ 0`. The clock checker must enforce 64-bit width or `total < 2^32`.

**3. Challenging the Rust comparison**
The 2.2–2.4% gap is an unverified private source-level benchmark outside this proof scope. It omits the trusted adapter’s separate-view setup and C-side arithmetic/root checks, makes no semantic-equivalence claim, and benchmarks an asymmetric target: this proof forces a two-pass scan-then-reload loop with per-bit `TBNZ` branches rather than Rust’s single-pass LLVM codegen.

**4. Faster K route preserving guarantees**
Preserve `inGroup` while cutting cost by:
1. **Single-pass fusion:** discharge `.block` directly from scan-time `.below`/`.zeroBit` facts instead of requiring `.complete` and a second memory pass.
2. **One-branch alignment check:** replace `alignBits` `TBNZ`s with one `TST w, #(2^k - 1)` + `B.NE` proving `2^k ∣ w`.
3. **Stride-2 `LDP` unrolling:** extend `paid`/`Run.dec` to validate two lanes per `SUBS #2`, halving loop-control overhead.
