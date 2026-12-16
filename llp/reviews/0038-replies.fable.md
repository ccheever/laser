# LLP 0038, Batched font replies — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Replies.kCJj8K/panel/replies.txt, SHA-256 4c0ed6d082483032ac7263a7ec0d06f03b4d759161217fc4daa2deae9358a828

**Recommendation: revise.** I reviewed by reading only and ran nothing. The port holds up on the paths I traced, but it is slower than the Rust controls and the addition does not say so. Retaining shipping Rust is right.

**Correctness**
- **Credit:** each call's first unit is the prepaid `charge!`, so `paid` reproduces the original cost of one per reply plus one per cell. A validation on the last unit re-enters in `ITEM_EMIT` uncharged.
- **Malformed replies:** `project` never indexes past the request, including lookahead. Sentinels reach `ITEM_RANGE`, and the checks run in the original order.
- **Late failure:** the valid prefix reaches only the private `Parts` before the named panic. A mid-batch `ITEM_INVALID` panics before `publish`.
- **Tails, lookahead, borrows:** oversized tails and row lookahead match the original, and `ItemJob` holds only integers. Rows staying unchanged between calls is only a comment contract.
- **Stitching:** only slot 0 of a later request can set bit 8. `font_key` swaps `FontId` equality for bit equality; `publish` catches a false join, but nothing catches a missed one (±0.0 sizes, any field outside the key).
- **Script choices:** `describe_runs` takes the wide path only when `begin==0 and end==codes.len`. Under scheduled credit the first chunk after a validation has `take = credit-1`, so it scans per cell. It also returns to Rust at the 32-cell boundary. This plausibly contributes to overflow paid, +61.5% against prior.
- **Gaps:** I saw no unit test reaching that path. Poll placement is checked against prior only.

**K against Rust**
- **Ownership:** guarantees are equal, since Rust owns everything and K borrows per call. K costs 88 future bytes over aligned, 224 over ship, plus 896 stack bytes zeroed per call that memory.md excludes.
- **Speed:** against aligned, K is slower in 22 of 24 section and paid rows with wholly positive ranges, by 19% to 110%. That includes `early`, the one win over prior. The ship column credits earlier K work.
- **Check elision:** K's only win over optimized Rust is overflow section against fused, at −13%. K is 1–13% faster than forced, so discharged checks buy little; my reading is that the hand-written guards remain.

**How K can win without weakening guarantees**
- Lend the cell, index and boundary tables as slices so K does the lookups under proof. This removes `project` and the 640-byte slab.
- Write run records into a caller slab instead of packed words that Rust re-decodes with asserts.
- Run the wide scan on `codes[begin..end]` in every slot and continue past it in the same call.
- Let loop-range facts discharge the per-cell guards.

**Authoring, verification, compile latency**
- **Syntax:** costs include guards restating loop ranges, `as_u64(0)` literals, positional `a, b, c` payloads and bit layouts kept only in comments. These are not authoring evidence; that needs a timed fresh task in both languages.
- **Verification:** Lean's 737 sites cover memory safety only, with no functional specification of run decisions.
- **Compile latency:** unmeasured. Report clean and one-line-edit rebuilds per arm, split into K, Lean and Rust. Cache proofs per function rather than per assembled module.

**Measurement:** with five pairs the duplicate-K ranges are about ±5–10%, with outliers to +41%. Only the large isolated effects are readable, and prepare and full are noise. The addition should state the aligned result before the final 18-pair run.
