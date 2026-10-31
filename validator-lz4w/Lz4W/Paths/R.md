# [observed] Lane R

[observed] Scope: the frozen `Split.EndChecks` and `Split.FinalReturn`
interfaces, without extra premises or changes to the frozen sources. Work
started at 2026-10-31T10:15Z. No agents, network, remote commands, clones,
stash, commits, or real-index staging were used.

[observed] Orientation used `llp-orient`, `SPLIT.md`, the repository rules
and scope fence, LLP 0000, the empty foundation/current overlay, and
LLP 0002.003.003 sections 2–3. The governing boundary is the actual frozen
word execution and strict specification; no new LLP or process is needed.

[observed] Public declarations are in namespace `Lz4W.Paths.R`:

- `finalReturn : Lz4W.Split.FinalReturn` proves words 243–244, the exact
  zero-extended result length, output, frames, safety, and `RET x30`.
- `endChecks : Lz4W.Split.EndChecks` handles words 236–242 and the strict
  final-literal and last-match-distance guards, using the frozen `pos = n`.
- `Lz4W.Machine.refusal_exit why` remains the existing refusal proof.

[observed] All helpers stay under `Paths/`. Reusable candidates for hoisting
are `ptr_sub_base`, `ptr_sub_ptr`, `pc_displace`, and
`exec_mem_of_no_stores`. The end-specific helpers certify each word, compose
the two/four/seven-step paths, and restore the shared invariant via one
abstract transition. `Paths/R.lean` imports the slice and audits its axioms.

[inferred] Integration can supply `ending := Lz4W.Paths.R.endChecks` and
`finalReturn := Lz4W.Paths.R.finalReturn` to `Split.Slices`. No premise about
any other lane is used.

[observed] No R proof goal remains. The umbrella's axiom inventory contains
only `propext`, `Classical.choice`, and `Quot.sound`. All four frozen-source
SHA-256 values match the re-freeze in `SPLIT.md`; shared Machine files and
dependencies are unchanged. Every new file is below 1,500 lines.

[observed] Exact Lean and image commands, run inside `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/R-umbrella.log lake build Lz4W.Paths.R
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/R-build.log lake build Lz4W
python3 check_image.py > raw/R-image.log 2>&1
```

[observed] Both builds pass. The image check passes: 250 words, 1,000 bytes,
SHA-256 `0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
Development logs are `raw/R-final*.log`, `raw/R-words*.log`,
`raw/R-invariant1.log`, and `raw/R-end1.log`. Some development runs were
interrupted while replacing costly state normalization with field lemmas;
the final build/audit logs above are the completed validations.

[observed] Exact isolated-index setup and repository commands, run from the
repository root, following `SPLIT.md`:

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
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" npm run check > validator-lz4w/raw/R-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/check-bin:$PATH" git diff --cached --check
```

[observed] The isolated-index `npm run check` passes all budgets, 22/22 caps
regressions, issue formatting, and LLP validation: zero errors or unchecked
references (`raw/R-check.log`). Both whitespace checks pass. Source scans
find no proof shortcuts or temporary diagnostics. The 40 axiom inventories
cover every new theorem and the existing refusal theorem; only the three
standard axioms listed above occur. Final Lean builds have no R warnings.

[observed] Time spent: approximately 14 minutes on 2026-10-31, beginning at
10:15Z. The slice is complete; no open R goal or extra hypothesis remains.
No commit was made; the orchestrator can stage and commit the seven changed
files. All generated logs, assembler outputs, and isolated-index artifacts
remain ignored under `raw/`.
