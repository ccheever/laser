# [observed] Lane E: entry and token parsing

[observed] Delivered `Lz4W.Paths.E.entrySlice : Lz4W.Split.EntrySlice` in
[EEntry.lean](EEntry.lean), and `Lz4W.Paths.E.tokenParse : Lz4W.Split.TokenParse`
in [EToken.lean](EToken.lean). Both have exactly the frozen interface types;
neither assumes another lane's proof. [E.lean](E.lean) imports both and audits
their axioms. `Lz4W.lean` imports this umbrella.

[observed] Entry proves the five-step input-oversize refusal and seven-step
capacity-oversize refusal, empty-source refusal, canonical/noncanonical
zero-capacity cases, and the 19-step setup into `HeadInv`. Every path supplies
actual machine steps, safety, memory/ABI frames, the exact exit observation or
common invariant, and the frozen credit/budget obligations.

[observed] Token parsing covers the saturated-nibble extension cut, combined
shortcut margins, ordinary literal-copy cut, and the cap ≤13 corner. The latter
executes words 64–66 when the input guard refuses, or 64–69 when capacity
refuses: respectively ten or thirteen instructions from the token cut. Its
abstract continuation takes token → literal-length → refuse, preserving the
inherited answer and history.

[observed] Reusable helpers are kept under Paths, with no edit to Machine:

- [observed] [ESupport.lean](ESupport.lean): `Trace`, `Trace.segment`, scalar
  add/subtract-result and carry/condition facts, and `bytes_get_nat`.
- [observed] [EAbstract.lean](EAbstract.lean): `resume_token_step` and
  `resume_step_non_token`, preserving an arbitrary abstract continuation.
- [observed] [EExec.lean](EExec.lean): `readLE_one`, `exec_i19`, `exec_i20`,
  `ptr_sub`, `ptr_le`, and `ptr_lt`.
- [observed] [EState.lean](EState.lean): `scalar_inv` for paths preserving
  output/history and memory, `exec_ccmp`, `operand_shift0`, `exec_mem_eq`, and
  unsigned comparison helpers.
- [observed] [EExit.lean](EExit.lean): `refusal_at` and `refusal_after`, which
  permit oversized calls without `LoopInv.limits`; `return_after` packages an
  actual final RET. These are candidates for later hoisting by the orchestrator.

[observed] The frozen Statement, Split/Statements, Split/Assembly and Abstract
hashes match SPLIT.md. No frozen interface or other lane's statement was changed.
The new sources contain no forbidden proof shortcuts; the umbrella audit uses
only `propext`, `Classical.choice`, and `Quot.sound`. The largest file is
EToken.lean, 505 lines. No commit, real-index staging, agent, network, remote
command, clone or stash was used.

[observed] Commands run inside `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/E-final-build.log lake build Lz4W.Paths.E Lz4W
python3 check_image.py > raw/E-image.log 2>&1
```

[observed] Both pass. The build completes 491 jobs in 13.1 seconds, peak 0.95 GB;
the axiom inventory is in `raw/E-final-build.log`. Image validation reports
250 words / 1,000 bytes and SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.

[observed] The repository gate uses the exact root-scoped isolated-index
procedure below, from the repository root, with its output in `raw/E-check.log`.

```sh
mkdir -p validator-lz4w/raw/check-bin validator-lz4w/raw/check-objects
python3 - <<'PYSETUP'
from pathlib import Path
root = Path.cwd()
raw = root / 'validator-lz4w/raw'
(raw / 'check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/check-index" \
  GIT_OBJECT_DIRECTORY="{raw}/check-objects" \
  GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-lz4w/raw/check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-lz4w/raw/check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-lz4w/ showcase/decomp/harness/build.rs
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/E-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] Isolated-index `npm run check` passes: all budgets, 22/22 caps
regressions, issue formatting, and LLP validation (132 documents, zero errors,
zero unchecked references). The recorded run takes 5.79 seconds. Worktree and
isolated staged whitespace checks pass; the real index remains untouched.

[observed] Elapsed work and validation: approximately 35 minutes on 2026-10-31,
starting at 10:14 UTC and completing at 10:49 UTC. Both assigned obligations are
closed; there is no open goal. No counterexample or frozen-interface repair was
needed.
