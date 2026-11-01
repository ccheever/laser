[observed] Lane sc-lz4w-X, 2026-10-31. Both frozen row-X obligations are closed:
`Lz4W.Paths.X.literalExtension : Lz4W.Split.LiteralExtension` and
`Lz4W.Paths.X.matchExtension : Lz4W.Split.MatchExtension`. Neither theorem adds
premises. Import `Lz4W.Paths.X`; the package umbrella now imports it too.

[observed] The proofs cover terminated extensions, arbitrary runs of 255 bytes,
input exhaustion before the load, an already oversized accumulator, a next byte
above remaining capacity, and successful departure at words 64/136. Successful
runs restore the complete frozen invariant and pay its decreasing credit.
Refusals compose the existing two-word `Machine.refusal_exit_at` into a complete
exit, with the same abstract answer, frames, ABI and exact-buffer access safety.
The failure reason tag has no predicate in the frozen invariant; these terminal
compositions use the extension-capacity tag for every parser refusal.

[observed] Reusable helpers, all in namespace `Lz4W.Paths.X` and new Paths files:

- [observed] `XSemantic.lean`: `extension_relimit` preserves any result fitting
  another limit; `extension_none_or_over` characterizes early bounded refusal.
- [observed] `XMachine.lean`: scalar add/sub/CMP and byte-load equations,
  `source_byte` and `ExtStable` composition. The scalar, condition and
  `ptr_sub_ptr` helpers now live in `Machine/Arithmetic.lean` (hoisted 2026-11-01).
- [observed] `XTrace.lean`: `xInstr_word` certifies the extension words;
  `trace_segment` turns checked finite traces into actual safe segments.
- [observed] `XIteration.lean`: exhaustion takes two instructions; accumulator
  overflow takes five or six, byte overflow eight, and an accepted byte eleven.
- [observed] `XLoop.lean`: `extension_run` composes any number of iterations.
  All runs cost at most `11*(n-pos)+2`; a successful result at `next` also costs
  at most `11*(next-pos)`, which is enough for the frozen credit proof.
- [observed] `Machine/AbstractRank.lean` now supplies `phaseRank_step`,
  `walk_stable`, and `resume_phase_step`, hoisted on 2026-11-01 from
  `XResume.lean`, which was then removed.
- [observed] `XAbstract.lean`: `literal_refused` and `match_refused` advance the
  same abstract history when parsing against remaining capacity refuses early.
- [observed] `XSetup.lean` and `XResults.lean`: cut setup, preserved registers,
  refused-invariant restoration and complete refusal composition.

[observed] `XAxioms.lean` audits all 53 new theorems. The observed inventory uses
only `propext`, `Quot.sound`, and `Classical.choice`. A source scan finds none of
the prohibited proof shortcuts. The longest new Lean file has 193 lines.
The four re-frozen source hashes match SPLIT.md exactly and all Machine files
remain unchanged. No other lane's statement is proved or assumed.

[observed] Work began at 2026-10-31T10:14:55Z. The two frozen proofs, umbrella,
and 53-theorem axiom inventory passed by 10:37:58Z (about 23 minutes).
Validation passed by 10:39:31Z, about 25 minutes total including orientation.

[observed] Exact Lean and image commands, run from `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X-umbrella.log lake build Lz4W.Paths.X
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X-Lz4W.log lake build Lz4W
python3 check_image.py > raw/X-image.log 2>&1
```

[observed] Both guarded builds and the image check passed. The image remains
250 words / 1,000 bytes with SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
Every development Lean invocation was guarded, serial, and single-job/thread;
its log uses `raw/X-*.log`. Failed development elaborations are retained in
those ignored logs; the delivered sources contain only completed proofs.

[observed] Exact isolated-index setup and repository commands, run from the
repository root, follow SPLIT.md. The real index is never staged.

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
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/X-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] The isolated-index repository check passed twice (5.50 seconds, then 4.84): all budgets,
22/22 caps regressions, issue formatting, and LLP references/metadata with zero
errors or unchecked references. Both isolated whitespace checks passed. The real
index remains unchanged. The complete repository output is `raw/X-check.log`.

[observed] No commit, real-index staging, agent, clone, network, remote command,
or stash was used. Every maintained edit is under `Lz4W/Paths/` or the allowed
package umbrella. There is no remaining X proof goal.
