# LLP 0035 graph cost attribution — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the matched graph measurements, Rust controls, source excerpts and proposed work counters before the queue timing results. Dispositions are in LLP 0035.002.
**Input:** Laser-Graph-Costs.9iQdAF/panel/factor.txt, SHA-256 07ef977fe478736f90d6b7cac11efde1c66717dcd257021d16fb633288e92abb

**Challenge to Rust comparisons**
`kkf/ship` (+1.64% [-0.22, +3.57]) hides the real deficit. `base` (shipping Rust with K’s hash/ThinLTO) beats `ship` by 3.46% [-5.50, -1.37], leaving `kkf` +5.56% [+3.73, +6.93] slower than matched optimized Rust. That splits into port design (`rrr/base` +3.16% [+0.87, +5.26]) and K’s owner (`owners/average` +1.82%; `kkf/rrr` +2.26%). Comparing K to `rrr` targets a regressed design while confounding FFI/inlining (`separate Rust` was +3.73% over direct Rust). Zero-crossing intervals do not mean parity; `retained` already regresses (+3.95% [+0.64, +7.53]).

**How K can beat optimized Rust with checks preserved**
Once `rrr/base` overhead is removed, combine Lean proofs with boundary ownership: statically discharge the remaining 156 runtime checks on the hot `complete`/`plan_tickets` path (preserving check semantics without Rust’s dynamic bounds/slot checks), and return the next queue head from `complete` to eliminate most of the 6.6k–51.3k intervening `advance` calls per layout without crossing callbacks.

**Correctness issue**
`complete` marks return code `5` fatal mid-publication, requiring the host transfer guard to abandon the store. Unlike `publish()`, `finish_fragment()` calls `self.0.complete` twice without `self.transfer()`. If `5` unwinds, `ensure_live()` passes over a half-mutated queue and stale host counts. Also verify `try_retire` retires `self.2` alongside `dir.retire_consecutive`.

**Recommended next test and stop condition**
Gate the queue-placement diagnostic strictly; even a win cannot fix `rrr/base`. Run the untimed `base`-vs-`rrr` profile (fragment creation, ticket/queue ops, directory lookups), then time the narrowest representation fix in `rrr` and `kkf` against `base` and `ship`. **Stop condition:** if `rrr/base` upper bounds stay above +1.0% on any primary layout, halt incremental tuning and redesign the state/queue model.

**Uncertainty**
Queue-placement timings are unknown; shared-host noise is wide (`repeat/kkf` spans [-3.00%, +2.08%] on `retained`); single cached builds conflate alignment luck with real gains; and the separate-Rust control used an older hash.
