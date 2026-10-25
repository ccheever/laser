# S3 runtime interfaces and parallel simulation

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

## Integrated foundation

[observed] The merged coverage and Hoare transport theorems are proved in
`Showcase/FragmentV1Machine.lean` and `Showcase/FragmentV1Hoare.lean`.
The remaining simulation proof holes are enumerated in the session-4 split
below; no definition contains an admitted proof.

## Session 3 authorized repairs

[inferred] (orchestrator) `MachineCompletion` compares final x30 with
`initial.entry.machine.x 30`: a body state may carry a nested BL's live link,
whereas egress restores the saved raw entry link. Public `RefinesAt` retains
raw-entry `linkRestored`; its initial state is the raw entry.

[inferred] `CompileSimulation compiler certificate` names an explicit static
predicate of `p candidate image` and its field requires that certificate after
the compile equality. The concrete syntactic predicate is defined in
`Lower/FragmentV1/Certificate.lean`; parameterization avoids an import cycle
with the frozen data types. It contains no execution-refinement premise.

[observed] Certificate API (session 3): namespace
`Lower.FragmentV1.Certificate`; `LoweringCertificate p candidate image` checks
fieldwise allocation identity, entry offset zero, `EntryShape p`, no lane
locals, no escaping loop exits in while preparations, and `expected p candidate image.poolOffsets = .ok spec` with exact
`intentions`, `nodes`, and `calls` equality. `expected` traverses all functions
and resolves the independently specified recipes. `check` is Boolean,
`check_sound`/`check_iff` expose its Prop. B may prove the concrete check by
kernel `decide`, splitting recipe/label equalities per function if necessary;
`of_resolved` assembles split lowering/resolution equalities;
no generic compile-implies-certificate theorem is required. Use
`CompileSimulation compiler Certificate.LoweringCertificate`.

[observed] `CertificateParts.lean` supplies bounded append/assembly equations.
`CertificateB2.patch` adds two concrete proof modules after B2's source merge;
their checked `ConcreteCertificate.lexer_certificate` supplies the predicate
for B2's `lexerS3`, `lexerAllocation`, and `lexerImage`. The patch keeps this
standalone worktree buildable until B2's modules are available here.

## Session 4: runtime interface v2

[inferred] (orchestrator brief, 2026-10-25) This lane may repair
`Interface.lean`; public `FragmentV1Relation.lean` and
`FragmentV1Machine.lean` remain owned elsewhere.

[observed] `StateRel` now carries `completeControl`, `suspendedControl`, and
`frameShape`/`cellShape`. `ControlContext`'s data definitions live in `Interface.lean`;
`ControlContext.lean` proves the head projections. Current nodes match the
complete rank-erased task list at their structural path. Suspended frames
retain the call's destinations, callee, path and complete saved tail, and tie
the saved LR slot to that same path's return byte. Frame shape identifies the declared locals/results and unique cells/buffer names.
`cellShape` bounds every active binding below `nextCell`, forbids prefilled
unallocated cells, and makes direct cell owners unique across the active stack;
inout aliases retain an ancestor owner. [inferred] These are necessary for
`allocateFrame`/`prepareCall` on arbitrary body states, since allocation neither
clears old cell values nor checks the freshness counter.
Private frame buffers retain the private arena's name, so an arbitrary
runtime frame cannot disguise one as an executable parameter.

[observed] `BindingRel`'s memory alternative requires both `Ty.read = value`
and `mem.readLE target 8 = valueBits value`, with all eight bytes initialized.
The canonical bits use the same home witness as the alias and type clauses.
Active register homes already require canonical `valueBits`. This covers
Boolean 0/1 and zero-extended narrow integers, including indirect homes.
Indirect targets are memory-only ancestor homes of the same declared type.
`olderCallers ir frame` restricts each frame to its own older ancestors; an
inactive caller cannot borrow storage from a younger suspended frame.
`homeStorage` requires every active home slot to be initialized;
memory-only homes remain canonical even when their IR cell is undefined, so
a first narrow assignment preserves canonical high bytes. Register spills for
undefined cells may contain arbitrary bits.

