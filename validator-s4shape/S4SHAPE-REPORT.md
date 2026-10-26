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

# Session 2 — canonical theorem over table-free V2

[observed] Start `2026-10-26T00:03:39Z`; one-hour checkpoint due `01:03:39Z`,
proof stop `02:03:39Z`, hard deadline `02:33:39Z`. This section supersedes
session 1's proposed boundary. [inferred] (orchestrator, session-2 brief):
RefinesVia is not adopted. The target is canonical
`Refines lexerS3 shapeImage.toArtifact`; no extra pools are permitted.

[observed] V2 is experiment shape `all-no-inline-range`: all-no-inline with a
five-local range-comparison ident_end, no new pools, and the unchanged frozen
entry record (including its 25,904-byte contractual frame). Export validation
and base compilation passed. The allocation occupies 19,872 bytes; frame
metadata reserves 25,904 bytes. It has 13,750 code words, versus V's 13,691.
No compiler source or frozen IR was edited.

[observed] Milestones: V2 built and span-equal `2026-10-26T00:09:26Z`;
two-session timing complete `2026-10-26T00:11:06Z`. Five binaries passed
310 dev files, accepted concatenation, 32 golden span comparisons; all four
non-b binaries also passed 32 projected goldens. Timing source:
`experiments/raw/shape-timing-{21,22}.jsonl`, nine rotated rounds per session,
50 samples, five warmups, reverse starting order in session 22, all unofficial.
Each run consumed 1,451,061 bytes, 259,741 tokens, zero refusals; 90/90 runs
passed. The same binaries were hash-bound to the preceding equality checks.

| Session | arm (b) ms | S3 ms | proved s4homes ms | V base ms | V2 base ms | V2's retained S3→V gain |
|---|---:|---:|---:|---:|---:|---:|
| 21 | 1.594 | 34.205 | 26.648 | 14.617 | 14.720 | 99.5% |
| 22 | 1.713 | 34.073 | 26.812 | 14.356 | 14.619 | 98.7% |

[inferred] V2 loses approximately 0.5–1.3% of V's base-path gain, below the
brief's approximately 15% threshold. Continue with V2. These shared-machine
measurements are not official performance claims or proof of correctness.

[observed] Frame answer / canonical boundary closed `2026-10-26T00:13:43Z`:
`lake build S4Shape.V2.Boundary` passes (2,636 cached/replayed/new jobs).
Canonical entry equivalence and transport print only the standard three axioms.
`FrameCheck` permits unused tail space; image frame metadata comes from the
IR's entry extent. V2 therefore carries 25,904 bytes in IR, with no compiler edit
and no machine padding instructions. Actual allocation/certificate proof remains
in the static rows; the successful unchanged-compiler experiment is independent
runtime evidence of the fit.

[observed] Re-split building `2026-10-26T00:17:02Z`:
`lake build S4Shape.V2.Attempt` passes (4,167 jobs), including candidate image
quotation, exact row interfaces, entry/coverage transport, concrete composition,
scan/root assemblies and `lexer_shape_refines_of_rows`. All printed closed
proof cones use only propext, Classical.choice and Quot.sound. The assembly has
explicit static and semantic hypotheses; the parameter-free headline is open.
No new admission has been added. Historical RefinesVia comments and SPLIT/FACTS
are explicitly retired; the new default will select only the canonical package.

[observed] `emit_refines : V2.EmitRefines` closed `2026-10-26T00:18:31Z`.
`lake build S4Shape.V2.Emit` passes (2,705 jobs); the actual V2 token-store
execution, safety, exact values, caller/inout cells, public bytes and initialized
bits are proved. Shared session-1 frozen execution and store models are reused.
Printed axiom set is exactly the standard three; no table contract is assumed.

[observed] Complete V2 `ident_refines` closed `2026-10-26T00:21:45Z`.
`lake build S4Shape.V2.Ident` passes (2,659 jobs). The new range predicate,
actual safe initialized source loads, direct lookahead call, invariant/rank and
nearest break behavior, complete returned segment and exact first rejected cursor
are proved. Frozen exact first-stop execution and uniqueness are reused from
session 1. The full relation includes exact returned values, caller/inout cells,
public bytes and initialized bits, safety, immutable bytes and footprint.
The exact V2 execution and full refinement print only the standard three axioms.

