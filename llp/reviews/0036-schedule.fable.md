# LLP 0036 and 0036.006, scheduled graphemes — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.006.
**Input:** Laser-Steps.5iDB7M/panel/schedule.txt, SHA-256 b6079b5e49c0cf564208b4406bcaac3ca41301cca07f3301702cfbdb72527e66

**Verdict:** "Resuming a paragraph" stands as a baseline only; 0036.006's rule shouldn't be adopted as written. Shipping Rust stays.

**Blockers in 0036**

1. **A hint became a panic.** Shipping grows when `scalars` undercounts. The adapter caps the loan at `capacity + 1`, so K refuses and `assert!(batch.ok)` fires inside a poll. Every test passes exact counts; the four call sites are unaudited.
2. **The tuned control isn't equivalent.** It pays `charge!` per scalar across an await while K batches up to 255, and K still loses by 39%, so the real gap is larger. On ASCII it keeps shipping's range fill while K decodes every byte: 19.5× measures a missing path.
3. **Omitted:** scheduled labels are +32% [+2.8, +94.0] against shipping.
4. **Wrong unit.** All eight `job` intervals span zero; segmentation is about 5% of mixed preparation.
5. `GraphemeState` equality now includes the `boundary` output bit, a public behavior change.
6. The full Unicode break tests remain unrun; the U+094D linker deviation is carried over.

**Simpler moves**

- Host pushes the terminal offset. That deletes the lookahead byte, the `4*quota+1` contract and the silent false endpoint a wrong window produces.
- Keep shipping's ASCII chunk loop in the host.
- One failure channel, not `Result` plus `Batch.ok`.

**0036.006**

"Three or four sites, at most one non-loop" describes exactly `decode` and `advance`; a fifth caller recreates the cliff. Budget total expanded IR instead (both helpers cost 64 text bytes) and add an assertable selection, e.g. `--expect-inline decode,advance`, so CI catches silent drops. A third refit would be the case for the deferred `@inline`. Inherit 0036.002's numeric and stack gates; this RFC has none.

**Winning without giving up guarantees**

- A checked UTF-8 view built by the binding from `&str`: validity proven by the caller's type. The stated trigger is met, since three entries decode.
- Prove table facts at build time (every page < 112) to discharge the second lookup check.
- Hoist `offsets.len >= quota + 1` and `base + len` overflow to entry so per-boundary checks discharge.
