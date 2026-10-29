# Cleanup path rows

**Status:** Frozen row statements; universal row proofs outstanding
**Author:** Codex, lane sc-promote2b, session 2
**Date:** 2026-10-28 UTC

[observed] The four named `Prop` definitions are in
[`SClean/Split/Rows.lean`](SClean/Split/Rows.lean). The assembly in
[`SClean/Split/Assembly.lean`](SClean/Split/Assembly.lean) kernel-checks:

```lean
SClean.Split.scoped_path_lift_of_rows :
  SClean.Split.ControlRow → SClean.Split.SafetyRow →
  SClean.Split.MemoryRow → SClean.Split.ValuesRow →
  SClean.ScopedCleanupPathLift

SClean.Split.lexer_clean_refines_of_rows :
  SClean.Split.ControlRow → SClean.Split.SafetyRow →
  SClean.Split.MemoryRow → SClean.Split.ValuesRow →
  Validator.Showcase.FragmentV1.Refines
    Validator.Showcase.FragmentV1.lexerS3 SClean.cleanImage.toArtifact
```

[inferred] **Freeze:** changes to the four statements, `Run`, `OutputMemory`,
or the projection they use require the orchestrator's agreement. The frozen
`Rows.lean` SHA-256 is
`2f55b33e7c3131c53c6ec106198657dec02d80eaf1da3028b905e5c396d4c9d5`.
Each proof lane should add a closed proof of its row in its own directory.
No lane needs another row proof to state or prove its obligation.

## The cut

[observed] `Run` packages exactly the data and hypotheses already quantified
by `ScopedCleanupPathLift`: an admitted clean caller, fresh promoted reference
placement, and its located, safe, access-classified returning path with the
specified observation and ABI. It adds no target hypothesis. The existing
`ReferenceScopedPath.paired` constructs these premises for every admitted
caller; `Split.run_of_entry` (`SClean/Split/Projection.lean:45`) packages that
fact. The projection follows **actual source PCs**, not a guessed sequential
instruction counter. At each visited source word it emits the literal cleaned
instruction at `Position.point`, or nothing if `Position.kept` is false.
Branch offsets, calls, repeated visits and saved-link returns are retained
through that source execution.

[inferred] The shared interface is one deterministic target instruction list,
`run.cleaned`, rather than an existential list chosen independently by each
lane. Each row states a different property of that same execution. This
prevents assembling proofs about different target paths. The projection is a
definition, **not** a proof that its instructions are located or safe.

[inferred] I chose a cut by conclusions rather than freezing a new
one-block invariant. `Boundary.Related` lacks the global named-read and pool
guard provenance needed at arbitrary reached loads. A step/graph/read cut
would first have to settle a stronger shared invariant; that interface is
precisely part of the remaining proof work. Here each lane may strengthen its
own local invariant without changing another lane's theorem statement. There
is no universally quantified callback that assumes its own missing read
equality, and no equality between differently relocated pool pointers.

[inferred] The cost is duplicated graph/value reasoning. This is a split for
independent worktrees, not a claim that the remaining twenty sequential hours
divide into four five-hour proofs. A shared induction helper may later save
work, but the four closed row proofs must not depend on one another.

## Row 1: `ControlRow`

[observed] Statement: for every `Run`, the projected instructions are actually
located in the clean image throughout execution, and the final PC is the
target caller's saved return address. This includes branch selection and
stuttering over deleted instructions; syntactic branch relocation alone does
not discharge it.

[observed] Existing support, with paths relative to `validator-clean/`:

| Lemma | Purpose |
|---|---|
| `SClean/BlockShapeSound.lean:33`, `row` | Exact source and optional target instruction lookup. |
| `SClean/CertificateSound.lean:243`, `flow` | All 901 checked flow blocks. |
| `SClean/FlowSound.lean:28`, `valid`; `:38`, `starts` | Internal instruction and successor-block facts. |
| `SClean/Boundary.lean:45`, `initial` | Concrete root relation. |
| `SClean/TableFold.lean:49`, `fold`; `:73`, `checked` | Composition across each checked block. |
| `SClean/ControlSelection.lean:17`, `flags`; `:27`, `comparison`; `:38`, `test`; `:58`, `removed_compare`; `:72`, `unconditional_compare` | Actual predicates, including deleted/simplified CBZ. |
| `SClean/MappedControl.lean:48`, `conditional`; `:62`, `comparison`; `:76`, `test`; `:90`, `branch` | Actual next PCs under relocation. |
| `SClean/ReturnSelection.lean:37`, `mapped` | Host and internal return origins. |
| `SClean/Split/Projection.lean:13`, `sourceIndex_of_pc`; `:24`, `project_append` | Fixed trace coordinates and concatenation. |