[observed] Additional static subrow: `V2.entry_shape` builds (616 jobs).
It uses generic preservation of parameter modes, result types and scalar entry
parameter declarations through compaction; it does not evaluate root execution.

[inferred] RETIRED exploration (reverted at 00:40:42Z): replace the experiment's
formatted-string expression comparison with a total recursive constructor
comparison, shared by the independent port. This makes the constructed cleanup
program kernel-reducible and changes no specified semantics or trusted predicate.
[observed] Re-export plus `cmp` at `2026-10-26T00:26:29Z` found byte-for-byte
identical V2 program serialization AND assembly, and identical V program
serialization, before and after this choice. The timed binaries and their
hash-bound span checks are unchanged. This is a constructor implementation choice,
not a new search candidate or new performance claim.

[observed] Static normalization exploration was reduced in scope at
`2026-10-26T00:40:42Z`. Expr helpers' nested-list well-founded reduction blocked
closed `decide +kernel` attempts; changing the helpers left V/V2 serializations
and V2 assembly identical but made the old independent-port identity expand too
far. One identity elaboration hit the 30,000 MB heap cap (last sampled RSS
31.457 GB); a follow-up was interrupted through its recorded foreground session.
The helper refactor and the unclosed normalization/allocation/validation modules
were removed. Original constructor helpers are restored. Retained closed work:
entry ABI shape, exact canonical entry transport, emit, complete range ident,
concrete composition and the canonical row assembly. No 40-GB process was observed.

[observed] Canonical compatibility and both coverage conjuncts closed on the
actual quoted V2 image at `2026-10-26T00:42:14Z`.
`lake build S4Shape.V2.Compatibility` passes (2,887 jobs). This directly checks
all pool names and bytes, image extent, root entry bitmap, every bitmap position,
pool bounds/disjointness and the shared placement laws. `shape_compatible`,
`shape_coverage` (F) and `variant_coverage` (V2) print only the standard three
axioms. They assume neither successful compilation nor an execution result.

[observed] Bounded encoding row closed `2026-10-26T00:45:37Z`.
`lake build S4Shape.V2.Encoding` passes (830 jobs): 27 independently checked
blocks cover all 13,750 intended code instructions and exactly their 13,750
words. `shape_encoded` assembles them using the unchanged checked encoder.
Every block and the assembly print only the standard three axioms. This is
encoding correctness for the candidate intentions, not yet IR-to-intentions
lowering/whole-compilation correctness.

[observed] Strengthened frame answer and full placement closed at
`2026-10-26T00:48:20Z`. `lake build S4Shape.V2.Frame` passes (620 jobs):
`allocation_fits` proves `frameBytes shapeAllocation ≤ 25904` from local filtering
and monotone frame-budget arithmetic, avoiding optimizer reduction. The IR and
actual image both reserve 25,904 bytes; the actual image alignment is 16.
`lake build S4Shape.V2.Placement` passes (2,927 jobs): exact code/pool words,
decode prefix, reserved instruction/register conditions, every node/call extent,
bitmap and all placement fields. These proofs have only the standard three axioms.

[observed] Canonical handoff audit passed at `2026-10-26T00:51:11Z`:
`lake build S4Shape.V2.Axioms` passes (4,442 jobs), checking 38 result cones
and 27 encoding blocks with zero admissions and only the standard three axioms.
The exact canonical conditional theorem type is checked. The assembly instantiates
closed emit and ident itself and leaves exactly eleven explicit residual row
parameters (six scan/root rows; validation, compilation, certificate, entry,
ingress). The sibling default target is now this V2 audit. The historical
session-1 proposal still has its twelve old admissions outside this target;
none is used to make the V2 result appear complete.

[observed] Generic source-entry memory transport and V2 ingress closed at
`2026-10-26T01:02:07Z`: `lake build S4Shape.V2.Ingress` passes (4,167 jobs).
`entry_start_memory` proves arbitrary memories change only the entry config's
memory field. `shape_ingress` consumes the existing compilation and certificate
rows, reuses generic S3 ingress, and restores the exact caller IR memory without
any new StateRel or whole-memory agreement assumption.

