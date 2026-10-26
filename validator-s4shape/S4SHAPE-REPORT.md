# sc-s4sp session 1 report

[observed] Start 2026-10-25T22:06:09Z; proof stop due 2026-10-26T00:06:09Z;
hard deadline 00:36:09Z. The historical one-hour checkpoint is preserved below.
All times are UTC, read with `date -u`.

## Result and boundary

[observed] The exact canonical target is impossible. A proved theorem shows
successful S3 compilation of V implies `¬ Refines lexerS3 image.toArtifact`:
canonical Compatible requires exactly F's pool names, and V has two extra
immutable tables. A second proved obstruction uses the quoted candidate's
metadata directly. No false headline is admitted, no canonical definition is
shadowed, and no frozen or S3 source is edited.

[observed] The sibling package, independent port, consumed-facts analysis,
function-local exact relation, named split rows and word-level assemblies build.
The independent port is kernel-equal to `ShapeRewrite.shape "all-no-inline"`.
Both runtime UTF-8 reprStr serializations (no trailing newline) hash to
`37b8e2966ef98e123afd14862b8f1e9af649e2b0af0a21b621753129823712a3`.
V has 18 functions and a 19,888-byte private frame. Only emit, ident_end,
scan_line and lex_spans change; fourteen function trees stay equal.

[observed] Closed full local rows: `emit_refines` and `ident_refines`. It includes exact returns,
inout/caller cells, every public byte and initialized bit, safety, immutability
and footprint. Closed concrete composition: `substitution_and_composition`,
over EntryTransport and the exact root row. It derives totality without a run
hypothesis, and uses determinism for every successful V observation.

[observed] Root has its own actual-run split, including actual returned values
and observeChecked, rather than inheriting helper Segment semantics. This avoids
putting an extra copy of the root body below its actual entry continuation.
The generic arbitrary-program function-substitution theorem is not supplied;
callee substitution and unchanged vendor_end's use of changed ident_end remain
inside the open scan/root proof rows.

[observed] Ident's 512 table entries, table predicate/lookahead equality and
first-stop existence/uniqueness are proved. Actual initialized safe table loads,
argument snapshots, unchanged at calls, the annotated V loop and the exact frozen
fn_945 first-stop summary are proved. Both complete ident executions share the
unique exact FirstStop; public memory/initialization and caller cells agree.
The entire ident row is admission-free, rather than only a bounds summary.

## Files and decisions

[observed] Only `validator-s4shape/` is added. Configuration: lakefile.toml,
lean-toolchain, lake-manifest.json, .gitignore. Documentation: FACTS.md,
SPLIT.md, REPORT.md. Lean sources are grouped as:

- Rewrite/Program/Functions/Hash: independent measured-program port and identity.
- Image: untrusted raw-layout snapshot, not compilation correctness.
- Boundary/Attempt: canonical impossibility and proposed corrected assembly.
- Local/Cells/Effects/FunctionSplit/RootSplit/Assembly/Composition: exact interfaces and
  proved caller-cell, row and word assemblies.
- EmitCode/EmitExec/EmitSafety/EmitModels/EmitRuns/Emit: closed emit refinement.
- IdentTables/IdentLoads/IdentFirstStop/IdentFrozenLoop/IdentFrozenExact: closed
  tables and exact frozen execution. IdentCode/IdentAt/IdentAtPrepare/IdentAtCall:
  exact V constructor, source transport, argument snapshots and at calls.
  IdentReadExec/IdentFetch/IdentBodyExec/IdentFrame/IdentLoop/IdentEntry/IdentRun:
  checked V body/loop, annotations, safe loads and complete V execution.
  IdentVariant/Ident: closed exact V summary and complete local refinement.
- Axioms: optional session audit of the exact named admission frontier and
  closed proof cones, including unchanged canonical S3 headlines.
- Scan/{Progress,Values,Memory}, Scan; Root/{Progress,Values,Memory}, Root;
  Entry/Contract/Compilation/Certificate/Ingress/Coverage/Rows: named residuals
  and their proved assemblies.

