# LLP 0038, Reusing title text — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-TextSpans.3mTNrG/panel/titlespans.txt, SHA-256 82fd828a926f6192b41915741827034baa4a83ccc1d91a834e3a0450cd847803

**Revise and retain as an experiment in LLP 0038.** The pilot justifies pursuing SIMD flank reuse. Keep shipping Rust and defer Local and any language RFC.

### Correctness and verification

The cuts look sound on inspection. Each successful block excludes non-ASCII bytes, low controls and adjacent spaces, including across the inner boundary. The 17-byte condition prevents crossing. Reclaiming one byte, or two when the first is a space, restores a visible anchor. DEL is accepted, consistently with the reference, although “printable ASCII” is inaccurate.

The detached Lean result is useful but conditional. The 893 safety sites and 17 existing postconditions do not establish the new functional contract. Prove that the scanner produces `Before` and `After`, that byte classification refines `Cell`, and that `normal_clean` decides the model’s unchanged predicate. Establish writer equivalence, output length, complete control preservation and UTF-8 validity. Record which obligations remain outside the trusted verification path.

Add adversarial differential tests for:

- `x⁴⁷ SPACE RLI CR ZWSP SPACE y⁴⁷`, varying both alignments independently.
- Long transparent-control chains spanning both cuts, with CRLF and U+061C.
- One-byte residual windows, DEL anchors, and Local windows of 63–65 bytes.
- Arithmetic approaching `u32::MAX`, using a symbolic length model.

Rust retains the original loan, checks slice boundaries and validates output. Local’s validated middle and borrowed flanks compose safely. Verify generated ABI exclusivity, non-retention and fallback behavior separately.

### Performance and adoption

The pilot’s late-navigation improvement of 67.9% against Spans is encouraging. Spread navigation is 220.3% slower, runs 40.7% slower, and threshold 76% slower. These are substantial unresolved gaps. The independent NEON comparator is essential. Inspect its generated instructions, match optimization and linkage, and give Rust the same Local and hybrid opportunities. Compare complete outputs and ownership across every arm before timing. Equal byte counts alone miss substitutions.

The 64-byte threshold remains provisional. Separate the pooled 63/64/65 cases and sweep lengths, alignment, change position and clean-input frequency against forced and disabled scanning.

Local has promising narrow-window results, but duplicate variability compromises attribution. Measure stack frames, initialization, copying, validation traffic and code size alongside requested heap bytes.

### Next experiment

Use bounded vector iteration to eliminate redundant loop guards visible in assembly. Batch reductions across several blocks and resume bulk copying inside sparse dirty middles, retaining scalar context at every transition. Fuse classification with window discovery where profitable.

K’s named arguments and explicit effects help auditing. Repeated bounds guards, numeric states and duplicated bridge logic increase authoring friction. Try library abstractions and stronger compiler range inference first. Reconsider an RFC only after demonstrating recurring limitations across independent ports.
