# LLP 0035 owner profile training — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the owner profile plan, control definitions, measured distributions and source excerpts before timing. Dispositions are in LLP 0035.
**Input:** Laser-Owner-Profile.mjhxM9/panel/rates.txt, SHA-256 c6ff5fde6facbe0201ecf09e564794cc72f5f6ffb5562f820cd272b75fafbf1f

**Verdict:** probably a distraction. Run a ceiling check before the screen.

**Evidence**
- **Noise:** repeat−kkf is −0.41 [−4.01, 2.12], reading the columns as estimate, low, high. Prior intervals are all about ±3%, so a 1% gate is unresolvable at that power, as with the eager design.
- **Gap:** kkf−base is 5.15 [1.74, 7.83], but rrr−base is already 2.74 [−0.09, 5.63]. Roughly half the deficit appears in a Rust graph too.
- **Eager shift:** kearly−kkf (−1.89) and rearly−rrr (−1.87) match, so it was not K-specific.
- **Layout mix:** 92–97% survive, runs reach 256, and retirements carry lines only. Children, exclusions, tokens and leaf retirements are zero; burst has zero owner operations.

**Inference**
- Branches this regular are already predicted by the M5. PGO's remaining lever is block placement and inlining inside one small function. It cannot cross the Rust/C boundary, where the K-specific remainder plausibly sits.
- Both training streams miss the measured mix (child paths; leaf retirements). A null would confound "feedback fails" with "wrong profile". Match the mix class and report profile branch weights beside this table.
- Burst is a free negative control: any shift there is link-layout perturbation.

**Risks**
- **Stale profiles:** regenerated C changes CFG hashes, and Clang drops those functions' counts with only a warning. Make profile-mismatch warnings errors; "nonempty" is insufficient.
- **Rust comparison:** Clang 22 and rustc likely carry different LLVMs, and rustc PGO can reach monomorphizations outside the object. Keep within-implementation effects only, as planned.
- **Multiplicity:** simultaneous intervals across this many arms widen further.

**Ergonomics:** every stateful owner would need a valid-sequence trainer, a pinned profile artifact and staleness checks.

**Decisive test:** take measure (a) ns/op for ordinary K × operations per layout (6,837; 49,178) ÷ layout time, cross-checked by in-situ sampling. If the owner's share is under about 5%, no profile reaches 1%: stop. Otherwise diff ordinary and profiled disassembly of `complete`; an unchanged hot path leaves nothing to time.

**Simpler:** have K mark fatal-5 and growth paths cold from facts it already has. That is deterministic and needs no corpus. Larger wins are likelier from host-side directory work, or from cross-language LTO of the same checked C if LLVM versions match (both inference).
