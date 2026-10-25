# S3D phase 2 handoff

[observed] Historical session-3 receipt. [SPLIT.md](SPLIT.md) supersedes its
remaining-work inventory with the session-4 parallel statements and assembly.

[observed] `scan_line_summary` and `lex_spans_summary` remain unproved in
[Composition.lean](Composition.lean). That tracked file and both public contract
files are unchanged. Its two inherited `sorry`s remain and are excluded from
all claims of completed proof below. [Observed source: `git status` and the
headline declarations in `Composition.lean`.]

[observed] The completed components are imported by [Proofs.lean](Proofs.lean).
The final Lean environment audit covers definitions as well as theorems and
rejects every axiom except `propext`, `Classical.choice`, and `Quot.sound`.
No component is imported from C1's worktree.

## Completed components

- Actual scan cursor initialization, the outer invariant/header/rank checks,
  condition preparation, and the complete whitespace continue/back edge.
- All nine local helper boundaries: actual machine-level `prepareCall`, initialized
  callee frames, unchanged `HelperSummaries a` hypotheses, real pending returns,
  result assignment, caller-state preservation and caller effects.
- The complete comment route through the outer body and its actual break,
  including the post-break invariant checks.
- The common source load; token-start/column-operand assignments; the complete
  diagnostic-column subtraction, addition, u32 conversion, unwrap and bad_col
  assignment. These preserve/re-establish the resource invariant.
- Remaining-byte credit, template-tail and emission footprint arithmetic;
  token-state bounds and classification/recovery flags; immutable source/pool
  transport; NumberSlice reconstruction from interval facts; scalar return
  assembly and the nonempty-success argument.

[observed] Every local call theorem still requires the argument/resource facts
at its particular control-flow point. In particular, the numeric-loop proof
must establish `NumberSlice` before the overflow call. The caller's preceding argument assignments remain branch obligations unless
separately proved. The local boundaries alone do not establish the complete scan body or either headline summary.

| Frozen site (lexer.lsr) | Helper | Completed local theorem |
| --- | --- | --- |
| 68:19, 153:76, 153:89 | at (three sites) | `Scan.lookahead_preserves_scan` |
| 74:7, 83:9 | vendor_end, ident_end | `Scan.endpoint_preserves_scan` |
| 110:22 | number_overflows | `Scan.number_preserves_scan` |
| 141:22 | template_end | `Scan.template_preserves_scan` |
| 158:14 | punct | `Scan.punctuation_preserves_scan` |
| 185:5 | emit | `Scan.emission_checked` |

## Remaining proof obligations

[inferred] The next work should compose the proved boundaries through the
actual identifier/vendor routing, three decimal loops and exponent setup,
quoted-string/escape loop, color loop and lookahead routing, punctuation cursor
and bracket-depth assignments, and first/second/seen updates plus emit argument
setup. Then close the outer induction, early returns and whole-function effect.
The common column/start components and comment route are available separately;
the full noncomment front-to-token path is not yet composed.

[inferred] `lex_spans_summary` has no phase-2 implementation in this worktree.
Its root initialization, physical-line/trim loops, indentation charge, snapshot,
refusal recovery, structural token budgets, EOF loops and checked observation
remain. No new hypothesis was added to either public contract.

[inferred] Estimate after this run: 4–8 additional single-agent hours for
`scan_line_summary`; 8–16 further hours for `lex_spans_summary`, with low
confidence until the first numeric-loop proof establishes a reusable pattern.

## Contract changes needed

None. [observed] `LexerLeaf/Contracts.lean` and `LexerCore/Contracts.lean` are
unchanged, and every helper summary is used with its phase-1 obligation.

## Interface requests

None. [observed] All adaptations live under `LexerCore/`; the frozen IR and
other lanes' files are unchanged. No contract-valid frozen-IR guard failure
was found in the paths proved here; complete scan totality is still open.

## Implementation decisions

[inferred] These choices were made within the lane's implementation scope:

- Preserve C1-inspired generic rules as local snapshots under `Rules/` and the
  `Hoare.CoreRules` namespace, with attribution for later deduplication.
- Add `checked_call_summary` to expose the actual pending return syntax and
  evaluated values to the resume proof, leaving the public summary contracts
  unchanged.
- Use `LiveFrame`, `ScanFlags`, and `ScanHeaderFlags` as internal proof-side
  invariants. Entry-only temporary freshness is omitted from `LiveFrame`;
  first-token recovery and zero-token success need the extra flags.
- Split arithmetic and scalar certificates into small kernel terms. A large
  monadic simplification proof hit kernel recursion limits even at a high
  limit; the replacement certificates build with small memory footprints.
