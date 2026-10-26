# Literal V2 integration update

[observed] V2 now uses quoted literals for all four changed functions and the
same fourteen frozen functions, constant list and complete entry/frame.
`CallerNormalForms` is proved by reflexivity. Compilation and the lowering
certificate are unconditional; the canonical assembly has the exact type
`SemanticRows → Refines lexerS3 shapeImage.toArtifact` (five semantic fields).
The three `ScanProgress.CodeRows` syntax certificates are closed. Generator
identity, the fixed IR hash and the measured base-image words are build checks,
not theorem premises. The abandoned table-variant admission scaffolds and their
exclusive wrappers are deleted. See
[S4Shape/V2/V2-QUOTE-NOTES.md](S4Shape/V2/V2-QUOTE-NOTES.md) for current statements,
remaining smaller rows, provenance, verification and API changes. The session
records below describe their historical definitions/status, including retired
`port_eq_export`, static hypotheses and now-deleted table scaffolds.

# S4 shape session 2: canonical V2 split

[inferred] This section supersedes session 1 below. RefinesVia was rejected by
orchestrator direction in the session-2 brief; it is retained only as historical
evidence, outside the new default target. The intended final statement remains:

```lean
theorem lexer_shape_refines : Refines lexerS3 shapeImage.toArtifact
```

[observed] V2 lives in `S4Shape.V2`; `shapeProgram` is kernel-equal to experiment
`shape "all-no-inline-range"`. It changes the same four functions as V, retains
the original constant list byte-for-byte, and retains the complete frozen entry
record. The fixed S2 IR, canonical predicates, compiler and S3 theorem are unchanged.

## Frame answer

[observed] `V2.entry_eq`, `regions_eq`, `initialized_eq`, `input_contract_eq`,
`machine_entry_eq` and `artifact_entry_iff` prove equality/iff of every relevant
canonical ingress field. The measured allocation ends at byte 19,872. V's
19,888-byte private extent included 16 instrumenting bytes; these were never
additional allocated homes. V2 carries F's 25,904-byte frame size in its IR.
`V2.contractual_frame_bytes` proves that value.

[observed] No compiler padding instructions are required. `FrameCheck` in
`validator/Validator/Lower/FragmentV1Alloc/Allocation.lean` checks each frame's
end **≤** the program's contractual frame extent, rather than equality.
`FragmentV1Encode/Layout.lean` constructs image.frameBytes from
request.program.entry.frameBytes. The unchanged compiler successfully compiled
V2 with this larger extent. The remaining slot-allocation/certificate proof is
part of the explicit static rows; no numerical allocation equality is assumed
by the frame/entry transport proofs.

## Canonical assembly

[observed] `V2.canonical_transport` proves that canonical `Refines V2 image`
and `SameEntryObservation` imply canonical `Refines lexerS3 image`. The frozen
witness uses exactly the **same** `a,m`, without relocating F's frame or changing
caller bytes. All actual machine runs, prefix safety, return, SP/link, immutability
and ABI clauses are retained. Canonical coverage follows directly from F's
unchanged `universal_coverage`; `coverage_of_compatible` also transports it to V2.
There is no separate three-pool coverage row and no new public relation.

[observed] `V2.substitution_and_composition` is the concrete session-1
composition argument specialized to identical entries. It provides V2 completion
without an execution hypothesis, and uses interpreter determinism to handle
any successful V2 run. Local substitutions remain inside scan/root rows.
`V2.lexer_shape_refines_of_rows` is a proved assembly over `StaticRows` (compilation, certificate, paired entry) and
`SemanticRows` (six scan/root rows). The closed emit and ident proofs are instantiated inside it, not passed as open row hypotheses. Its conclusion has exactly the intended canonical form; its
remaining row hypotheses are explicit. It is not the parameter-free headline.
No new `sorry`, `axiom` or `native_decide` is used. The sibling default target is now `S4Shape.V2.Axioms`; the historical proposal is outside its closure.

[observed] `V2.Compatibility` also closes compatibility and universal coverage
directly for the actual V2 quoted image, independently of the compile row. It
checks the retained threshold bytes and full bitmap/placement metadata in the
kernel. These are positive canonical conjuncts, not merely pool-name equality.