[observed] Canonical assembly updated and audit passed at
`2026-10-26T01:03:05Z`: `lake build S4Shape.V2.Axioms` passes (4,445 jobs),
41 result cones plus 27 encoding blocks, zero admissions. Exactly nine explicit
residual parameters remain. ProgramContract is derived from successful compilation
and closed entry ABI shape; ingress is derived from compilation/certificate.
Validation remains required inside the compilation row, not silently assumed.

## Session-2 one-hour checkpoint

[observed] Recorded `2026-10-26T01:03:56Z`, one hour and 17 seconds after start.
Closed: V2 construction and exact exporter identity; 310 dev files, accepted cat
and 32 goldens; two interleaved timing sessions; canonical entry/compatibility
and universal coverage; complete emit and range ident; concrete composition;
canonical conditional headline assembly; entry ABI shape; planned allocation
fits F's frame; actual image frame metadata; 27 bounded encoding blocks and full
placement; generic entry memory transport and ingress from existing static rows.
The latest audit passes 41 result cones and 27 blocks with zero admissions.

[observed] Nine independent goals remain: scan progress, values and memory;
root progress, values and memory; successful exact compilation; the syntactic
lowering certificate; paired root entry preparation. Validation and allocation
checking plus IR→symbolic lowering/label resolution are open compilation subrows.
There is no parameter-free `lexer_shape_refines`; the theorem is the explicit
row assembly. Historical RefinesVia is retired and outside the default target.

[inferred] Revised remaining estimate: approximately 8–21 lane-hours (six
scan/root rows 330–840 minutes; compilation including validation/allocation
115–270; certificate 15–45; paired entry 30–75). Encoding/placement and ingress
no longer consume separate future budgets. Next: tighten the compilation split
around the already closed blocks and use the remaining proof window on cheap
entry/allocation facts; stop all proving by `02:03:39Z`.

[observed] Resolved raw layout and scalar-subset check closed at
`2026-10-26T01:10:40Z`: `lake build S4Shape.V2.Compilation` passes (3,044 jobs),
including StaticLayout. `shape_layout_resolved`, `shape_no_lanes` and
`shape_compiles_of_rows` print only the standard three axioms. The exact remaining
compilation subrows are validation, allocation checking, 18-function symbolic
lowering, and resolution against the SAME symbolic witness. The compiler itself,
encoder and canonical theorem definitions remain unchanged.

[observed] `lake env lean -M 30000 S4Shape/V2/Hash.lean` plus an independent
Python LE-word comparison passed at `2026-10-26T00:54:04Z`: the independent port,
exporter and measured-before-refactor program serializations agree, SHA-256
`1d324bd2a502a2d562934965bbc7341d42c974e519059639246c1b278f28170e`.
The quoted candidate and measured assembly agree on all 13,828 words / 55,312
bytes, SHA-256
`86e5a35a0284c0024c80ccc7f9a0826ba694dc67a3fe5fdf676a69974199d6ad`.
All 90 timing rows retain the equality-checked binary digests, expected consumed
counts, and V2's loaded-image digest. This is artifact identity evidence, not a
claim that whole compilation or the parameter-free refinement is proved.

## Session-2 final verification ledger

[observed] Proof work stopped `2026-10-26T01:17:08Z`, before the
`02:03:39Z` proof cutoff. The requested measurement, canonical re-split and
cheap-row closure are delivered; the nine larger independent residual rows are
not presented as solved. Final verification recorded `01:18:27Z`.
Job counts below include cached/replayed dependencies, not new theorem counts.

[observed] From repo root, `E=showcase/lexer/arm-d/experiments` below is a path
abbreviation, not a shell variable required by the commands. All Lean commands
used `LEAN_NUM_THREADS=1`, foreground execution, and the sibling's 30,000 MB
heap limit. No clean/cache deletion, index mutation, commit, remote operation,
subagent or held-out input was used.

