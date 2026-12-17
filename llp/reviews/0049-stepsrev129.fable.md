# LLP 0049.012.008, Logical iterations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/stepsrev129.txt, SHA-256 fb075a5eb107da513c8caf4e8a5b670e190c6026a496a85981bd510fd41bb82f

**Verdict:** Proceed with ordered copies as an experiment, but gate `+count`. Ordered grouping generalizes; splitting is still one syntactic shape. Keep Rust in production.

**Proof**
- `chunk` guards and charges every copy. If the emitter hoists one group guard, no lemma shows it implies the k step guards, `plus` cursor checks and fuel charges. Prove that, or keep per-copy guards.
- `trace` assumes one state type. Splitting needs a simulation through a projection, with identical fail/exit/continue classification. State it over any commutative monoid, not `count+%term` syntax.
- `exact_loop` collapses back to `Option`. The native entry returns a status/value pair, so a failure could expose an uncombined partial. Prove the failure payload.

**Object**
- Clang may re-serialize `4+count` and still pass, which is a silent fallback. Require k distinct loop-carried registers and distinct load displacements, failing closed.
- Allow displacement-parametric packets. Rematerializing `x0` costs four of 32 instructions.

**Author**
- A CLI-named local breaks on rename or shadowing. Bind to loop identity.
- Second workload: the modular checksum, plus an early-failure loop that must accept ordering and refuse splitting.

**Comparison**
- The `cinc` chain costs about one cycle per row, near front-end throughput for eight instructions. Four lanes may recover little of the 19–20%. Preregister a prediction.
- Report achieved Rust shapes from objects, not requested ones. Bucket by length: 30–31 rows is seven groups plus a tail. Replaying identical vectors 64 times trains tail branches.
- Shipping Rust is scalar `is_empty`, inline, on different storage. It is a weak baseline, and the emitter never calls the tally.

**Beating Rust**
Both languages pay `uaddlv`, `umov`, `cmp` and `cinc` per row. Keep flags in vector lanes: compare against zero, fold, subtract into vector accumulators, and transfer once per vector under a proved no-wrap bound. Tuned Rust can copy this; K's edge is the checked equality.
