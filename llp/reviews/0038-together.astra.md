# LLP 0038, Graphemes in the line engine — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed integration, tests and initial timing excerpt. The research records the later controls and tests.
**Input:** Laser-WholeText.CkTsQk/panel/together.txt, SHA-256 e411fa7452e4663422d49bc5f8042d6fcd35434d4f61ff112bd98920afde709a

**Recommendation — revise and retain the experiment. Defer adoption.** The combined reproducer is valuable, and the performance gaps warrant recording before proceeding to the next experimental section.

### Correctness and scheduling

The most concerning issue is GB9c. `advance` sets `linker` on any Indic linker without tracking a preceding consonant. A leading U+094D followed by क should permit a break before क. The matched and tuned Rust implementations reproduce this logic, so agreement cannot establish correctness. Reconcile this counterexample with the reported Unicode conformance results and inspect the generated property encoding.

The cancellation and credit comparisons are strong. The retained test covers only `can_wait_for_shaping=true`, however, and the whole-input `is_ascii()` scan precedes the first checkpoint. Measure maximum uninterrupted work separately from poll counts. The three integrated schedule differences remain attributable to the line overlay on the supplied evidence.

### Rust comparison and performance

The factorial design, reversed pairs, duplicate executable and two links are persuasive. Seven preparation wins against shipping establish a combined benefit, but **no preparation comparison establishes an incremental grapheme win or parity** against the existing K line port.

- Plain scheduled scanning is approximately 180% slower than shipping and inconclusive against matched Rust, implicating the shared batching protocol.
- Unicode scheduled scanning is 22–41% slower than matched Rust. This deserves backend investigation.
- Wide synchronous scanning requests 18,456 peak bytes versus shipping’s 32.
- The supplied summary omits `forced` and `only` comparisons despite the harness generating them. Publish those rows before attributing costs to checks or integration.

### Ergonomics and optimization

K’s records, explicit mutation and named arguments communicate ownership well. Repeated facets, duplicated ASCII loops and bit-level expressions obscure invariants. Manual binding patches and divergent build flags are the larger usability problem.

**Highest-impact next action:** resolve GB9c independently, then profile generated Unicode scanning against matched Rust. Investigate record scalarization, redundant range checks and table access. For ASCII, test bounded bulk prefix writes that avoid zero-filling while retaining initialization guarantees, CRLF history and exact scheduler credits. Rerun affected paired comparisons before drawing conclusions.