| Verification command | Final result |
|---|---|
| `python3 E/shape.py export --shapes all-no-inline-range` | Pass; Program.validate, unchanged compiler, 18 functions, 13,750 code words, frame 25,904 |
| `python3 E/shape.py build --shapes all-no-inline-range --layers base` | Pass; separate experimental executable |
| `ARM_D_IMAGE=s4homes RUSTFLAGS='-C target-cpu=native' CARGO_TARGET_DIR=showcase/lexer/arm-d/target/s4homes cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml` | Pass; normal receipt/audit and literal checks, 11,542 words / 46,168 bytes |
| `E/raw/bins/arm-d-proved --image-info`; `E/raw/bins/arm-d-s4homes --image-info` | Pass; expected S3 `af972a8a…f9` and s4homes `650cbfbd…2c` complete-image digests |
| `python3 E/shape.py verify --shapes all-no-inline all-no-inline-range --layers base --controls arm-b arm-d-proved arm-d-s4homes` | Pass: 310 dev files, accepted cat, 32 golden files; five arms, zero differing files/execution failures; four non-b arms each pass 32 projected goldens |
| `python3 E/shape.py bench --shapes all-no-inline all-no-inline-range --layers base --controls arm-b arm-d-proved arm-d-s4homes --session 21 --rounds 9 --iters 50` | Pass; 45/45 runs, unofficial |
| Same bench command with `--session 22` | Pass; 45/45 runs, reversed starting order, unofficial |
| `python3 E/shape.py summary --session 21`; same with 22 | Pass; every row has expected consumed bytes/tokens/refusals; medians above |
| `lake build S4Shape.V2.Boundary` | Pass, 2,636 jobs; all canonical entry conjuncts and canonical transport |
| `lake build S4Shape.V2.Attempt` | Pass, initially 4,167 jobs; final revised assembly also built by Axioms |
| `lake build S4Shape.V2.Emit` | Pass, 2,705 jobs; complete exact local refinement |
| `lake build S4Shape.V2.Ident` | Pass, 2,659 jobs; actual range loop and complete exact local refinement |
| `lake build S4Shape.V2.EntryShape` | Pass, 616 jobs; final scalar-parameter preservation proof |
| `lake build S4Shape.V2.Contract` | Pass, 548 jobs; contract assembly over validation/entry shape |
| `lake build S4Shape.V2.Compatibility` | Pass, 2,887 jobs; actual image compatible with F, F/V2 coverage |
| `lake build S4Shape.V2.Encoding` | Pass, 830 jobs; 27 blocks / 13,750 instructions |
| `lake build S4Shape.V2.Frame` | Pass, 620 jobs; planned allocation fits F's frame |
| `lake build S4Shape.V2.Placement` | Pass, 2,927 jobs; full placement and decode prefix |
| `lake build S4Shape.V2.EntryMemory` | Pass as dependency of final Ingress build; arbitrary-memory entry transport |
| `lake build S4Shape.V2.Ingress` | Pass, 4,167 jobs; ingress derived from compilation/certificate |
| `lake build S4Shape.V2.Compilation` | Pass, 3,044 jobs; includes closed StaticLayout and four-subrow compile assembly |
| `lake build S4Shape.V2.Axioms` | Pass, 4,446 jobs; 44 result cones + 27 blocks, zero admissions, nine explicit residual parameters |
| `lake env lean -M 30000 S4Shape/V2/Hash.lean` in sibling | Pass; exact exporter/port program identity and candidate LE-byte export |
| Inline Python independent `.long`/LE-byte, program serialization, binary digest and timing audit comparison | Pass; 13,828 words / 55,312 bytes, exact hashes above; all 90 timing rows bound to checked binaries and V2 loaded image |
| Default `lake build --log-level=error` in `validator-s4shape/` | Pass, 4,446 jobs; canonical V2 target |
| Default `lake build --log-level=error` in unchanged `validator/` | Pass, 4,394 jobs; S3 zero-admission gate and literal audits |
| `PYTHONPYCACHEPREFIX=E/raw/pycache python3 -m py_compile E/shape.py`; `python3 E/shape.py --help` | Pass; syntax and CLI surface |
| `npm run check` (two final runs) | Pass, 5.15 s / 4.79 s: 7 budget categories, 22/22 regressions, issues, 127 LLP docs / 2,733 refs / 4,839 files, zero errors/unchecked |
| `git diff --check`; independent changed/new-source inventory | Pass; 68 changed/new source files, largest 437 lines; 63 V2 Lean modules, no new admission/axiom/native_decide source |
| `git diff --exit-code -- validator showcase/lexer/fragment/ir validator-s4homes showcase/lexer/arm-d/image` | Pass; frozen IR, canonical definitions/compiler, S3, proved s4homes and deployed literals untouched |