[inferred] Decisions beyond the brief, all revisable: propose sibling RefinesVia
(F frozen observations, V physical deployment) instead of silently changing
Refines; keep the literal target explicitly refuted pending author review;
make coverage a separate direct V row because S3's universal_coverage is
lexerS3-specific; use distinct helper-segment and root-run splits; explicitly
exclude fresh private cells from the caller map and require both frame
separation and stable inout aliases; allow F's unused logical frame to relocate
in EntryTransport, without requiring V callers to allocate F's larger frame;
quote raw image data using S3's candidate pattern, leaving all compilation
certification open; isolate compaction certificates from symbolic execution.

[observed] No subagents, remote commands, held-out inputs, timings, staging,
commits, default-arm changes, new gates, or files under validator/ or another
S4 package were used or changed. Raw probes/logs/serialization stay ignored.

## Admissions and unfinished work

[observed] Twelve admitted rows, each explicitly listed in SPLIT.md:
`scan_progress`, `scan_values`, `scan_memory`,
`root_progress`, `root_values`, `root_memory`, `entry_transport`,
`shape_programContract`, `shape_compiles`, `shape_certificate`,
`shape_ingress`, `shape_coverage`.
No added axiom or native_decide. The proposed headline still has sorryAx in its
closure and is not a correctness result. Actual compilation, literal/deployment
ties and full scan/root refinements remain unproved. Entry transport, V
validation and three-pool deployment coverage also remain open.

[inferred] Initial remaining estimate after the split: roughly 12–27 lane-hours,
including direct three-pool coverage and entry transport. Shared proof lemmas
may reduce overlap. This is a revised estimate, not a measured proof cost.

## Verification ledger

[observed] Successful targeted builds so far: Program (541 jobs), Boundary
(542), Functions (546), Local (547), FunctionSplit (548), Assembly (1,846),
initial complete Attempt (2,117), EmitCode (614), EmitExec (615), Cells (552),
EmitSafety (597), EmitModels (675), EmitRuns (619), Emit (680), Composition
(1,848), IdentTables (641), IdentFirstStop (642). After interface changes,
the final check will rebuild every downstream S4 module serially and the
unchanged default S3 target once.

[observed] `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Hash.lean`:
18 functions; two equal serializations; shasum -a 256 produced the two identical
hashes above. `lake env lean ... S4Shape/Emit.lean`: standard three axioms only.
All other closed rows will receive a final printed-axiom check.

[observed] Failed development attempts were corrected: initial rfl for the port
was replaced by S3's kernel snapshot pattern; hash probe initially collided
with the imported exporter's main, then needed an explicit Constant annotation;
Local used reserved `public` as a binder; FunctionSplit needed typed av;
Image's initial quote hit maxRecDepth and passed with S3's million-depth setting;
Assembly initially assumed universal_coverage was generic (it is specialized);
Contract needed the Local import; direct/simp compaction expansion failed and
was replaced by prune/fold invariant lemmas; Cells needed explicit binder types;
variant store proof needed early tokenBuffer unfolding; model congruence and
tracked-exit conversion needed small simplifications; composition needed
bounded take/append rewrites; FirstStop's nested tactic hole was restructured.
No failing check is being counted as passed.

[observed] Memory/process discipline: no detached sessions, cleans or deleted
build caches; one foreground Lake command at a time; final/downstream builds
are explicitly ordered by module. `ps` is sandbox-denied, so measured live RSS
is unavailable. All sibling Lean builds use a 30,000 MB heap limit and
precompileModules=false. This is a heap bound, not a measured RSS claim.
`/usr/bin/time -l` instrumentation also failed on the sandbox-denied sysctl
kern.clockrate; the underlying Lean run passed and was rerun without time.
The first image-data module build took 112 seconds; no monolithic compilation
proof reduction was attempted.

## UTC milestones

[observed] Milestones captured with `date -u` (UTC):