[observed] `DescriptorRel` excludes `.frames`. It still requires descriptors
for every allocated buffer parameter, including an immutable pool forwarded
under a parameter name; only implicit constant descriptors can omit a home.
[inferred] The latter detail is needed because `prepareArg` preserves a
forwarded constant's role while renaming it (`FragmentV1Exec.prepareArg`),
and `Certificate.bufferPart` reads the renamed parameter's descriptor.
For an original program-constant name, `StateRel.constants` also fixes that
name to its own pool region, preventing substitution of a different pool;
forwarded parameter aliases may still retain their original region name.

[observed] `ImagePlacement` now includes
`FragmentV1Machine.PlacementLaws image.toArtifact image.codeWords`, for the
exact prefix consumed by simulation. `Encode.CompatibleCheck` checks
`PoolBytes` for each zipped offset/declaration pair, using bounded byte
indices; `placementCheck_sound` constructs `Compatible` with that same
placement witness. `MachineCompletion` also retains `ReservedConstant fuel
initial`. `Word.Prefix` and prepend composition preserve this monitor.
`completed_run_abi` in `Refinement.lean` identifies the unique externally
completed run and supplies the strengthened `Refines` ABI conjunct.

[observed] The former tail-injection and private-descriptor impossibility
claims were removed. The source injected-tail executions, observation
uniqueness, and raw noncanonical Boolean recipe remain true. Regressions now
prove `HomeObstructions.rejects_noncanonical_binding`,
`DescriptorObstruction.private_ignored` and
`DescriptorObstruction.parameter_descriptor`. Relabeling requires a complete
`ControlContext.Current`, not a head match. The still-true
`PrepExitObstruction` recipe regression remains; the certificate's
`loopPreparationsSupported` clause excludes that case.

## Session 4: parallel proof split

[inferred] The split uses small source transitions, with a proved induction
over arbitrary finite `run` fuel. This replaces mutually dependent statement
and whole-callee summary proofs. Each call transition executes spill,
argument setup, BL and the callee prologue; each nested return executes the
callee egress, caller reload and result copies. Callee body transitions are
handled by the same finite-run induction. A lane may use structured four-exit
induction and `Calls.validated_DAG` internally, but cannot assume another
lane's unfinished simulation theorem.

[observed] All shared statements are in `Simulation/Contracts.lean`, namespace
`Validator.Lower.FragmentV1.Simulation`. `Static p candidate image` contains
validation, allocation identity/validity, exact image placement and the
syntactic `Certificate.LoweringCertificate`. `DataRel` removes only the PC
from `StateRel`. `ExpressionSlice` checks the actual builder execution,
local labels at the actual image offset, pool-label resolution and exact
instruction slice. These are syntactic hypotheses, not execution premises.
`ExpressionCorrect` also requires `EvaluationFrame`: memory and initialization
bits outside the current evaluation slots stay fixed, protecting prepared
callee arguments and earlier return-result slots across later evaluations.
`FrameTransfer` partitions calls, returns and empty task lists from other
source transitions. `StatementSteps`, `FrameSteps`, and `TerminalCorrect`
state the complete step and completion obligations in Lean.

| Lane / owned files | Exact open lemma(s) | Allowed assumptions from other parts | Estimated remaining agent time |
| --- | --- | --- | --- |
| A: `Simulation/Expressions.lean` | `Simulation.expression_correct` | `Static` and the shared contracts; existing proved scalar/memory/Boolean recipe ingredients. No statement/call/boundary oracle. | 2–4 h |
| A: `Simulation/Boundary.lean` | `Simulation.entry_stateRel`, `Simulation.terminal_completion` | Entry uses `Static`, raw `InputContract`, `MachineEntry`, `ArtifactEntryFor`, and `entryStart`; terminal may assume `ExpressionCorrect`. No statement/call oracle. | 1–2 h |
| B: `Simulation/Statements.lean` | `Simulation.statement_steps` | `Static` and `ExpressionCorrect` only. Extract expression slices and structural labels from the certificate; prove loads/stores, assignments, erased steps, branches and all loop exits. | 2–4 h |
| C: `Simulation/Frames.lean` | `Simulation.frame_steps` | `Static` and `ExpressionCorrect` only. Prove alias/frame preservation, setup and result copies. No callee summary or statement oracle; use validated DAG facts as needed. | 2–4 h |

[inferred] Total remaining estimate: 7–14 agent-hours; three concurrent lanes
have an estimated 3–6 hour critical path. These estimates are planning
judgment, not measured proof times. Proof implementation is the next session's
work; only the five named theorems above may contain `sorry`.

