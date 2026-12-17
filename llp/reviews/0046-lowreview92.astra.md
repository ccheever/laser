# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowreview92.txt, SHA-256 6ca64244b037b3e5c52294512669b5c0345663637eb0c836b76382f8950cae18

## 0046.046.000 — Label obligations

**Verdict — Proceed with the experiment.** The existing fixed point makes `dead` inexpensive and useful. Define it against `live`, including return reads, with explicit tests for partial vector writes preserving other lanes. A single `ins` must not kill the entire incoming Q value.

Implement `before_store` as forward reachability with a sticky may-have-stored bit, joining by OR and revisiting loop headers. Cover every supported store form. Specify duplicate handling across overlapping declarations.

**Falsifiers.** The packed handler must accept the three proposed dead registers. `commit` must reject x13 and x14. A claim before `invalid` must fail through a previously committed row. Reject any changed encoding or altered admission of existing programs.

## 0046.046.001 — Column addresses

**Verdict — Proceed after specifying resolution order.** The current row checker scans already decoded instructions and requires a used root. Separate declaration resolution from instruction validation to avoid circular dependence. Lower once to typed ADD, then run existing checks unchanged.

Require an exact integral power-of-two byte scale within encoder limits. Resolve the anchor by binding identity. Preserve source locations and show both spellings in inspection.

**Objection and falsifiers.** Matching units cannot detect a wrong same-unit index. Demonstrate that limitation explicitly. Reject mismatched anchors, destructive aliases, fractional scales and mutated linked shifts. Require identical words and independent replay for both layouts.

## 0046.044.010 — Shared writer, revised scope

**Verdict — Conditional implementation of composition only.** The revision correctly defers retained-width consumption and nested-call conventions.

Separate immutable walk identity from per-method substitution. Whole `Plan` equality includes consumer-specific fields and could reject legitimate siblings. Conversely, matching signatures cannot establish argument identity. Traverse resolved call edges, including beyond the selected region unless its leaf status is independently established. Bind each rescan control as rigorously as its machine counterpart.

**Falsifiers.** Alternate methods on one finished loan with fresh scratch, then deliberately reuse dirty scratch, change budgets, swap same-typed operands, shorten columns and exchange linked sites. Require correct refusals or oracle agreement and actual entry counts. Require an unrelated client.

## Research and Rust comparisons

The research supports authoring improvements. It establishes neither register-pressure cost nor performance parity.

Compare optimized safe Rust sharing equivalent validated loans against K with identical handler policy, construction, eager expansion and boundary accounting. Keep rebuilt original and actual shipping Rust separate. Report paired uncertainty by placement and memory costs.

K could beat Rust by accumulating the initial use union during construction and proving fresh-zero scratch per invocation, eliminating the preliminary scan. Give Rust the same opportunity. Preserve convergence semantics and independently replay the proof before removing checks.
