# D1 integrated proof

[observed] Unconditional theorems in `Derive/Json/Proofs/Final.lean`:

- `Derive.Json.Proofs.headline : Derive.Json.headline` — `∀ input : List Byte, input.length ≤ maxLength → blockModel input = reference input`.
- `Derive.Json.Proofs.headlineFast : Derive.Json.headlineFast` — `∀ input : List Byte, input.length ≤ maxLength → blockModelFast input = reference input`.

[observed] Here `Byte`, `maxLength` and `reference` are in `Derive.Json`,
and both block models are in `Derive.Json.Block`; `maxLength` is 64 MiB.

[observed] `Derive/Json/Proofs/Axioms.lean` prints:
```text
'Derive.Json.Proofs.headline' depends on axioms: [propext, Classical.choice, Quot.sound]
'Derive.Json.Proofs.headlineFast' depends on axioms: [propext, Classical.choice, Quot.sound]
```
[observed] The same audit covers `packedOr_of_library` with exactly these axioms.
No frozen statement or definition changed; `Diagnostic.lean` stays unimported.

[observed] `PackedOr.lean` derives the list/mask statement in `Needs.lean`
from `Derive.Proofs.lemma_k`: turn the length-64 list into a vector, use
`lemma_f` and bit extensionality to identify its pack with the given mask,
then commute Boolean OR. Both packed-OR statements are unchanged.
[observed] Mechanically moved the 48-line `StageFacts.lean` module into
`Derive/Proofs/`: five helpers, including three `Stage.outs` list lemmas.
Its 39-line theorem block is unchanged; only imports, namespace and comment differ.

[observed] Costs below use whole-file Lean lines, including comments/blanks;
reuse columns describe present dependencies, while rows retain original lane charges.
`NOTES.md` reports 40 min; `PROOF-LIB.md` 13.15; `PROOF-KERN.md` 19.63.
Statement lines were counted at `1f41141f`; proof counts match those records.

| Phase | Lane minutes | Reusable Lean | Per-kernel Lean | Harness/root Lean | Total Lean |
|---|---:|---:|---:|---:|---:|
| Statements/models/harness | 40.00 | 317 | 462 | 309 | 1088 |
| Library, including (k)'s statement | 13.15 | 695 | 0 | 2 | 697 |
| Kernel, including moved helpers | 19.63 | 48 | 691 | 1 | 740 |
| Integration | 6.33 | 0 | 48 | 0 | 48 |
| **Production total** | **79.11** | **1060** | **1201** | **312** | **2573** |

[observed] The separate, unchanged kernel diagnostic adds 71 Lean lines:
**2644 lines including diagnostics**; its time is inside the kernel window.
Integration adds 24 lines of final theorems, 20 of OR adaptation and 4 audit lines.
[observed] Integration timing: 2026-11-10 07:09:45–07:16:05 UTC = 6.33 wall min
(Studio A, through final verification/record; publication follows; 45-minute box).
[inferred] Reusable line counts indicate generic definitions/proofs, not measured
savings on a second kernel. Historical stage notes remain historical snapshots.

[observed] Validation: `LEAN_NUM_THREADS=6 lake build` passes;
root `npm run check` passes (22/22 regressions, references/metadata clean).
[observed] Full `LEAN_NUM_THREADS=6 ./diff.sh` passes (exit 0): 73,050 cases,
43,198 accepted / 29,852 refused, zero reference/general/fast-model disagreements.
All executable obligations pass, including O9 on 20,000 blocks, both variants.
The stage-1 words agree on all 36,911 valid-UTF-8 cases; among 36,139 other
inputs, 1,189 disagree, all containing 0xFF (the known whitespace-table mismatch).

[inferred] Review first: the frozen reference/headline and the 64 MiB bound;
then `Final.lean`'s hypothesis discharge, the packed-OR adapter, and O9's
fast-path carry relation. These theorems cover the Lean block models;
the stage-1 machine words still need their own refinement theorem.
[observed] Both branches are parents of merge `3a5ed1c4`; all changes stay
inside `validator-derive/`.

## Corrections after review — 2026-11-10

[observed] Two blind reviews of `d4cdb98b`
([Claude](../llp/reviews/0006.043.000-derivation-program.d1-proof.opus.md),
[xAI](../llp/reviews/0006.043.000-derivation-program.d1-proof.grok.md)) found the
result sound and this record's costs understated. Added by the orchestrating agent;
the text above is unchanged.

- **Time.** 19.63 minutes is the per-kernel lane's time to its last proof
  (06:41:38–07:01:16Z). `PROOF-KERN.log` runs on to the diagnostic at 07:04:03Z and
  validation at 07:06:52Z, so the lane took about 25.2 minutes to validation. The
  sentence above that puts the diagnostic "inside the kernel window" is wrong. The
  79.11-minute total is authoring time. It leaves out the lanes' validation tails,
  both review rounds and the orchestration. None of this approaches the 135-minute
  cap.
- **The frozen route was replaced, not proved.** `blockDerivation` in
  `Derive/Json/Statement.lean` (O9 from (c), (e), (f), (i), (j)) is never proved. O9
  needed the added statement (k) and five helpers nobody planned, three of them list
  inductions over staged outputs. They are generic over `Stage` and were moved to
  the library, but the per-kernel lane had to find them.
- **(k)'s form.** `Derive/CertK.lean` is stated over `Bulk.pack`; a real kernel's
  masks are built by algebra and needed the adapter in
  `Derive/Json/Proofs/PackedOr.lean`. A second kernel would repeat that adapter
  unless the `Needs.lean` form moves into the library.
- **Stale names.** The audit block in `PROOF-KERN.md` still lists the `outs_*`
  helpers under `Derive.Json.Proofs`; they now live in `Derive.Proofs`.
- **What this does not show.** Reuse on a second kernel is unmeasured, and (h)'s
  padding premise probably does not fit UTF-8. The monoid certificates and the
  length bounds are on no headline's proof path. The 19.63 minutes exclude the
  per-kernel design (stages, certificates, the block relation, O1–O10), which was
  done in the 40-minute statement phase.
