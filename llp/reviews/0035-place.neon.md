# LLP 0035 reserving fragment IDs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the ID reservation and publication experiment, research and RFC excerpts, source, tests and paired results. Dispositions are in LLP 0035.
**Input:** Laser-Place.dah8JK/panel/place.txt, SHA-256 b1d1eae7b7f9daaf977cb9a39c5f1d953bc4bf3c26a091022a83aa225d0b14c9

**Verdict:** Reject all variants; none warrants further confirmation.
[observed] `block` regresses `old` on `insert` (+10.52%), `lined` (+8.75%), and `burst` (+4.15%). `hint` and `local` yield noisy ties vs `old` on `insert` (−1.31% [−4.02, +1.56]), `lined` (−1.75%), `burst` (−0.75%), and `layouts` (+0.20%), while trailing `hintR` (+7.51% `insert`, +16.20% `burst`) and `shipping` (+4.07% `layouts`). Promoting `hint` violates the no-noisy-tie rule.

**Correctness, ownership, ergonomics:**
[observed] K's `fragment_reserve` is clean (`no_gc`, `certify no_alloc`) and passes 282 release and 83 fault tests, including sentinel saturation and `Transfer` unwind poisoning. However, K cannot verify host exclusivity: `Book`'s raw `(next, limit)` integers rely on Rust privacy and convention.
[inferred] Splitting ID state across K and Rust weakens ownership ergonomics for zero practical gain.

**Challenging the comparison:**
[observed] One `#[inline(always)]` on Rust `create_fragment` separates `block` from `hint` yet shifts `insert` by ~10%. Meanwhile, `matched` vs `shipping` already differs by +6.14% (`insert`) and −26.82% (`burst`), and `repeat` vs `block` spans −2.5% to +1.9% on `layouts`.
[inferred] Comparing K against ticketless `shipping` conflates ticket cost with K overhead; layout noise masks small gains, and the ~14us `issue` win shrinks to ~3us in `insert`.

**Material concerns & falsifiable recommendations:**
1. **Wrong bottleneck:** [observed] With zero K ID calls (`local` vs `localR`), `issue` nears parity (+2.36%), but `held` is +65.75% (41.5us vs 25.1us), implicating `retain_space_inner`. *Rec:* Drop ID reservation; profile per-insert/release native calls and target only costs explaining >50% of the `insert`/`burst` gap vs `matched`.
2. **Fragile FFI boundary:** [inferred] Out-of-line wrappers erase batching wins. *Rec:* Test cross-language LTO/inlining for `no_alloc` K methods; falsify if `held` stays above 30us without manual inline hints.
3. **Confounded baselines:** *Rec:* Gate K ABI/compiler work against `matched` and require predicted layout wins above `repeat` noise (>2.5%).

**Highest-value next step:** Eliminate per-operation FFI overhead on `retain_space_inner` and release drain via cross-language LTO/inlining or by moving the hot insert/drain loop into K.
