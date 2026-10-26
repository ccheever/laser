# V2 literal integration

[inferred] Lane `sc-s4quote`, Codex, 2026-10-26 UTC. Scope is integration and
syntax/metadata repair; no new scan/root semantic simulation is claimed.
[observed] Read-only `git show main:llp/0002.003-validated-native-backend.rfc.md`
confirms §11.8 decision 9: quote V2, pin the generator by hash, and state the
theorem on the literal. This worktree's LLP ends at decision 6. Foundation
is empty. The frozen S2 IR, `validator/` and `validator-s4homes/` are protected.

[observed] Start (`date -u`): **2026-10-26 03:11:02 UTC**. One-hour checkpoint
is due 04:11:02, proof stop 05:11:02, hard deadline 05:41:02 UTC.

## Definitions and exact headline

[observed] `Literals.lean` quotes all four changed functions with the existing
`compilation_function%` mechanism. Its definitions contain literal `Function`
constructor terms after elaboration. `Program.lean` defines `shapeEmit`,
`shapeIdent`, `shapeScan` and `shapeRoot` from those literals, then explicitly
lists the same eighteen functions in the same order. Fourteen are the frozen
literal functions. Constants, layouts and the complete entry record come from
`lexerS3`; their equality theorems use `rfl`. The entry/frame remains 25,904 bytes.
The canonical V2 program/functions do not call `scanLocals` during kernel reduction.

[observed] `compilationScan`/`compilationRoot` are aliases of the canonical
literal callers. The retained `CallerNormalForms` certificate has the closed
proof `caller_normal_forms := ⟨rfl,rfl⟩`. It is no longer a hypothesis of
compilation, image transport, any static row, or the canonical assembly.
`shape_compiles` and `shape_certificate` are unconditional kernel proofs:

```lean
shape_compiles : compiler.compile shapeProgram = .ok shapeImage
shape_certificate : Certificate.LoweringCertificate shapeProgram shapeAllocation shapeImage
```

[observed] The exact current canonical headline type is:

```lean
S4Shape.V2.lexer_shape_refines_of_rows :
  S4Shape.V2.SemanticRows →
  Validator.Showcase.FragmentV1.Refines
    Validator.Showcase.FragmentV1.lexerS3
    S4Shape.V2.shapeImage.toArtifact
```

[observed] `static_rows` supplies compilation and certificate internally.
`lexer_shape_refines_of_static_rows` retains the explicit-static assembly for
reuse by `EntryAssembly`. There is no parameter-free `lexer_shape_refines`:
its five semantic row families remain unproved. Root values follow from root
memory; entry, ingress and the program contract follow from closed compilation.
The public relation is canonical `Refines`, with the frozen IR as specification.

## Provenance checks and trust

[observed] `QuoteChecks.lean` is imported by the package audit/default target.
At elaboration its `#eval` does the following, raising an error on mismatch:

1. Compares quoted constructor expressions (`toExpr`) for every function
   against both the independent `Rewrite.shape "all-no-inline-range"` and
   the measured exporter `_root_.shape "all-no-inline-range"`. This guards
   generator/literal drift, including statements, sites and annotations.
2. Compares each complete `reprStr` program serialization with the literal
   program, guarding the remaining program fields, and pins its UTF-8 bytes
   with no added newline to SHA-256
   `1d324bd2a502a2d562934965bbc7341d42c974e519059639246c1b278f28170e`.
3. Runs the unchanged checked base compiler on the literal program, compares
   all resulting image words with `shapeImage.words`, and hashes the complete
   little-endian image, including pool and padding. The expected 13,828 words /
   55,312 bytes have SHA-256
   `86e5a35a0284c0024c80ccc7f9a0826ba694dc67a3fe5fdf676a69974199d6ad`.
   This guards drift from the measured **base compiler** image.

[observed] IR provenance: the read-only sibling
`../sc-s4meas/showcase/lexer/arm-d/experiments/LITE.md`, “Boundary and
construction”, records the exact V2 IR hash and ignored `raw/lite/` evidence.
Base-image provenance: `validator-s4shape/S4SHAPE-REPORT.md`, session-2 hash
check, records the exact image hash and the independent `.long`/little-endian
comparison; `../sc-s4sp/validator-s4shape/raw/v2-image.bin` is its saved export.
SHAPE.md's original table-based `all-no-inline` and LITE.md's V2 homes/recipe
images are different artifacts. This integration pins the range-based V2 base
image recorded by S4SHAPE, not those other compiler configurations.