[observed] The gate sees tracked files. The 63 new V2 modules remain untracked
because staging was forbidden; the orchestrator must rerun the gate after adding
them. They were independently checked for source caps and whitespace. No gate
or second tracker was added. The existing sibling default audit target was
switched from the retired proposal to the canonical V2 package.

[observed] Failed development commands are not counted as passing verification.
Boundary initially tried numeric reduction through opaque constructor loops,
then retained its proved entry/frame metadata facts instead. Emit required
qualified helper names and alias unfolding. Ident required explicit comparison
cases and a missing FirstStop namespace import. EntryShape's general parameter
lookup attempt was reduced to the scalar-entry case after three rounds. Frame
needed explicit reflexivity/qualified max and preserved results. EntryMemory
needed explicit Except branches and the precise forIn action; ingress needed an
explicit raw-memory projection. StaticLayout needed entry_eq before final kernel
reduction. Hash needed explicit Program/Image/BitVec types. Two wrapper path
errors were corrected before final checks. All new V2 modules are built by the
final target, apart from Hash, which was directly Lean-checked.

[observed] Ignored probes under raw/ tested Expr equality/recursion and constructor
reduction. Deriving DecidableEq for nested Expr was unsupported; a total mutual
comparison probe passed. Several reductions stayed stuck; a diagnostic pretty
printer probe hit Lean's loose-bvar panic. The attempted normalization sources
were removed after the memory-capped identity attempt and interruption already
recorded. No probe is an admitted theorem or a dependency of the handoff target.
`ps` was denied; libproc sampled only this lane's foreground Lean child for RSS.
Largest recorded sample was 31.457 GB; heap limits remained 30,000 MB throughout.

## Session-2 files and decisions

[observed] Changed tracked files: experiment `ShapeRewrite.lean` and `shape.py`;
`validator-s4shape/{FACTS.md,SPLIT.md,S4SHAPE-REPORT.md,lakefile.toml}`;
legacy `S4Shape/{Rewrite,Assembly,Attempt}.lean`. The legacy assembly/attempt
changes are retirement comments; Rewrite adds the independently constructed V2
range shape while retaining historical V.

[observed] Added 63 modules under `S4Shape/V2/`: Program, Image, Hash, Boundary,
Local, FunctionSplit, RootSplit, Composition, Contract, EntryShape, Frame,
Compatibility, Placement, StaticLayout, Compilation, EntryMemory, Ingress,
Attempt, Axioms; EmitSafety/EmitRuns/Emit; IdentCode/IdentAt/IdentAtPrepare/
IdentAtCall/IdentReadExec/IdentFetch/IdentBodyExec/IdentFrame/IdentLoop/
IdentEntry/IdentRun/IdentVariant/Ident; Encoding and Encoding/B00–B26.
Generated data, logs, timing JSONL, byte exports and temporary probes remain raw/.

[inferred] Decisions beyond the brief, all revisable: name V2
all-no-inline-range and use five locals with short-circuit byte comparisons;
carry the complete frozen entry record rather than add a frame-extension
simulation; retain old V as clearly retired evidence in a separate namespace;
represent residual rows as explicit hypotheses rather than new admissions;
use nine rotated rounds/50 samples and reverse starting order for the two
sessions; expose base-only layers and selectable controls in the existing
harness; use 512-instruction encoding blocks; prove frame fit by monotone local
filtering; derive ingress and ProgramContract from existing compilation rows
rather than duplicate them. The attempted constructor normalization was reverted.

[observed] Against the brief: task 1 complete, task 2 complete as a canonical
proved re-split, task 3 closes emit/ident plus the entry, frame, compatibility,
coverage, encoding, placement, layout and ingress subrows above. The public
parameter-free headline, scan/root equality, exact compilation and its syntactic
certificate, and paired root preparation remain open. No current theorem is
presented as a complete shape refinement. A deployed proved V2 option/receipt
and official Studio A timing are not supplied by this session.

[observed] Session-2 end: `2026-10-26T01:24:48Z`. No staging or commit.
