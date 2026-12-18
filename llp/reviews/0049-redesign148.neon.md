# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/redesign148.txt, SHA-256 4e12492f64ef430e91870cc9ed717301d1ec755a27a527553328c9f35c7727aa

**Verdict:** Acceptable as a narrow, disciplined experimental round after the Revisions, which rightly withdraw 004 and 005 and bound 002 and 006. However, **three blocking defects** remain in the combined plan: (1) **fragment mismatch**—`000`+`001`+`003` target the `u64` export fragment and cannot certify the motivating `u32` triples build; (2) **guard-elimination gap**—`001` drops ABI and mask changes, so no active proposal removes redundant cross-call checks; (3) **bottleneck mismatch**—most effort targets proof wiring while the measured speed gap is inner-loop SIMD scheduling, which `005` and `006` defer.

**Per-Proposal Review (Revised Scope):**
- **000 (Open callers):** Acceptable for experiment. Requiring an independent arbitrary-provider proof fixes swapped-slot blindness. Remaining defect: naming sites by traversal order plus span makes consumer mappings brittle across edits.
- **001 (View domain):** Acceptable only as a proof discipline on `000`. Dropping the ABI and guard changes leaves no compiler mechanism; note the sample `selected` theorem ignores its domain hypothesis (`_`), underscoring the Revision's warning.
- **002 (Reassembly):** Acceptable. Testing one-sided partial failure with lexical loans and ordinary results before adding linear restoration is sound, but requires a new K test since `prefix` edits both halves.
- **003 (Schedule laws):** Acceptable for algebra and multiplicity proofs, but unmotivated for speed: `fused_value_score` (`3*head+full`) yields `1.00–1.01×` at ≥341 triples and regresses small sizes (`1.229×`, `1.095×`). Testing an ordinary K multi-accumulator schedule is the right control.
- **004 (Observations):** Properly withdrawn; retaining the `+2^62` counterexample usefully tests `003`.
- **005 (Staged graphs):** Properly withdrawn; avoids duplicating instruction semantics.
- **006 (Linked entry):** Acceptable as a bounded refusal probe, but effectively pre-blocked until the checker supports vector instructions.

**Challenge to Rust and Assembly Comparisons:**
`results.csv` does not isolate composition cost. K matches or beats idiomatic scalar Rust (`sable_plain`/`sable_score`), and `ochre_value_plain` already trails `coral_plain` by `1.49–1.79×` at ≥341 triples without any caller split or weighting. The `1.5–2.0×` gap to `sable_tuned` and `coral_*` compares LLVM auto-vectorization (4 accumulators, 4-word and scalar tails) against explicit target-specific NEON (8 widening MACs, binary 8/4/2/1 tail) and hand Arm64—plus a 1-triple fast path where `sable_tuned` even beats `coral_tuned` (`1.90×` vs `1.18×`). Link-order ratios alone omit absolute times, variance, and microarchitectural attribution.

**Simpler Alternative:**
Skip the `000` compiler pass for now; handwritten parameterized Lean clients plus `rfl` binding (`Laser.Machine.Caller.Paired`) already separate wiring from semantics. First benchmark multi-accumulator K source loops, then extend K's *single* existing instruction semantics to widening NEON MACs—unblocking both authored schedules and `006` simultaneously.
