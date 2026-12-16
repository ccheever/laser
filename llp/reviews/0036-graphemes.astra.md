# LLP 0036 grapheme boundaries — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.
**Input:** Laser-Text.d2IiQh/panel/graphemes.txt, SHA-256 ca026a6c8a6417b1eaa2727bb32421d46f0874cc12595d9f46b1164c341a2914

**Proceed with the research. Revise the RFC before implementation. Defer adoption and compiler-wide optimization defaults.**

### Rust comparison

The experiment demonstrates a useful table and allocation strategy. K loses to equivalent Rust by 26–50% on offsets and 4–12% on CSS. Shipping Rust’s asynchronous machinery also confounds attribution of the gains.

Keep both controls and add a diagnostic Rust implementation using the same checked byte decoder as K. Retain `char_indices` as the competitive baseline. Measure decoding, ABI overhead, helper calls and output materialization separately.

The simultaneous confidence criterion is sensible. Check serial dependence across rounds and use independent process blocks if necessary. Add varied lengths, nearly ASCII strings and less repetitive paragraphs to expose branch prediction and cache effects.

### Correctness and ownership

The borrowed input and exclusive scratch loan are sound design choices. Verify generated bindings reject overlapping mutable and immutable regions, handle fuel exhaustion, and discard partial output on every failure. Exercise capacity arithmetic near ABI limits.

The differential coverage is strong. Extend it to every reachable history state crossed with every property tuple. Exact3’s linker rule appears to permit a leading Indic linker followed by a consonant without a preceding consonant. Record that as a potential inherited conformance discrepancy.

### Performance and authoring

Prioritize checked ASCII scanning with CRLF handling, then independently measure helper inlining and scalar replacement of `History`. Benchmark a scalar-count sizing pass against byte-sized allocation, including zero initialization, retained capacity and conversion costs. Mixed peak payload already grew 146%. Clarify whether executable growth includes the embedded table.

Keep records and same-name arguments. Generate named class and Indic constants alongside the table, with explicit discriminant checks. A reusable checked UTF-8 iterator deserves a separate research RFC.

### TypeScript and visibility

**The proposed visibility split is coherent.** `pub` selects the script interface. `@export_abi` independently requests native library linkage. Document the build-mode matrix, preserve whole-module checking, and verify actual emitted symbols alongside metadata. Update the existing diagnostic that counts `@export_abi` functions. Explicitly document the external compatibility break.

The framed TypeScript demo is a poor long-term interface. It makes callers supply 33 KB of trusted implementation data and permits silently incorrect counts from corrupted properties. Prefer a pinned module-owned table and a borrowed text view. Measure bridge copying and distinguish endpoint count from grapheme count.
