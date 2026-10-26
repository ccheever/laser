# sc-s4lite: closed replay into the recipe headline

[observed] Start (`date -u`): `2026-10-26 09:19:40 UTC`, at `7319bc02`.
All source changes are new `S4Shape/Callee/LiteWire*.lean` modules or new
`S4V2R/Lite/` modules. No existing source, shared relation, Prep module,
frozen IR, compiler, image, package configuration, index or commit is changed.

## Result and remaining call sites

[observed] `S4V2R.Lite.lite_recipe_refines_of_call_sites`, in
`validator-s4v2r/S4V2R/Lite/CallSites.lean`, concludes exactly:

```lean
Refines lexerS3 liteRecipeImage.toArtifact
```

[observed] Its arguments are `LiteWire.VendorCallSites`,
`LiteWire.ScanCallSites`, and `LiteWire.RootCallSites`. These are three
groups of **five concrete CallSites propositions**, not three individual
site propositions. The scan group contains the number and template helper
sites as well as the outer scan sites. The expanded theorem,
`lite_recipe_refines_of_explicit_call_sites`, takes exactly these five rows:

| Caller | Relation | Index and family |
|---|---|---|
| vendor | `Sync (fun _ _ _ => False) []` | `Bool`, `vendorCallees V2.shapeIdent` |
| number | `Sync (fun _ _ _ => False) []` | `Unit`, `LiteWire.numberCallees` (threshold only) |
| template | `Sync templateWrites []` | `Bool`, `LiteWire.templateCallees` (at, frame) |
| scan | `Sync scanWritesFor scanMutable` | `Lite.ScanCall`, `Lite.scanCallees` |
| root | `Sync (fun a _ => rootWrites a) []` | `Lite.RootCall`, `Lite.rootCallees` |

[observed] All five use `Lite.program` and `(fun _ => True)` as the allowed
predicate. They retain the original caller rows and preconditions, including
the root's **original RootPre**. There is no internal-replay, source-coverage,
bound, helper-refinement, root-body, relation, compile, entry or machine-row
hypothesis in the headline. No CallSites proposition is claimed closed.
Reducing this to just three *individual* caller-site propositions would also
require closing number's and template's nested sites; the grouping does not
hide those remaining proof obligations.

[observed] `lite_recipe_refines_of_prep_rows` accepts the corresponding exact
`PreparedSiteRows` and supplies all five CallSites using the existing
`call_sites_of_family_of_prep_rows` and vendor/scan/root specializations.
`LiteWirePrep.lean` supplies only adapters, not a new preparation definition
or a strengthened admission. In particular its root adapter uses the existing
`root_call_sites_of_prep_rows` without a continuation-adjusted precondition.

## Closed rows and terminal root

[observed] `LiteWire.scan_rows` constructs the existing `Lite.ScanRows` from
the vendor sites and scan site group. It uses Round 3's closed vendor/scan
InternalReplay exports and the number/template BodyRows exports. Punct,
trimmed-end, declaration, threshold and frame are closed FunctionRefines
results. `LiteWire.other_scan_rows` has only number/template CallSites
arguments; `LiteWire.other_root_rows` has **no arguments**.

[observed] `LiteWireCallSyntax.lean` tracks actual current and suspended
source tasks' call origins. Empty call syntax therefore rules out CallHead
at a Sync-related prefix. This closes the punct, trimmed, declaration,
threshold and frame site rows outright. Threshold and frame reuse S3's
existing summaries and footprints; their ordinary source/replay proofs use
the same Round 3 syntax/authority/bound assembly. There is no new lexer
resource contract or whole-function normalization.

[observed] `LiteWire.rootRelation` is Sync over `scopeInvocation`: only the
entry todo lists are cleared. `ScopeRootPre` retains the complete original
RootPre and identifies this cleared configuration with that original entry.
`LiteWireRoot.lean` closes `RootBodyRows` for this relation. It cuts S3's
actual completed root at the pending return, reuses Round 3's syntax,
descriptor, region and authority pieces, and uses `prefix_bound_of_halt` in
both directions to identify every reachable terminal boundary. Root caller
stacks are empty by FrameReady's maximal call rank; this is proved, not a new
entry assumption. Return typing, the target return and public bytes are proved.

[observed] Consequently:

```lean
LiteWire.root_rows :
  LiteWire.TerminalRootCallSites → Lite.RootRows LiteWire.rootRelation
```

