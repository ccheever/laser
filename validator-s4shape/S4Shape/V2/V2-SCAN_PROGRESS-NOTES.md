# V2 scan_progress lane

[inferred] Lane sc-s4vsp, following the orchestrator brief. Work is confined to
13 new modules below `S4Shape/V2/Scan/` and this note. No tracked shared file,
frozen IR, compiler, S3 theorem, row interface or assembly was changed.

## Result

[observed] The requested unconditional `scan_progress` row is **open**.
`S4Shape.V2.scan_progress_of_rows` is a proved assembly with exactly this type:

```lean
ScanProgress.CodeRows → ScanProgress.BodyRows → EmitRefines → IdentRefines →
  Completes LaserFragment.fn_934 shapeScan ScanPre
```

[observed] The lane audit checks 42 proof cones with zero admissions and only
`propext`, `Classical.choice`, and `Quot.sound`. The conditional assembly has
those same three axioms. No `sorry`, added axiom, or `native_decide` was used.
The default canonical package still has its existing open semantic rows.

[observed] Closed independently of the residual body rows:

- Actual V2 outer constructor spine through both `scanLocals` passes:
  `scan_spine`, `body_shape`, `outer_shape`.
- Actual simplified V2 annotation and retained cursor declaration:
  `annotation_eq`, `cursor_decl`. These use structural rewrite laws, the
  equation lemmas for substitution, and local-filter retention; they do not
  normalize the whole transformed function.
- All target annotation/rank checks. Paired initialization and real loop
  admission are proved conditional only on the three syntax equalities below.
- Separate finite source/target paths, prefix safety and immutable-byte
  composition, frozen-cursor rank induction, natural exit, and construction
  of the exact `PairedRuns` required by the existing row interface.
- `frozen_scan_complete` extracts S3's actual safe frozen completion from exact
  `ScanPre`. `frozen_whitespace`, `frozen_comment`, `frozen_routing` and
  `frozen_body_progress` expose actual S3 branch paths and resource postconditions.
- Source-byte and initialization agreement, safe V2 source fetching and length
  evaluation, exact source/token descriptors, and renamed caller-cell equality
  at each synchronized checkpoint.

[observed] `Path` retains the active frame and caller stack at both endpoints.
Consequently the final returned Segment cannot use a nested callee's pending
return. Target return values are unconstrained here, matching the independent
progress row; return-value equality remains the separate `scanValues` row.
`Sync` carries the frozen `ScanInvariant`, classification flags, exact current
formal reads, original entry aliases, public bytes/initialization, both current
write/effect bounds, both immutable prefixes, and V2's contract/pools.

## Exact residuals and estimates

[inferred] Remaining lane-minute estimates below are estimates, not observed
proof costs. Shared prefix/commit work can reduce the sum. The revised serial
remaining estimate is approximately 3–7.5 lane-hours, beyond this attempt's
remaining proof budget. This is the reason for handing off the proved split.

[observed] `CodeRows` has exactly three fields; the actual outer shape,
annotation, and local-declaration certificates are already closed:

| Field / exact statement in `Scan/Code.lean` | State | Estimate |
|---|---|---:|
| `initialization_shape : initialization = .seq .skip (.assign "i@1393" (.local "start@1300"))` | open | 5–15 |
| `prep_shape : prep = .seq .skip .skip` | open | 5–15 |
| `condition_shape : condition = .binary .lt .unsigned (.local "i@1393") (.local "end@1289")` | open | 5–15 |

[observed] The five independent fields of `BodyRows` in `Scan/Rows.lean` are:

| Field / precise statement | State | Estimate |
|---|---|---:|
| `whitespace : Route White` | open target transport; frozen path closed | 15–45 |
| `comment : Route Comment` | open target transport; frozen path closed | 20–60 |
| `identifier : EmitRefines → IdentRefines → Route Identifier` | open target transport; frozen path closed | 45–90 |
| `decimal : EmitRefines → Route Decimal` | open target transport; frozen path closed | 45–90 |
| `quoted : EmitRefines → Route Quoted` | open target transport; frozen path closed | 45–120 |

[observed] `Route select` universally quantifies over `Origin` and `BodyPoint`.
On the selected frozen byte/lookahead, it supplies either real finite source
and target paths to pending returns in the scan's own scope, or real finite
paths to a new synchronized header with a strictly larger cursor. These are
smaller body-iteration obligations, not renamed whole-function completion.
`White` selects whitespace; `Comment` selects nonwhite `//`; `Identifier`
selects nonwhite/noncomment identifier-or-punctuation; `Decimal` selects
nonwhite/noncomment digits; `Quoted` selects nonwhite/noncomment quote,
backtick, or color introducer. Each definition is explicit in `Rows.lean`.

[inferred] The identifier transport must cover unchanged `vendor_end` calling
changed `ident_end`. The decimal and quoted transports must cover the unchanged
numeric/template helpers in the changed program context. Constructor equality
alone does not discharge those substitutions. The three lexical transports
also need the target classification/emission tail; that work can be shared.

## Interface requests

