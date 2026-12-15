# LLP 0038 and 0038.000, Exact3 line breaking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Phases.2JR5EO/panel/window.txt, SHA-256 958b9eb292bc66ade12b07f4740b9d835c24b009f33998e518ad3d6c316f4015

**No ratification.** Both drafts remain preliminary; adoption is blocked until every primary section and integrated workload demonstrates parity against shipping and optimized Rust.

1. **Performance regressions come from eager adapter work, and the Rust baseline is incomplete.**
   In `summary.txt`, `scan` regresses on `mixed` (+25.7% rules, +24.5% CSS), `marks` (+14.8% rules, +12.3% CSS), `label` CSS (+3.6%), and `mixed job` vs. `base` (+4.6%). `describe()` eagerly runs four Unicode lookups—calling `is_pi_or_pf` and `initial_quote` twice whenever `initial_quote()` is false—on every non-ASCII token, plus lookahead and boundary re-encoding. Meanwhile, `packed.rs` is absent from `summary.txt`, leaving K vs. bit-packed Rust unmeasured.

2. **Ownership is sound, but async framing and speculative batching regress checkpoint/budget behavior.**
   Synchronous exclusive loans (`edit words`) avoid borrows across `.await`, and `BreakState` preserves checkpoint equality by masking `ALLOW`. However, holding `Decisions` (`[u32; 66]`) across yields in `tailored_from` inflates label peak live memory by 256 bytes, and `refill()` does up to 64 tokens of uncharged speculative work before yielding. `Decisions::at` also trusts an unchecked monotone-cursor and state-consistency invariant (`i >= self.start`).

3. **Verification and LLP 0038.000 have unfinished gaps.**
   `kernel.lsrk.in` proves 30/31 Lean sites (1 runtime check remains) and relies on differential tests rather than a state-machine theorem. In LLP 0038.000, the diff propagates `--force-all-checks` and cache keys cleanly, but omits the stated zero-module directory rejection and leaves WebAssembly forced-check emission untested.

4. **Raw `u32` bit-packing weakens ergonomics and type safety.**
   Without K enums, bitfields, or `Option`, the port overloads bit 10 (`DOTTED` in, `ALLOW` out), shifts class codes by `+1` via `prepare.rs`, and overwrites `words` in place while reading `i+1..i+2`. Protocol correctness moves from types to adapter discipline.

5. **How to make K faster while keeping its guarantees.**
   Retain `certify no_alloc` and synchronous loans, but: (a) gate `describe()` lookups by `t.class` or fuse property bits into a compact table during `push_token()`; (b) store the packed descriptor on `Token` (or a pre-encoded slice) to eliminate re-encoding and remove the 264-byte buffer from `tailored_from`'s async frame; (c) prove the 31st Lean site.

**Revise now:** Benchmark `packed` Rust in paired rounds, fix `describe()` and `Decisions` framing, and land 0038.000's empty-directory error and Wasm test. **Defer:** K syntax/type additions and adoption until full parity is demonstrated.
