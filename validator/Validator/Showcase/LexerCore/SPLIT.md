# S3D session 4: parallel composition split

[observed] The source of each statement is the linked `Step.lean`; shared
definitions are [ScanSplit/Contracts.lean](ScanSplit/Contracts.lean) and
[RootSplit/Contracts.lean](RootSplit/Contracts.lean). This supersedes the remaining
work in [PHASE2.md](PHASE2.md), whose completed components remain available.
[inferred] Ownership and estimates below implement the orchestrator's session-4
brief; they are not human ratification. Estimates are remaining single-agent hours.

[observed] Both [Composition.lean](Composition.lean) headline bodies are proved
applications. The four parameterized assembly/induction theorems use only
`propext`, `Classical.choice`, `Quot.sound` (or a subset). The instantiated
headlines still depend on `sorryAx` from the **twelve** split lemmas below;
this is a parallel handoff, not completed lexer totality.

## Shared boundaries and allowed assumptions

[inferred] Freeze `SplitPath.lean`, `ScanSplit/`, `RootSplit/`, and the public
contracts during the parallel pass. Each row exclusively owns its directory
prefix and may add helpers there. No lane may assume another row's theorem
except the explicit callbacks described here; request exact interface repairs.
All rows may use the already proved phase-2 components in `Proofs.lean`.
No frozen IR, other lane file, or public contract was changed.

[observed] `Split.Path` is actual finite `Steps`, `AccessSafe`, immutable-region
preservation, and the complete caller `Effect`; it supplies no execution oracle.
Every scan row uses `HelperSummaries a`; the three routing rows additionally
receive `CommitCorrect a`, with its complete explicit candidate precondition.
They do not import the commit implementation or one another.

## scan_line (namespace `Validator.Showcase.FragmentV1.Lexer.ScanSplit`)

| Owned file | Exact lemma | Start → end; assumptions beyond the common ones | Hours |
| --- | --- | --- | --- |
| [ScanIdentPunct/Step.lean](ScanIdentPunct/Step.lean) | `identifier_punctuation_step` | `BodyReady` and `IdentifierPunctuation` → `BodyResult`; identifier/vendor routing, punctuation and bracket depth. | 0.75–1.5 |
| [ScanDecimal/Step.lean](ScanDecimal/Step.lean) | `decimal_step` | `BodyReady` and digit byte → `BodyResult`; all three decimal loops, exponent setup and actual `NumberSlice` before overflow call. | 1.5–3 |
| [ScanQuotedColor/Step.lean](ScanQuotedColor/Step.lean) | `quoted_color_step` | `BodyReady` and byte 34/96/35 → `BodyResult`; quoted/escape loop, template, hex loop and lookahead routing. | 1–2 |
| [ScanCommit/Step.lean](ScanCommit/Step.lean) | `classification_emit_step` | `Candidate` → `CommitCorrect`'s next header; no route callback. Prove first/second/seen, emit argument setup, emit and back edge. | 0.75–1.5 |

[observed] `BodyReady` contains the existing outer `ScanInvariant`, live frame,
header flags, base/depth bounds, end read, strict inside condition, nonspace and
noncomment facts, and the exact outer marker. The three selectors cover every
remaining byte. `BodyResult` is a finite path to `Failure` or `Advanced`:
failure supplies the actual pending return, code 3..7, invariant and recovery
flags; advance supplies the next invariant/header flags and strict cursor progress.

[observed] `Candidate` specifies the exact state reads after routing, bounds,
source/pool/token resources, initialized prefix, and the origin invariant's
arithmetic. It requires neither preassigned emit arguments nor an emit summary.
`commitTasks` names the frozen classification/increment/emission continuation.
[ScanSplit/Assembly.lean](ScanSplit/Assembly.lean) proves outer admission,
whitespace/comment paths, both success exits, failure returns, rank induction,
initialization and the whole-function effect. No assembly hole remains.

## lex_spans (namespace `Validator.Showcase.FragmentV1.Lexer.RootSplit`)

