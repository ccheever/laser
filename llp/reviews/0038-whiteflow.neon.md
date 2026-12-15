# LLP 0038, Whitespace and text cells — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Whitespace.7y5Hni/panel/whiteflow.txt, SHA-256 b4280cea9a459cdc5698f9e4953b2b058f41c811b7103872bf1917cc8d09a9b4

**Recommendation: Revise** (keep experimental; do not adopt).

### Correctness, Semantics, and Lifecycle
- **Row representation & failures:** Because the fast path guards `items.text().len() <= u32::MAX`, `raw.len()` and all `WhiteJob` cursors fit in `u32` without overflow. `atoms` stays aligned because `AtomicInline` uses `\u{fffc}`, which is never `blank` or collapsible. `mode == 0` accurately defers invalid-style panics to the original lookup point, and `collapsed_cell` strictly validates returned tags (`<= AtomicPlace`) and scalars (`0x00ff_ffff` rejects stray bits 21–23).
- **CRLF & transparent boundaries:** Run-start `\r\n` consumes `\n` without a style check, while mid-run `\r` checks subsequent styles—matching `whitespace.rs`. `white_transparent`, `first.lo < first.hi` (collapsed-box adjacency), and `job.last_space` faithfully reproduce Exact3’s adjacency quirks.
- **Poll accounting:** The `room`/`prepaid`/`due_chunk` handoff preserves `wide_collapse` poll counts and remainder state exactly.
- **Adversarial cases:** `white_next` performs an **uncharged** linear scan over transparent rows; pathological runs of bidi controls or places beside newlines or `PreLine` spaces cause $O(N^2)$ work within a single poll, breaking bounded-work guarantees.
- **Cancellation & ownership:** K borrows remain synchronous inside `apply`, preventing cross-`.await` aliasing and leaks. However, dropping a suspended job frees `raw`, `edges`, and `flow` synchronously rather than retiring `Parts` to `FragmentArena`.

### Challenging the Comparison, Performance, Costs, and Verification
The provisional survey shows K’s 12–29% `section`/`paid` gains over `ship`/`prior` come from **shrinking `RawCell` (40B→32B) and amortizing scheduler checks**, not from K itself. Against apples-to-apples safe Rust (`aligned`/`fused`), K is mostly tied or slower (e.g., `+7.8%` vs `fused` on `brackets section`, `+7.1%` vs `aligned` on `overflow section`), while regressing `short` (+25–35%) and `brackets full` (+18.6%) vs `ship`. Compile and authoring costs are unmeasured. Verification certifies `no_alloc`/`no_trap` (829 sites, 559 checks elided/retained) but lacks a contents theorem; unit tests share the refactored `Flow::push_cell` with `wide_collapse` and omit adversarial transparent runs and wide-fallback dispatch.

### Wide Fallback & Future Bloat
Inlining `wide_collapse(...).await` inflates the future from **792B to 1,456B**, adding up to 656B to `scheduled` peak heap. Isolate it behind a `#[cold] #[inline(never)]` helper returning `Pin<Box<dyn Future<Output = Flow> + '_>>` (`Box::pin`) so common jobs pay only a fat pointer.

### Friction and How to Beat Rust Safely
Splitting whitespace across Rust and K duplicates `blank`/transparency rules, requires manual bit-packing (`white_words.rs.in` plus `const` assertions), and adds brittle verifier-pleasing bounds checks (`unit>=256`, `n>=WS_BATCH`). To beat `fused` Rust without weakening guarantees:
1. Shrink `WhiteRow` to **16–20B** (`u32` `lo`/`hi`/`style`, packing `mode` into unused `word` bits 21–23) to cut memory bandwidth.
2. Eliminate the 1,024B decision buffer and `collapsed_cell` re-validation by writing validated cells directly or fusing passes.
3. Add SWAR/SIMD scanning in `white_clean` and cache `white_next` so lookahead is $O(N)$.

**Retests needed:** Isolate `wide_collapse`, add adversarial transparent-run tests, measure whole-build costs, and run the two-link 18-pair protocol against a compact `fused` Rust baseline.
