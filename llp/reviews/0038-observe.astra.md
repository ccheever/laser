# LLP 0038, Observing inline boxes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed observation port and preview timings. LLP 0038 records subsequent changes and tests.
**Input:** Laser-Observation.SF0vIK/panel/observe.txt, SHA-256 c5229608e1af7c99a1909c12af367a85e033d6d03371243432cea393e70f59d1

**Disposition — Revise and continue experimentally. Retain shipping Rust.** The observation rules look equivalent on valid inputs. The preview does not establish performance parity, and the supplied differential checks leave important state unexamined.

### Correctness and resumption

- **Verify the new ancestry invariant.** Both implementations now reject nondecreasing paragraph indices. Establish that every itemization path, including continuations and synthetic boxes, assigns parents smaller indices. Previously, attachment required only a resolvable parent.
- **Check the actual cached graph.** `inspect_observation` omits `row.parent`, the suspended child key and the slot’s innermost member. Compare normalized links against paragraph ancestry after each completed link and at attachment. Exercise fresh children sharing previously observed parents, with suspension immediately before parent resolution.
- Add a targeted test where several ancestors open on the same cell across multiple windows, followed by a window with no opening. Verify that the outermost eligible opening survives and the innermost member remains unchanged.

The credit arithmetic looks correct. Distinct ancestors justify gathering prior state before publication.

### Ownership

The disjoint input and action slices, integer cursor and ordered publication are sound design choices. The poison sentinel prevents retry through the interrupted observation. Inject a panic between map insertion and each vector append, then verify that repoll fails closed and dropping the job restores requested heap. Ordinary cancellation tests do not exercise partial publication.

### K syntax and ergonomics

Keep the guarded `stop` local. It makes predecessor safety explicit. No language extension is justified. Generate named flag predicates or action accessors from the shared constants, and document that rejection can leave a written prefix. The four positional booleans deserve a named Rust-side options record.

### Rust comparison and optimization

- `controls.py` redirects the engine call, while `steps.rs` binds `chosen` directly to `laser_line`. Demonstrate that each generated isolated benchmark actually selects its intended implementation. Publish capture hashes and per-workload replay counts. The missing `paths.txt` prevents independent verification here.
- Add an optimized fused Rust control using identical caching and credit accounting without row packing. This separates the cost of the chosen interface from K execution.
- Exploit the 4,411 cached links. Avoid redundant parent writes, specialize repeated visits to skip fresh-edge preparation, and test exact widened integer addition for forced-break cancellation. Preserve validation, fuel and allocation guarantees. Measure stack traffic as well as heap.

Preview K trails shipping Rust on 11 of 12 layouts. Even RTL reverses on repeat. Require the stated paired uncertainty and repeat-spread gates for every primary section and integrated comparison before adoption.