[observed] `lite_recipe_refines_of_terminal_call_sites` is the corresponding
headline retaining exactly that terminal-site hypothesis and the scan groups.
`root_terminal_sites_of_prep_rows` also adapts generic prepared rows over the
cleared scope entry when that interface is useful.

[observed] The main headline consumes the existing root preparation output
instead. `LiteWire.root_function_refines` uses `root_frozen`, Round 3's closed
root BodyRows and the original root CallSites. `LiteWireRootFinish.lean`
converts this local root refinement to the actual `RootRefines` statement.
`LiteWireTailSetup` and `LiteWireTail` prove total call/return and step
transport when an outer root-body continuation is appended, then remove that
continuation from the actual target prefix. `LiteWireRootRun` uses the
source task invariant and the scoped-frame theorem to prove the artificial
continuation is never consumed. The result retains every actual access,
state, return value and observation. No completed target execution is assumed.

## Exact assembly handoff

[observed] Import `S4V2R.Lite.CallSites`. Once the five site rows above exist,
the direct replacement is:

```lean
S4V2R.Lite.lite_recipe_refines_of_explicit_call_sites
  vendorSites numberSites templateSites scanSites rootSites
```

[observed] Alternatively use the prepared-row headline, with
`LiteWire.ScanPrepRows` containing number, template and scan preparation and
`LiteWire.RootPrepRows` definitionally the original root PreparedSiteRows.
The terminal route remains available through `LiteWire.root_rows` and the
terminal headline. The orchestrator may import the new audit target without
changing an existing default target.

## Context and decisions

[observed] Read CLAUDE/rules/scope, LLP 0000 and foundation/current (foundation
empty), LLP 0002.003 §§11.5, 11.7, 11.8, LLP 0002.003.001 §3 decision 11,
SEARCH/LOWERING, current V2 SPLIT/FACTS/report, all callee rounds, CPREP-NOTES
and V2R-NOTES. Applied `llp-orient` and `style`. The specification remains
frozen lexerS3 and the boundary remains canonical Refines. Context handoff:
none. No held-out input, corpus run or timing experiment was used.

[inferred] Choices beyond the brief: expose five actual sites in three groups
and provide an explicitly expanded theorem; close the additional threshold
and frame leaves for the nested helper families; track call syntax for
call-free helpers; use a cleared continuation for terminal RootBodyRows but
also prove continuation removal so the public root sites retain RootPre;
provide both local and terminal headline routes; inspect new definition cones
as well as theorem cones. These are this lane's implementation choices, not
human-ratified decisions.

[observed] No interface repair is requested. `entryPair_todo` reconstructs
the existing EntryPair/CellMap after changing only todo; it does not modify
their definitions or depend on the removed root/cell coincidence formula.
The parallel preparation lane still owns actual closure of all five sites
and its shared-interface repairs. No unconditional lite refinement or
deployment/timing claim is made here.

## Files

[observed] Ten new Lean modules under `validator-s4shape/S4Shape/Callee/`:
`LiteWire`, `LiteWireEntry`, `LiteWireCallSyntax`, `LiteWireLeaves`,
`LiteWireRoot`, `LiteWireTailSetup`, `LiteWireTail`, `LiteWireRootRun`,
`LiteWireRootFinish`, `LiteWirePrep`. Two under `validator-s4v2r/S4V2R/Lite/`:
`CallSites`, `CallSitesAxioms`. This notes file is the only new prose file.

## Milestones and verification

[observed] UTC readings (`date -u`, 2026-10-26):

| Time | Milestone |
|---|---|
| 09:19:40 | Start |
| 09:34:48 | Initial scan/terminal-root row assembly builds |
| 09:36:57 | Initial conditional headline checked |
| 09:51:32 | Continuation-removal prefix lemmas build |
| 09:55:03 | Original RootPre local-to-terminal conversion builds |
| 09:56:42 | Headline reduced to five actual call sites; all root helpers closed |
| 09:58:08 | New admission/type audit builds; independent 12-source inventory passes |

[observed] The new audit checks 176 theorem cones, 53 definition cones and
five headlines, with zero admissions. It pins the grouped headline and its
fully expanded five-site statement by definitional equality. All printed
headlines use exactly propext, Classical.choice and Quot.sound. The final
direct audit passed in 1.58 seconds. Its foreground PID was 54038.

