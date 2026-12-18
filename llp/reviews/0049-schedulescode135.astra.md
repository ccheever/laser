# LLP 0049.014.002, Schedule proofs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedulescode135.txt, SHA-256 4ac45ed78eff4e81a6c1c07851340feb8651b01de3739ee436c0eee38b9ffa4e

**No proof-integrity blocker found for the two supplied candidates under the frozen semantics.** The broader authoring claim remains unestablished.

### Proof integrity

- `EditBlock.follows` derives execution from actual fetched instructions and successful `step` results. Interior successors are checked, exits are constrained by application postconditions, and returns are proved separately. I found no trusted schedule oracle or vacuous decode fallback.
- `delta.lsrm` genuinely changes load order, scratch allocation and arithmetic grouping. `Window.group` handles `sums + (incoming − outgoing)` through modular arithmetic normalization. The supplied 12-word question and successful 3.086-second log support unchanged proof reuse.
- `early.lsrm` changes accumulator placement, rematerializes zero, advances countdown and interleaves stores. `Prefix.batch` and `single` retain the heap, carry and pointer obligations. The supplied 41-word question and successful 17.407-second log support this second reuse case.
- Both axiom logs match the expected dependencies. The final theorems retain termination, arbitrary initial vectors, full-heap equality and caller rejection behavior.

### Scope and hidden work

I found no candidate-specific proof adapter in `run.py`. Each image regenerates its question and image equality and re-elaborates the application proof.

Scan remains substantially specialized. It fixes scalar registers, selects the first cleared vector as accumulator, singles out `v1` for persistent zero, assumes particular branch ordinals and recognizes specific arithmetic forms. Swapping two entry clears is a useful equivalent challenge. These are completeness limitations, not soundness defects.

The independent window result is meaningful within the disclosed one-vector interface. The scan alternate provides weaker evidence of generalization.

### Evidence blockers and next steps

- The driver checks linked digests, direct-site metadata, kernel image equality and exact axiom output. The supplied logs omit negative-control and stale-evidence results. Preserve those results before claiming the rejection matrix passed.
- `b.eq` exercises unsupported decoding, and omitted W normalization exercises query refusal. Add a decoded wrong-target branch and a direct Lean high-half challenge.
- Record handwritten versus generated changes against the previous proofs. Zero incremental edits on these candidates does not establish reduced first-proof effort.

Further private trials are feasible within the observed replay ceiling. No production or performance conclusion follows.