[observed] None of these evaluator, serialization or `/usr/bin/shasum` results
is trusted by the theorem. The elaborator produces data, never an equality
proof. The kernel checks every literal-based syntax/metadata fact, bounded
compiler row, certificate and assembly; `shape_compiles` ties the exact
canonical literal program to the exact proof image. The checks add provenance
failure modes to a build; they add no axiom, theorem premise, or native proof.
A build check's success is not a semantic proof or a deployment receipt.

## Proof repairs and other lanes

[observed] The former `S4Shape.V2.port_eq_export` theorem is removed. Generator
identity is a build check; the audit instead checks the literal definitions and
the unconditional compilation/certificate proofs.

[observed] `Scan/Code.lean` closes all three syntax certificates by `rfl`:
initialization, loop preparation and loop condition. `code_rows` packages them;
`scan_progress_of_rows` now takes only `BodyRows` before emit/ident premises.
`Scan/Axioms.lean` pins that new type; the canonical default imports the scan,
scan-memory and root component audits alongside its own checks.
`Scan/Spine.lean` replaces transformation-specific private machinery with direct
literal certificates for the spine, body/outer shape, annotation and cursor.
The scan memory surface is checked directly on the literal. Emit/ident body,
locals and parameter facts reduce directly, as do root entry metadata and
name/result projections. Frame bounds reduce only metadata, not whole-function
execution. Generic `Rewrite` preservation lemmas remain available where used.

[observed] Every V2 statement referring to `shapeProgram`, `shapeScan`,
`shapeRoot`, `shapeEmit` or `shapeIdent` now refers to these literals. Runtime
constructor/serialization checks establish that the selected data match the
old generated trees; no theorem equating a literal caller with `scanLocals`
is asserted. Semantic lane interfaces retain their safety, footprint, public
bytes/initialization, actual-run and prepared-entry requirements. Their
mathematical task is now refinement of the literal function/program. Proofs
that relied on definitional unfolding to `scanLocals` need the same literal
projection repairs; generic cleanup lemmas keep their original meaning.

[inferred] Other lanes should rebase these structural repairs before importing
new results. `scan_progress_of_rows` loses its `CodeRows` argument; compiler
and image transport lemmas lose `CallerNormalForms`; the canonical assembly
loses its `StaticRows` argument. All are intentional interface changes, not
new semantic assumptions. No root-entry premise is weakened.

## Remaining open rows

[observed] `SemanticRows` has exactly these fields (definitions are in
`FunctionSplit`, `RootSplit`, `Local` and `Attempt`):

```lean
scanProgress : EmitRefines → IdentRefines → Completes LaserFragment.fn_934 shapeScan ScanPre
scanValues : EmitRefines → IdentRefines → ValuesAgree LaserFragment.fn_934 shapeScan ScanPre
scanMemory : EmitRefines → IdentRefines → MemoryAgrees
  LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable
rootProgress : EmitRefines → ScanRefines → RootCompletes
rootMemory : EmitRefines → ScanRefines → RootMemoryAgrees
```

[inferred] Existing smaller-row split and estimates, carried from the merged
lane notes rather than a new semantic proof attempt:

| Family | Named residuals / exact interface | Estimated lane-minutes |
|---|---|---:|
| Scan progress | `ScanProgress.BodyRows`: whitespace, comment, identifier, decimal, quoted routes | 60–150 |
| Scan values | `ScanReturnValues`, `ScanMutableValues`; memory supplies `ScanValueEffects` | 60–150 |
| Scan memory | `ScanMemory.Rows`: `FrozenReturnMatches`, `StoreTracesMatch`, `VariantCellFrame` | 110–285 |
| Root progress | `RootProgress.Rows`: `ExecutionReplay`, `ReplayProtection`, `ReplayOutputReady` on `Started` entries | 120–255 |
| Root memory | `RootMemory.Rows RootMemory.Prepared`: returned values, token/refusal/level/saved bytes, variant footprint | 115–240 |

[observed] Compilation/validation/allocation/lowering/resolution/certificate,
paired entry, compatibility, coverage, placement and encoding are not open
rows. Emit and ident refinements remain closed. No new semantic row is claimed.

## Retired scaffolds and decisions