[observed] One Lean/lake process at a time, `LEAN_NUM_THREADS=1`, foreground
execution and a 30,000 MB Lean heap cap. Local build caches were APFS-cloned
from `sc-s4vint` into this worktree; no other worktree was written. No cache
was cleaned or deleted. `ps` was sandbox-denied; libproc sampled only the
recorded shape build and its children (one sample: 1,696,202,752 resident
bytes for Lean PID 54340). Final resource measurements are recorded below.

[observed] Development shape commands were
`lake build S4Shape.Callee.<Module> --log-level=error` for `LiteWireRoot`,
`LiteWireCallSyntax`, `LiteWireLeaves`, `LiteWire`, `LiteWireTailSetup`,
`LiteWireTail`, `LiteWireRootRun`, and `LiteWireRootFinish`. `LiteWireEntry`
and `LiteWirePrep` were checked as dependencies. Recipe commands were
`lake build S4V2R.Lite.CallSites --log-level=error` and the new audit target.
All final modules are in the new passing audit's closure.
Failed development checks were elaboration fixes: explicit continuation
arguments, return-type reduction, field reconstruction after todo changes,
constructor scope/indentation, monadic map distribution, namespace/binder
names and Nat annotations for audit counters. Two broad continuation-proof
build attempts were interrupted through their owned foreground sessions
(exit 130), then replaced with bounded monadic algebra and split modules.
No failed check is counted as passing evidence.

[observed] Final verification (job counts include cached dependencies):

| Command / working directory | Result |
|---|---|
| `LEAN_NUM_THREADS=1 lake build S4V2R.Lite.CallSites --log-level=error`, `validator-s4v2r/` | Pass, 5,630 jobs; grouped, expanded, terminal and prepared headlines |
| `LEAN_NUM_THREADS=1 lake build S4V2R.Lite.CallSitesAxioms --log-level=error`, same | Pass, 5,752 jobs, 2.77 s; foreground PID 53916; peak child RSS 2,505,392,128 bytes |
| `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4V2R/Lite/CallSitesAxioms.lean`, same | Pass, 1.58 s; 176 theorem / 53 definition cones, five headlines, two exact types, zero admissions; PID 54038 |
| `LEAN_NUM_THREADS=1 lake build --log-level=error`, `validator-s4shape/` | Pass, 4,789 jobs, 104.41 s; default V2 audit; PID 54042 |
| Same default command, `validator/` | Pass, 4,394 jobs, 1.03 s; unchanged S3 admission/literal audits; PID 54472 |
| Same default command, `validator-s4homes/` | Pass, 5,043 jobs, 1.04 s; PID 54475 |
| Same default command, `validator-s4v2r/` | Pass, 5,686 jobs, 1.16 s; original recipe audit; PID 54478 |
| `npm run check`, repository root | Pass, 4.58 s; seven budget categories, 22/22 regressions, issues, 128 LLP documents / 3,905 references / 5,829 files; zero errors or unchecked references |
| Independent Python inventory of new sources and note | Pass: 13 files, 12 Lean modules / 1,314 Lean lines, largest 209 lines; all 12 new LLP reference targets resolve; no cap, newline or whitespace errors |
| `git diff --check`; `git diff --exit-code`; protected-path diff | Pass; all tracked sources/configuration remain unchanged |

[observed] The sequential direct-audit/default-build wrapper exited zero,
with no failed checks and an aggregate peak child RSS of 2,494,578,688 bytes.
This is the wrapper's measurement, not a claimed peak for every earlier
development attempt. The largest measured audit-build peak is in the table.

[observed] Verification completion (`date -u`): `2026-10-26 10:01:33 UTC`.
All requested non-call rows and both headline interfaces are proved. Five
explicit call-site obligations remain with the preparation lane, as listed
above; no extra semantic/body row remains. The one-hour checkpoint would be
`10:19:40 UTC`, and the 2h15m cutoff `11:34:40 UTC`; neither was reached.
No checkpoint time or revised proof estimate is fabricated for an unreached
milestone. No fallback was used for an internal or terminal-body field.

[observed] The repository gate sees tracked files. Staging is forbidden, so
the orchestrator must rerun it after adding these new files. Their actual Lean
cones and independent source/reference inventory have been checked. No
subagent, remote command, held-out access, staging or commit was used.

[observed] End (`date -u`): `2026-10-26 10:02:33 UTC`. Final inventory:
13 new files, zero errors; tracked diff empty. No staging or commit.