[inferred] Keep `Simulation/Contracts.lean` and `Simulation/Assembly.lean`
fixed during the parallel proof pass. Each lane may add helper modules under
its owned `Simulation/Expressions/`, `Simulation/Boundary/`,
`Simulation/Statements/`, or `Simulation/Frames/` prefix; shared statement
changes need an exact interface request to the orchestrator.

[observed] The concrete certificate's large conversions are serial modules
`CertificateLexerParts/Base.lean` and `CertificateLexerParts/F00.lean` through
`F17.lean`, imported in order by `CertificateLexerParts.lean`. They retain
`ConcreteCertificate.lowered00` through `lowered17` and the unchanged
`ConcreteCertificate.lexer_certificate` statement. This bounds peak memory
without changing the image or the certificate predicate.

[observed] `Simulation/Assembly.lean` owns no proof holes.
`Simulation.static_of_compile` derives the static premises from compiler
checks. `Simulation.segment_prefix` derives encoded prefix monitors from a
located safe path and StateRel. `Simulation.finite_run` proves arbitrary
finite-run assembly from `StatementSteps`, `FrameSteps` and `TerminalCorrect`.
`Simulation.compileSimulation compiler` proves
`CompileSimulation compiler Certificate.LoweringCertificate` by applying the
split lemmas. `Simulation.raw_completion` prepends `entry_stateRel`'s actual
ingress. The assembly proof itself is complete; the concrete assembled result
still depends on `sorryAx` until the five split lemmas are proved. Its proof
with explicit step interfaces (`finite_run`) has only the standard kernel
axioms. No headline refinement or lexer termination is claimed here.

[observed] The only B1/B2 compatibility edits are:

- `FragmentV1Encode/Placement.lean`: zipped pool byte checks, a finite
  `PlacementLawsCheck`, and their soundness construction. This repairs the
  merged `introN` failure and supplies the exact shared placement laws.
- `FragmentV1Alloc/PlacementProof.lean`: carry `PlacementLawsCheck` through
  `FastPlacement` and `fastPlacement_check`.
- `FragmentV1Alloc/FastPlacement.lean`: discharge the extra finite field by
  kernel checking the unchanged image.

[observed] No emitted image constructor, words, frozen IR body, or
`lexer_compiles` statement is changed. No commit or index mutation is made.

## Session 4 verification receipt

[observed] 2026-10-25 UTC: the runtime/assembly modules, B2's
`lexer_compiles`, `ConcreteCertificate.lexer_certificate`, C1's twelve-helper
`LexerLeaf.Simple.All` bundle, and all 23 `FragmentV1Rules` modules passed
scoped builds. The concrete compilation and certificate axiom reports contain
only `propext`, `Classical.choice`, and `Quot.sound`. `finite_run` has those
same three; the assembled simulation retains `sorryAx` from the five split
lemmas, as explicitly intended for the parallel handoff.

[observed] Cache qualification: the serial normal-build passes checked the
static B2 chunks through `Encoded`. After the last runtime-only ancestry
correction, `lake --old build <module>` reused those static artifacts and
built the remaining layout/placement/compilation and independent certificate
modules against the final interface. A complete transitive B2 rebuild after
that last correction was not repeated. The compiler, encoder, image data and
public relation/machine sources were unchanged by that correction.

[observed] An integrated temporary Lean gate then re-added the actual proof
bodies as theorem declarations with `Elab.async := false`, forcing kernel
checks in the final environment for `checkerSound`, `encodeRoundTrip`,
`placementSound`, `lexer_placement`, `lexer_compiles`, `lexer_certificate`,
`finite_run`, and `completed_run_abi`. All eight passed. This gate ran with
one Lean thread and a 38,000 MB Lean heap limit. The serial build monitor
sampled process RSS through macOS libproc (`ps` was sandbox-denied); peak
sampled RSS was 24,812,672 KiB, about 23.7 GiB. No process crossed 40 GiB.

[observed] `npm run check` passed (22/22 regression tests; issue formatting;
127 LLP documents, 1,100 references, zero reference/metadata errors).
`git diff --check` passed, as did the explicit unchanged-file check for
`FragmentV1Relation.lean`, `FragmentV1Machine.lean`, and the frozen IR.
New files remain untracked under the lane's no-`git add` instruction; the
orchestrator must rerun repository checks after staging them.
