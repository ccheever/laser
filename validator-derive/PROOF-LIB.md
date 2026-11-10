# D1 reusable proof library

[observed] Lane `d1-lib`, Studio A, started 2026-11-10 06:41:39 UTC.
[observed] CPU-path proofs completed by 06:52 UTC; optional schedule proofs follow.
[observed] Frozen statements (a)–(j) and JSON files are unchanged.

| Lemma | Status | Lean lines | Wall minutes |
|---|---|---:|---:|
| (h) blocked refinement | proved | 305 | 6.0 |
| (e) packed scan | proved | 14 | 0.2 |
| (c) staged composition | proved | 14 | 0.2 |
| (i) simulation | proved | 12 | 0.2 |
| (f) lane packing | proved | 39 | 1.5 |
| (j) valid mask | proved | 13 | 0.2 |
| (g) compaction | proved | 114 | 1.2 |
| (k) packed OR | proved | 40 + 15 statement | 0.5 |
| (a) fold/reduce | pending | 0 | 0 |
| (b) exclusive scan | pending | 0 | 0 |
| (d) bounded window | pending | 0 | 0 |

[inferred] Per-lemma times estimate wall intervals, including local checking;
initial reading, shared integration and final checks are separate.
[observed] (h)'s count includes `Trace.lean`, `BlockData.lean`, `Blocked.lean`;
(g) is a separately charged dependency. Other rows count their whole proof file.
[observed] No false statement or missing premise found.
[inferred] (h) is harder because serial output uses `Array Nat` while bulk
output uses `Array (BitVec 32)`, and the block driver addresses the original
array instead of recursing over a suffix. `Trace` and `BlockData` bridge these.
[inferred] (g)'s reverse/CLZ loop needs a decreasing set-lane list invariant;
this is implementation proof work rather than a statement problem.
[observed] No extra dependencies or prohibited proof tactics were added.

[observed] Output of `lake env lean Derive/Proofs/Axioms.lean`:
```text
'Derive.Proofs.lemma_h' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Proofs.lemma_e' depends on axioms: [propext, Quot.sound]
'Derive.Proofs.lemma_c' does not depend on any axioms
'Derive.Proofs.lemma_i' does not depend on any axioms
'Derive.Proofs.lemma_f' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Proofs.lemma_j' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Proofs.lemma_g' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Proofs.lemma_k' depends on axioms: [propext, Classical.choice, Quot.sound]
```
