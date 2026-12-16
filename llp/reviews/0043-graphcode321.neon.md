# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode321.txt, SHA-256 53af0993d6e9fbda58a107c9c94220c66338081942ce330fd91a5dd70e93a89d

**Release-blocker review (LLP 0043.029 diff): no concrete release blockers found.**

- **Order & replay identity:** `proof_order::positions` uses iterative Kosaraju with non-K identity, validates dense `FnId`s and local callees, and preserves intra-SCC order. `build_cmd`, `checked_module`, and `laser-sunfish` all route fresh counted replies through `apply_lean_mask_counted`, verifying every wire-order row (including zero-site rows) before mutating flags while keeping CLI `lean_functions` rows in module order.
- **Guards & traces:** `witness.rs` and `domain_ops.rs` pack `VarMap` using the same proof-order schedule and `earlier && result_hint.is_some()` predicate, aligning trace and witness variables without leaking future hints. Retained runtime entry checks stay enforced (confirmed by the wasm32 guard test), self-recursion still emits `(call ...)` for `Checker.lean`'s `allAcyclic`, and mutual later-member edges stay opaque with havocs.
- **Diagnostics:** All-negative K replies without producer notes report `Indeterminate` even with no dependencies; producer evidence (`DirectRecursion`, `ConservativeOp`, and opaque counted-loop endpoints) remains specific; mixed replies attribute `FailedDependency` to explicit rejected callees without misdirected loop hints.
- **Performance & Rust baseline:** This diff produces the same object bytes and makes no performance claim. Longer term, K can outperform Rust's runtime bounds and contract checks by pairing Lean-certified site elision with tighter SCC-local specialization and cache-preserving witness reuse, while retaining Rust as the differential oracle.

No ratification.