[inferred] **Estimate: 8 hours.** Likely new modules:
`SClean/Split/Control/{Invariant,Block,Graph,Proof}.lean`, namespace
`SClean.Split.Control`. These own branch/return and graph proofs. Existing
modules above are inputs; add helpers within this directory rather than
editing them.

[inferred] Consistency argument: retained control words are already checked
against the shrinking map. Deleted comparisons are checked constant untaken;
simplified comparisons retain their taken destination. Correct live scalar
interpretation and link origins therefore determine a finite projected path
with the corresponding host return. No assertion is made that arbitrary
unrelated machine states select the same branch.

## Row 2: `SafetyRow`

[observed] Statement: every actual access made by the projected target path
satisfies `Word.Safe`: region permission, no wrap, and initialized bytes for
loads. The row includes ordinary read provenance and relocated pool bounds.
It receives the source's actual `Word.Safe` and classified footprint in `Run`,
not a pre-established safe target path.

[observed] Existing support:

| Lemma | Purpose |
|---|---|
| `SClean/ReadShapeSound.lean:26`, `retained` | Every retained target read has its genuine source instruction. |
| `SClean/PrivateLoadSafety.lean:15`, `allowed` | Transport initialized private reads. |
| `SClean/StoreSafety.lean:16`, `allowed`; `:34`, `scalar` | Transfer actual write permission. |
| `SClean/BorrowedReadRows.lean:17`, `value` | Checked row demand plus borrowed-word read equality. |
| `SClean/BorrowedReadSound.lean:35`, `value` | Actual scoped private-word interpretation. |
| `SClean/TargetReadDemand.lean:15`, `source_result` | Source-result demand for a live target read. |
| `SClean/ThresholdGuard.lean:45`, `bound`; `SClean/ThresholdContinuation.lean:25`, `bound` | Local `x9 < 309` and preservation to the pool load. |
| `SClean/PoolLoadSafety.lean:16`, `byte` | Legal initialized target pool access once bounded. |
| `SClean/PoolRead.lean:23`, `byte` | Equal actual relocated pool bytes. |
| `SClean/ClassifiedOrigins.lean:33`, `store` | Classified stores preserve saved-link words. |

[inferred] **Estimate: 12 hours.** Likely new modules:
`SClean/Split/Safety/{Provenance,PoolGuard,Block,Proof}.lean`, namespace
`SClean.Split.Safety`. This lane owns the global propagation of region and
threshold provenance. Do not weaken the pool bound to a passing Boolean
address-shape check.

[inferred] Consistency argument: cleanup creates no new read instruction
sites; forwarding removes reads and uses proved common values. Private loads
retain initialized-byte correspondence. Ordinary accesses use the same named
caller regions, while pool addresses use their own relocated constant region
and the concrete guard. The missing work is carrying those facts globally,
not inventing permission for an arbitrary equal numerical address.

## Row 3: `MemoryRow`

[observed] Statement: after the source and projected target paths finish, all
`16 * tokenCapacity` token-buffer bytes and all 240 refusal-buffer bytes agree,
including their initialization ghosts. It deliberately imposes no equality
on dead private frame payloads or the differently placed image bytes.

[observed] Existing support:

| Lemma | Purpose |
|---|---|
| `SClean/MachineMemory.lean:25`, `ordinary_entry`; `:39`, `visible_entry` | Equal caller data and initialized bytes at entry. |
| `SClean/Boundary.lean:19`, `Related.memory` / `frameInitialized` | Existing public and private-ghost invariant components. |
| `SClean/JointStore.lean:19`, `interpret` | Actual store address/value equality under two-sided demands. |
| `SClean/StoreSafety.lean:16`, `allowed` | Stores stay in common mutable caller regions. |
| `SClean/JointLoad.lean:18`, `retained`; `:42`, `deleted` | Maintain live values while removing reads. |
| `SClean/EndpointObservation.lean:16`, `machine` | Assembly consumes exactly these two byte/ghost equalities. |
| `../validator-promote/SPromote/MemoryFrame.lean:16`, `EqualOn` | Reusable byte and ghost relation. |

[inferred] **Estimate: 8 hours.** Likely new modules:
`SClean/Split/Memory/{Invariant,Stores,Block,Proof}.lean`, namespace
`SClean.Split.Memory`. This lane owns output-byte and ghost induction; it may
track the stronger visible-memory domain locally. Restrict equality of private
words to demanded words. Session 1 found 22 blocks refuting equality of every
non-link private payload.