[observed] `V2.allocation_fits` in Frame.lean proves the actual
planned allocation is at most 25,904 bytes without reducing optimizer output:
compaction filters locals, preserving params/results, and frame-budget arithmetic
is monotone. `V2.Placement` proves the actual image carries frameBytes=25904 and
frameAlign=16. Thus both the IR and the image reserve F's frame; actual slots
provably fit. Whole allocation validity remains part of compilation, not a frame
size assumption.

[observed] All 13,750 code instructions are kernel-checked in 27 encoding blocks;
`shape_encoded` assembles exact code words. `words_code_pool`, decode-prefix,
reserved registers, node/call extents and the full placement checker are closed.
These are completed compilation subrows, not a claim that whole compilation is
closed. The source-to-intentions lowering, allocation check and label resolution
remain in `compiles`.

[observed] `V2.EntryMemory` proves source entry is unchanged except for its memory
function when the initial memory changes. `V2.shape_ingress` reuses S3's generic
`Simulation.entry_stateRel`, the canonical same-region memory bridge, and restores
the caller's exact IR memory. It takes only successful compilation and the
existing lowering certificate; ingress is no longer an independent open row.
`program_contract_of_compile` likewise derives validation from compiler soundness
and combines it with the closed EntryShape/field transport. This removes a
redundant contract hypothesis; proving compilation still requires actual validation.

[observed] `V2.shape_layout_resolved` closes raw layout over the actual resolved
instructions/nodes/calls; `shape_no_lanes` closes the executable scalar-subset
check. `V2.CompilationRows` exposes the four remaining compilation subrows and
`shape_compiles_of_rows` is a proved assembly using the unchanged compiler.
Its symbolic state is shared by lowering and resolution, so witnesses cannot
come from different programs or lowerings.

| Exact compilation subrow | State | Remaining lane-minutes |
|---|---|---:|
| `validated : shapeProgram.validate = .ok ()` | open | 45–90 |
| `allocationChecked : check shapeProgram shapeAllocation = .ok ()` | open; frame bound already proved | 10–30 |
| `lowered : lowerProgram shapeProgram shapeAllocation = .ok symbolic` | open, 18 bounded function checks | 30–75 |
| `resolved : resolveSymbolic shapeProgram symbolic = .ok shapeResolved` | open, bounded labels/instructions/nodes/calls | 30–75 |
| `shape_layout_resolved`, `shape_encoded`, `shape_placement`, `shape_no_lanes` | closed | 0 |

## Exact rows and estimates

[inferred] Remaining estimates are lane-minutes. Statement abbreviations are
defined in `V2/{Local,FunctionSplit,RootSplit,Composition,Attempt}.lean` and retain
the exact frozen call-site predicates, cells, byte initialization and footprints.
Every progress/value/memory family shares the same actual execution witnesses.
The statuses below are updated only after a successful targeted build.

| Row / precise statement | Status | Estimate |
|---|---|---:|
| `emit_refines : V2.EmitRefines` | closed; session-1 symbolic execution/models reused | 0 |
| `ident_refines : V2.IdentRefines` | closed; actual range loop and frozen exact first-stop summary | 0 |
| `scanProgress : EmitRefines → IdentRefines → Completes fn_934 shapeScan ScanPre` | open | 60–150 |
| `scanValues : EmitRefines → IdentRefines → ValuesAgree fn_934 shapeScan ScanPre` | open | 60–150 |
| `scanMemory : EmitRefines → IdentRefines → MemoryAgrees fn_934 shapeScan ScanPre scanWritesFor scanMutable` | conditional on three subrows (`ScanMemory/Assembly.lean`) | 110–285 |
| `rootProgress : EmitRefines → ScanRefines → RootCompletes` | interface repaired (started root); conditional on three replay subrows (`Root/Progress.lean`) | 120–255 |
| `rootValues` | removed; derived from rootMemory (`RootValues.lean`) | 0 |
| `rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees` | interface repaired (started root); conditional on six subrows (`RootMemory/Assembly.lean`) | 115–240 |
| `ProgramContract shapeProgram` | proved from successful compilation plus closed EntryShape | 0 |
| `validated : shapeProgram.validate = .ok ()` | open compilation subrow; included in compile estimate | 45–90 |
| `compiles : compiler.compile shapeProgram = .ok shapeImage` | open; validation/allocation/lowering/resolution remain, encoder/placement closed | 115–270 |
| `certificate : LoweringCertificate shapeProgram shapeAllocation shapeImage` | open | 15–45 |
| `entry : V2.EntryTransport` | closed from compilation (`Entry.lean`); field removed from `StaticRows` | 0 |
| `shape_ingress (compiled) (certificate) : Ingress shapeProgram shapeImage` | closed from the existing compile/certificate rows | 0 |

