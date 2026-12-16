# LLP 0035 continuing a child list — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent assessment of the trace, proposed changes, controls and measurement design before timing. See LLP 0035 for changes after review.
**Input:** Laser-Drain.tOXsOH/panel/cursor.txt, SHA-256 154829ceabcab7d824e6766ebb448d066b420b9d2fb7c13204ff604c1820b4ba

**Observations**
- `distinct` continuations are 76–88% of completions in `retained`, `large`, and `grid`, and 0% in four other workloads.
- `plan_tickets` and `apply_tickets` already specialize `rows.len == 6` with distinct IDs.
- On `large`, `check` fires 559,446 times and `locate`+`apply` 197,734 times vs. 43,650 `distinct` completions.
- The port already does fewer `write`s than original Rust everywhere (161k vs. 217k on `large`), yet K trails original Rust by 5.33% and matched Rust by 1.73%.

**Fundamental Concerns (Inferences)**
1. **Low ceiling:** A only trims stack zeroing and a 2-step loop; B only trims local staging already specialized in helpers. Neither touches the far larger `check` or `locate`/`apply` costs.
2. **Duplication:** A second fast path in `complete` mirrors `plan_tickets`/`apply_tickets`, risking status-priority (0 vs. 4) drift.
3. **Overfitting:** Optimizing a case absent from four workloads risks branch/code-size regressions on `burst`/`mixed`, like the prior hold attempt.
4. **Confounded baselines:** Original Rust omits tickets; matched Rust omits K's session/poison checks. Matching specialization in Rust measures symmetry, not K's real overhead.

**Recommendation (Inference)**
Skip A alone. Prefer a **simpler alternative**: profile where the 1.73% and 3.42% gaps live (`check`, `locate`/`apply`, FFI) before changing `complete`. If still curious, run A+B together as one ceiling check.

**Rust & Memory Comparison Challenge (Inference)**
Fewer port `write`s undermine assuming completion-path writes drive the 5.33% gap. Without isolating ticket accounting, session/poison checks, and page locality (`same_page` is 99.5% on `large` vs. ~53% on `retained`/`grid`), comparisons conflate stronger guarantees with implementation overhead.

**K Ergonomics & Correctness (Inference)**
Helper `no_gc`/`no_alloc`/`no_trap` certifications are clean, and net-zero queue mutation (`consume` + `enqueue` tag 10) safely avoids `grow_ring`. Still, duplicating validation across fast paths in `complete` hurts clarity and invites 0/4/5 status bugs.

**Beating Rust Without Weakening Guarantees (Inference)**
- Combine `advance` + `complete` under one session/liveness guard to amortize `check`s (559k on `large`).
- Exploit `same_page` locality (43,445/43,650 on `large`) for single-page host lookup/apply while preserving revalidation.
- Retain the port's lower `write` count while removing redundant `locate`+`apply` traversals.