[inferred] Consistency argument: fresh source placement preserves caller
buffers initially. Only corresponding common-output stores can change their
bytes or ghosts; eliminated stores concern dead private values. Thus even
unobserved buffer tails retain equal raw bytes and equal initialization flags.
This is stronger than observation equality, but requires no false equality of
all machine memory.

## Row 4: `ValuesRow`

[observed] Statement: at completion, source and target agree on x0, x1 and x2,
and on x19 through x28. Target x30 equals its own caller's saved link. SP,
x18, x29 and v8..v15 are already covered by actual image-reserved execution in
`EndpointABI.frame`. Pool pointers and temporary link addresses may differ
during the run.

[observed] Existing support:

| Lemma | Purpose |
|---|---|
| `SClean/InitialValues.lean:47`, `interpreted` | Shared initial environment for arbitrary admitted callers. |
| `SClean/JointRows.lean:45`, `ordinary` | Two-sided scalar interpretation. |
| `SClean/JointLoad.lean:18`, `retained`; `:42`, `deleted` | Fresh load names with real read equality. |
| `SClean/JointStore.lean:19`, `interpret` | Live private words after aliasing stores. |
| `SClean/JointControl.lean:34`, `carried` | Live values across control rows. |
| `SClean/TableStability.lean:65`, `execute` | Fresh names across actual checked prefixes. |
| `SClean/TableFold.lean:73`, `checked`; `:98`, `output` | Whole-block interpretation and output equality. |
| `SClean/BorrowedReadRows.lean:17`, `value`; `SClean/PoolRead.lean:23`, `byte` | Actual read-equality ingredients. |
| `SClean/JointOrigins.lean:15`, `edge`; `:26`, `call`; `:38`, `load`; `:51`, `store` | Saved-link origins. |
| `SClean/EndpointABI.lean:17`, `frame` | Assembly converts these terminal values to the full ABI. |

[inferred] **Estimate: 10 hours.** Likely new modules:
`SClean/Split/Values/{Invariant,Reads,Block,Proof}.lean`, namespace
`SClean.Split.Values`. This lane owns the terminal live-value and link proof.
Its local read invariant can differ from the safety lane's: it must establish
actual byte equality, while the safety lane must establish permission and
initialization. Neither may assume a shared fresh load name proves its own
value.

[inferred] Consistency argument: the checked terminal demands include observed
counts and restored scalar callee saves; two-sided liveness avoids equating
dead private payloads. Source and target begin with identical caller registers.
Saved-link origin zero denotes that same host value, so internal relocation
does not require an impossible equality of code addresses.

## Parallel work and handoff

[inferred] The four directories above are disjoint ownership suggestions, not
new tools or a tracker. Keep `Rows.lean`, `Assembly.lean`, `Projection.lean`,
the concrete examples, existing support and image/certificate data unchanged.
Write each row's final theorem as a closed constant of its named `Prop`.
The orchestrator can then apply `lexer_clean_refines_of_rows` directly.
Only the orchestrator should refresh `SClean/All.lean` after combining lanes.
`generate-imports.py` now includes nested modules, so the existing audit sees
all four proof directories.

[inferred] Estimated work is **38 lane-hours**, plus **2 hours** for final
integration/audit after the four proofs. An ideal four-lane critical path is
about **14 hours**, subject to the unresolved provenance work. The larger total
than session 1's 20-hour sequential estimate prices duplicated global
induction. If that duplication dominates, the best sequential plan is to let
the values lane finish a richer block invariant first, then reuse it in
control, memory and safety; the frozen row statements still need no change.

## Non-vacuity and verification

[observed] `SClean/Split/Vacuity.lean` checks a concrete empty-input caller:
64 KiB source base, 128 KiB tokens, 192 KiB refusals, 256 KiB scratch, 512 KiB
frames, and a 1 MiB clean image. The clean image is actually overlaid and
placed; the pool bytes come from that image. `contract`, `machine` and `entry`
prove all original caller requirements, and `run_exists` proves the shared
row premise inhabited using the existing closed promoted-path theorem.

[observed] `SClean/Split/ExampleRun.lean:80` constructs an explicit complete
`Run` at fresh source base 2 MiB: **239 source instructions**, projected to
**179 target instructions**. Its actual observation is one EOF token (start
and end zero, line one, `colKind = 265`), zero refusals and zero bytes
consumed. The kernel checks source location, safety, scope, return,
observation and ABI, then separately checks **each of the four row
conclusions** for that same `Run` (`control`, `safety`, `memory`, `values`).
These checks include a real initialized token write and uninitialized refusal
tails, rather than just empty output equality. All five printed axiom sets
are subsets of `propext`, `Classical.choice`, `Quot.sound`.

