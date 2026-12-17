# LLP 0049.012.003, Separate providers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/separate124.txt, SHA-256 5f41226b67802a15f4b292e3bcea2e5c43e070d0ec437b1fd893c522e3395e6b

**Blocking gaps**

- `transfer` proves substitution within one caller. It establishes neither equivalence between callers nor success. Require a separately replayed theorem relating the original and extracted entries, then derive the extracted exact-count theorem from `paired_result` and `fits`. Audit the final theorem’s axioms too.
- Namespaces alone cannot establish provider identity. Replace every bare packet index, including cached transitive dependencies, with a resolved provider/function/packet key. Check the selected program and ordered result mapping against that identity. Reject ambiguous imports and unsupported selections without fallback.
- `batch` is not an unrestricted exact-count operation. At 128 all-ones words, sixteen updates wrap every byte to zero. Preserve the caller’s 120-word bound wherever arithmetic correctness depends on it. Avoid imposing that bound on a general equivalence theorem unnecessarily.
- A projection permutation can preserve the final count. Test ordered four-field equality with asymmetric seeds and inputs. Separately duplicate a projection to produce a count-changing counterexample.

**Smallest reusable mechanism**

Generate optional Lean equations at resolved call sites. Unfold forwarding wrappers, normalize checked binds, and prove pointwise equality of portable computations. Supply one generic `iterate` congruence lemma over equal step functions, preserving failure, exit, back edges and fuel. Use it recursively for the extracted batch and directly for the extracted step. Compare actual arguments, guards, subviews, projections and continuations. Discharge identical portable packet computations by reduction even when provider identities differ.

Compose those equalities with each entry’s substitution theorem. Keep the original arithmetic proof untouched. Let programmers select comparison roots, inspect residual obligations and supply independent proofs outside compiler-generated evidence. Require no new syntax, prescribed abstraction boundary or code-generation change.

**Trust and performance**

Lean checks generated equations and packet semantics. Translation, memory behavior, register placement, ABI lowering and linked execution remain separate obligations. Keep both verification flags false.

Freeze complete returning machine sequences for the extraction trial. Compare against shipping Rust and equally tuned Rust with identical input contracts, target features, vectorization opportunities and integration boundaries. Record paired timings, uncertainty, memory, spills and call overhead on Ibex3 and boundary workloads.

Separately try four independent vector accumulators, allowing 31 updates before widening, or pairwise widening before horizontal reduction. Reprove byte bounds and exact totals, retain ownership checks, and give optimized Rust the same opportunities. Require demonstrated parity before adoption.
