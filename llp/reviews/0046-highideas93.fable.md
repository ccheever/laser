# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highideas93.txt, SHA-256 b2f32628353ef19fa7bce7bf62e4f5dd0e41b17424f191c056c6f462731d5acf

## Corrections

- **Benchmark reading.** The corrected run puts direct K 3.4–5.8% behind matched Rust and 14–19% behind specialized Rust, worse than the superseded 1.7–4.0%. The 18–21% win over "original Rust" is a policy win over a rebuild, diluted by construction and disposal. Shipping time is unmeasured. State whether the Rust baselines use unchecked indexing; if so, guarantees aren't matched.
- **Wide vs compact.** `thin` skips kills for `reg>=64`; wide honors 256 registers, and `valid` never constrains `reg`. They are comparable only on a `reg<64` corpus.
- **Wrapping.** `passes+%1` and `k+%2` aren't wrapping intent; both are bounded and dodge a proof.
- **Adoption gaps.** `^ALL`, `for i` and `status:5` are not language gaps.
- **Lowering.** Contracted `while` conditions go wholly to Beam, which may hoist reads: an untested trap-order risk. Membership duplicate detection is textual (`0x42` vs `66`).

## Proposals (not ratified)

**1. Fixed destructuring (everyday).** `let [a,b,start,end]=graph[i..<i+4]` and `after[i..<i+4]=[m0,m1,m2,m3]`.
- Lowering: today's indexed reads and writes in index order, so traps are identical.
- Reject: non-literal width, arity mismatch, write through a non-`edit` slice.
- Withdraw if lowered Beam differs from the handwritten form.

**2. Unit-indexed slices (general).** `index Word(u32)`; `index Row(u32)=Word>>2`; `defs: Slice[u64] by Row`. Nominal, with no inference.
- Lowering: erased to `u32`. Only `w.row()` (`>>2`) and `r.word()` (checked `<<2`) convert.
- Reject: `incoming[a]` in `thin`, `defs.len!=graph.len`, `Word+Row`.
- Withdraw if the wide and compact entries can't both type-check without casts.

**3. `certify no_bounds_trap`.** This is where K can beat Rust: safe Rust keeps the check on `incoming[h>>2]`, while K can remove it by proof without `unsafe`.
- Lowering: none. It checks on lowered Beam that `validated` facts and invariants discharge every index check, and names survivors.
- Reject: `thin` without `validated`; `valid` without `h>=n`.
- Withdraw if the row-offset chain needs induction beyond loop invariants, or if check-free K shows no integrated gain.

**4. Encoded sums.** `sum Outcome as u64: Exhausted=0, Invalid=ALL, Passes(n) where 0<n<ALL`.
- Lowering: the same ABI word. Constructing `Passes` requires the range fact, which forces plain `passes+1`.
- Reject: overlapping encodings, non-exhaustive match, `Passes(passes+%1)`.
- Withdraw if existing sums with explicit layout already express it.