- Separate zero-based frame allocation, cell/root layout and alias borrowing.
  Closed layout certificates avoid repeating large declaration/root searches.
- Add `Proofs.lean` as the importable boundary of completed components. The
  final axiom audit does not import the two unproved headline declarations.

## Milestones and agent-minutes

[observed] One agent worked throughout. Minutes are elapsed single-agent wall
minutes from `2026-10-25T09:47:31Z`. Times marked “by” are the first recorded UTC
clock reading after that build, not an invented exact completion instant.

| UTC | Agent-minutes | Milestone |
| --- | ---: | --- |
| 09:47:31 | 0.00 | Start |
| 09:55:21 | 7.83 | Initialization establishes ScanInvariant |
| 10:28:36 | 41.08 | Complete whitespace continue path |
| 10:32:15 | 44.73 | Exact outer header/condition/rank admission |
| 10:40:32 | 53.02 | Three at boundaries (3/9) |
| 11:12:40 | 85.15 | Punct boundary (4/9) |
| by 11:28:43 | 101.20 | Ident/vendor boundaries (6/9) |
| by 11:33:02 | 105.52 | Overflow boundary (7/9) |
| by 11:36:49 | 109.30 | Template boundary (8/9) |
| 11:54:15 | 126.73 | Emit boundary and caller effect (9/9) |
| by 12:15:55 | 148.40 | Full comment body/break exit and first combined audit |
| by 12:28:21 | 160.83 | Column guards/conversion and token-start setup |

`scan_line_summary`: milestone not reached. `lex_spans_summary`: not started.
Final verification and end timestamp are recorded below after they complete.

## Files

[observed] All new files are under this lane's owned directory. The two tracked
phase-1 Lean files remain unchanged. New Lean files:

- `AtCall.lean`
- `CaptureBegin.lean`
- `ColumnArithmetic.lean`
- `ColumnChecked.lean`
- `ColumnCode.lean`
- `ColumnConversion.lean`
- `CommentArguments.lean`
- `CommentArm.lean`
- `CommentBody.lean`
- `CommentBranch.lean`
- `CommentCode.lean`
- `CommentCompare.lean`
- `CommentExit.lean`
- `CommentTest.lean`
- `CommentWhitespace.lean`
- `Effects.lean`
- `EmitCall.lean`
- `EmitEffect.lean`
- `EmitInputs.lean`
- `EmitLayout.lean`
- `EmitMetadata.lean`
- `EmitReady.lean`
- `EmitReturn.lean`
- `EndpointCall.lean`
- `EndpointMetadata.lean`
- `EndpointReturn.lean`
- `FrameReadyThree.lean`
- `FrameReadyTwo.lean`
- `LiveFrame.lean`
- `MemoryFacts.lean`
- `MutableEffect.lean`
- `NumberCall.lean`
- `NumberMetadata.lean`
- `NumberReturn.lean`
- `NumberSlice.lean`
- `Proofs.lean`
- `PunctCall.lean`
- `RootBundles.lean`
- `Rules/Arithmetic.lean`
- `Rules/Atomic.lean`
- `Rules/ByteRead.lean`
- `Rules/Calls.lean`
- `Rules/Certificates.lean`
- `Rules/Clauses.lean`
- `Rules/Control.lean`
- `Rules/ControlRead.lean`
- `Rules/EnvFacts.lean`
- `Rules/FrameLayout.lean`
- `Rules/Frames.lean`
- `Rules/FreshReads.lean`
- `Rules/Immutable.lean`
- `Rules/LocalRestrict.lean`
- `Rules/Locals.lean`
- `Rules/LoopSteps.lean`
- `Rules/Loops.lean`
- `Rules/Names.lean`
- `Rules/Paths.lean`
- `Rules/Pure.lean`
- `Rules/PureCertificates.lean`
- `Rules/PureIf.lean`
- `Rules/ReadExec.lean`
- `Rules/ReadOnly.lean`
- `Rules/SizeInt.lean`
- `Rules/Structured.lean`
- `Rules/Symbolic.lean`
- `ScanAtSites.lean`
- `ScanContinue.lean`
- `ScanEmitSite.lean`
- `ScanEndpointSites.lean`
- `ScanHeader.lean`
- `ScanInitialization.lean`
- `ScanLocal.lean`
- `ScanLoop.lean`
- `ScanNumberSite.lean`
- `ScanPrefixCode.lean`
- `ScanPunctSite.lean`
- `ScanRead.lean`
- `ScanResources.lean`
- `ScanReturn.lean`
- `ScanScalar.lean`
- `ScanState.lean`
- `ScanStateBundle.lean`
- `ScanSyntax.lean`
- `ScanTemplateSite.lean`
- `ScanWhitespace.lean`
- `SourceFacts.lean`
- `StateBundleReads.lean`
- `StateBundleTransport.lean`
- `StateFacts.lean`
- `TemplateBuffers.lean`
- `TemplateCall.lean`
- `TemplateMetadata.lean`
- `TemplateReturn.lean`
- `TwoResults.lean`

