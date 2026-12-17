# LLP 0049.012.004, Proof-only reference — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reference125.txt, SHA-256 3b73e06846ac3421cae9f10cd2c18b1b1041fc1041b901b790ed0cb6d24104c3

**Verdict:** worth shipping experimentally behind the flag, with the changes below. This is from the packet alone; nothing was run.

**Correctness**
1. **Keys lack a graph tag.** `table` and `done` key on `(module index, fn id)`, and `compose` rejects duplicate module names. Same-named revisions are either refused or alias into a self-comparison.
2. **Types compare graph-local IDs.** `a.ret_ty != b.ret_ty` compares record IDs and demands scalar results, so `read.pair` is incomparable and the dropped-field challenge is vacuous. Compare structurally via `shape`.
3. **`graph` feeds `native::pack`.** Keep the reference identity in a separate field, or the archive-equality evidence breaks.
4. **Source recheck uses `path.with_file_name`.** The reference needs its own root.
5. **Equality is same-fuel.** A candidate with a different trip count is extensionally equal but unprovable; report "inconclusive", never "different".

**Ship experimentally**
- **Identity:** a versioned, length-prefixed digest over sources, normalized IR, packets, ordered roots, Lean pin and templates. Today's `identity` is undelimited, includes live `prefix`/`force`/`route`, and hashes `{native:?}`, which is marked non-persistent.
- **Namespace:** keep numeric definitions inside `Live`/`Frozen` Lean namespaces, since proofs already use `ref` as a term. Add injectively encoded aliases only for requested roots, plus one `Live.read.pair_eq`.
- **Command:** `--model-reference PATH [--model-reference-id HEX]`. Each live root appears exactly once on the left, the right side is frozen-only, `ref` is reserved as a module name, and a pin mismatch fails before Lean.

**Negative controls**
- Mutate only the frozen body: equality must fail and archive bytes stay identical.
- Change a guard that only affects failing inputs.
- `a_b.c` versus `a.b_c`, and a live module named `ref`.
- One extra loop iteration.
- A stale `caller.lean` or verdict beside the reference must be ignored.
- Edit the reference mid-build.

**Cost:** the 45 s/64 KiB replay budget is per file and now covers two graphs. Budget per graph and report reference time separately.

**Rust**
- **Shipping:** 0.52–0.54 compares a different producer, method and build. The same source rebuilt gives 0.905–0.915, on fresh only.
- **Matched:** K is at most 1.2% faster than `pair30`.
- **Tuned:** K trails `split` by 0.9–1.8% on vectors, and pooling flips the order, so the gap is layout-sensitive.
- **Workload:** it is a study sum; production tests emptiness.

To beat Rust with the same guarantees:
- Port `split`'s structure as the candidate through this mechanism.
- Benchmark an early-exit emptiness consumer.
- Prove guards once at entry where safe Rust rechecks.
- Measure integrated, under randomized link order.