[observed] The old table ident is not asserted to refine V2 by constructor equality.
Reusable pieces are frozen first-stop existence/uniqueness and exact frozen
execution, generic source/at-call machinery, the read-only loop/annotation
argument, flat emit's symbolic execution/models and concrete composition.
V2's new byte comparisons and actual loop execution have their own closed proofs.
Unchanged `vendor_end` still calls changed ident_end; scan/root substitution
must cover that context and all frozen helper call-site predicates.

[inferred] One-hour residual estimate: approximately 8–21 lane-hours across nine independent rows (session 2). After the session-3 row lanes, seven rows remain open or conditional; root values and entry are closed. Validation remains an explicit compilation subrow; it is not counted twice.
The range measurements and same-frame/same-pool choice remove the known static
obstruction; they do not by themselves close the source or compilation rows.

---

# Historical session 1: exact proof split

[inferred] Draft, Codex lane sc-s4sp, 2026-10-25. The session brief authorizes
this sibling package and explicitly permits named `sorry` rows on this branch.
The canonical frozen program and S3's audited sources remain untouched.

## Boundary decision and identity

[inferred] Historical session-1 permissions and proposals below do not apply to session 2. RefinesVia is rejected and no new admissions are permitted.

[observed] `S4Shape.port_eq_export` kernel-checks the namespace-local
port against the original `ShapeRewrite.shape "all-no-inline"` constructor.
Runtime UTF-8 `reprStr` serialization, with no added newline, has SHA-256
`37b8e2966ef98e123afd14862b8f1e9af649e2b0af0a21b621753129823712a3`
for both definitions. There are 18 functions; V's private frame is 19,888
bytes versus F's 25,904. `functions_exact` names all four changed functions
and all fourteen unchanged constructor trees. This hash identifies the
program, not a proved compilation or deployed executable.

[observed] **The literal requested theorem is false under canonical Refines.**
`S4Shape.compiled_not_refines_frozen` proves that successful S3 compilation
of this V implies `¬ Refines lexerS3 image.toArtifact`: Compatible requires
exact pool-name equality, while V adds two pools. `S4Shape.requested_headline_impossible`
applies the same argument directly to the quoted image metadata. No admission
is used in either obstruction. The exact canonical headline is not admitted.
See FACTS.md for the consumed-facts analysis recorded before proof work.

[inferred] A proposed sibling relation `RefinesVia F V image` keeps F's actual
execution/observation as specification and uses V's entry/pool/frame layout for
physical deployment. It conjoins ProgramContract F, canonical Refines V image,
and FrozenObservation F V. `S4Shape.RefinesVia.frozen_witness` proves that the
machine observation has a finite safe frozen execution witness on equal caller
storage. This proposed boundary needs author review; it is not a change to the
canonical relation or an accepted replacement for the requested theorem.

## Exact local boundary

[observed] `S4Shape.FunctionRefines fn vn P writes mutable` quantifies over frozen
and variant entries, related formal values and descriptors, inout cell/root
aliases and injectively renamed caller cells. P is the existentially packed
exact frozen entry predicate, not ScanReturned/RootReturned's weaker bounds.
Both executions are finite scope-local returned Segments. They return exactly
the same values and establish equal formal/inout values, caller cells, public
bytes and initialized bits; AccessSafe, ImmutablePreserved and Effect constrain
prefix accesses, actual writes, unchanged memory/initialization and cell effects.
All V pools, including the retained threshold, require exact bytes and initialized
read-only descriptors. V's InputContract supplies disjointness/nonwrap; EntryPair
also records buffer-name distinctness and private-cell freshness against callers. Private locals, fuel and access logs differ.
Root composition also owes the actual return and observeChecked equality.