[observed] Removed eighteen abandoned table-variant modules: all twelve
admission-bearing leaves and the wrappers depending exclusively on them.
This includes the requested `Root/Memory`, `Root/Values`, `Contract`, `Root`
and `Rows`, plus `Root/Progress`, three `Scan/` leaves, `Scan`, `Entry`,
`Compilation`, `Certificate`, `Ingress`, `Coverage`, `Composition`, `Attempt`
and their obsolete admission audit `Axioms`. An import-graph closure check
found no V2 dependent. Admission-free frozen/helper/generic modules still used
by V2 are retained. Full-build verification is recorded below.

[inferred] Decisions beyond the brief: quote emit and ident as well as callers
so all changed functions are literal; retain `CallerNormalForms` as a reflexive
compatibility certificate; preserve the explicit-static assembly under a new
name; delete all admission-bearing abandoned leaves with their exclusive
wrappers instead of leaving dangling legacy imports; extend the existing audit
to import the merged semantic assemblies; use the platform SHA-256 executable
with securely created temporary files, removed after hashing. No new repository
gate, tracker, compiler option or semantic proof is introduced.

## One-hour checkpoint

[observed] Recorded with `date -u` at **2026-10-26 04:11:17 UTC** (start + 1 hour 15 seconds).
Closed/implemented: all four literal definitions and the explicit program list;
reflexive caller normal forms; all three CodeRows syntax certificates; scan
spine/annotation/cursor and entry/frame/name/result metadata repairs; every
merged scan/root helper in the first targeted build; unconditional validation,
allocation, lowering, resolution, compilation and certificate proofs; the
canonical assembly over only SemanticRows; all twelve old admissions and their
six exclusive wrappers removed. Import-graph checks pass. The first repository
check passes 22/22 regressions and all other gate categories.

[observed] Remaining integration validation: the final-source static rebuild is
in later helper/root resolution, following a proof simplification in
compilation_program_eq. Its first complete pass found only a missing list-type
annotation in QuoteChecks, which is fixed. The corrected runtime generator/IR/
image checks, expanded audit, full library/default builds, direct type audit and
three negative provenance probes still need to finish. The five semantic row
families listed above remain open on this branch and are outside this lane's
integration assignment. No new semantic proof has been attempted.

[inferred] Revised remaining integration estimate: **10–20 minutes** for the
remaining kernel checks, runtime/failure probes and final report, allowing room
for a small verification repair. The final proof source is stable; no further
proof goal is being introduced. This remains well inside the 05:11:02 proof stop
and 05:41:02 hard deadline.

## File inventory

[observed] Three files created: `V2/Literals.lean`, `V2/QuoteChecks.lean`, and
`V2/V2-QUOTE-NOTES.md` (paths relative to `S4Shape/`).

[observed] Twenty-three V2 Lean files changed: `Attempt`, `Axioms`,
`CheckedCompilation`, `CompilationData`, `CompilationImage`, `Emit`, `EmitRuns`,
`EntryAssembly`, `EntryPreparation`, `EntryShape`, `Frame`, `IdentCode`, `Program`,
`Root/ProgressFrame`, `RootMemory/Entry`, `Scan/Axioms`, `Scan/Code`, `Scan/Progress`, `Scan/Spine`,
`ScanMemory/Surface`, `ScanValueHelpers`, `ScanValues`, `StaticLayout` (all `.lean`).
Three existing documents changed: package `FACTS.md`, `SPLIT.md` and
`S4Shape/V2/V2-COMPILATION-NOTES.md`. The eighteen deletions are listed above.
No source or configuration outside `validator-s4shape/` is changed.

## Verification and UTC ledger

[observed] All five requested integration tasks are complete. The final tree
passes all ten checks in the serial verification runner. Job counts include
cached/replayed dependencies, not new theorem counts. Commands below use
`LEAN_NUM_THREADS=1`; S4 builds retain the existing 30,000 MB heap limit, and
direct Lean commands explicitly use `-M 30000`.

