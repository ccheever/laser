# LLP 0049.019.006, Linked handoffs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joincode169.txt, SHA-256 294ad725aa8e937c9822eab64f7b7852a336209d52016a1e26e63d869eb8bfaa

**Blocker — `Joint.lean`, `Witness.machine`.** The reusable theorem requires `Wide.checkWith … = true`, which imposes a search limit of `4 * words.length + 1`. A valid producer execution exceeding that limit cannot instantiate `join`. This undermines the claim that the theorem covers arbitrary matching producer executions.

Replace the field with the semantic execution witness:

```lean
machine : ∃ pc t,
  ArmBlock.Edit.Runs writer.words (start i slot) 0 s w pc t ∧
  Wide.End writer.words (edited i slot w) pc t x
    (fun u => forwarded x u = true)
```

Pass `h.machine` directly to `Wide.connect`. In `reached`, construct the field using `Wide.executedWith machine`. This confines the search bound to concrete examples.

**Verification gap — second placement.** `replay.py` writes the native executable’s `Image.lean`, but the supplied change does not show the complete handoff theorem replay against that placement. The late-clobber test checks a modified producer separately.

Run the complete `Joint`, `Lines`, and `HandoffChecks` compilation chain against a second linked placement with unchanged instruction words. Assert that the origins differ and retain the axiom checks.

The publication, stale-count, rejection, and return-register checks otherwise look sound within the stated model. No performance or production-adoption claim is warranted. Rust should remain in production.