[observed] `S4Shape.function_assembly` is proved: progress, value/cell and
byte/footprint rows are quantified over the same PairedRuns witnesses. Separate
rows cannot pick inconsistent executions. S4Shape.root_function_assembly shares actual returned results and checked observations; it does not push a duplicate root body below the entry continuation. Both cleanup passes are included in
`shapeScan = scanLocals (scanLocals fn_934)` and the corresponding shapeRoot.

## Named rows

[inferred] Estimates below are remaining lane-minutes, not measurements or
promises. Statements use the exact definitions in Local.lean, FunctionSplit.lean
and Assembly.lean. The twelve open theorem bodies are explicit `sorry`; assembly bodies
are ordinary proof terms. Every admitted row is listed here.

| Row / precise Lean statement | Files touched | State | Remaining minutes |
|---|---|---|---:|
| `emit_refines : EmitRefines` | Emit*.lean; Cells.lean | closed; standard three axioms only | 0 |
| `variant_ident_exact : VariantIdentExact` | IdentVariant.lean; Ident*.lean | closed; actual V loop and at calls, standard three axioms only | 0 |
| `ident_refines : IdentRefines` | Ident.lean | closed full refinement; standard three axioms only | 0 |
| `scan_progress (emit : EmitRefines) (ident : IdentRefines) : Completes LaserFragment.fn_934 shapeScan ScanPre` | Scan/Progress.lean | open | 60–150 |
| `scan_values (emit : EmitRefines) (ident : IdentRefines) : ValuesAgree LaserFragment.fn_934 shapeScan ScanPre` | Scan/Values.lean | open | 60–150 |
| `scan_memory (emit : EmitRefines) (ident : IdentRefines) : MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable` | Scan/Memory.lean | open | 45–120 |
| `scan_refines : ScanRefines` | Scan.lean | proved assembly over three scan rows | 0 |
| `root_progress (emit : EmitRefines) (scan : ScanRefines) : RootCompletes` | Root/Progress.lean | open | 60–150 |
| `root_values (emit : EmitRefines) (scan : ScanRefines) : RootValuesAgree` | Root/Values.lean | open | 60–150 |
| `root_memory (emit : EmitRefines) (scan : ScanRefines) : RootMemoryAgrees` | Root/Memory.lean | open | 45–120 |
| `root_refines : RootRefines` | Root.lean | proved assembly over three root rows | 0 |
| `entry_transport : EntryTransport` | Entry.lean | open | 30–75 |
| `substitution_and_composition (entries : EntryTransport) (root : RootRefines) : SourceComplete shapeProgram ∧ FrozenObservation lexerS3 shapeProgram` | Composition.lean | closed concrete root composition; standard three axioms only | 0 |
| `shape_programContract : ProgramContract shapeProgram` | Contract.lean | open | 10–30 |
| `shape_compiles : compiler.compile shapeProgram = .ok shapeImage` | Compilation.lean; Compilation/ per-function and per-encoding-block modules | open | 60–150 |
| `shape_certificate : Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage` | Certificate.lean; per-function certificate modules | open | 15–45 |
| `shape_ingress : Ingress shapeProgram shapeImage` | Ingress.lean | open | 30–75 |
| `shape_coverage : FragmentV1Machine.Coverage shapeProgram shapeImage.toArtifact` | Coverage.lean | open | 45–120 |
| `lowering_assembly … : Refines p image.toArtifact` | Assembly.lean | proved over explicit static/entry/source rows | 0 |
| `frozen_assembly … : RefinesVia F V image.toArtifact` | Assembly.lean | proved | 0 |
| `lexer_shape_refines_via : RefinesVia lexerS3 shapeProgram shapeImage.toArtifact` | Attempt.lean | proved assembly; has admitted dependencies | 0 |