[observed] Bare kernel normalization is insufficient for the current constructor:
`Rewrite.same` compares `reprStr` strings, whose pretty printer calls private
partial functions; `Rewrite.subst` is well-founded/irreducible and needs its
equation lemmas. A direct probe of reflexive `Rewrite.same` does not reduce with
`decide` (it is provable by rewriting reflexivity). Session 2 recorded the same
normalization frontier. No runtime evaluation was accepted as a proof.

[inferred] Orchestrator request: supply the three finite syntax certificates
above, either by further structural proofs or through a proof-friendly shared
constructor with the candidate identity retained. This lane does not change
shared constructors or demand a particular fix.

[observed] A development assumption that target and frozen annotations were
constructor-equal was wrong: V2 removes redundant `true` terms. It was replaced
by the proved `annotation = expectedAnnotation`, and `expectedAnnotation`
contains the actual simplified terms and original sites. The final assembly
has no frozen-annotation-equality hypothesis.

[inferred] Assembly integration once the residuals close: import
`S4Shape.V2.Scan.Progress` and fill `SemanticRows.scanProgress` with
`scan_progress_of_rows codeRows bodyRows`. No shared assembly edit was made.
The optional lane-local audit is `S4Shape.V2.Scan.Axioms`.

## Files and decisions

[observed] Created Lean modules: `Code`, `Spine`, `Paths`, `State`, `Header`,
`Initialization`, `Admission`, `Rows`, `Progress`, `Frozen`, `FrozenRoutes`,
`Resources`, `Axioms`, all below `S4Shape/V2/Scan/`. Created this note. All
shared files retain their previous contents.

[inferred] Choices not dictated by the brief: split at paired outer-loop
checkpoints; use the frozen cursor rank rather than either interpreter fuel;
retain original `EntryPair` plus current effects to derive caller-cell equality;
use five body-route residuals; retain a finite syntax bundle while sealing its
outer structure/annotation/local subrows separately; add a lane-local proof-cone
audit without changing the package default or adding a gate. An exploratory
universal body-transport wrapper was removed because it demanded simulation of
arbitrarily long source paths rather than just the selected iteration.

## Verification

[observed] Successful final verification commands:

- In `validator-s4shape/`, `LEAN_NUM_THREADS=1 lake build
  S4Shape.V2.Scan.Axioms --log-level=error`: pass, 2,647 jobs; all 13 lane
  modules checked, 42 audited cones, zero admissions.
- In `validator-s4shape/`, `LEAN_NUM_THREADS=1 lake build --log-level=error`:
  pass, 4,446 jobs; unchanged default canonical package audit passes.
- In the repository root, `npm run check`: pass, 5.07 s; seven budget
  categories, 22/22 regression tests, issue formatting, 127 LLP documents,
  2,746 references in 4,644 files, zero errors/unchecked. New lane files are
  untracked because the brief forbids staging; the orchestrator must rerun
  the tracked-file gate after adding them.
- `git diff --check`: pass. Direct Python inventory of the new source files:
  13 Lean files, 1,309 lines, largest 316; source cap and trailing whitespace
  pass. Kernel auditing, not this inventory, verifies absence of admissions.

[observed] Final direct audit: `LEAN_NUM_THREADS=1 lake env lean -M 30000
S4Shape/V2/Scan/Axioms.lean` passes with 42 cones, zero admissions and only the
three permitted standard axioms on all four printed results. In `validator/`,
`LEAN_NUM_THREADS=1 lake build --log-level=error` passes, 4,394 jobs;
`Validator.S3.Axioms` passed in 255 seconds. No S3 source changed.

[observed] Targeted development builds also passed for `Paths`, `State`,
`Header`, `Initialization`, `Rows`, `Progress`, `Spine`, `Frozen`,
`FrozenRoutes`, and `Resources`. Failed development attempts were corrected:
opaque/well-founded reduction; namespace/binder inference; continuation record
rewrites; symbolic local lookup predicates; and the incorrect raw annotation
identity. No failed command is counted as passing.

[observed] Foreground only, one Lean/Lake workload at a time; no clean/deleted
cache, detached process, subagent, remote command, held-out input, timing,
staging or commit. Sibling proof builds use the existing `-M 30000` heap limit.
`ps -o pid,rss,command -p $$` was sandbox-denied; no measured RSS claim is made.

## UTC milestones

[observed] UTC readings came from `date -u`:

| UTC | Milestone |
|---|---|
| 2026-10-26 01:30:18 | Start |
| 2026-10-26 01:56:42 | First conditional assembly/source audit: 33 cones |
| 2026-10-26 02:05:52 | Final proof/source-inventory checkpoint: 42 cones |
| 2026-10-26 02:06:28 | Proof work stopped; final verification/documentation only |

[observed] The one-hour checkpoint (02:30:18), two-hour proof cutoff
(03:30:18), and 2.5-hour deadline (04:00:18) were not reached. This is a
bounded partial result with explicit smaller residuals, not a closed row.

[observed] Final verification completed at 2026-10-26 02:09:29 UTC. All required
default/audit/repository checks passed. The unconditional row remains open.

[observed] Lane end (`date -u`): 2026-10-26 02:10:09 UTC, elapsed 39 minutes
51 seconds. No one-hour or two-hour checkpoint was reached.