## Verification

[observed] Commands already completed successfully:

- Serial targeted component builds: 87/87 before the final column/start additions
  (15.48 seconds). Final all-module counts follow below.
- `lake env lean /private/tmp/sc-s3d-axioms.lean`: initial combined environment
  audit passed for 2,246 declarations, including 1,540 theorems. Final counts
  include the column/start components and follow below.
- `npm run check`: PASS in 4.20 seconds; 7 budget categories, 22/22 caps tests,
  issue format PASS, 127 LLP documents / 1,048 references / 2,910 files checked,
  zero reference errors and zero unchecked references. This command sees tracked
  files; no git add was run, so the orchestrator must repeat it after staging.
- `git diff --check`: PASS.
- `git diff --exit-code -- showcase/lexer/fragment/ir
  validator/Validator/Showcase/LexerLeaf/Contracts.lean
  validator/Validator/Showcase/LexerCore/Contracts.lean
  validator/Validator/Showcase/LexerCore/Composition.lean`: PASS (unchanged).
- Git untracked-file ownership check: 95/95 new files inside `LexerCore/`.
- Source-line check: maximum 298 lines per new Lean file, below the 1,500 cap.

[observed] Intermediate targeted build attempts found elaboration/simplification
errors and kernel recursion limits; their replacement modules built successfully.
`/usr/bin/time -l` could not read its sysctl statistics, and `ps` was denied by the
sandbox. Memory was measured through Python child resource statistics instead.
The largest measured component build used 5,940,854,784 bytes (endpoint metadata);
the broader repository-pass peak was not retained because that driver stopped
at its first failing module.
No `lake clean`, `.lake` deletion, `native_decide`, git staging/commit or remote
command was run.

### Final verification results

[observed] `lake --log-level=error build
Validator.Showcase.LexerCore.Proofs`: PASS, 734 build jobs. This imports all 94
new Lean files and the existing contracts, excluding `Composition.lean`.

[observed] `lake env lean /private/tmp/sc-s3d-axioms.lean`: PASS, 2,334 declarations
including 1,601 theorems; only `propext`, `Classical.choice`, `Quot.sound`.

[observed] `lake --no-build --log-level=error build`: PASS, all default targets
up to date (461 jobs). `lake --log-level=error build`: PASS (461 jobs).

[observed] A broader serial pass over 423 explicitly enumerated repository
modules stopped at `Validator.Lower.FragmentV1Encode.Placement`, after 202
successful module invocations. The failed command was
`lake --log-level=error build +Validator.Lower.FragmentV1Encode.Placement`.
At `Validator/Lower/FragmentV1Encode/Placement.lean:46:10`, `introN` fails because
the goal is a conjunction of the pool-bytes property and an existential
`PlacementLaws` property, rather than a binder. The remaining 220 modules were
not attempted by that pass. This file is outside the owned directory and was
left unchanged. The passing default-target build does not erase this broader
verification finding.

[observed] Verification logs from this session are in `/private/tmp/`:
`sc-s3d-proofs-final.log`, `sc-s3d-axioms-final.log`,
`sc-s3d-default-build.log`, `sc-s3d-final-builds.log`, and
`sc-s3d-npm-check.log`. No Lean process remains running from those commands.

[observed] Final whitespace cleanup was followed by 95/95 serial LexerCore
module targets passing in 18.30 seconds (including the existing contracts and
94 new files; excluding the unproved Composition module). Peak child resource
statistic for this pass: 508,477,440 bytes. The final axiom audit again passed
2,334 declarations / 1,601 theorems, and the default build again passed 461 jobs.
The final `npm run check` passed in 4.75 seconds with the same 22/22 tests and
zero reference/metadata errors. New-file whitespace and ownership checks passed.

## End

[observed] `date -u`: **2026-10-25T12:45:47Z**. One-agent elapsed charge: **178.27
agent-minutes**, including build waits (a conservative charge, not a separate
measurement of word-composition-only time). All lane verification processes
have finished. The work stopped within the three-hour wall-clock ceiling.

[observed] Final status: `scan_line_summary` unproved; `lex_spans_summary` not
started. The two inherited headline `sorry`s remain unchanged. All newly
reported proved components pass the final axiom audit. No commits or staging.
