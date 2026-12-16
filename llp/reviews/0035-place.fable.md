# LLP 0035 reserving fragment IDs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the ID reservation and publication experiment, research and RFC excerpts, source, tests and paired results. Dispositions are in LLP 0035.
**Input:** Laser-Place.dah8JK/panel/place.txt, SHA-256 b1d1eae7b7f9daaf977cb9a39c5f1d953bc4bf3c26a091022a83aa225d0b14c9

**Verdict: no variant warrants further confirmation; Rust stays in place.**

[observed] `block` fails outright against prior K: insert +10.5% [+6.6, +13.9], lined +8.7%, burst +4.1%. `hint` and `local` tie prior K on all four gating rows; every interval spans zero, inside the identical-binary band (about ±3–5%). Against its Rust twin, `hint` loses clearly: insert +7.5% [+5.1, +11.4], burst +16.2%.

[observed] Tested correctness is solid: sequence parity, cuts, sentinel, identical bytes. [inferred] Ownership is weaker: K knows "authorized", not "issued", so it protects little more than `local` yet costs eight bytes, a refill branch and dependence on one host inline hint.

## Concerns

1. **ID issuance is an exhausted lever.** [observed] `local` removes native issuance entirely and gets insert −1.5% [−5.3, +1.6]. [inferred] No reservation scheme beats that ceiling. Recommendation: stop range work; reopen only if a rerun with at least 101 rounds puts `local` vs old insert wholly below zero.

2. **The microbenchmarks neither transfer nor isolate issuance.** [observed] Issue dropped 12.9 µs per 16,384 IDs; insert dropped 3.3 µs, unresolved. `shipping`, `local` and `localR` all use a plain counter yet read 16.19, 9.88 and 9.68. [inferred] Setup and teardown contaminate both rows, so "−33% vs original" is no issuance win. Recommendation: report slopes across 16,384 and 65,536 iterations; prediction: `shipping` and `localR` slopes agree within 10%.

3. **Wins over original are protocol effects, not K.** [observed] On burst, matched Rust beats shipping by 26.8%, more than K does. Only same-protocol twins isolate the language; there K never leads. The "vs matched" columns actually use `blockR`/`hintR`.

## Next step

[observed] Held minus issue is about 33 µs for `hint` versus 18 µs for `hintR` (unpaired); burst and mixed trail Rust by 16–17%. [inferred] The gap sits in hold and release boundary calls. Profile linked burst and mixed code, then add one `local`-style arm with host-owned space holds. Prediction: `hint` vs `hintR` insert spans zero; if it stays above +5%, the cost is publication instead.
