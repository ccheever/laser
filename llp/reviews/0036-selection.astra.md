# LLP 0036.002 private calls, revised trial — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.002.
**Input:** Laser-Private.Zey2z5/panel/selection.txt, SHA-256 b8a1be2166ff01e2a94f5cd75d0a7bb67b6034e698bbc8e310dff154ca706ce6

**Verdict — Approve the revised experiment, with two blockers before measurement.** Deferring syntax is the right decision. The diagnostic establishes a useful optimization opportunity, but the selector remains a hypothesis.

**Blockers**

1. Freeze the selection algorithm before timing. Specify numeric limits for statements, expressions, locals and aggregate expansion per caller. Define record size using target layout, including padding. Two call sites per helper still permit arbitrarily many eligible helpers in one loop. Reject unknown call edges and native alternatives conservatively.
2. Define the stack gate over reachable call paths. A smaller `boundaries` frame alone cannot establish lower peak stack usage. Include surviving callees and report unresolved estimates.

**Highest-value changes**

- Keep both Rust adoption controls. Hinted K still loses 9–16% on general offsets to single-pass validating Rust through identical bindings. The ABI diagnostic weakens the case for blaming interop. It cannot separate layout, optimization visibility and calling overhead. Compare generated loop assembly for spills, redundant bounds checks, record materialization and branches.
- Verify identical failure status, written prefix, untouched suffix and loan release after a checked failure following mutation. Exercise forced checks and ordinary release builds. Preserve the checked return convention and exclusive output loan.
- Report selection reasons and actual surviving calls. Include an unrelated positive selection and near-miss fixtures. Developers should understand why a harmless refactor changes eligibility without learning a new annotation.
- Apply the retention gates independently to both shuffled series. Report linked text alongside object text.

**Best route to beating Rust:** exploit inlining to scalarize `History` and `Scalar`, eliminate redundant checks through proven range facts, and retain fused validation. ASCII bypasses both helpers and remains roughly 95% slower than shipping Rust. This experiment cannot plausibly resolve that gap. Keep shipping Rust.
