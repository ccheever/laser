# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/cutorigin168.txt, SHA-256 9e34278974550a985d8ed3b110cb4305756763f3099b94aa7f9fc2faf507a1b1

**Verdict: No concrete blockers for a bounded development trial.**

**Gate, Origin & Edits:**
`Gate.through` and `Gate.suffix` soundly factor arbitrary `Edit.Runs` across a rank-dropping `gate`, preserving write logs and `Edit.replay`. `Origin.origin` closes the conditional-bypass gap (`cbnz w8`), proving every path reaching `[header, limit)` executes `setupCode` and preserves `v31 = expected` via `Live.through`. Note that `Gate.check` skips decoding at `gate`; it is safe here only because `Origin` applies `setupCode`—document this precondition.

**Label Grouping & Tests:**
`label_data` enforces the 4,096-name, 256-byte, and 64 KiB caps and chunks into 64-entry `private def` groups to avoid Lean recursion limits; `Names.location?` enforces uniqueness and valid label PCs. `visits.rs` covers bypasses, skipped lookups, extra visits, reentry, swapped endpoints, axiom hygiene, and `LASER_LEAN_CHECK`.

**Rust Comparison & Faster K:**
This is a synthetic microbenchmark on a noisy shared host where even the byte-identical assembly control swings from 0.967 to 1.034; it is not a comparison against equivalent, tuned, shipping Rust (LTO/PGO, real caller integration). For faster K keeping `Gate`/`Live`/`Edit` guarantees, replace the `tbl`+`trn1`+scalar-split loop with a pure-NEON `ext`+`add` prefix scan (removing `v31` setup and `fmov` cross-domain hops) and software-pipeline loads.
