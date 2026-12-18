# LLP 0049.014.001, Edit outcomes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editscode134.txt, SHA-256 9d0c64450e882af83d3bda9e79ed90a7a96ccdd3370d7a9b125ddc287fb9a179

**1. High — Proof and link checks fail open under optimized Python.**
`run.py::check`, `run.py::linked`, and the mutation driver rely on `assert`, including `assert __debug__`. Python removes all of these under `-O` or `PYTHONOPTIMIZE`. A Lean failure can consequently print `proved`, and mismatched linked-image hashes can pass silently. Replace acceptance-critical assertions with explicit exceptions. Add a regression that deliberately fails a theorem and checks rejection under optimized Python.

**2. Medium — Linked-image identity depends on two serializers agreeing.**
`run.py::question` constructs `image` from the JSON listing. `values/edits.rs::edit_input` independently emits `Direct.trial.words`. `linked` authenticates the question and image separately against their respective digests. It never directly checks that the numeric list Lean decoded equals the authenticated image. A stale quotation shared by both question-producing paths could survive these comparisons. Generate a kernel-checked equality between `Direct.trial.words` and the little-endian words reconstructed from the authenticated image. Add a mismatch control that changes only one representation.

**3. Medium — Loop invariants are checked only on taken iterations.**
`values/edits.rs::commands` wraps loop bodies in `K.check`. In `EditOutcome.lean`, `K.loop` evaluates the condition first, and `K.iterations` immediately succeeds at zero remaining iterations. A false invariant at zero-trip entry or after the final iteration therefore escapes checking. If invariants are loop-header obligations, check them before the condition and at the terminal counted state. Add zero-trip and final-backedge counterexamples. This affects the reusable semantics and future scan proof. `advance` has no such invariants.

**4. Medium — Negative controls accept unrelated failures.**
The mutation driver's `control` accepts nearly any query exit code 1. `run.py::check` accepts almost any Lean error after two diagnostic exclusions. A broken quotation or unrelated elaboration failure can count as stale-proof rejection. Validate the generated question independently, distinguish expected query rejection from proof failure, and require failure at the intended obligation.

I found no concrete counterexample to `Window.equivalent` or `Window.verified` within the supplied mathematical abstraction. The evidence-handling issues remain relevant to claiming that those theorems cover the linked image. `Prefix.routes` and `Prefix.decoded` establish no scan execution or outcome theorem.
