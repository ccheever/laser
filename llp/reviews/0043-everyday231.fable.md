# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday231.txt, SHA-256 a81f8a5f78d20e03cedc5ecd0ff28b0d3730eeddb18980273fb3931326e611e6

**Advisory only; nothing here ratifies the Draft.** Checker points are inferred from the excerpt shown.

## Rust comparisons
- The 8.4%/17.1% gaps compare checked K with shipping Rust (overflow checks off) and a mixed solver under shared load. Use overflow-checked, layout-matched Rust for attribution and shipping Rust only for the production switch. Predeclare primaries and pin one LLVM.
- The 1,000,100 matches use zero-extended u64 inputs, so `__multi3`'s cross-term line never ran with nonzero high halves. Low words are uncounted. Rust u128 shares LLVM, so add a schoolbook oracle.
- 446 emitted checks and 1671 sites are not executed counts. Profile first.

## Compiler fixes, ranked by Exact3 benefit
1. **Clang 22 link.** Ship the helper as an archive member: pulled only on an undefined reference, user shims win, no retry. Assert no self-call in the object, since `noinline` is only a heuristic.
2. **Replay.** Each new rule needs a Lean lemma.
   - `linearizeExact` has no cast case; add lossless-widening linearization.
   - `strideHyps` returns `[]` for `.rem`; add `0 ≤ dst ≤ d−1` for unsigned source and positive literal divisor.
   - If a failed cutpoint revokes the whole mask, havoc loop-written variables instead, and record `prefix.len==17` at binding.
3. **Signed owner slice.** u64 and i64 slices share layout, so lift the lowering restriction and pass pointer plus length with no copy.

## Bounded language trials
4. **0043.014 private records.** `q.buf.len` is a type constant, so making it conflict with a live loan buys no guarantee.
5. **One nested nominal import.** DashPiece is padding-free, so add a padded control.
6. **Arena[i64] loan.** Run only with a second caller; meanwhile diagnose budgets below one element.
7. **Field reordering.** Deferred.

## Faster with guarantees intact
- Eliminate checks by dominance; `offer`'s guard already proves its index.
- Version loops: one precheck, with the checked loop as fallback, keeps first-trap order.
- Cache base and length during a loan, since growth is already rejected.
- Share cold trap blocks.

## Avoid
- Link retry.
- Axioms from observed ranges.
- Further type-specific syntactic rules.
- Copy-in/copy-out signed slices.
- Extract-edit-reassign element writes.
- Typed reinterpretation of byte arenas.
- Structural import identity.
- `restrict` inferred from spelling.
- A wrapping-product language construct.

## Stop or withdraw
- **Checker:** withdraw if any near miss certifies (narrowing cast, u64+u64, length 3, variable divisor), a lemma needs an assumption, or corpus verify time rises over 5%. Stop at add 1/1, read 3/3, and the local prefix matching the parameter version.
- **Link:** withdraw on added bytes or imports in a non-using module, an overridden shim, or one mismatched word.
- **Signed slice:** withdraw if it needs a copy or new ABI.
- **Storage:** withdraw if Pilot writeback disagrees on any arm, or the record-versus-split-locals time ratio has an upper bound above one after profiling.
- **Import:** withdraw if no join is deleted in dash, or the same-shape negative passes.
- **Arena and reordering:** withdraw without a second independent client.