| Owned file | Exact lemma | Start → end; allowed unfinished dependency | Hours |
| --- | --- | --- | --- |
| [RootInit/Step.lean](RootInit/Step.lean) | `root_initialization` | Raw `RootEntry` → `HeaderInv` at base 0/count 1/previous none; no callback. | 0.5–1 |
| [RootPhysical/Step.lean](RootPhysical/Step.lean) | `physical_line_step` | `HeaderInv` → `Exited`, strictly advanced header, or nonblank `LineReady`; helpers only. Includes outer checks and physical/trim loops. | 1.5–3 |
| [RootSnapshot/Step.lean](RootSnapshot/Step.lean) | `snapshot_step` | `LineReady` → `SnapshotReady`; helpers only. Declaration newline and charged snapshot copy. | 1–2 |
| [RootIndentScan/Step.lean](RootIndentScan/Step.lean) | `indentation_scan_step` | `SnapshotReady` → `ScannedReady`; helpers plus unchanged `scan_line_contract a`. Indent charge/push/pop, resets, scan call, continuation ledgers. | 2.5–5 |
| [RootRecovery/Step.lean](RootRecovery/Step.lean) | `refusal_recovery_step` | `ScannedReady`, refusal ≠ 0 → `Progressed`; no callback. Restore levels/depth, initialize refusal, advance or break at twenty. | 1–2 |
| [RootStructural/Step.lean](RootStructural/Step.lean) | `structural_success_step` | `ScannedReady`, refusal = 0 → `Progressed`; helpers only. Attribute writes, budgeted newline, base advance. | 0.75–1.5 |
| [RootEof/Step.lean](RootEof/Step.lean) | `eof_step` | `Exited` → `EofReady`; helpers only. Dedent/EOF loops, suppression, unchanged count and final resource bounds. | 0.5–1 |
| [RootObservation/Step.lean](RootObservation/Step.lean) | `checked_observation_step` | `EofReady` plus accumulated `Effect` → actual finite root return satisfying `RootReturned`; no callback. Include n=0 and `observeChecked`. | 0.25–0.5 |

[observed] `HeaderInv` uses the public `RootInvariant`, actual outer tasks and
previous rank, live frame, constants and consumed=n. [inferred] Its additional
`RecoveryReserve` retains `ntok + 2*(count-1) + pendingNewline ≤ 2*base+1` before
the first refusal: dedents may be emitted and then the saved stack restored.
This proof-side strengthening is still an obligation of initialization/line steps.

[observed] Line predicates carry exact locals, nonblank bounds, current output
prefixes and charged stacks. `SnapshotReady` adds `SavedSnapshot` at the old base.
`ScannedReady` includes both conditional continuation ledgers and one-slot newline
credit; indentation/scan proves that arithmetic, recovery/structural execute it.
`Progressed` ends at `Exited` or a strictly larger-base `HeaderInv`. `Exited`
distinguishes consumed from base on refusal twenty and bounds line before EOF.
`EofReady` supplies `RootResources` at the actual return-setup subtree.
[RootSplit/Assembly.lean](RootSplit/Assembly.lean) proves the complete n-base
induction and composes initialization, EOF and the final run. No assembly hole.

## Decisions, estimates and milestones

[inferred] Shared candidate callback; three disjoint byte selectors; eight root
stages; recovery reserve; conditional ledgers owned by indentation/scan; exact
frozen task continuations. These are this lane's implementation choices.
Remaining totals: scan 4–8 h; root 8–16 h, independently schedulable by prefix.
Interface requests: none. No contract-valid frozen-IR guard failure was found.

[observed] One agent; minutes below conservatively charge all elapsed wall time.
UTC readings are `date -u`; “by” means the first recorded reading after a build.

| UTC on 2026-10-25 | Agent-minutes | Milestone |
| --- | ---: | --- |
| 12:47:31 | 0.00 | Start |
| 12:52:38 | 5.12 | Scan split statements, shared contract built |
| by 12:58:46 | 11.25 | scan_line_summary assembled and built |
| by 13:07:51 | 20.33 | Root invariant built |
| by 13:07:51 | 20.33 | All eight root split statements built |
| by 13:10:25 | 22.90 | lex_spans_summary assembled and built |
| by 13:12:19 | 24.80 | Both rebuilt after boundary review |
| 13:19:05 | 31.57 | End; final verification complete |

[observed] Final verification: targeted module builds passed; all 19 new/changed
Lean sources passed serial re-elaboration. The environment audit checked 2,519
declarations, exactly 12 direct split admissions, no admitted definitions or new
axioms. Default `lake build`: PASS (461 jobs). `npm run check`: PASS (22/22 tests,
127 LLP docs, 1,066 references, zero errors). Git whitespace/ownership checks pass.
Peak corrected sampled RSS: 1,427,439,616 bytes; `ps` was sandbox-denied, so the
serial recheck used macOS libproc. New files remain untracked under no-git-add;
the orchestrator must repeat repository checks after staging. Logs: /private/tmp/sc-s3d4-*.log.
