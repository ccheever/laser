# LLP 0049.019.005, Inline machine helpers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinerev164.txt, SHA-256 c47272cdf4dc4846d0dace39978e39e28d1ede27b8b201e62a1b99ae9e9ccbdb

**Verdict:** nothing blocks running the trial, but one thing blocks its stopping rule.

**Blocker.** Counting "linked comparison" as a refusal makes the flat original the oracle. New helpers have no flat twin. Fit's loop and hit's dispatch sit outside Clamp's straight-line transfer, so assignment errors there get no semantic check.

**Discriminating test.** In fit's second call, write `prior: x8` instead of `x12`. Class, overlap, effects and flow all pass. If only the word diff refuses, record that helpers add no assignment assurance.

**Smaller gaps.**
- Never-chosen `comptime if` arms are unchecked source; reject them like unused definitions.
- `edit` conflates in-out with write-only (`ptr`, `last`), hiding stale inputs.
- Boundary flag invalidation is invisible in words; name the checker that owns it.

**Rust.** Aligned losses of 19.1% and 50.2% across runs are not a stable baseline to "retain". Only clear has pairs. The relevant comparison, source cost against Rust's free inlining, is missing.
