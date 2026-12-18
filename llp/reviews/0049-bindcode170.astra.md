# LLP 0049.017.009, Composition across modules — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindcode170.txt, SHA-256 314a8f57820badfed2191e97c2192c61c2dcd3b1b48bf31a955e75c321ad8cff

**Verdict — Revise.** The Lean substitution looks sound for the quoted A and B programs. Two gaps prevent a stronger claim about checked imports and replacement safety.

### Blocking findings

1. **`Region::project_client_input` accepts unverified module/function pairs.** A Rust caller can pair the current `app` module with an old `last` function from another elaboration. Change the current continuation to `dst[0]`, retain its imports, and supply the old function. The exporter reads the old body while emitting the current module’s identity. Both binding proofs can still pass. The CLI constructs consistent pairs, so this is an API trust-boundary defect. Resolve targets inside a single checked project or require project-owned handles. Add a stale-function regression test.

2. **The endpoint does not pin the requested copy law.** `Binding.application` follows `Resume.action Resume.op`. Switching both the worker and configuration to wrapping double can produce a successful theorem under the same name. That theorem is valid, but insufficient evidence that a copy requirement survived replacement. Add a frozen copy-specific endpoint and require the double configuration to fail it while passing its own endpoint.

### Limits and tests

- Open and closed exports share `instructions`, import resolution and slot construction. Comparing `sites` and `ids` detects traversal disagreement but cannot detect shared mistranslation. The handwritten schedules provide useful independent evidence for these fixtures. Keep checked-IR translation explicitly trusted. Consider emitting one typed call description and deriving both interpretations in Lean, eliminating the redundant traversal.
- `Controls.failed` supplies zero published count throughout. A faulty observer that ignores status and reads whenever count is positive passes these controls. Test `FULL` with `written = 1`, different initialized scratch words and an erroneous observer consuming `written`. Require absence in both cases.
- Add direct malformed-IR tests for missing arguments, wrong modes and invalid local slots. Assert the intended refusal reason.
- Flattened replay and leaf identity establish no linked imported-call execution guarantee. The reported tests support the experiment. I could review only the supplied material.

### Rust comparison and K performance

Compare each schedule against equally optimized Rust with matched inlining, alias information, guards, observable destination writes and allocation boundaries. Include tuned fused Rust and separate shipping results. Measure imported versus local costs independently.

Try cross-module inlining, proven elimination of redundant capacity checks, and forwarding the last committed word to avoid the observer reload. Preserve public rejection behavior, ownership checks and zero-before-transformation semantics. Native performance remains unresolved.
