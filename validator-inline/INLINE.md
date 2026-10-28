# IR inlining on the proved V2 shape

**Status:** Session 2 complete; M0–M4 pass, unconditional inline image refinement checked
**Author:** Codex, lane sc-inline
**Date:** 2026-10-27 UTC

[observed] Session 2 closes
`SInline.lexer_inline_recipe_refines : Refines lexerS3 inlineRecipeImage.toArtifact`
without hypotheses. Its exact owned admission audit is **0**; the headline
uses only `propext`, `Classical.choice`, and `Quot.sound`. The image and M0
measurements are unchanged. Sources: [Complete.lean](SInline/Complete.lean),
[Audit.lean](SInline/Audit.lean), and the session-2 evidence below.

## Session 1 — historical checkpoint, retained

[inferred] This lane implements the orchestrator's layer-1 assignment under
[LLP 0002.003.001 §7.2](../llp/0002.003.001-s4-search-record.research.md#72-promotion-and-inlining-on-v2-and-the-table-free-control).
The brief's decisions are attributed to the orchestrator, not to ccheever.
Foundation is empty. The source and timed boundaries remain those of
[LLP 0002.003 §3.3](../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).

[observed] M0 passes: the inline image is **10.76% / 10.68% faster** than
V2 in two sequential, interleaved sessions on shared Studio B. These are
unofficial measurements, with no Studio A result claimed. Sources:
`raw/inline/timing-{1,2}.jsonl`, `results.json`, `milestones.txt`.

[observed] `SInline/Program.lean` quotes the V2 scanner and root with the
existing SHAPE IR inliner applied. It substitutes seven `emit` sites, one
`ident_end` site and one `punct` site. The root has six emits; the scanner
has one site for each helper. The standalone helpers remain, including
`ident_end` for vendor calls. The constant pool is unchanged: **309 bytes
plus three padding bytes**, with no identifier tables. The entry layout is
unchanged. Private allocation grows **19,872 → 20,240 bytes**, inside the
frozen **25,904-byte** extent. Sources: `raw/inline/{v2,inline}.json` and
the kernel-checked `constants_eq`, `entry_eq`, `layouts_eq`.

| Candidate | Total words | Core code words | Executed instructions | Session 1 ms [range] | Session 2 ms [range] |
|---|---:|---:|---:|---:|---:|
| V2 | 8,324 | 8,246 | 216,101,350 | 8.273 [8.244–8.330] | 8.193 [8.144–10.200] |
| Inline | 9,045 | 8,967 | 191,337,804 | 7.383 [7.279–7.400] | 7.317 [7.260–8.781] |
| V2 + diagnostic promotion/cleanup | 5,544 | 5,466 | 157,576,491 | 6.456 [6.376–6.485] | 6.462 [6.359–7.704] |
| Inline + diagnostic promotion/cleanup | 5,885 | 5,807 | 130,117,643 | 5.284 [5.219–5.337] | 5.271 [5.192–6.390] |

[observed] Inlining removes **24,763,546 instructions (11.46%)** before
promotion. With the same fixed promotion/cleanup diagnostic on both inputs,
it removes **27,458,848 (17.43%)**, with **18.15% / 18.43%** lower elapsed
medians. Thus the gain is already present before promotion. The diagnostic
uses the existing unproved allocator and twelve-pass cleanup; it is neither
a layer-2 proof nor an isolated causal measurement of promotion alone.
Sources: `screen.py`, per-image `*-promotion.json`, `*-dynamic.json`.

[observed] The dev-concatenation counters remove all **259,741 `emit`**
and **81,756 `punct`** calls; `ident_end` drops **94,629 → 83**, retaining
vendor calls. Helpers lose 56,748,720 attributed instructions while the two
callers gain 31,985,174; other function totals are unchanged. Their net is
exactly the 24,763,546 reduction above. Inlined work is charged to the
callers, so the helper difference alone is not an instruction saving.
Source: `raw/inline/call-attribution-check.json` and `*-dynamic.json`.

[observed] V2PROMO's **5.114 M** marginal starts from its **115.044 M**
cleaned recipe stack; this IR screen starts from the proved **216.101 M**
V2 image. The two deltas therefore use different starting images. Sources:
[V2PROMO measurements](../showcase/lexer/arm-d/experiments/V2PROMO.md#checked-interleaved-measurements)
and the table above.

[observed] Every ordinary and counter binary in the table passes **310 dev
files, the dev concatenation, and 32 goldens** (343 inputs), with zero span
differences or execution failures. Expected golden projections also pass
**32/32** for each. Counters count original core instructions and are never
timed. The original `bench/run.mjs` uses nine rotating rounds, 50 calls per
process, five warmups, batch one and `--unofficial`; session two reverses
the binary order. All **72/72 timing rows** consume 1,451,061 bytes and
produce 259,741 tokens and zero refusals. Input SHA-256:
`eb0a89da0b4ae5c1847d8e9d2260e8cacfdbb8f00dab2a3fd031b54e087d470b`.
Sources: `raw/inline/checked.json`, `shape-inline-*-*.log`, timing JSONL.

[observed] The fresh V2 compilation reproduces its complete proved pin:
`f2821ad4d1a0ba8bc2c304db3b90a34c610c00fdf5e5c9f6ee9ae92b56d7c7cf`.
The complete inline image SHA-256 is
`891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c`.
The build checks the full linked image extent against assembled bytes for
both ordinary and counter binaries. Sources: `*-image.json`, `*-linked.json`.

[observed] The image grows by **721 words (8.66%)** while removing 11.46%
of executed instructions. No final 1.35–1.4× arm (c) result has been measured
or proved by this layer. Sources: the image/instruction table above and
`raw/inline/results.json`.

[observed] **The whole inline image is not yet proved.** The requested
unconditional `SInline.lexer_inline_recipe_refines` does not exist. The
checked result `recipe_refines_of_remaining` has three explicit scanner
route hypotheses. A zero-admission audit of this supporting library cannot
turn that conditional statement into an unconditional headline. Sources:
[SInline/Remaining.lean](SInline/Remaining.lean),
[SInline/RootComplete.lean](SInline/RootComplete.lean).

[observed] M1 closes one generic actual-source call-substitution construct,
`call_substitution_with_source`, followed by **nine helper-site comparisons**:
**seven `emit`, one `ident_end`, one `punct`**. It composes real source call
setup/return, left-to-right snapshots, alpha renaming, mapped inout cells,
result assignment, and structured local exits. Its supported result arity is
**zero or one**; loop atoms retain their own execution/realization obligation,
and the continuation conversion requires that returns do not escape such
loops. The identifier loop is a checked local-break instance. This is a
reusable supported-construct theorem with explicit typing, freshness and
primitive obligations, not a theorem about every arbitrary function body.
Sources: [SInline/CallLaw.lean](SInline/CallLaw.lean),
[SInline/Cps.lean](SInline/Cps.lean),
[SInline/EmitEquivalence.lean](SInline/EmitEquivalence.lean),
[SInline/Ident/Equivalence.lean](SInline/Ident/Equivalence.lean),
[SInline/PunctEquivalence.lean](SInline/PunctEquivalence.lean).

[observed] The site admissions derive clone initialization from ordinary
caller reads and execute the snapshots. They do not assume fresh cloned
locals already contain arguments. The shared homes may retain stale values
between sites; only successful initialized reads are transported, and the
extra private homes are masked in the reused logical scanner relation.
Sources: `EmitArguments.lean`, `Snapshots.lean`, `Ident/Admission.lean`,
`PunctCall.lean`, `PrivateProjection.lean`, `EffectProjection.lean`.

[observed] M2's root side closes from the single function-local scanner
refinement. It reuses the existing `RootJoint` state/stage relation through
a projection of the original 80 locals, while the real root has 84 locals.
Initialization, physical line/trim/declaration handling, fallback emission,
indentation, push/pop/dedent/reinsertion, refusal restoration, success newline,
EOF and the final return all have actual checked inline paths. The borrowed
scanner call transport uses the real 129-local inline scanner and nine inout
aliases. Sources: `RootComplete.lean`, `RootReplay.lean`, `RootScanPost.lean`,
`RootIndentationStage.lean`, `RootNormalDedent.lean`, `RootRefusalStage.lean`,
`RootEofStage.lean`, `RootSuccessStage.lean`, `RootFinal.lean`.

[observed] M2's scanner side reuses `ScanJoint`'s original source invariant,
cursor/rank and logical checkpoints with a private-home projection of the
original 88 locals. Actual initialization, loop admission, natural return,
whitespace backedge, both comment exits, initialized byte loads, nonslash
begin/column capture, nondash vendor setup, identifier dispatch, decimal
entry and all three quoted selectors are checked. The ordinary nondash letter/underscore identifier path closes through the
real cloned identifier call, result assignment, common emit and backedge.
Ordinary punctuation also closes: all four selectors, initialized lookahead,
argument snapshots, cloned call, result/kind assignment, local refusal and
cursor/depth updates reach a checked return or the common commit boundary. The common commit and
cloned emit execute together with an exact
byte/initialization model, restore the source invariant, and return through
the actual loop backedge. Identifier result assignment also reaches that
shared candidate boundary. Sources: `ScanRelation.lean`,
`ScanInitialization.lean`, `ScanFinished.lean`, `ScanWhiteRoute.lean`,
`ScanCommentRoute.lean`, `ScanLoaded.lean`, `ScanEntry.lean`,
`ScanNondash.lean`, `ScanDecimalEntry.lean`, `ScanQuotedEntry.lean`,
`ScanInlineEmit.lean`, `ScanCommitPrepare.lean`, `ScanCommitTarget.lean`,
`ScanCommitPair.lean`, `ScanCommit.lean`, `ScanIdentAssign.lean`,
`ScanIdentCall.lean`, `ScanPunctCall.lean`, `ScanNondashPositive.lean`,
`ScanPunctEntry.lean`, `ScanRead.lean`, `ScanPunctRead.lean`,
`ScanPunctInvoke.lean`, `ScanCandidateLocal.lean`, `ScanPunctTail.lean`,
`ScanPunctBody.lean`.

[observed] What remains is the **other token-path composition**: slash/dash/vendor
identifier cases, decimal execution, and string/template/color execution,
joined to the actual helper replacements
and the now-closed common commit/backedge. The remaining interface is
`Remaining.Rows`: `identifierOther` has type `EdgeIdentifier`, restricted
to byte 47 (slash) or byte 45 (dash); both ordinary letter/underscore and
ordinary punctuation are closed. `decimal` and `quoted` remain whole
token-body obligations. Its rows start after a proved initialized byte load and end at a checked matching
return or at `ScanCandidate.Point`; common commit/backedge execution is
already supplied. The broader `ScanTokenRows.Rows` and `ScanLoadedRows.Rows`
interfaces remain available. `scan_refines_of_routes`
assembles return values, public bytes, all formal reads, actual effects and
caller-cell equality, then `recipe_refines_of_scan` supplies the complete
root and canonical lowering. Sources: `Remaining.lean`, `ScanTokenRows.lean`, `ScanLoadedRows.lean`, `ScanRows.lean`,
`ScanReplay.lean`, `RootComplete.lean`, `Composition.lean`, `Lowering.lean`.

[inferred] The next joins can start from `ScanDecimalEntry.enter` and
`ScanQuotedEntry.quoted_entry`. Program-parametric number, vendor and
template refinements already exist in `Helpers.lean`; their real scanner
call checkpoints still need joining. For slash lookahead,
`Ident.ExtendRead.control` already transports the old direct-read certificate
under the enlarged declarations. The slash/dash route compositions and
stateful quoted effects remain work, not supplied assumptions hidden in a
headline. Sources: `Helpers.lean`, `Ident/ExtendRead.lean`, `Remaining.lean`.

[observed] `SInline.recipe_compiles` closes through staged kernel checks of
the unchanged proved recipe compiler. `ImageCheck.lean` binds its image to
the M0 bytes and SHA-256. A direct compiler-success computation first
exhausted its configured memory limit after **166.0 seconds**, at
**33,027,670,016 bytes** maximum child RSS; this was a failed computation,
not an interface refutation. Staging avoids repeating it. Sources:
`raw/inline/compilation-direct-resource.json`, `stage.py`, `SInline/Stage/`,
`SInline/Compilation.lean`, `SInline/ImageCheck.lean`.

[observed] The final punctuation integration encountered two distinct existing
finite-control interpreters: leaf and core have different `Flow` types.
Increasing recursion depth did not solve the attempted implicit conversion.
Reusing the existing `ExtendSymbolic.read` lemma transports the leaf read
certificate under the added declarations; `ScanRead.pair` then restores
the same scanner checkpoint. The new candidate adapter transports local
cursor/depth tails into that checkpoint. All of these formulations were
kernel checked; no needed interface was refuted. Sources:
`ExtendSymbolic.lean`, `ScanRead.lean`, `ScanCandidateLocal.lean`,
`raw/inline/proof-logs/`.

[inferred] Implementation decisions not dictated by the brief: reuse the
existing SHAPE `inlineFn` and literal quoting; retain standalone helpers
needed by other callees; use fixed promotion/cleanup controls only as a
separate diagnostic; stage the compiler-success proof; restrict the generic
call construct to the helpers' zero-or-one-result interface; retain minimum
token/source resource views; reuse the leaf-interpreter extension for
its distinct control type; and project extra private homes into the old joint relations while executing the real
new frame. All additions stay in this new package. No additive helper in an
existing package was needed.

[inferred] At the cutoff, layer 1 has used the full **10-hour wall box**;
its **12-hour remaining estimate** projects roughly **22 hours total**.
The generic supported call construct closed inside the original price band;
consumer integration into complete scanner/root execution dominates the
remaining cost. This is a planning projection, not another measured result.
Sources for the measured intervals are the milestone table below.

[inferred] The observed integration cost raises the planning estimates for
ordinary private-home promotion from SEARCH's **14–30** to **24–48 lane-hours**,
and for the useful recipe bundle from V2RETUNE's **20–45** to **32–64 lane-hours**,
including each layer's consumer integration. Reserve another **8–16 hours**
for final combination, image/audit/review and official timing across layers.
The ordinary-home estimate covers the layer-2 scope; V2PROMO's broader
**28–60 h** allowance includes caller-home extensions. These are revised
estimates, not approved budgets. Inlining's actual
scanner integration remains unfinished, so the estimates retain substantial
uncertainty. Sources for the previous prices:
[SEARCH](../showcase/SEARCH.md#price-the-proof-not-just-the-speed),
[V2RETUNE](../showcase/lexer/arm-d/experiments/V2RETUNE.md#prospective-proof-layers-and-price-on-v2).

[observed] Process discipline had two violations: at about **10:47 UTC**,
an owned build briefly overlapped an orphaned owned process; at about
**17:54 UTC**, treating a still-running poll as completed overlapped two
owned builds for about **seven seconds**. The affected builds exited and
were rerun; the second overlap stayed below 2 GB per Lean child. The raw
runner now uses an atomic owned-build lock and refuses a second launch.
No other lane's processes were killed. Sources: `raw/inline/milestones.txt`,
`raw/inline/proof-logs/`, `raw/inline/run-lean.py`.

[observed] The final Git inventory check initially exposed unignored build
and raw evidence files in the new package. Adding its local `.gitignore`
resolved this: Git now lists exactly the **496** intended source/config/report
candidates, with zero unexpected files, zero staged changes and zero existing
tracked changes. Both raw evidence and `.lake` products are ignored; the
owned-build lock is released. Source: `raw/inline/git-scope-check.json`.

[observed] The Studio A handoff is `raw/inline/inline.bin`, `bins/inline`,
its V2 controls, diagnostic controls, metadata, and **17-file SHA256SUMS**.
`raw/inline/rerun-interleaved.sh` verifies the manifest and runs two reversed
nine-round sessions using the original harness without `--unofficial`.
The lane's own sessions use `--unofficial`. No proof receipt or accepted-image
replacement has been issued. The raw bundle is git-ignored and must be
copied separately for Studio A. Sources: that manifest/script and `screen.py`.

[observed] The final package contains **496 new source/config/report files**:
**489 Lean modules**, including **172 staged compiler modules**, two Python
scripts (`screen.py`, `stage.py`), three Lake/toolchain files, a package `.gitignore` and this report.
All are under `validator-inline/`; no existing package helper was added.
The package-local ignore file excludes `.lake/`, `raw/` and `__pycache__/`;
Git's new-source listing is checked against the exact inventory.
The Lean sources contain **31,368 lines**; the largest source is the
**489-line** import aggregator. Every Lean file has an LLP reference; the
manual check validates **494 source references**, all local report file links,
new-file whitespace/newlines and Python syntax. The exact path inventory is
`raw/inline/session1-source-files.txt`. Source: `raw/inline/session1-new-package-checks.json`.

[observed] The exact owned audit is **0 admissions / 5,491 declarations**,
with no added axioms. It traverses **35,239 reachable declarations**, finds
no project execution overrides, and checks all **489** new Lean sources and
the Lake options. Printed axioms of all audited roots, including the
conditional recipe results, are confined to `propext`, `Classical.choice`,
`Quot.sound`. Sources: `SInline/Audit.lean`, the default-build and direct-audit
logs under `raw/inline/proof-logs/`. This audits supporting results; the
unconditional M3 headline remains absent.

[observed] Named public `SInline` theorem counts are split by explicit module
ownership in `Audit.lean`, rather than calling the caller-specific work
generic. The **one central generic call law** has **nine semantic site
instances** (7/1/1); the broader audited counts below also include structural
support and compiler certificates.

| Named theorem category | Count |
|---|---:|
| Generic/shared infrastructure (explicit owner list) | 238 |
| Helper and caller integration, including site execution/comparison | 2,103 |
| Literal/site certificates (`Instances`, `Sites`) | 150 |
| Staged compiler/result checks | 714 |
| Total named public namespace theorems | 3,205 |

[observed] Final verification commands and outcomes follow. Commands run from
the new package unless a different working directory is shown. Lean commands
were launched through the raw runner with `LEAN_NUM_THREADS=1`, a 30,000 MB
Lean limit and a 40 GB owned-process monitor. No `.lake` was cleaned or deleted.

| Command / check | Result |
|---|---|
| `python3 screen.py build`, `verify`, `count` for V2/inline; fixed `promotion`, then build/verify/count for both diagnostics | PASS: eight binaries × 343 inputs, zero span differences/errors; expected goldens 32/32 each |
| `python3 screen.py bench v2 inline v2-promoted inline-promoted --session 1`, then `--session 2`; `summary`; `manifest` | PASS: two sequential reversed interleaved sessions, 72/72 correct rows, both gains >3% |
| `lake build` (actual default targets, via `python3 raw/inline/run-lean.py`) | PASS: 6,678 jobs; audit above |
| `lake env lean -M 30000 SInline/Audit.lean` (via raw runner) | PASS: exact same zero-admission/axiom/source/override checks |
| `lake env lean -M 30000 SInline/ImageCheck.lean` (via raw runner) | PASS: 9,045 words, exact M0 bytes and SHA-256 pin |
| `npm run check` (repository root) | PASS: 7 budget categories; 22/22 cap tests; issue format; 129 LLP docs, 5,173 refs in 7,752 files, 0 errors/unchecked |
| `shasum -a 256 -c SHA256SUMS` (raw bundle) | PASS: 17/17 files |
| `sh -n raw/inline/rerun-interleaved.sh` | PASS; script is executable |
| Counter call/function reconciliation | PASS: 56,748,720 helper difference − 31,985,174 caller increase = 24,763,546 net; other function counts unchanged |
| `otool -L raw/inline/bins/inline` | Only the standard `/usr/lib/libSystem.B.dylib` dependency |
| `python3 raw/inline/verify-new.py` | PASS: new sources/refs/links/caps/whitespace, compiler-image equality, eight checked binary hashes, all timing rows and dev-input hash |
| Git new-source inventory / ignore / lock check | PASS: exactly 496 candidates, raw and `.lake` ignored, no owned build active |
| `git diff --check` (repository root) | PASS |
| `git diff --exit-code -- . ':(exclude)validator-inline'` (repository root) | PASS: all existing tracked source, frozen IR, proof packages and headlines unchanged |

[observed] The budget and issue portions of `npm run check` use tracked
files (`scripts/caps.mjs`, `scripts/issue.mjs`); `ref-check` walks the filesystem
and includes the new source references. The brief forbids staging in this
lane. The new files were also checked explicitly by the kernel source audit
and the raw new-package checker. The orchestrator must rerun the complete
repository check after adding them. No staging operation, commit, stash,
checkout, reset, push, subagent or remote command was used.

[observed] The complete M0 subprocess arguments are in
`raw/inline/commands.txt`. Iterative owned Lean build records, including
unsuccessful formulations and interrupted computations, are indexed in
`raw/inline/verification-commands.{json,tsv}`. Initial resource records without
recorded argv are marked as such; commands were not invented for them.
The index contains **279** retained records: **129 pass**, **149 failed
formulations**, and **one stopped computation**; eight initial records lack
argv. Failures before the final passing build are retained as failures, not
admissions or kernel refutations. Source: `verification-summary.json` and
adjacent logs.

[inferred] **Remaining estimate: 12 additional hours** to close the three
remaining token-body rows, obtain the unconditional M3 headline, and complete
its final audit/review. This is one estimate at the deadline, informed by the
closed call/commit, ordinary identifier and ordinary punctuation work; it
is not a claim that the remaining bodies are merely mechanical.

[observed] Wall-clock checkpoints below were recorded with `date -u` and are
retained in `raw/inline/milestones.txt`. Intervals describe wall-clock
milestones; compiler staging and supporting work overlapped milestones.

| Event | UTC, 2026-10-27 | Wall interval |
|---|---|---|
| Start | 09:57:02 | — |
| M0: GO, two sessions complete | 10:03:15 | 6m 13s |
| M1: generic call law and seven emit comparisons | 13:22:30 | 3h 19m 15s after M0 |
| M2 partial: all root stages under scanner refinement | 17:58:24 | Checkpoint |
| M2 partial: all helper joins, common commit/backedge, ordinary identifier; begin M4 validation | 19:14:27 | 5h 51m 57s after M1 |
| M2 partial: ordinary punctuation fully joined; identifier residual reduced to slash/dash | 19:37:02 | Checkpoint during M4 |
| M2 complete | Not achieved | — |
| M3 unconditional headline | Not achieved | — |
| M4 / End | 19:57:27 | 10h 00m 25s total; 0h 43m 00s since M4 began |

[observed] The hard cutoff was **2026-10-27 19:57:02 UTC**. The final
report stamp is **2026-10-27 19:57:27 UTC**, with **10h 00m 25s** wall
clock from the recorded start. M2 and M3 remain incomplete; the lane stops
with the conditional result and the exact residual interface above. Source:
`raw/inline/milestones.txt`.

## Session 2 — remaining routes and unconditional headline

[observed] Session 2 began **2026-10-27T21:11:13Z**, with a **12-hour**
box ending **2026-10-28T09:11:13Z**. It continued the checked first-session
modules from f48e24b3. It did not reconstruct the image, redo M0, or change
any existing source proof, frozen IR, recipe compiler, canonical transport,
or headline outside this package. All new route proofs and adapters are
under `validator-inline/SInline/`. Sources: Git scope check, the milestone
file `raw/inline/milestones-session2.txt`, and the new modules listed below.

[observed] All residual rows are discharged by `ScanEdges.route`,
`ScanDecimal.route`, and `ScanQuoted.route`. `Complete.lean` supplies those
closed proofs to the existing `recipe_refines_of_remaining`; that theorem
already composes the scanner, root, proved recipe lowering and canonical
transport. The resulting requested headline has no hypotheses. The older
conditional theorems and their statements remain unchanged. Sources:
[Complete.lean](SInline/Complete.lean), [Remaining.lean](SInline/Remaining.lean),
[Composition.lean](SInline/Composition.lean), [Lowering.lean](SInline/Lowering.lean).

[observed] The slash route transports the existing checked lookahead into
the enlarged caller frame and reaches ordinary punctuation. Dash routing
executes the real `vendor_end` call: a longer endpoint reaches the checked
identifier assignment; an endpoint equal to the cursor reaches punctuation.
Decimal routing reuses the existing mantissa/fraction/exponent paths and
executes the real `number_overflows` call. String and color reuse V2's
existing joint loop proofs, then execute their local refusals or reach the
common candidate. Template routing reuses its program-parametric helper
refinement, real two-result assignment and token-buffer effect, then executes
its Option tail. No emit/backedge or root proof was rebuilt. Sources:
`ScanSlashRoute.lean`, `ScanDash.lean`, `ScanVendorCall.lean`,
`ScanDecimal.lean`, `ScanStringLoop.lean`, `ScanColorPrefix.lean`,
`ScanTemplateCall.lean`, and `ScanTemplateTail.lean`.

[observed] One additional generic mechanism transports an already checked
execution across unused private caller homes. Its balanced read-path form
uses unchanged allocation and unchanged caller count to rule out frame
transfers, so a checked nonallocating loop path can run under the enlarged
frame and unchanged complete state. `ScanExtend` specializes that transport
to the original 88-local prefix. Allocating helpers use the existing detached
entry and stack-restoration method with `inlineProgram` instead. These
adapters are proved over their constructs, rather than repeating loop
inductions at each route. Sources: `HomeExtension/`, `ScanExtend.lean`,
`ScanDetached.lean`, `ScanDetachedRuns.lean`, `ScanDetachedSource.lean`.

[observed] An attempted target `FlowTasks endpointAllowed` certificate for
`shapeIdent.body` is kernel-refuted by `decide`: that stricter closed-control
predicate is false for the optimized helper. It is not a needed semantic
interface. The checked alternative retains the actual target stack and
restores only the isolated frozen run, exactly the approach already present
in V2's `SitesEndpointSource`. The final proof uses that alternative and the
existing vendor refinement. No required interface remains refuted or assumed.
Sources: the failed `ScanVendorCall` log and subsequent passing logs in
`raw/inline/proof-logs/`, `ScanDetachedSource.lean`, and V2's
`S4Shape/V2/ScanJoint/SitesEndpointSource.lean`.

[inferred] Choices made in session 2: transport nonallocating read paths
with their complete states instead of rebuilding V2's loop inductions;
factor common candidate, return, scalar and helper-resource adapters;
retain the actual target stack for vendor's optimized nested helper; and
keep all route-specific continuation proofs in this new package. No helper
module was needed in an existing package. These are implementation choices
within the orchestrator's brief, not human ratification of a new design.

[observed] The image still has **9,045 words** and SHA-256
`891e7d97ec0309c198bc34e0e5fe93773d4ecf72a630532a3e3d25273505084c`.
The existing `raw/inline/inline.bin`, `raw/inline/bins/inline`, controls and
17-file `SHA256SUMS` remain the Studio A handoff; every manifest entry passes.
The session-1 M0 gains remain **10.76% / 10.68%**, unofficial shared Studio B
measurements, with **11.46% fewer instructions** and **8.66% more words**.
No new timing claim or 1.35–1.4× arm (c) claim is made by this proof completion.
Sources: `ImageCheck.lean`, `raw/inline/results.json`, `SHA256SUMS`.

[observed] Exact final audit: **0 admissions / 6,239 owned declarations**,
**38,350 reachable declarations**, no added axioms, no project execution
overrides, **551 Lean sources** checked. The unconditional headline's printed
axioms are exactly `propext`, `Classical.choice`, `Quot.sound`. The one central
generic call law and its **nine semantic helper-site instances** remain the
same as session 1. The broader public theorem counts below include structural
support, integration and compiler certificates; their categories are explicit
in `Audit.lean`. Sources: `session2-default-build.log`, `session2-audit.log`.

| Named theorem category | Session 1 | Final | Session-2 addition |
|---|---:|---:|---:|
| Generic/shared infrastructure | 238 | 294 | 56 |
| Helper and caller integration | 2,103 | 2,530 | 427 |
| Literal/site certificates | 150 | 150 | 0 |
| Compiler/result checks | 714 | 714 | 0 |
| Total | 3,205 | 3,688 | 483 |

[observed] Files created in session 2 are the following **62 Lean modules**
under `SInline/`. `All.lean` adds their imports; `Audit.lean` adds the final
headline root and the generic owner classification; this report is updated.
The exact source inventory is retained in `raw/inline/session2-source-files.txt`.

- Generic execution transport: `HomeExtension/{State,Statements,NoAllocation,Steps,ReadPath}.lean`.
- Shared scanner adapters: `Scan{Extend,Pure,Scalar,ScalarSync,TaskPair,ReadEffects,QuotedFacts,CallResources,CandidateEffect,CandidateRead,FinishEffect,Detached,DetachedRuns,DetachedSource}.lean`.
- Slash: `Scan{RangeRead,Slash,SlashRoute}.lean`.
- Dash/vendor: `Scan{VendorDetached,VendorCall,VendorFinish,VendorPair,VendorRouting,VendorPositive,Dash,Edges}.lean`.
- Decimal: `Scan{DecimalNumber,DecimalPoint,DecimalNoExponent,DecimalCallPoint,NumberSetup,NumberDetached,NumberCall,DecimalAfterCall,Decimal}.lean`.
- String: `ScanString{Setup,Loop,Interior}.lean`, `ScanString.lean`.
- Color: `ColorAt.lean`, `ColorAtExec.lean`, `ScanColor{Prefix,Post,Counter,Point,Accept,Invalid,Select}.lean`, `ScanColor.lean`.
- Template: `ScanTemplate{Setup,Prep,Detached,Run,Call,Tail}.lean`, `ScanTemplate.lean`.
- Final joins: `ScanQuoted.lean`, `Complete.lean`.

[observed] Route completion timestamps below are wall-clock checkpoints,
not independent additive route durations: shared adapter work serves several
routes. M0 and the original M1 site comparisons were already complete in
session 1 and were reused. Sources: `milestones-session2.txt` and the
archived per-command resource/exit records.

| Session-2 event | UTC, 2026-10-27 | Elapsed from start |
|---|---|---|
| Start | 21:11:13 | 0 |
| Slash route | 21:19:32 | 8m 19s |
| Decimal, no-exponent exit | 21:38:19 | 27m 06s |
| String route | 21:42:31 | 31m 18s |
| Decimal, all routes | 21:49:57 | 38m 44s |
| Color route | 21:58:13 | 47m 00s |
| Template route | 22:00:10 | 48m 57s |
| Dash/vendor; every remaining route | 22:04:06 | 52m 53s |
| M2 complete / M3 unconditional headline | 22:04:26 | 53m 13s |
| Full default build and exact audit | 22:05:15 | 54m 02s |
| M4 / End | 22:09:06 | 0h 57m 53s |

[observed] Verification commands run from `validator-inline/` unless noted:

| Command / check | Result |
|---|---|
| `lake build SInline.Complete` through the atomic runner | PASS: 6,720 jobs; unconditional headline, standard axioms |
| `lake build` through `python3 raw/inline/run-lean.py` | PASS: 6,740 jobs with warm dependency replay; complete owned/axiom/source/override audit |
| `lake env lean -M 30000 SInline/Audit.lean` through the runner | PASS: same exact zero-admission audit |
| `lake env lean -M 30000 SInline/ImageCheck.lean` through the runner | PASS: 9,045 words; exact unchanged image and SHA-256 |
| `npm run check` (repository root) | PASS: 7 budget categories, 22/22 cap tests, issue format; 129 LLP docs, 5,235 references in 7,814 files; 0 errors/unchecked |
| `shasum -a 256 -c SHA256SUMS` (raw bundle) | PASS: 17/17 |
| `sh -n raw/inline/rerun-interleaved.sh` | PASS |
| `python3 raw/inline/verify-new.py` | PASS: 558 source/config/report files, 551 Lean modules, 35,914 Lean lines, 556 source references, largest source 551 lines; whitespace/links/caps/Python/path dependencies/image/binary hashes/timing rows pass |
| Git exact new-file inventory, ignored raw/build products, and released launch lock | PASS: exactly 62 new Lean files and 3 tracked edits, all in this package; no staged changes |
| `git diff --check` (repository root) | PASS |
| `git diff --exit-code -- . ':(exclude)validator-inline'` and `git diff --cached --exit-code` (repository root) | PASS: existing packages/IR/headlines unchanged; no staging |

[observed] All Lean launches used the atomic owned-build lock and the
existing one-thread runner, 30,000 MB Lean limit and conservative 40 GB RSS
monitor, below the session's 80 GB stop ceiling. No owned launch overlapped,
no process required a memory stop, and no `.lake` was cleaned or deleted.
Peak observed owned RSS was **4,225,122,304 bytes**. The 79 retained Lean command records have 26 passes and 53 failed formulations, zero stopped computations and zero overlapping owned builds. The failed attempts precede the final passing build and audit; they are not admissions. Sources: `session2-verification-summary.json` and `session2-verification-commands.json`. Sources: `session2-default-resource.json`,
`session2-audit-resource.json`, and session-2 records under `proof-logs/`.
No subagent, remote command, staging operation or commit was used. The
orchestrator must add the new files and rerun the tracked-file repository
checks; the lane explicitly checks all new sources without staging them.

[observed] **Session-2 measured wall clock: 0.965 hours
(0h 57m 53s), versus the 12-hour remaining estimate.** The estimate
was high by 11.035 hours. Both sessions together used
10.972 hours (first session: 10h 00m 25s; second: 0h 57m 53s),
versus the projected approximately 22 hours. The brief permits stopping
when M3 closes; M4 validation and this report are also complete. No layer-1
proof work remains. Sources: the two milestone files and final stamps.

[inferred] Revise ordinary private-home promotion to **24–40 lane-hours**
(previous session: 24–48), the useful recipe bundle to **28–56 lane-hours**
(previous: 32–64), and cross-layer combination/audit/review/official-timing
integration to **6–12 hours** (previous: 8–16), for **58–108 additional
lane-hours** overall. Session 1's 10-hour mechanism-and-integration cost
argues against returning to the original low prices. Session 2's short
completion, with 56 shared lemmas supporting 427 integration theorems and
no repeated loop inductions, argues for reducing the upper integration
allowance. Promotion still changes homes/aliases and recipes still introduce
new semantic transformations, so this is not a linear extrapolation from
session-2 route speed. These are planning estimates, not approved budgets.
Official Studio A timing, promotion and the useful recipe proofs remain
subsequent-layer work; they are not open obligations of this layer's headline.