| Verification command | Result |
|---|---|
| `lake build S4Shape.V2.Axioms` | PASS, 4,640 jobs before the final component-audit imports; 79 result cones and 27 encoding blocks, zero admissions; literal constructor heads checked. |
| `lake build --log-level=error <all 310 surviving S4Shape module names>` | PASS, 4,676 jobs; every source module, including all merged row/component audits and retained helpers. Exact module arguments are in `raw/final-verification.json`, produced by `python3 raw/final_verify.py`. |
| Default `lake build --log-level=error` in `validator-s4shape/` | PASS, 4,657 jobs; final canonical package and component audits. |
| Default `lake build --log-level=error` in unchanged `validator/` | PASS, 4,394 jobs; S3 gate intact. |
| `lake env lean -M 30000 raw/QuoteTypeAudit.lean` | PASS; exact headline, unconditional compilation, unconditional certificate and CodeRows types; four axiom reports. Headline/compilation/certificate use only the standard three; CodeRows uses only propext. |
| `lake env lean -M 30000 raw/quote-negative-functions.lean` | PASS as a rejection test: exit 1, exact generator/literal constructor mismatch. |
| `lake env lean -M 30000 raw/quote-negative-ir.lean` | PASS as a rejection test: exit 1, exact IR-hash mismatch; reports the required actual hash. |
| `lake env lean -M 30000 raw/quote-negative-image.lean` | PASS as a rejection test: exit 1, exact image-hash mismatch; reports the required actual hash. |
| `npm run check` | PASS, 4.93 seconds: 22/22 regressions, issues valid, seven budget categories; 127 LLP docs / 2,926 refs / 4,833 tracked files, zero errors/unchecked. Earlier check also passed in 4.43 seconds. |
| Independent Python saved-image length/SHA-256 assertions | PASS: measured V2 base export is 13,828 words / 55,312 bytes with the pinned image hash. |
| Independent Python inventory/import/cap/whitespace assertions | PASS: 310 surviving modules; no removed-module import; all 3 created + 26 modified + 18 deleted paths inside this package; largest edited Lean source 189 lines. |
| `git diff --check` | PASS. New-file whitespace was checked independently. |
| `git diff --exit-code -- validator validator-s4homes showcase/lexer/fragment/ir showcase/lexer/arm-d/image` | PASS; all protected sources and deployed S3 literals unchanged. |

[observed] The positive provenance run passed both complete generator comparisons,
the required IR SHA-256 and the exact base-compiler image pin. The three negative
probes are isolated copies under ignored `raw/`; canonical files were never
mutated to test failure. The runtime check is not a kernel premise.

[observed] Development failures were corrected, not counted as positive results:
a first Lake invocation from the repository root had no configuration; one
entry-parameter proof needed explicit membership simplification; an initial
relative-path helper invocation was corrected. QuoteChecks' destructured loop
left a field type unresolved even with a list annotation; a typed helper with
explicit Program projection fixed it. The package has no umbrella S4Shape.lean,
so `lake build S4Shape` was replaced with explicit source-module targets. That
broader build found the stale Scan/Axioms CodeRows argument, now repaired and
included in the default audit. No check was weakened and no expected hash was
re-blessed. Final verification is 10/10 passing.

[observed] Foreground monitoring sampled at most **25,038,749,696 bytes** RSS
for a lane build process (25.04 GB), below the 40 GB boundary. The local runner
would stop a Lean process above 38 GB; it never triggered. Initial spot checks
also stayed below 40 GB. No detached job, cleanup/cache deletion, subagent,
remote command, held-out input, staging/index mutation or commit was used.
Raw probes, runners, logs, memory records and serialization exports stay ignored.
The repository gate sees tracked files; the orchestrator must rerun it after
adding the three new files.

| Milestone (`date -u`, UTC) | Timestamp |
|---|---|
| Start | 2026-10-26 03:11:02 |
| Unconditional compilation/certificate proof pass observed | 2026-10-26 03:47:13 |
| One-hour checkpoint (full closed/open record above) | 2026-10-26 04:11:17 |
| Positive provenance and package audit pass observed | 2026-10-26 04:15:42 |
| Full source-module build / final default-build sequence | 2026-10-26 04:19:20–04:19:25 |
| Ten final checks complete | 2026-10-26 04:19:40 |
| Independent final inventory/cap/import checks | 2026-10-26 04:20:21 |
| End / handoff | 2026-10-26 04:22:00 UTC |

[observed] The two-hour proof-stop milestone was not reached; the lane finishes
before it. No integration work remains. The five explicit semantic row families
remain open, with the exact statements and inherited estimates above. There is
no new parameter-free refinement claim. No commit or staging was performed.

