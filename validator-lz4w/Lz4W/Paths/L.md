[observed] Lane `sc-lz4w-L`, working alone in this worktree on 2026-10-31.
Started at 10:14:58 UTC. Both frozen slice declarations were closed by
about 10:51 UTC; the remaining time was spent auditing, reducing lookup elaboration
cost, and running the required handoff checks. No open proof goal remains.

[observed] Delivered, with exactly the frozen types and no additional premises:

- [observed] `Lz4W.Paths.L.literalWildCopy : Lz4W.Split.LiteralWildCopy` in `LWild.lean`.
- [observed] `Lz4W.Paths.L.literalTailCopy : Lz4W.Split.LiteralTailCopy` in `LTail.lean`.

[observed] Import `Lz4W.Paths.L` for the L umbrella. `Lz4W.lean` imports it.
`LAxioms.lean` checks both frozen types and inventories all 149 new theorem
declarations. The only axioms in the inventory are `propext`, `Quot.sound`,
and `Classical.choice`.

[observed] The proof covers the literal input/capacity refusals, the 13-word
prologue, both loads before both stores in wild32, its positive execution even
for zero literals, exact 16-byte iteration and 8/4/2/1 tails, restoration of the
final-literal nibble, and departure to final checks precisely at source end.
Wild32 restores the saved logical cursors and discards the speculative suffix.
Every successful departure restores the shared `LoopInv`, supplies its actual
safe `Segment` and abstract transition, and pays the shared credit. Refusals
reach the appropriate input/capacity refused cut before any literal transfer.

[observed] Reusable helpers, all added under `Paths/` for later hoisting:

- [observed] `LWords.word_of_decode`: obtains an instruction lookup from a word lookup
  and its decode, using the existing `Image.decodes` certificate. This avoids
  repeatedly reducing the entire preceding decoded instruction list. The
  measured word-module build dropped from about 61 seconds / 6 GB to
  12.8 seconds / 1.49 GB (`raw/L-words-fast.log`).
- [observed] `LTransfer.literalTransfer_segment`, `literalTransfer_byte`,
  `literalTransfer_prefix`, and `literalTransfer_append`: exact source-to-output
  transfers for every scalar width and Q, safe execution at adjacent image
  words, unchanged earlier prefix, and byte-array append.
- [observed] `LCopyMemory.literalMemory_transfer` and `literalMemory_finish`: maintain a
  physical copied prefix and retain only its logical prefix at a departure.
- [observed] `LState.LiteralState.transfer` and `LiteralState.forward`: local copy-state
  composition, with a capacity frame, image preservation, initialized history,
  and live registers. This is an internal copy invariant, not a replacement
  for the frozen parse-loop relation.
- [observed] `LCommon.follows_segment`, `follows_append` and
  `resume_literal_step`, with `Machine/AbstractRank.walk_stable` (hoisted 2026-11-01): actual execution-list composition and the abstract
  continuation equality needed at a literal transition.
- [observed] `LWildTransfer.wild32_segment` and `literalState_wild32`: the two-load
  literal wild transfer; its comparison with sequential exact transfers uses
  source/destination disjointness and is specific to literals.
- [observed] `LRestore.literal_success_result` and `LRefuse.literal_refused_result`:
  restore the frozen relation and its credit from a completed literal path.

[observed] No frozen source, shared machine helper, dependency, image, or
assembly source was edited. The four source hashes pinned in `SPLIT.md` match.
No commit, real-index staging, agent, network operation, remote command, clone,
or stash was used.

[observed] Lean commands ran inside `validator-lz4w/`, serially, with the guard
and one job/thread. Final build and image commands:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/L-final-build.log lake build Lz4W.Paths.L Lz4W
python3 check_image.py > raw/L-image.log 2>&1
```

[observed] Image validation passes: 250 words, 1,000 bytes, SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
The final build and axiom output are in `raw/L-final-build.log`; repository
check output is in `raw/L-check.log`.

[observed] Root-scoped isolated-index setup and checks, run from repository
root exactly as required by `SPLIT.md`:

```sh
mkdir -p validator-lz4w/raw/check-bin validator-lz4w/raw/check-objects
python3 - <<'PYSETUP'
from pathlib import Path
root = Path.cwd()
raw = root / 'validator-lz4w/raw'
(raw / 'check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \\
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
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/L-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] Final validation results: the guarded umbrella/full build passes
(500 jobs, 39.2 seconds, peak 1.52 GB). All 149 new theorem declarations are
inventoried with only standard axioms. The image check passes with the pin
above. Isolated-index `npm run check` passes all budgets, 22/22 caps regression
tests, issue formatting, and LLP validation with zero errors and zero unchecked
references. Both whitespace checks pass. Source auditing finds no forbidden
proof shortcuts or axiom declarations; all 21 Lean sources are at most 159
lines. Total lane work was approximately 47 minutes; no open goal remains.
