# LLP 0049.014.001, Edit outcomes — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/scanproof134.txt, SHA-256 0d46c3b2b6897bc8f3ca034ea6388f9a7b8f457281efab47a73fd719abe7f7f8

**No blocker found for the private scan equivalence claim.** The supplied proof goes materially beyond the RFC’s anticipated scan boundary. This is a static review. I did not run Lean or the controls.

### Claims that survive

- `Prefix.equivalent` and `Prefix.verified` close both generated questions. The portable proof uses definitional equality against the quoted commands, and the machine proof consumes the decoded numeric words. Both establish termination with the same status and complete heap.
- `routes` correctly derives the row cap from the mathematical shape and bounded previous-row length. It handles short-circuiting, wrapping multiplication, rejection, and zero-length dispatch. `forwarded` establishes actual argument order.
- The machine induction connects real loads, widening, halfword arithmetic, carried sums, stores, writeback, countdowns and all remainder lengths. The portable induction checks bounds, arithmetic and invariants on entered iterations. Shared-view overlap and preservation outside the written prefix are accounted for.
- The reference recurrence matches the workload’s four independent modular channel prefixes added to the previous row. `column` provides a useful downstream result.

### Qualifications and missing evidence

- **Genericity needs precise wording.** The semantic framework and induction rules are reusable. The scan proof is specialized to this instruction sequence, register allocation, quoted locals and loop structure. Its universality concerns admissible inputs. There is no general correctness theorem for the Rust quotation or arbitrary generated programs.
- **Link identity remains a trusted boundary.** `matchedImage` checks the quoted words against the listing-derived image. `verify_link` connects that image to the reported linked digest and site check. Lean does not independently extract the linked body or establish caller marshaling.
- **Negative controls establish stale-proof rejection.** Several fail at syntactic decomposition or exact decoding. They do not establish semantic inequivalence. The supplied driver-level stale-evidence tests exercise slide only.

### Future work

The actual integral-image workload additionally requires first-row initialization, successive row splitting, predecessor selection, composition across height and rectangle-query correctness. Arbitrary previous-row contents make the present theorem suitable for that induction, but do not establish it.

The slide proof and linked replay results were not supplied here, so I cannot independently assess those RFC requirements.
