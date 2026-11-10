# D1 reusable proof library

[observed] Lane `d1-lib`, Studio A, started 2026-11-10 06:41:39 UTC.
[observed] CPU-path proofs completed by 06:52 UTC; (a), (b), (d) by 06:54:48 UTC.
[observed] Reading and proof construction: 13.15 wall minutes in total.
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
| (a) fold/reduce | proved | 31 | 0.5 |
| (b) exclusive scan | proved | 46 | 1.0 |
| (d) bounded window | proved | 28 | 0.5 |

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
[inferred] (a), (b), (d), (e), (c), (i), (f), (j), (k) have no statement-level
proof obstacle beyond the bookkeeping reported above.
[observed] No extra dependencies or prohibited proof tactics were added.
[observed] Proof files total 680 lines, plus 15 for (k) and two root imports.
[observed] Every proof file is below 1,500 lines. All eleven lemmas are proved.
[observed] `LEAN_NUM_THREADS=6 lake build` passes (51 jobs in total).
[observed] Final `npm run check` passes: 22/22 regressions, refs and metadata clean.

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
'Derive.Proofs.lemma_a' depends on axioms: [propext, Quot.sound]
'Derive.Proofs.lemma_b' depends on axioms: [propext, Quot.sound]
'Derive.Proofs.lemma_d' depends on axioms: [propext, Quot.sound]
```
