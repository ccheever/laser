# S4 shape session 1: exact proof split

[inferred] Draft, Codex lane sc-s4sp, 2026-10-25. The session brief authorizes
this sibling package and explicitly permits named `sorry` rows on this branch.
The canonical frozen program and S3's audited sources remain untouched.

## Boundary decision and identity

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

## Compilation split: no monolithic reduction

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
