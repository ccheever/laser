[observed] Lane T, 2026-10-31. The delivered theorem is
`Lz4W.Paths.T.matchTailCopy : Lz4W.Split.MatchTailCopy`, in `TPath.lean`.
`Lz4W.Paths.T` is the umbrella and axiom audit, imported by `Lz4W`.
The theorem has exactly the frozen type and no extra hypotheses. It uses
no other lane's theorem. Both physical entries (136 and 152), capacity
refusal, exact 16/8/byte copies, token departure, match-at-input-end refusal,
abstract steps, memory/ABI frames, safety, and shared credit are closed.

[observed] Locally reusable helpers, all in namespace `Lz4W.Paths.T`:

- `TTransfer.lean`: `Prefix`, `prefix_of_bytes`, `bytes_of_prefix`,
  `prefix_append_match`, `periodic_read`, and `prefix_write`. A transfer no
  wider than the offset reads initialized periodic history, including overlap.
- `TMachine.lean`: `ops_word` checks the local word table against the frozen
  image; `Chain`, `execs`, and `chain_segment` compose actual safe word paths.
  Scalar execution/condition lemmas, `ptr_sub`, and (in `TLoops.lean`)
  `pointer_lt` may be hoisted by the orchestrator.
- `TCopy.lean`: `transfer_mem`, `transfer_prefix`, `transfer_regs`, and
  `transfer_segment` cover actual scalar/Q load-store pairs, post-index
  pointers, exact-buffer safety, and memory-prefix extension.
- `TLoops.lean`, `TBytes.lean`, and `TTests.lean`: `chunk_loop`, `byte_loop`,
  `byte_test`, and `chunks` prove the exact loops and their instruction counts.
- `TSetup.lean`, `TFinish.lean`, `TAbstract.lean`, and `TInvariant.lean`
  connect the guards, copy completion, abstract continuation, and frozen cuts.

[observed] The umbrella audits 33 declarations, including the public theorem.
The public theorem's transitive axioms are only `propext`, `Classical.choice`,
and `Quot.sound`. All 12 new Lean files are at most 260 lines each (1,334
lines total). The source scan found no prohibited proof shortcuts or custom
axiom declarations. The four frozen-source hashes equal the values in SPLIT.md.

[observed] Validation commands run inside `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/T-final-build.log lake build Lz4W.Paths.T Lz4W
python3 check_image.py > raw/T-image.log 2>&1
```

[observed] The guarded build passed (491 jobs; 20.9 seconds; peak 1.59 GB).
The image check passed: 250 words, 1,000 bytes, SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.

[observed] Repository validation uses SPLIT.md's root-scoped isolated index,
with adapter/index/objects under ignored `validator-lz4w/raw/`. The real index
is untouched. The exact setup and check commands and final result follow below.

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
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/T-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] The isolated-index repository gate passed: all seven budget
categories, 22/22 caps regressions, issue formatting, and LLP validation
(132 documents, zero errors and zero unchecked references). Both whitespace
checks passed. The first run took 5.01 seconds (`raw/T-check-initial.log`);
the final run includes these completed notes (`raw/T-check.log`).

[observed] Time spent: about 22 minutes, starting at 10:15 UTC. No open T goal
remains. No commit, real-index staging, agent, network access, clone, remote
command, or stash was used. Changes are limited to the new `Lz4W/Paths/T*`
files and the umbrella import in `Lz4W.lean`; ignored logs and isolated-index
artifacts are under `raw/` as required by SPLIT.md.
