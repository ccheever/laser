# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowreview92.txt, SHA-256 6ca64244b037b3e5c52294512669b5c0345663637eb0c836b76382f8950cae18

### Research (0046.046) & Rust Comparisons
0046.046 rightly prioritizes second-hop proofs over extra registers and defers ABI status changes. However, comparing K’s specialized Arm64 loop against original or shipping Rust conflates layout specialization with language advantage; optimized safe Rust can also amortize validation behind a `CheckedView`. Isolated kernel timings also omit FFI and eager-widening costs.

**Beating safe Rust with equal guarantees:** Safe Rust cannot elide indirect bounds/alignment checks (`incoming[edge_target]`) inside `handler` without `unsafe`, as its type system cannot carry second-hop invariants. K can beat safe Rust legally by finishing the machine proof linking the validator’s target/alignment invariants to actual loads—erasing the five handler guards, easing `v0` spilling pressure, and reusing one `CheckedView` across consumers.

### 0046.046.000 — Label Obligations
- **Verdict:** Implement with changes (trial only; no ratification).
- **Objections:** `flow.rs` computes `live`/`live_high`, but `u64` masks risk collision/truncation across `X0–X30`, `Q0–Q31`, and flags. `before_store` needs a new forward CFG pass.
- **Changes:** (1) Define disjoint `X`/`Q`/flag bit-sets so `W`/lane reads mark whole registers live. (2) Enumerate all store `Op`s and check back-edges. (3) Report offending use/store lines, not only header lines.
- **Falsifiers:** Any changed word; missing a `W`/lane read for `dead`; accepting `before_store` after a loop-carried store.

### 0046.046.001 — Column Addresses (`rowaddr`)
- **Verdict:** Implement with changes (trial only; no ratification).
- **Objections:** Pure sugar over `add` with pass-ordering risk (`rows.rs` validates `code` post-parse, but `rowaddr` needs `bind`/`rows` before lowering) and risk of implying bounds safety.
- **Changes:** (1) Resolve `bind`/`rows` before lowering `rowaddr` to `Op::Add`, preserving source lines. (2) Reject `d == root`, `d == idx`, `idx == root`. (3) Display both `rowaddr` and concrete `add ... lsl #S` in inspection.
- **Falsifiers:** Any word diff vs. manual `add`; bypassing `rows.rs` checks; accepting mismatched anchor/slice pairs.

### 0046.044.010 + Revision — Shared Writer
- **Verdict:** Implement **Revision scope only** with changes; keep retained-width consumption deferred.
- **Objections:** `columns::Plan` hardcodes one `consumer`/`arguments`; `writer_trial.rs` emits one `LASER_ROW_INNER` macro and fixed bridge names (colliding across methods) and checks reachability by region `name`, not `FnId`.
- **Changes:** (1) Split `Plan` into shared `ValidatorPlan` and per-method `MethodBinding`s, verifying identical validator/walk/lanes. (2) Parameterize C link macros and Rust method/rescan names from resolved K names, deleting `combine()`. (3) Enforce `FnId`-based reachability banning sibling regions and revalidation.
- **Falsifiers:** String-splicing or bypassed per-method identity; accepting mixed plans, transitive sibling calls, or swapped same-typed args; failing an unrelated two-method client.
