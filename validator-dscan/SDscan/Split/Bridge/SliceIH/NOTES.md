# [observed] IH helper bridge slice

[observed] Lane `sc-dscan-IH`, Studio B, 2026-10-31. The exported theorem is
`SDscan.Split.Bridge.ihelper_slice : IHelperSlice`, in
[the umbrella](../SliceIH.lean). It has exactly the frozen type, with no
additional hypotheses. All deliverables are new files in this directory and
that umbrella; existing source and image files are unchanged. No commit,
stash, agent, clone, network access or remote command was used.

## [observed] Governing context

[observed] Read RESPLIT, SLICES in full, Statements, Slices and
IdentifierRelation, in the requested order. Read the repository rules, scope
fence, root LLP, foundation/current directories, and the `llp-orient` and
`style` skills. Foundation is empty; root/current design remains Draft.
The governing scope is LLP 0002.003
[§3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base),
[§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary)
and [§11.8](../../../../../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
The task preserves the exact images, caller contracts and observation/ABI
boundary. No design decision, process apparatus or LLP maintenance is added.
Hand-off: none.

## [observed] Proof components and reuse

[observed] [Policy.lean](Policy.lean) proves source/frame byte provenance
from admitted region separation, then footprints for the descriptor load,
the overlapping Q loads, entry, zero-mask iterations and hit exit. Access
permission alone is not treated as image separation. The cursor bound is the
existing `n+47` bound; each Q load stays inside the original `n+64` source
region. All helper instructions are non-storing, so their store obligations
are empty for every slot list.

[observed] [Scan.lean](Scan.lean) instruments the existing Helper loop and
sentinel/padding scan with one extra footprint field. It reuses the original
local blocks, control, safety, cursor and frame lemmas. The footprint path
appends at each actual backedge, including the entry and final hit path.
The inactive guard is handled separately without imposing a new cursor bound.

[observed] [Paths.lean](Paths.lean) proves uniqueness for two physical helper
paths starting in the same machine state, using the original `Follows`,
bounds 1832–1874 and common exit 1889. The exit is outside both paths' allowed
index range. Thus [Footprints.lean](Footprints.lean) transfers the instrumented
policy to the exact existing `HelperReplayed` target list, rather than choosing
a second list for footprint evidence. It recovers cursor, descriptor,
initialized home-read permission and padding from Inline's existing source
origin and replay-memory libraries.

[observed] [Step.lean](Step.lean) uses the narrow
`InlineIdent.Replay.Helper.Step` module's `helper_replay_step`. That theorem
supplies the scalar split, target fetch/code-PC/safety/reserved/runtime,
node-4421 live/memory relation and actual origin continuation. The adapter
proves positive scalar progress, appends the target's encoded history, and
preserves entry, regions, PC, SP and full v8–v15 equality. Scalar and target
SP/vector frames use `SClean.ReservedPath.execute` on their actual lists.

[observed] The helper join uses `witness.memory` at
`(InlineIdent.replayRow 4421).live`; it keeps demanded homes and initialized
ghosts. Existing `replay_helper_memory` uses `replay_helper_home_dead` only
for dirty helper homes and `replay_helper_home_carry` for other demands.
No zero join mask or global private-memory equality is introduced.

[observed] `helper_advance` is stronger than the wrapper's assumptions:
this read-only target macro's provenance follows directly from the admitted
origin context, so its proof does not need `GoodSlots` or the supplied scalar
footprint policy. The public theorem still has exactly `IHelperSlice` and
accepts both frozen arguments. It imports no sibling slice implementation.

## [observed] Lean commands and results

[observed] Every command below ran inside `validator-dscan/`, serially,
with the supplied guard and both job/thread variables set to one.
The final umbrella build passed in 17.5 seconds, peak 3.18 GB. Its audit prints
only `propext`, `Classical.choice`, `Quot.sound` for `ihelper_slice`.

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/IH-umbrella-03.log lake build SDscan.Split.Bridge.SliceIH
```

[observed] Development commands, in order, used the same prefix
`LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py`:

| Log | Remaining command | Result |
|---|---|---|
| `raw/IH-deps.log` | `lake build SDscan.Split.InlineIdent.Replay.Helper.Step` | PASS, warm dependencies |
| `raw/IH-policy-01.log` | `lake build SDscan.Split.Bridge.SliceIH.Policy` | FAIL, namespace ambiguity and reserved local identifier |
| `raw/IH-policy-02.log` | `lake build SDscan.Split.Bridge.SliceIH.Policy` | PASS |
| `raw/IH-scan-01.log` | `lake build SDscan.Split.Bridge.SliceIH.Scan` | PASS |
| `raw/IH-paths-01.log` | `lake build SDscan.Split.Bridge.SliceIH.Paths` | FAIL, Word/machine execution projection |
| `raw/IH-footprints-01.log` | `lake build SDscan.Split.Bridge.SliceIH.Footprints` | FAIL, remaining doneCode projection unfolding |
| `raw/IH-footprints-02.log` | `lake build SDscan.Split.Bridge.SliceIH.Footprints` | FAIL, explicit cursor bound and dependent input rewriting |
| `raw/IH-umbrella-01.log` | `lake build SDscan.Split.Bridge.SliceIH` | FAIL, unavailable tactic in progress proof |
| `raw/IH-umbrella-02.log` | `lake build SDscan.Split.Bridge.SliceIH` | FAIL, List lemma name |
| `raw/IH-umbrella-03.log` | `lake build SDscan.Split.Bridge.SliceIH` | PASS, complete exact statement and axiom audit |

[observed] Failed development logs remain under ignored `raw/`. The final
checked sources contain no proof placeholders, extra axioms or prohibited
decision tactics. No semantic statement or frozen file needed alteration.

## [observed] Isolated-index repository check

[observed] The following commands run from the repository root. They follow
RESPLIT's root-scoped Git shim: fixture repositories retain their own indexes.
Temporary index, objects, shim and logs stay under ignored `validator-dscan/raw/`.
Only the IH files are added to the temporary index. The real index is untouched.

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import hashlib
import subprocess
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
index = Path(subprocess.check_output(['git', 'rev-parse', '--git-path', 'index'], text=True).strip())
(raw / 'IH-index-before.sha256').write_text(hashlib.sha256(index.read_bytes()).hexdigest() + '\n')
(raw / 'IH-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'IH-check-objects').mkdir(parents=True, exist_ok=True)
(raw / 'IH-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/IH-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/IH-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'IH-check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/IH-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/IH-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-dscan/SDscan/Split/Bridge/SliceIH validator-dscan/SDscan/Split/Bridge/SliceIH.lean
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/IH-check-bin:$PATH" npm run check > validator-dscan/raw/IH-check.log 2>&1
PATH="$PWD/validator-dscan/raw/IH-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/IH-check-bin:$PATH" git diff --cached --check
```

[observed] The isolated-index `npm run check` passed: 22/22 caps regressions,
issue formatting, and 130 LLP documents / 9,108 references, with zero errors
and zero unchecked (5.96 seconds, `raw/IH-check.log`). Both worktree and
isolated staged whitespace checks passed. All seven deliverables are at or
under 1,500 lines; the largest Lean file has 192 lines. A source scan found
no prohibited proof shortcuts or axiom declarations. The final umbrella
build emits no warnings for the new modules.

[observed] All tracked existing files are unchanged (`git diff --exit-code`).
The frozen Statements/Slices/IdentifierRelation SHA-256 values match SLICES
and RESPLIT. The real index SHA-256 stayed
`e4b98686a47796fb6fd702fa67b7e4452d6b0e7cb7e3f359ec684cea0222a581`.
The temporary index contains exactly seven new IH files. After completing
these notes, the same isolated-index check is repeated with the following
command; its final output is in `raw/IH-check-final.log`:

```sh
PATH="$PWD/validator-dscan/raw/IH-check-bin:$PATH" git add -- validator-dscan/SDscan/Split/Bridge/SliceIH validator-dscan/SDscan/Split/Bridge/SliceIH.lean
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/IH-check-bin:$PATH" npm run check > validator-dscan/raw/IH-check-final.log 2>&1
PATH="$PWD/validator-dscan/raw/IH-check-bin:$PATH" git diff --cached --check
```

## [observed] Time

[observed] The required initial `date -u` returned
`Sat Oct 31 17:51:28 UTC 2026`. Development and the first complete repository
validation reached `18:00:54 UTC`: 9 minutes 26 seconds elapsed. Final notes
and their check follow immediately, before the lane deadline. Nothing remains
open in IH; whole-bridge integration belongs to the orchestrator.
