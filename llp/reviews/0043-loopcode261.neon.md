# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode261.txt, SHA-256 d14e2a2c8b01c3e90f0d0a1df69b5b1c3cf015a926f61fb2430450674e35fc04

**Findings (by severity):**

1. **High — Retry gating & endpoint gaps (`domain_ops.rs`, `witness.rs`, `witness_ctrl.rs`):**
   `saved` requires `has_local_end` (`!spare.ends.is_empty()`). A `ForCounted` ending at an existing user local (outside `spare.ends`) populates `missing_bounds` without triggering retry. `witness_ctrl.rs` also only checks `PureExpr::Local`, missing `SliceLen`/`ContainerLen` endpoints that `exprValueFitsTy` checks directly in `hyps`, and silently skipping untracked locals.

2. **Medium — Unchecked retry acceptance (`witness.rs`):**
   When `retry.missing_bounds.is_empty()`, the retry replaces pass 1 without verifying that `diag_sites` or `diag_notes` did not regress. Prepending `preferred_bounds` shifts hypothesis indices at every cutpoint, which can disrupt shared-certificate proofs elsewhere. Multi-loop cascades discovering a new missing bound on pass 2 also discard partial progress.

3. **Medium — Eager happy-path cloning (`witness.rs`):**
   `self.clone()`, `hyps.clone()`, and `oct.clone()` execute for every `has_local_end` function even when `missing_bounds` stays empty, adding avoidable allocation overhead on the common path.

4. **Low — Coverage gaps (`replay.rs`):**
   Missing tests for user-local and `SliceLen`/`ContainerLen` endpoints, multi-loop retry cascades, and post-retry site-regression checks; hardcoded VarId/cut substrings (`"(for 33 u32"`, `"4 ((assign 5"`) are brittle.
