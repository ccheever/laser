# S3 first interface freeze

[inferred] Lane A, 2026-10-25 UTC; interfaces only, integration-branch proof holes
are explicitly enumerated below. Source: `showcase/LOWERING.md` §§1, 3, 5–7, 9.
All namespaces below start with `Validator`.

## Files and consumers

- `Showcase/LexerS3.lean`, namespace `Showcase.FragmentV1`: `lexerS3` is exactly
  `LaserFragment.program` with `entry.frameBytes := 25904`. Alignment stays 8.
  `lexerS3_frozen_fields`, `lexerS3_validate`, `lexerS3_step`, `lexerS3_run`,
  `lexerS3_programContract` are proved. B/C/D consume these. The Lake
  `LexerFrozen` library imports the existing IR files, including `ZContract`;
  there is no second authoritative program or repeated S3 contract evaluation.
- `Showcase/FragmentV1Machine.lean`, namespace
  `Showcase.FragmentV1.FragmentV1Machine`: `Artifact`, `PoolOffset`, `State`,
  `Snapshot`, `lift`, `step`, `run`, `model`, `Placed`, `ArtifactEntryFor`,
  `ArtifactEntry`, `ABIFrame`, `CallerValid`, `SameCaller`, `Overlay`,
  `Compatible`, `Coverage`. `step_projection`, `run_projection`, and
  `entryCoverage` are proved. D consumes these for the headline and raw-run
  corollary. `model` takes exactly words, entry offset, bitmap, pool offsets.
  `ArtifactEntry` specializes `ArtifactEntryFor` to `lexerS3` and its 25,904
  bytes. Private frame bases are 16-byte aligned (the manifest ABI); this
  implies the program's unchanged 8-byte alignment.
- `Showcase/FragmentV1Relation.lean`: `RefinesAt` is verbatim. The repaired
  `Showcase.FragmentV1.Refines` lives in `FragmentV1Machine.lean` and conjoins
  `ProgramContract`, universal `Coverage`, and refinement under fixed
  `MachineEntry` plus `ArtifactEntryFor`. The model retains `entryCoverage`.
- `Showcase/FragmentV1Hoare.lean`, namespace `Showcase.FragmentV1.Hoare`:
  `Assertion`, `Posts`, `StepTriple`, `RunTriple`, `Triple`, `Segment`,
  `FunctionSummary`, `RootSummary`. C implements all 16 helper summaries in
  `Showcase/LexerLeaf/`; D implements scan_line/root in `Showcase/LexerCore/`.
  Helpers use `FunctionSummary` (scope-local return/break/continue);
  `RootSummary` includes the actual final return transition. `Segment` stops
  before executing a scope-local transfer; its postcondition sees that state.
  `run_consequence`, `run_prefix`, `skip_rule`, `call_rule`,
  `call_summary_rule`, `loop_rule` are proved.
  Existing `FragmentV1Lemmas` supplies nearest-exit and call-return laws.
- `Lower/FragmentV1/Interface.lean`, namespace `Lower.FragmentV1`:
  `Image`, `Home`, `DescriptorHome`, `FunctionFrame`, `NodeBoundary`,
  `ControlPoint`, `AllocationCandidate`, `StateRel`, `BindingRel`,
  `DescriptorRel`, `SavedLinkRel`, `CallBoundary`, `CompileError`, `Compiler`,
  `AllocationValid`,
  `CheckerSound`, `EncodeRoundTrip`, `ImagePlacement`, `PlacementSound`,
  `MachineCompletion`, `CompileSimulation`, `compile_simulates`.

## B: executable lowering, allocation, encoder

[inferred] Implement a `Compiler` record in `Lower/FragmentV1Alloc/` and
`Lower/FragmentV1Encode/`: `compile`, `compile_with`, `check`, `checkedEncode`.
The exported `compile`/`compile_with` are record projections with an explicit
compiler argument; there is no placeholder executable or opaque constant.
Prove `CheckerSound`, `EncodeRoundTrip`, `PlacementSound` for that record.
A implements `CompileSimulation` for B's record in phase 2; its
`compile_simulates` field consumes those three static guarantees and has the
IR-completion/AccessSafe/StateRel premises in LOWERING §3. It is a proof
signature, not an asserted theorem for arbitrary unverified implementations.
B constructs `lexerImage : Image`, proves compilation and the literal words
identity, then exports the shared manifest and independent literal serialization.
`Image.toArtifact` (also a coercion) feeds the concrete machine/entry predicates.
`codeBitmap` has one bit per word; `NodeBoundary.code` offsets are image-relative.
Every home/descriptor/temp/result/LR offset is relative to its function frame;
`FunctionFrame.offset` is relative to x6. Header offsets are relative to x6.

## C/D: semantic and word proofs

[inferred] C/D consume frozen `F0000`–`F0017Z` terms without editing their bodies.
Use `lexerS3` directly or the transport below. C's summaries must be universal,
with actual call-site preconditions discharged by D. A owns ingress and generic
simulation in phase 2; callers of D's headline supply raw contractual entries,
never `StateRel` or initialized homes. D instantiates `Refines`, coverage and
`ABIFrame`, builds the package in `Validator/S3.lean`, and projects its run to
`Arm64.run` using `run_projection`. No phase-1 theorem claims lexer totality.

## E: image packaging and deployment evidence

[inferred] E consumes `Image`'s `words`, `codeWords`, `codeBitmap`, `entryOffset`,
`poolOffsets`, `frameBytes`, `frameAlign`, plus B's export in
`showcase/lexer/arm-d/image/lexer-image.json` (format `laser-arm64-image-v1`).
The JSON `pools` array serializes `poolOffsets`; JSON `threshold` names the IR's
`$threshold` pool. Offsets/bytes are identical. Keep an explicit
`codeBitmap` only for a nonprefix image. Export frameBytes=25904/frameAlign=16;
entry x0–x6 and result x0–x2 follow `MachineEntry`/`observeChecked`.
B owns frozenProgramHash/relationHash/machineHash/wordsSha256 export; hashes
identify artifacts, full equality checks all code/pool/padding bytes.
E owns writer/extractor/adapter and full linked/loaded-image comparison in
`showcase/lexer/arm-d/`, consuming B's independent literal serialization.

## Deferred theorem proofs (`sorry` inventory)

- A, phase 2: `FragmentV1Machine.universal_coverage` in
  `Showcase/FragmentV1Machine.lean`. Covers arbitrary valid source/padding,
  capacity and initial public writable bytes via overlay, plus every valid
  UTF-8 content at every length, including zero. Frames are private placement;
  `SameCaller` preserves source/tokens/refusals/scratch and their byte contents.
- A, phase 2: `Hoare.lexerS3_transport` and `Hoare.lexerS3_triple_transport` in
  `Showcase/FragmentV1Hoare.lean`.
  Transport run/four-exit predicates, safety and immutable regions over the
  proved identical step/run behavior. Entry predicates must ignore the unused
  private descriptor; no equality of the two entry configurations is claimed.

[observed] These are the only phase-1 proof holes; no definition contains one.
B's guarantees and A's simulation are Prop signatures, not axiom declarations.
