# Slice II: inline wrapper replay

[observed] The exported theorem is
`SDscan.Split.Bridge.i_inline_slice : SDscan.Split.Bridge.IInlineSlice`,
with exactly the frozen type and no additional hypotheses. Import
`SDscan.Split.Bridge.SliceII`. The umbrella checks the type and prints its
axioms: only `propext`, `Classical.choice`, and `Quot.sound`.

[observed] The proof consumes the scalar wrapper at word **3360**, replay
node **1988**, and restores `IdentifierRelated` at word **3446**, node
**1989**. It keeps the actual scalar split, positive consumption, the
same-mask live/memory relation, the origin continuation, decoded target
history, entry regions, SP, and full v8–v15 agreement. Existing files,
frozen statements, row libraries and image data are unchanged.

[observed] The native path carries footprints through its inactive guard,
descriptor setup, both overlapping Q loads, every zero-mask backedge, and
the hit/clamp/exit path. The scalar source paths, including hyphen
lookahead, come from the existing `inline_replay_step`. The scalar and
native paths rejoin through the existing continuation and demanded-home
lemmas. No scalar/native instruction-count equality is used.

[inferred] The new footprint work requires source-address bounds as well
as access safety. `region_public` uses the admitted region separation to
justify descriptor-frame and source bytes. `loop_with_policy` instruments
the existing decreasing-distance loop construction, reusing its semantic
block, zero and hit lemmas. A policy-carrying scan replaces the local
witness's native path; least-boundary uniqueness retains its scalar result.
The native path performs no stores, so this slice works for arbitrary
`slots`; its frozen good-slot and scalar-policy arguments remain unchanged.

[observed] Reusable results in the new files:

| File | Results |
|---|---|
| `Policy.lean` | `region_public`, `source_public`, `frame_public`; free/setup/load/block/zero/hit footprint policies |
| `Loop.lean` | `loop_with_policy`: existing physical loop witness and all interior footprints |
| `Scan.lean` | `scan_sentinel_with_policy`, `scan_padding_with_policy` |
| `Incoming.lean` | `scan_from_replay`, `inline_replay_with_policy`: actual prefix/live/memory inputs, including inactive bounds |
| `Step.lean` | `replay_policy`, `encoded_append`, `boundary_inline_number`, `advance`; exact exported slice |

[observed] Imports name the existing local modules needed for each result:
`InlineIdent.Entry`, `Sentinel`, and `Replay.InlineStep`. The final adapter
imports the frozen `Bridge.Slices` to name its task. No Checkpoint, AuditAll,
or whole Proof umbrella is imported.

## Governing context and time

[observed] Read RESPLIT, all of SLICES, Statements, Slices and
IdentifierRelation in the requested order, plus the repository rules,
scope fence, and `llp-orient`/`style` skills. Foundation is empty; root and
current LLPs are Draft. This implementation respects LLP 0002.003
[§3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary)
and [§3.4](../../../../../llp/0002.003-validated-native-backend.rfc.md#34-producers).
No design or caller-contract change was needed; LLP hand-off: none.

[observed] `date -u` at start: **2026-10-31 17:51:29 UTC**. The proof and
axiom audit had passed by **18:01:54 UTC**: **10 minutes 25 seconds** for
orientation, implementation and guarded Lean checks. Repository validation
had also passed by **18:03:21 UTC**, **11 minutes 52 seconds** after start.
Including the final notes refresh, total lane time is approximately
**12 minutes**. No agent, commit, stash, clone, network access or remote
command was used. There is no remaining open II goal.

## Validation and reproduction

[observed] Run Lean from `validator-dscan/`, serially, using the guard and
one job/thread. The successful umbrella command was:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/II-umbrella-04.log lake build SDscan.Split.Bridge.SliceII
```

[observed] Result: **PASS**, exit 0, **8.8 s**, peak **3.17 GB**. The log
prints the exact frozen type and only the three standard axioms above.
Development logs are `raw/II-deps.log`, `II-policy-*.log`, `II-scan-*.log`,
`II-incoming-*.log`, and `II-umbrella-*.log`. Development errors concerned
reserved names, missing narrow imports, recursion while unfolding the
literal image length, and core tactic/lemma names; the statement and images
were unchanged. The final checked files contain no proof placeholders or
forbidden decision shortcuts.

[observed] Repository checking uses RESPLIT's root-scoped isolated index.
The exact setup, run from the repository root, is:

```sh
python3 - <<'PY'
from pathlib import Path
import hashlib
import subprocess
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(
    ['/usr/bin/git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
index = Path(subprocess.check_output(
    ['/usr/bin/git', 'rev-parse', '--git-path', 'index'], text=True).strip())
index = (root / index).resolve()
(raw / 'II-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'II-check-objects').mkdir(parents=True, exist_ok=True)
(raw / 'II-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/II-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/II-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'II-check-bin/git').chmod(0o755)
(raw / 'II-real-index.sha256').write_text(
    hashlib.sha256(index.read_bytes()).hexdigest() + '\n')
PY
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git read-tree HEAD
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git add -- validator-dscan/SDscan/Split/Bridge/SliceII.lean validator-dscan/SDscan/Split/Bridge/SliceII
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git diff --cached --check
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" npm run check > validator-dscan/raw/II-check.log 2>&1
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git diff --cached --check
```

[observed] The shim scopes Git overrides to this worktree; caps fixtures
use their own indexes. Maintained additions are confined to this directory
and the umbrella. Temporary validation files and logs stay under ignored
`raw/`; the real index is never staged.

[observed] `npm run check` passed in **6.28 s**: **22/22** caps regressions,
issue formatting, **130 LLP documents / 9,108 references**, zero errors
and zero unchecked (`raw/II-check.log`). Worktree and isolated-index
whitespace checks passed. The real index retained SHA-256
`96bbe4149efede3223706b8965c3267d8aa12baf67f182fef6671ae50f6f4932`;
all pre-existing tracked files are unchanged. Local checks found no
forbidden proof constructs, invalid documentation links, or file over
1,500 lines. The final note refresh is included in the isolated index for
the final repository recheck:

```sh
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git add -- validator-dscan/SDscan/Split/Bridge/SliceII/NOTES.md
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" npm run check > validator-dscan/raw/II-final-check.log 2>&1
PATH="$PWD/validator-dscan/raw/II-check-bin:$PATH" git diff --cached --check
```