[inferred] Progress rows must establish frozen call-site predicates, not assume
them at root. In particular scan's calls to emit, ident_end, number_overflows
and template_end retain actual argument snapshots, caller continuations,
resource credits and initialized scratch prefixes. Value rows prove exact
branch/guard equivalence and the exact error/bad_col/result values. Byte rows
include tokens, refusals, levels, saved levels and initialization. Unchanged
vendor_end calls changed ident_end: constructor equality alone is not a semantic
transport proof; this call must also be covered when lifting helper contracts.

[inferred] The substitution row is the final root-return/observation assembly
once local call substitutions have been proved inside the scan/root rows. A
fully generic arbitrary-program substitution theorem is not supplied by this
interface. It remains a requested generalization; the closed concrete composition
uses the exact root run row, whose local call substitutions remain open.

## Closed ident subrows

[observed] IdentTables.tables_exact pins both table declarations to V's constants;
class_lookup and letter_lookup prove all 256 entries of each table universally.
IdentLoads.loaded_class_test and loaded_letter_test also establish actual
initialized, region-safe byte loads against V's pool contract. The table test
is identAdmit exactly, including cursor+1 lookahead and stopping at limit.
IdentFirstStop proves existence and uniqueness of the exact first-rejection
specification. IdentFrozenLoop and IdentFrozenExact strengthen the frozen
fn_945 run to show every preceding cursor is admitted; they do not edit S3.
IdentCode certifies V's six-local constructor tree. IdentAtPrepare/IdentAtCall
execute actual argument preparation, unchanged at calls, and return assignment.
IdentReadExec/IdentFetch/IdentBodyExec bridge the checked symbolic executor to
actual pinned-table/source fetches. IdentFrame/IdentLoop prove each annotated
loop step, rank, break and exact FirstStop; IdentEntry/IdentRun derive the entry
context and complete initialization/loop/return execution. VariantIdentExact
therefore has no execution or callee-precondition hypothesis and no admission.
Ident.lean closes the complete relation, including exact caller-cell and public
initialization equality. The entire ident refinement is admission-free.

## Historical compilation split: no monolithic reduction

[observed] Image.lean quotes untrusted raw-layout data using S3's snapshot
pattern. This is not compilation correctness. No `decide` or `snapshot_rfl`
of whole compilation is attempted. The exact compilation equality remains open.

[inferred] Close Compilation.lean using the exact S3 decomposition:

1. Snapshot plan/frames and prove the allocation checker per frame.
2. Quote and kernel-seal `lowerFunctionState shapeProgram shapeAllocation fn fresh`
   for 18 functions, root first, with fresh-label counters chained exactly.
3. Assemble lowerProgram with lowerFunctions_step. Kernel-seal label maps
   per function, and resolve instructions/nodes/calls in bounded chunks.
4. Quote candidate image; encode 256–512-instruction blocks separately and
   assemble encodeInstructions_append_ok. Pin code/pool/bitmap metadata.
5. Prove layoutResolved, placement and compileWith_from_raw from those pieces.
   Derive the public compile API equality without reducing either whole API.
6. Prove the lowering certificate per function against the same nodes/calls.

[inferred] Crucially, coverage is its own row: S3's theorem named
`universal_coverage` is specialized to lexerS3 and one threshold pool.
Generic lowering is reusable; this concrete deployment theorem is not.
The smaller V frame also prevents using S3's extension-only frame lemma.
EntryTransport may relocate F's unused logical frame; it must never strengthen
V's public caller contract to require F's larger frame allocation.

## Proof budget and milestones

[observed] Start: 2026-10-25T22:06:09Z. One-hour reassessment due
23:06:09Z; stop proving 2026-10-26T00:06:09Z; hard handoff deadline
00:36:09Z. Timestamped progress and command outcomes are in S4SHAPE-REPORT.md.
The package uses precompileModules=false and a 30,000 MB Lean heap limit;
ps is denied by the sandbox, so no measured RSS is claimed.

[inferred] Final remaining estimate: approximately 9–23 lane-hours across the
twelve admitted rows. Emit, concrete composition and complete ident are closed.
