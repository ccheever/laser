# Literal V2 update

[observed] The current V2 definition is literal IR. Its exact checked compilation
and certificate need no `CallerNormalForms` premise; generator/hash agreement
is checked only during elaboration. The canonical assembly needs only five
semantic row families. Current provenance, proof boundary and residuals are in
[S4Shape/V2/V2-QUOTE-NOTES.md](S4Shape/V2/V2-QUOTE-NOTES.md); session evidence below
retains its original construction context.

# Session 2 update

[observed] The obstruction below applies to historical table-based V only.
V2 (`all-no-inline-range`) adds no pools, carries F's entire entry record, and
has building proofs in `S4Shape.V2.Boundary` for every canonical entry conjunct.
The new canonical assembly and remaining rows are recorded at the top of SPLIT.md.
[inferred] RefinesVia is not adopted (orchestrator, session-2 brief).

## Which frame equality is required

[observed] Canonical `FragmentV1Machine.Artifact` has no frameBytes field, so
`Compatible` does not itself equate a manifest frame numeral with F's. The
canonical theorem does use F's footprint in `privateFrameRegion`,
`InputContract`, `MachineEntry`, `ArtifactEntryFor` and the ghost lift/safety
snapshot. `ImagePlacement`/`PlacementCheck` separately requires the compiled
image's frameBytes to equal its own compiled program's entry.frameBytes.
`FrameCheck` only requires each slot frame's end to be at most that extent.
Sources: FragmentV1Machine.lean (Artifact, ArtifactEntryFor, Refines),
FragmentV1Relation.lean (regions/entry), FragmentV1Encode/Placement.lean and
FragmentV1Alloc/Allocation.lean.

[inferred] For this proof route, carry F's entire entry record in V2, rather
than introduce a new larger-frame simulation transport. This gives identical
contract regions, ghost initialization/snapshots and raw contractual ingress;
it adds no caller assumption beyond canonical F. The compiler reserves that
IR extent in the manifest and emits the same V2 instructions, with no padding
instructions or compiler modification. `V2.allocation_fits` proves the planned
slots fit. `V2.image_frame_bytes` pins the actual image to 25,904 bytes.
The distinct local-cell/root-entry preparation still requires `EntryTransport`;
entry-predicate equality alone does not prove that row.

# S4 shape: consumed facts, before proofs

[observed] Analysis recorded at session start, before adding any proof. Sources:
`validator/Validator/S3.lean`, `S3/{Source,Compilation,Memory,Raw}.lean`,
`Showcase/{FragmentV1Relation,FragmentV1Machine,LexerS3}.lean`,
`Lower/FragmentV1/{Refinement,Simulation/Assembly}.lean`, and SHAPE.md's
"Exact prospective refinement obligations and price".

[observed] `lexer_encoded_refines` consumes exactly the following IR facts:

| Fact | Use | Route to V |
|---|---|---|
| `lexerS3_programContract` | Refines's first conjunct; compiler validation / entry preparation | Prove V.validate and EntryShape directly; inherit numeric/layout clauses by equality. Function rewriting is not validation-preserving by definition. |
| `source_completion` | Finite F run, checked observation, AccessSafe, ImmutablePreserved from InputContract alone | Derive V completion from exact local refinements and frozen call-site entry predicates; existing loose summaries alone cannot establish equal outputs. |
| `RootSplit.Init.entry_config`, `entry_start` | Canonical prepared root frame and StateRel ingress | Prove V's entry directly: locals and nextCell differ. Relate public inputs to frozen entry modulo private-cell renaming. |
| InputContract / MachineEntry | Caller byte agreement, capacity, padding, initialization, regions | Need explicit two-program entry transport. V has two extra immutable pools and a changed private frame. Cannot reuse F's entry predicate verbatim. |
| `lexer_compiles_with`, certificate, checkerSound, placementSound, encodeRoundTrip | Static simulation, pools, frame and word layout | Direct split kernel compilation and syntactic certificate for V; reuse generic soundness proofs unchanged. |
| `lexer_compatible` | Exact pool names AND bytes; placement laws | Direct for V, impossible for F with V's unmodified compiled image: pool-name lists differ. |
| `lexer_coverage` | Universal simultaneous image/caller coverage | Prove directly for V: despite its name, universal_coverage is specialized to lexerS3 and its single threshold pool. Frozen caller-visible fields agree; three-pool placement needs a new sibling proof. |
| `input_contract_of_regions`, `stateRel_with_memory` | Allow IR/raw memories to differ outside contractual regions | Generic StateRel bridge reuses V; F-specific input_contract_of_regions must be ported or replaced by explicit transport. |
| F AccessSafe | Prefix monitoring of actual IR accesses | Supplied by S3 for F. V safety must be established by the local proof, including table reads, not inferred from equal final observation. |
| F ImmutablePreserved | Every immutable source/pool/image byte | Supplied by S3 for F. V requires preservation for both new tables as well. |
| completed_run_abi | ABI for all completed raw runs | Reuse generic lowering's MachineCompletion and determinism; no new IR ABI assumption. |

[observed] S3's withFrameBytes adaptation preserves step/run because those
ignore entry.frameBytes. It does NOT preserve entryRegions, InputContract,
entryInitialized, or canonical root allocation by reflexivity. Existing
accessSafe_withFrameBytes only handles an extension, with nonwrap, and only
unchanged functions/constants. V requires a separate frame/pool transport.

## Literal headline obstruction

[observed] `Refines F image` includes `Compatible image F` as a static conjunct.
Compatible requires `image.poolOffsets.map name = F.constants.map name`.
F has only `$threshold`; V retains that pool and appends `$shapeClassTable`
and `$shapeLetterTable`. PlacementSound for successful compilation fixes all
three names. Therefore the exact requested headline cannot hold under the
existing canonical Refines, independently of any local refinement proof.
It is not an open proof row. A sibling two-program relation can retain F as
observation specification and use V solely for physical deployment. No frozen
source or canonical predicate will be edited, and no shadowing of Refines is
permitted. The proposed relation remains unratified; no user answer was received during
this session. The literal target is refuted instead of admitted.

## Orientation pack

[inferred] Scope is this sibling package only. Governing LLP: 0002.003,
current Draft, sections 11.5, 11.7, 11.8 and 3.1/3.3/3.4; foundation empty.
The exact frozen program remains the observation specification; private
cells/fuel may differ; every public byte and initialized bit must agree.
No design ratification, additional gate or changed trusted base is claimed.
Likely documentation update: SPLIT.md plus session report in this package.
Hand-off: none; incompatible public relation is reported explicitly.