| UTC | Milestone |
|---|---|
| 2026-10-25T22:06:09Z | start |
| 2026-10-25T22:09:15Z | package/V equality and identical program hashes |
| 2026-10-25T22:09:49Z | consumed-facts analysis and compiled-image obstruction |
| 2026-10-25T22:25:10Z | split-and-assembly-built |
| 2026-10-25T22:39:49Z | emit-refines-closed |
| 2026-10-25T22:44:56Z | composition-closed |
| 2026-10-25T22:49:21Z | ident-tables-and-first-stop-closed |
| 2026-10-25T22:54:58Z | frozen-ident-exact-and-ident-assembly-built |
| 2026-10-25T22:58:01Z | ident-loaded-tables-closed |
| 2026-10-25T23:00:56Z | variant-at-summary-closed |
| 2026-10-25T23:03:50Z | first-exact-admission-audit-passed |
| 2026-10-25T23:06:01Z | variant-ident-code-certified |
| 2026-10-25T23:06:22Z | one-hour-checkpoint-written |
| 2026-10-25T23:15:38Z | direct-next-argument-preparation-closed |
| 2026-10-25T23:17:17Z | variant-lookahead-call-closed |
| 2026-10-25T23:26:31Z | variant-read-execution-bridge-closed |
| 2026-10-25T23:27:02Z | variant-fetch-model-certified |
| 2026-10-25T23:34:12Z | variant-body-executor-closed |
| 2026-10-25T23:36:56Z | variant-frame-and-annotation-facts-closed |
| 2026-10-25T23:43:17Z | variant-loop-exact-closed |
| 2026-10-25T23:49:10Z | variant-function-run-closed |
| 2026-10-25T23:50:01Z | ident-refines-closed |
| 2026-10-25T23:55:33Z | final-proof-audit-passed |
| 2026-10-25T23:55:41Z | s4-default-and-hash-passed |
| 2026-10-25T23:56:17Z | proof-work-stopped |
| 2026-10-25T23:56:38Z | repository-check-passed |
| 2026-10-25T23:58:36Z | s3-default-build-passed |

## One-hour checkpoint

[observed] Checkpoint written 2026-10-25T23:06:22Z, at one hour. Closed: package/export
equality and hash; canonical obstruction; complete emit refinement; concrete
root composition; generic word assemblies; all table values and actual safe
initialized table loads; exact frozen ident first-stop summary; V's unchanged
at summary. The S4 audit passes 25 closed proof cones and exactly 13 named
admissions; S3's headline remains on the standard three axioms. Ident's six-local
constructor certificate is being checked.

[observed] Open: V's actual ident loop/call row; scan and root's three rows each;
entry transport, V program contract, split compilation, syntactic certificate,
raw ingress and three-pool coverage. The literal canonical target is refuted,
not an open goal. The full arbitrary-program substitution generalization is
also not supplied by this session's concrete root composition.

[inferred] Revised remaining estimate: V ident 60–180 lane-minutes; whole variant
about 11–25 lane-hours, dominated by scan/root cleanup and bounded compilation
certificates. The next budget goes to V ident's concrete code/loop prerequisites;
all proof work stops by 00:06:09Z, and no open row will be reported as proved.

## Final verification

[observed] `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/Axioms.lean`
passes: 39 closed proof cones, exactly 12 named admitted rows. Printed emit,
ident, exact V ident, composition, canonical obstruction and canonical S3
headline use only propext, Classical.choice and Quot.sound. The proposed S4
headline still reports sorryAx, as expected. `lake build S4Shape.Axioms` also
passes (4,419 jobs including cached dependency/replay jobs).

[observed] `LEAN_NUM_THREADS=1 lake build --log-level=error` in this sibling
package passes (2,258 jobs). `LEAN_NUM_THREADS=1 lake env lean -M 30000
S4Shape/Hash.lean` passes the direct export comparison; `shasum -a 256
raw/all-no-inline.ir.txt raw/original-all-no-inline.ir.txt` reports the two
identical program hashes recorded above. This is a program identity check,
not a compilation proof or runtime performance measurement.

[observed] `npm run check` passes in 4.93 seconds: seven budget categories,
22/22 regression tests, issue formatting and LLP validation (127 documents,
2,178 references in 4,233 files, zero errors/unchecked). The command only sees
tracked files; the orchestrator must rerun it after staging the new package.
A direct Python inventory of the unstaged handoff passes the source cap:
61 files, 54 Lean modules, 3,402 Lean lines, largest file Rewrite.lean at 361.
`git diff --check` passes; `git status --short` shows only this new package.
No files were staged or committed.

