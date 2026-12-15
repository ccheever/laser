# LLP 0038, Paired cut checks and LLP 0038.008 — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the guarded experiment, its first timing run and Draft LLP 0038.008 before the direct comparison revision. See LLP 0038 for the retest and dispositions.
**Input:** Laser-CutPairs.Es3NC7/panel/cutpairs.txt, SHA-256 257856a55e8a018b698649b13926fcf365a9c76fbf05b609a009c70a555a2fbb

## Exact3 paired cuts: keep as experiment, revise

**Correctness.** `sameCuts` covers arbitrary keys but relates two models, not the K source. The test oracle is `binary_search_by_key` on duplicate and unsorted rows, which std leaves unspecified, and the single-endpoint and cluster-table paths still use it. After a std change, one byte's answer could depend on the other endpoint. Use a "last equal row" oracle and route single lookups through the same search.

**Ownership.** `.expect` puts a panic on a certified no-trap path; fall through instead. `assert!(pair.valid)` means the invalid exits and fallback never run. `as u32` lets 2^32+4 alias key 4: inherited, now enshrined by the test.

**Timing.** The write-up omits `cuts_rtl` at +167% against previous K and +67% against the separate control with zero K calls, and `cuts_ascii` at +31% against matched. That ~1.3 ns/segment scales to roughly 39 of the 106 µs captures gap; explain it first. Matched roughly equals shipping on captured cuts: pairing itself buys little, and K's gain is saved crossings. Every integrated comparison with previous K is open. Bands of 13–32% cannot resolve parity; loop replays to ≥1 ms per sample.

**Beating Rust.** Cross once per run: pass the cut list, return packed bits, validate views once, with endpoint and AllUnsafe decisions in K. Prove `left+width ≤ len` and delete the per-iteration guards, `valid` and the fuel loop. That is a check-free search Rust only gets with `unsafe`.

## LLP 0038.008: revise

- **Cost.** The backend should already fold a zero-extended value compared above `u32::MAX`, so the guards are probably free. Confirm in disassembly and present this as ergonomics; it will not move parity.
- **Shape.** No syntax is the right call, but a constant bound for one spelling is a cliff. Prefer treating zero-extension as `dst = src` in `linearizeForAssign` under the same `exprValueFitsTy` precondition; it subsumes the bound and extends to inline casts. If it stays narrow, add a diagnostic naming the accepted spelling.
- **Soundness.** The precondition is right. Add tests: source reassigned after the cast, fit established only by a branch guard, identical producer and checker hypothesis lists across all 959 sites, and a rule-set version in the witness so cross-version witnesses reject. Record the `#print axioms` output.
- **Alternative.** An inclusive comparison in the search avoids `+1` with no verifier work.
