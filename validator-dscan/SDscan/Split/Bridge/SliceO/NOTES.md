# Slice O

[observed] Lane `sc-dscan-O`, Studio B, 2026-10-31. Work started at
17:51:28 UTC (`date -u`), with a three-hour limit and hard stop at 21:00 UTC.

[observed] The umbrella [SliceO.lean](../SliceO.lean) exports
`SDscan.Split.Bridge.o_slice : OSlice`. Its two components are
`SliceO.initial` and `SliceO.ordinary`, with exactly the frozen field types.
The ordinary theorem takes the supplied shape policy. No P proof or other
open slice is imported or assumed.

[observed] Every ordinary step consumes `[instruction]`, emits that same
singleton, retains its decoding, code PC, access safety, reserved-instruction
certificate and footprint, and appends it to the relation's actual target
history. Nonterminal steps use the actual `origin_replay_next` successor.
Terminal RET constructs `IdentifierExit`, including token/refusal values and
initialized bits. All existing tracked files remain byte-identical to HEAD.

## Proof organization and reusable lemmas

- [observed] [Common.lean](Common.lean): `policy_append`, `encoded_append`,
  `hardware_form`, `source_effects`, `footprint_transfer`, `input_base` and
  the entry theorem. `footprint_transfer` transfers actual access addresses
  and store addresses from checked scalar inputs and matching SP.
- [observed] [Nonterminal.lean](Nonterminal.lean): `nonterminal_step` dispatches
  to the existing ordinary memory, pure, free, control, call and ADR lemmas.
- [observed] [TerminalCoordinates.lean](TerminalCoordinates.lean): the nine
  kernel-checked chunks cover every direct-control outcome of the 4,359
  original instructions. `nonreturn_interior` excludes non-returning last
  instructions; `last_is_return` also recovers the empty root call context
  from the actual origin boundary and restored return value.
- [observed] [Terminal.lean](Terminal.lean): `output_retained`,
  `tokens_retained`, `refusals_retained`, `exit_home_absent`, `terminal_step`.
  Output/frame separation comes from the admitted input contract. No private
  home is demanded by `replayExit`.
- [observed] [Ordinary.lean](Ordinary.lean): `ordinary_footprint`, `advance_one`
  and the frozen ordinary theorem. The common fields use the existing
  `ReservedInstruction` certificate for SP and full v8–v15 preservation.

[observed] Direct imports use the frozen statement/entry modules, Inline's
`Replay.PureStep` and `Replay.ADRValues`, and shape's `Safety.FactsSound`.
No Checkpoint, AuditAll or whole row Proof umbrella is directly imported.

## Validation

[observed] The final umbrella build command, run from `validator-dscan/`, is:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/O-final.log lake build SDscan.Split.Bridge.SliceO
```

[observed] The umbrella prints axioms for both component theorems and
`o_slice`. Each inventory is exactly `propext`, `Classical.choice`,
`Quot.sound`. The final command passed (exit 0, 22.3 seconds, peak 4.01 GB).
The initial complete build is also recorded in `raw/O-umbrella-01.log`
(exit 0, 5.6 seconds, peak 3.17 GB). The final build removes local linter
warnings; inherited warnings are outside this lane. Earlier development failures
remain in `raw/O-*.log`; they involved local path setup, simplifier syntax,
entry-field reduction, numeric coordinates, and singleton membership.
No frozen statement or image needed alteration.

[observed] Repository checking uses RESPLIT's root-scoped isolated-index
method. The temporary Git shim, index and object directory are respectively
`validator-dscan/raw/O-check-bin/git`, `raw/O-check-index` and
`raw/O-check-objects`. The shim applies these overrides only when its actual
working directory is this repository root; cap regression fixture
repositories retain their own indexes. Its alternate objects are the local
common Git directory's `objects`. Only the new SliceO files are added to the
isolated index. The real Git index is hashed before and after checking.

[observed] The check command, from the repository root, is:

```sh
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/O-check-bin:$PATH" npm run check > validator-dscan/raw/O-check.log 2>&1
PATH="$PWD/validator-dscan/raw/O-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/O-check-bin:$PATH" git diff --cached --check
```

[observed] A local source scan checks the per-file 1,500-line cap and absence
of prohibited proof shortcuts and axiom declarations. SHA-256 comparisons
confirm the frozen Rows, Assembly, Statements, Slices and IdentifierRelation
files match HEAD. No existing tracked file is modified.

[observed] The root-scoped `npm run check` passed in 5.45 seconds: 22/22
cap regressions, issue format, 130 LLP documents, 9,108 references, zero
errors and zero unchecked. Both worktree and isolated staged whitespace
checks passed. `raw/O-index-audit.log` records equal before/after hashes for
the real index. All seven deliverables remain untracked in the real index.

[observed] Proof work and initial validation completed at approximately
18:02 UTC, about 11 minutes after the initial clock check. No open proof
goal remains. Final handoff preparation consists of recording these results
and refreshing the isolated index for the final notes.

## Governing context

[observed] `llp-orient` and `style` were read. Foundation is empty; current
LLPs remain Draft. The governing references are LLP 0002.003
[§3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary)
and [§3.4](../../../../../llp/0002.003-validated-native-backend.rfc.md#34-producers).
The exact images, shared relation, outer statements, observation and ABI are
unchanged. No agent, network, remote command, clone, stash or commit was used.
