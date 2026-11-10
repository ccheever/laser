# D1 per-kernel proof record

[observed] All O1–O10, O1′ and both headlines proved against frozen statements.
The headlines take library (c), (e), (f), (h), (i), (j), and packed OR (k) as hypotheses.
`Needs.lean` states exactly the entering-flag packed OR bridge; no library proof is assumed as an axiom.

| Result | Status | Method | Lean lines | Wall min | Diagnostic |
|---|---|---|---:|---:|---|
| O1 | proved | `rfl` | 1 | 0.05* | — |
| O1′ | proved | `rfl` | 1 | 0.05* | — |
| O2 | proved | constructors, Boolean cases, `simp` | 37 | 1.10* | — |
| O3 | proved | length-one list cases | 10 | 0.18* | — |
| O4 | proved | adder carry equations, mask algebra, Boolean cases | 137 | 3.07 | closes, 0.443 s |
| O5 | proved | six doubling identities, adjacent-bit equations | 67 | 4.73 | closes, 0.596 s |
| O6 | proved | shift-bit simplification | 9 | 0.55* | — |
| O7 | proved | kernel `decide` | 1 | 0.40* | — |
| O8 | proved | Boolean cases, kernel `decide` | 4 | 0.10* | — |
| O9 | proved, both variants | staged simulation, packed scans, OR bridge, fast-path split | 380 | 7.38 | — |
| O10 | proved | projections, `simp` | 12 | 0.25* | — |
| headline | proved from library | instantiate blocked refinement | 29 | 0.90* | — |
| headlineFast | proved from library | same derivation, fast block theorem | 6 | 0.50* | — |

[observed] `PROOF-KERN.log` contains UTC `date` checkpoints. Inclusive proof window:
2026-11-10 06:41:38–07:01:16Z = **19.63 / 135 lane-minutes**, 115.37 unused.
[inferred] Table work allocation totals 19.27 min plus 0.37 reading/setup (rounding).
[observed] O4 closed before its 45-minute checkpoint.
[inferred] *Individual cheap-row and headline times allocate shared measured batches:
cheap 2.68 min; headlines/audit 1.40 min. These were not individually isolated.
[observed] O5's first success log was premature; its final check is the 06:49:25Z boundary.
[observed] Row lines include attributed helpers; 739 production Lean lines total,
including common imports, namespaces and the 25-line audit. Diagnostic is separate.

[observed] No JSON-specific induction over input histories was needed. O4 and O5 use none.
O9 uses generic `Stage.outs` list inductions for length, take and indexed output;
these contain no JSON definitions or invariants, and all their cost is charged here.
[inferred] The stop rule did not fire: the kernel glue is applications and finite algebra.
Hardest was O9's list/index plumbing and the stale scalar carry in the fast path.
O5's flat AC normalization timed out; six small doubling identities avoided that cost.

[observed] Diagnostic times include independent Lean startup and word-to-scan wrappers.
Both `bv_decide` proofs add their own native solver axiom; neither is imported by any other file.
The complete diagnostic file checked in 0.590 s; asynchronous `#time` output is not wall time.

[observed] Axiom audit below covers every exported proof, including private dependencies transitively.
```text
'Derive.Json.Proofs.staging' does not depend on any axioms
'Derive.Json.Proofs.emission' does not depend on any axioms
'Derive.Json.Proofs.monoids' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.window' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.escape_scan' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.prefixXor_scan' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.predecessor' depends on axioms: [propext, Quot.sound]
'Derive.Json.Proofs.lanes' depends on axioms: [propext, Quot.sound]
'Derive.Json.Proofs.padding' does not depend on any axioms
'Derive.Json.Proofs.block_of_library' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.finishing' depends on axioms: [propext]
'Derive.Json.Proofs.headline_of_library' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.headlineFast_of_library' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.prefixXor_telescopes' depends on axioms: [propext, Quot.sound]
'Derive.Json.Proofs.fill_get' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.outs_length' depends on axioms: [propext]
'Derive.Json.Proofs.outs_take' depends on axioms: [propext]
'Derive.Json.Proofs.outs_get' depends on axioms: [propext]
'Derive.Json.Proofs.range_getD_take' depends on axioms: [propext, Quot.sound]
'Derive.Json.Proofs.packed_fold' depends on axioms: [propext, Quot.sound]
'Derive.Json.Proofs.block_general_of_library' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.block_fast_of_general' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.headlines_from_obligations' depends on axioms: [propext, Quot.sound]
```

[observed] Validation: `lake build`, the 45,322-case generated differential, and root `npm run check` pass.
[observed] Remaining work for integration: supply the proved library statements and reconcile (k).