[observed] The first complete-example attempt was stopped after 130 seconds
at 31.52 GB RSS: exhaustive existential location search was too expensive.
A sound finite checker now checks the candidate index obtained from the actual
PC and constructs the existential witness. Its second attempt exposed an
incorrect guessed empty observation; the actual EOF observation above was
substituted. The successful complete-example check took 103.20 seconds and
peaked at 13.32 GB measured RSS. Failed attempts remain in the command ledger.

[inferred] These are consistency checks, not universal row proofs. The four
universal rows remain the assigned work. The unconditional
`SClean.lexer_clean_refines` remains absent.

[observed] Session start from `date -u`: **2026-10-28 21:38:30 UTC**.
The 75-minute deadline is **22:53:30 UTC**. Exact commands, UTC starts, exits,
resource records and logs are under `raw/clean/split/`.

[observed] Final checks (commands run from `validator-clean/` except the
repository gate):

| Command | Result |
|---|---|
| `lake build -v SClean.Split.Rows` | PASS, 7,088 jobs. |
| `lake build -v SClean.Split.Assembly` | PASS, 7,094 jobs. |
| `lake build -v SClean.Split.Projection` | PASS, 7,090 jobs. |
| `lake build -v SClean.Split.Vacuity` | PASS, 7,090 jobs, after two corrected elaboration failures. |
| `lake build -v SClean.Split.ExampleRun` | PASS, 7,091 jobs, complete actual caller and all four concrete row checks. |
| `lake build -v` | PASS, 7,634 jobs. |
| `lake env lean -M 30000 SClean/Audit.lean` | PASS: **0 admissions / 14,127 owned declarations**, no added axioms; 58,378 reachable declarations, no project overrides; 616 owned Lean sources. |
| `lake env lean -M 30000 SClean/Split/Assembly.lean` | PASS: exact conditional headline type; both assembly theorems use only `propext`, `Classical.choice`, `Quot.sound`. |
| `lake env lean -M 30000 SClean/Axioms.lean` | PASS for support; explicitly warns that the unconditional headline is absent. |
| `lake env lean -M 30000 SClean/ImageCheck.lean` | PASS: 6,105 / 6,027 words, exact pinned SHA-256 `99cc5f2f…`. |
| `npm run check` (repository root) | PASS, 5.28 s: 22/22 caps regressions, issue formatting, 129 LLP documents / 6,527 references / 9,123 files, zero errors or unchecked references. |
| All-file source supplement and Python syntax check | PASS: 635 source/config files including 617 Lean files and 17 root Python files; maximum source length 614 lines; no whitespace or line-cap failures. |
| `git diff --check` | PASS. |

[observed] The full Lean command ledger contains **18 invocations: 14 passed,
3 failed and corrected, 1 deliberately interrupted**. It also records the
three exploratory path-evaluation commands and the decidability probe, all
passing. Maximum sampled descendant RSS across every attempt was **31.52 GB**;
no process reached 60 GB. Builds were serial, reused the warm caches, and
never cleaned or deleted `.lake`.

[observed] Created files: `SPLIT.md` and the five Lean modules in
`SClean/Split/`. Changed files: `CLEAN.md` (handoff link),
`SClean/All.lean` (five new imports), and `generate-imports.py` (recursive
module discovery). All changes stay in `validator-clean/`; no existing proved
module, frozen IR, image or base-package source changed. There was no git
index mutation, commit, subagent, remote command or held-out tuning. The new
files remain untracked as required by the lane brief; the orchestrator should
repeat the repository gate after adding them.

[observed] Milestones below use the successful commands' UTC completion
times from the ledger, rounded down to seconds. The final end timestamp is
recorded separately with `date -u`.

| Milestone | UTC | Elapsed from start |
|---|---|---|
| Named row definitions checked | 21:43:10 | 4m40s |
| Assembly checked | 21:43:25 | 4m55s |
| Concrete caller checked | 21:47:23 | 8m53s |
| Row statements frozen | 21:54:12 | 15m42s |
| All four conclusions checked at the complete example | 21:58:15 | 19m45s |
| Package build complete | 22:01:04 | 22m34s |
| Direct audit complete | 22:02:23 | 23m53s |
| Final axiom/image proof checks complete | 22:02:51 | 24m21s |

[observed] **End from `date -u`: 2026-10-28 22:05:18 UTC**; **26m48s** elapsed, within the 75-minute box. The requested split, assembly, concrete non-vacuity checks and handoff report are complete. The four universal proofs remain open. No Lean process remains running for this lane.