[inferred] Remaining effort: approximately 9–23 lane-hours, dominated by
scan/root call substitution, public byte/initialization proofs and exact bounded
compilation/certification. The 12 named residual rows are the complete audited
admission frontier; the literal canonical target is refuted and requires a
boundary decision before any final claim. RefinesVia remains a proposal.

## Targeted build commands

[observed] Each row is `LEAN_NUM_THREADS=1 lake build S4Shape.<module>`;
all listed final/development-target builds pass. Job counts include dependency
and replay jobs, not counts of newly proved facts. Repeated downstream builds
were run serially after interface changes. Their last successful logs are in
ignored raw/; no log is needed as a trusted artifact.

| Module | Successful build jobs |
|---|---:|

| Assembly | 1846 |
| Attempt | 2258 |
| Axioms | 4419 |
| Boundary | 542 |
| Cells | 552 |
| Certificate | 2096 |
| Compilation | 796 |
| Composition | 1848 |
| Contract | 548 |
| Coverage | 796 |
| Effects | 548 |
| Emit | 680 |
| EmitCode | 614 |
| EmitExec | 615 |
| EmitModels | 675 |
| EmitRuns | 619 |
| EmitSafety | 597 |
| Entry | 548 |
| FunctionSplit | 548 |
| Functions | 546 |
| Ident | 698 |
| IdentAt | 644 |
| IdentAtCall | 646 |
| IdentAtPrepare | 645 |
| IdentBodyExec | 682 |
| IdentCode | 674 |
| IdentEntry | 694 |
| IdentFetch | 648 |
| IdentFirstStop | 642 |
| IdentFrame | 683 |
| IdentFrozenExact | 650 |
| IdentFrozenLoop | 646 |
| IdentLoads | 643 |
| IdentLoop | 685 |
| IdentReadExec | 647 |
| IdentRun | 695 |
| IdentTables | 641 |
| IdentVariant | 696 |
| Image | 795 |
| Ingress | 2096 |
| Local | 547 |
| Root | 773 |
| Root.Memory | 549 |
| Root.Progress | 549 |
| Root.Values | 549 |
| RootSplit | 548 |
| Rows | 2256 |
| Scan | 768 |
| Scan.Memory | 550 |
| Scan.Progress | 550 |
| Scan.Values | 550 |

[observed] Additional direct Lean probes exercised source equality, compaction,
closed axiom reports and symbolic execution during development. Failed probes
were development failures, not passed verification; the corrected final proofs
are kernel-built and included in the admission audit. A first final-build wrapper
used the wrong relative path for its milestone log and exited before running
Lake; the corrected command is the one reported in the final ledger.

## Final handoff status

[observed] `LEAN_NUM_THREADS=1 lake build --log-level=error` in unchanged
validator/ passes (4,394 jobs), including Validator.S3.Axioms (136 seconds).
Its exact expected admission set is empty; the literal identity, source and
implementation audits therefore remain passing. The receipt writer was not run;
existing receipt, image and frozen sources remain byte-for-byte unchanged in git.
`git diff --exit-code` passes for the complete tracked tree. The final direct
source inventory finds exactly 12 explicit sorry bodies, no added axiom
declarations and no native_decide; the kernel dependency audit independently
attributes the same 12 names in the proposed headline's closure.

[observed] The final serial rebuild loop was:
`for module in Entry Composition Scan.Progress Scan.Values Scan.Memory Scan
Root.Progress Root.Values Root.Memory Root Contract Compilation Certificate
Ingress Coverage Rows Attempt Axioms; do LEAN_NUM_THREADS=1 lake build
S4Shape.$module; done`. Every invocation passed; the command stopped on any
failure. No whole-compilation reduction was run.

[observed] The requested session is partially complete: framework, fact analysis,
exact port/hash, precise split statements and proposed assembly build; emit,
concrete composition and ident are closed. The canonical headline is refuted.
Full scan/root refinement, exact compilation/deployment and a general contextual
substitution theorem remain unproved. No design is recorded as human-ratified.


[observed] Session end: 2026-10-26T00:00:19Z. Proof work stopped at 23:56:17Z,
before the two-hour cutoff. Total elapsed wall time: 1:54:10; within the 2.5-hour hard deadline.
