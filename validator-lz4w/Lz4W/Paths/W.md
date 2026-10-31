# [observed] Lane W handoff

[observed] `Lz4W.Paths.W.matchWideCopy : Lz4W.Split.MatchWideCopy` closes the
unchanged frozen W statement without additional hypotheses. Import
`Lz4W.Paths.W`. `Lz4W.lean` imports that umbrella. W is closed; no W goal remains.

[observed] The proof executes words 136–144, each six-instruction iteration at
145–150, and departure words 151/231–233. Each iteration performs load Q0,
store Q0, load Q1, store Q1 sequentially, establishing the first transfer's
periodic history before the second load. This includes distances 16–31.
Termination leaves fewer than 32 wild suffix bytes; restoring x2 discards that
suffix and preserves the complete logical output. The successor is the token
checkpoint when input remains, or the `matchAtEnd` refused checkpoint at input
end. Both successors satisfy the complete shared invariant and abstract steps.

[observed] The loop uses at most `6 * length` instructions. Including scalar
entry guards and departure costs at most `13 + 6 * length`. The theorem proves
both strict credit decrease and instruction-plus-successor-credit payment from
the frozen potential. Memory/access/ABI/source/image facts come from actual
instruction segments and the existing Machine interface.

[observed] Reusable API, all in namespace `Lz4W.Paths.W`:

| File | Checked helpers |
|---|---|
| `WPeriodic.lean` | `output`, `output_size`, `output_prefix`, `bytes_get`, `periodic_transfer`, `writeLE_periodic`, `discard_suffix` |
| `WMachine.lean` | `exec_sub`, `exec_add`, `exec_cmp`, `condition_hi`, `condition_lo`, `condition_lo32`, `ofNat_sub`, `ptr_sub`, `qcopy_mem`, `qcopy_x`, `qcopy_pc`, `qcopy_segment`, `qcopy_periodic`, `trace_segment` |
| `WPrepare.lean` | `prepare_properties`, `prepare_segment` |
| `WLoop.lean` | `iteration_properties`, `wide_loop` |
| `WFinish.lean` | `finishCopy_properties`, `finishCopy_segment`, `resume_head_at_end` |
| `WProof.lean` | `wide_route`, `wide_machine`, `matchWideCopy` |

[observed] `periodic_transfer` was checked and exported first. Its statement
supports any transfer width, with `0 < distance ≤ history.size` and
`count ≤ distance`: from a prefix equal to
`history ++ Lz4Spec.matchBytes history distance done`, preservation of that old
prefix, and copied bytes from distance `distance`, it proves the extended
prefix equals
`history ++ Lz4Spec.matchBytes history distance (done + count)`.
`writeLE_periodic` discharges preservation and copying for a readLE/writeLE
snapshot, using only a representable total prefix length to exclude aliasing.
`discard_suffix` restricts an established periodic physical prefix to any
shorter logical match length. These helpers are available for P and T.

[observed] `WMachine.lean` contains the local candidates for later hoisting into
Machine. No existing Machine helper or frozen source was edited.
`WAxioms.lean` prints the axioms of all 60 new theorem declarations, including
the main theorem; its inventory uses only `propext`, `Quot.sound`, and
`Classical.choice`. All W source files are below 1,500 lines, and the source
scan finds no forbidden proof shortcuts.

[observed] Validation commands run inside `validator-lz4w/`, serially:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/W-umbrella-final.log lake build Lz4W.Paths.W
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/W-full-final.log lake build Lz4W
python3 check_image.py
```

[observed] Repository checks use SPLIT.md's root-scoped isolated index. Exact
commands from the repository root:

```sh
mkdir -p validator-lz4w/raw/W-check-bin validator-lz4w/raw/W-check-objects
python3 - <<'PYSETUP'
from pathlib import Path
root = Path.cwd()
raw = root / 'validator-lz4w/raw'
(raw / 'W-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/W-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/W-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'W-check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-lz4w/raw/W-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-lz4w/raw/W-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-lz4w/Lz4W/Paths/ validator-lz4w/Lz4W.lean
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/W-check-bin:$PATH" npm run check > validator-lz4w/raw/W-check-final.log 2>&1
PATH="$PWD/validator-lz4w/raw/W-check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/W-check-bin:$PATH" git diff --cached --check
```

[observed] Final validation results:

- W umbrella build: PASS, 1.9 seconds, peak 0.77 GB; all 60 theorem
  declarations audited, standard axioms only, no W build warnings.
- `Lz4W` build: PASS, 0.5 seconds, peak 0.68 GB.
- Image check: PASS, 250 words / 1,000 bytes; SHA-256
  `0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.
- Isolated-index repository check: PASS, budgets, 22/22 caps tests, issue
  format, LLP metadata/references, zero errors or unchecked references.
- Worktree and isolated-index whitespace checks: PASS. All eight new Lean
  files are within the cap (largest: 227 lines); no forbidden proof shortcuts
  or custom axioms appear in them.
- Frozen statement, Split, Machine, Abstract, and Image files are unchanged
  against HEAD. The real index remains unstaged.

[observed] Elapsed lane work: about 17 minutes, starting at
2026-10-31T10:14:59Z and completing checks around 10:32Z. No commit,
real-index staging, network operation, remote command, clone, stash, or agent
was used.
