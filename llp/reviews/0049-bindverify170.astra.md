# LLP 0049.017.009, Composition across modules — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindverify170.txt, SHA-256 1ad52f4c469b117a72b4ef23cba0ac900e20980883a2ceb050484aaf1489e0c1

**Verdict — revise before landing.** One missed structural refusal remains. I found no counterexample to the substitution theorem for the supplied, checked K programs.

### Blocking finding

**`edits.rs`, `edit_parent` accepts an invalid tail-call result slot.** Change `worker.checked`’s call destination and immediately returned `PureExpr::Local` to the same `LocalId(u32::MAX)`, retaining the latter’s `U32` annotation. The exporter checks `dst == ret` and never validates that slot against `f.locals`. It then discards both IDs when constructing `Caller`.

The malformed IR can therefore produce unchanged proof input and inherit both proofs. This violates the explicit malformed-slot refusal requirement. It is a defense-in-depth defect, with no demonstrated path through ordinary checked K source.

Require an existing U32 destination local before collapsing the tail call. Add the mutation above and a second case targeting the source-view parameter. Both must return errors without panicking.

### Soundness and remaining limits

- The module-qualified resolution, ordered sites, arbitrary-hook equations, completed narrow returns and universal fuel quantification address the principal substitution risks. The independent copy and instruction-word demands are meaningful improvements.
- Open and closed export share `instructions` and `Context::call`. Comparing their site lists cannot detect a common mistranslation. The handwritten schedules and flattened control provide useful additional checks. Keep IR translation and import resolution explicitly trusted.
- The publication lemma establishes failure-result independence from scratch contents. Its unused `_frame` hypothesis means it establishes no scratch preservation property. The native oracle covers that separately.
- Tighten negative tests to identify the failed obligation. Currently any type mismatch in `Bind.lean` can satisfy several rejection tests. Add a mutation that changes only the open hook ordinal while preserving closed commands and site metadata.

### Rust comparison and K performance

`#[inline(never)]` on matched Rust’s `checked` and `split` can exaggerate K’s advantage. Retain that structural baseline, add an inline-permitted equivalent, and keep fused Rust. Long full-copy results approach tuned Rust while short and early-stop imported paths remain substantially slower. Tuned decoding also remains ahead.

Prioritize cross-module inlining or a separately verified fitting-input worker entry, preserving public guards and ownership checks. Explore carrying the last committed value through the loop to eliminate the final reload, with a separate equivalence proof.

After the slot fix and successful full rerun, I would approve this narrowly scoped experiment. I reviewed the supplied material statically and did not independently execute the suite.
