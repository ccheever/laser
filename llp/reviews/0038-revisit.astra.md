# LLP 0038, Revisiting inline boxes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed direct traversal and preview timings. LLP 0038 records subsequent changes and tests.
**Input:** Laser-Revisit.9Ruh3G/panel/revisit.txt, SHA-256 7b750e5e6edfc1c8f1e38275392bdd9bfa317e2a136916d8733d6433656f240e

**Disposition — retain as an experiment. Do not adopt.** The fast-path invariant looks sound for reachable states. The evidence supports continued investigation, especially on deep layouts. It does not establish parity with optimized Rust.

### Correctness and resumption

- **Test the actual 128-visit boundary.** The differential suite stops at depth 33. Add depths 127, 128, 129, 255 and 257, cutting immediately before and after inactive parents, missing links and eligible outer openings. Compare intermediate state, paid steps and final output against shipping Rust.
- **Strengthen cached-link validation.** Descending paragraph indices establish termination but cannot detect a link to the wrong lower-index ancestor. Exercise that corruption explicitly. Document the construction invariant that establishes exact parent identity and verify it independently in debug builds.
- **Protect attachment against replay.** `mem::take` makes attachment destructive. A second attachment silently substitutes cell zero. Enforce the monotonically advancing attachment cursor, test interrupted attachment and document whether an unwinding job must be discarded in this phase too.

### Ownership and ergonomics

- The short-lived disjoint loans and integer continuation keys are appropriate. Audit the generated wrapper’s pointer validity, alignment, length conversion, output separation and aliasing contracts. Portable certification leaves native equivalence and ownership obligations outstanding.
- Encapsulate the two meanings of `last` and `adjacent` behind phase-specific Rust accessors. Distinguish an inactive start from malformed traversal in the kernel result if other callers emerge. Both currently return zero visits despite different recovery implications.
- K’s bounded loop, record return and explicit mutable slice express this operation adequately. No syntax or language extension is justified.

### Rust comparison and performance

- **Fix the capped isolated control.** `instrument.py` selects the K implementation for `capped`, while `section.rs` replays captured budgets unchanged. Unless the kernel itself enforces eight, this measures the original K calls again. Suppress that comparison or capture and validate equivalent capped traversals.
- Add a fused Rust variant with a 128-visit limit. The existing eight-step version confounds dispatch frequency with algorithm choice. Keep the matched inline and ABI controls.
- Define the adoption bound separately from the directional noise threshold. An unresolved result cannot certify parity. Report both link layouts, paired uncertainty, memory costs and the empty-path regression investigation.

### Best opportunity to beat Rust

Profile call overhead and dependent parent loads separately. Try a compact immutable traversal table containing only parent, paragraph index, opener and culling state. Measure its construction and memory costs. Investigate compiler elimination of redundant bounds checks using equal slice lengths and validated parent indices. Preserve cut validation, fuel accounting and disjointness throughout.
