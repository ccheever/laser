# X1 ordinary and terminal footprint bridge

[observed] Lane `sc-dscan-X1`, Studio B, 2026-10-31. The first clock check
was `2026-10-31T17:51:32Z`. Work is confined to new files in this directory
and the sibling `SliceX1.lean` umbrella. No existing file was edited.

[observed] The umbrella exports
`SDscan.Split.Bridge.x1_slice : SDscan.Split.Bridge.X1Slice`.
Its component theorems are `SliceX1.ordinary` and `SliceX1.terminal`, with
exactly the frozen field types and no extra hypotheses. There are no open
goals in X1. This closes this slice only; other slices remain separate.

[observed] The required reading was completed in order: `RESPLIT.md`, the
whole `Bridge/SLICES.md` including the falsity review, `Statements.lean`,
then `Slices.lean` and `IdentifierRelation.lean`. The local `llp-orient`
and `style` skills, rules and scope fence were read. Foundation is empty;
the governing root/current documents are Draft. Governing constraints are
LLP 0002.003 [§3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary):
retain the same actual instruction path, observation and ABI. The task
requires no design change or LLP maintenance hand-off.

## Proof and reusable lemmas

[observed] `Access.lean` supplies these reusable results:

- `footprint_of_events` transfers `Footprint` from equal access-event lists
  and equal store-range lists. It does not require `GoodSlots`.
- `nonMemory_footprint` proves the footprint of a `Quote.nonMemory`
  instruction at any state and for any slots.
- `ordinary_events` proves both list equalities at every Quote source word
  `< 4359` from `RegisterAgree (Dead.live i)`.
- `ordinary_footprint` combines these for the unchanged Quote instruction.

[observed] `ordinary_events` reuses `Quote.family_checked`,
`Quote.live_inputs`, `Quote.memory_address_live`,
`Quote.memory_events_equal`, `Quote.nonMemory_events` and
`Quote.nonMemory_readOnly`. Pure/control/vector/ADR instructions have no
events or stores; the supported memory family has equal addresses. The
finite family certificate excludes pair and literal memory instructions.

[observed] `Ordinary.lean` uses `Quote.context_step` unchanged for target
decoding, safety, in-code placement and the successor `ContextBoundary`.
It adds reserved-instruction evidence and the transferred singleton policy.

[observed] `Terminal.lean` uses `Quote.last_control`, `Quote.branch_live`,
`Quote.nonMemory_pair` and `Quote.unchanged_fetched` to construct a singleton
`FutureResult` with the existing register, memory and initialized-ghost
relation. Its footprint is vacuous because the instruction is control.

[inferred] Reconstructing this small terminal adapter is necessary to name
the code list to which the footprint is attached: the opaque theorem
`Quote.terminal_result` returns `Nonempty (FutureResult ...)` without an
equation identifying its chosen `code`. No whole traversal was copied.

[observed] Imports use the frozen slice module and narrow existing Quote
libraries; no checkpoint, whole Proof umbrella or AuditAll import was added.

## Validation

[observed] All Lean/Lake commands ran inside `validator-dscan/`, one at a
time, with the guard and one job/thread:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X1-access-01.log lake build SDscan.Split.Bridge.SliceX1.Access
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X1-umbrella-01.log lake build SDscan.Split.Bridge.SliceX1
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X1-umbrella-final.log lake build SDscan.Split.Bridge.SliceX1
```

[observed] Both commands passed on the first attempt. Access took 16.3 s
with peak RSS 3.11 GB; the umbrella took 7.4 s with peak RSS 3.16 GB.
The umbrella audits `SliceX1.ordinary`, `SliceX1.terminal` and `x1_slice`;
all report only `propext`, `Classical.choice`, `Quot.sound`.

[observed] The final build, after narrowing the component imports to
`ContextBoundary`, `Future`, `TargetPath` and `Terminal`, also passed:
15.0 s, peak RSS 3.15 GB, with the same standard-only axiom inventory.

[observed] Repository validation uses RESPLIT's root-scoped Git shim and
an isolated index/object directory under ignored `validator-dscan/raw/`.
Exact setup from the repository root (the hash file additionally records
that the real index is untouched):

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import hashlib
import subprocess
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
real_index = Path(subprocess.check_output(['git', 'rev-parse', '--git-path', 'index'], text=True).strip())
(raw / 'X1-real-index-before.sha256').write_text(hashlib.sha256(real_index.read_bytes()).hexdigest() + '\n')
(raw / 'X1-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'X1-check-objects').mkdir(parents=True, exist_ok=True)
(raw / 'X1-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/X1-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/X1-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'X1-check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/X1-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/X1-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-dscan/SDscan/Split/Bridge/SliceX1 validator-dscan/SDscan/Split/Bridge/SliceX1.lean
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/X1-check-bin:$PATH" npm run check > validator-dscan/raw/X1-check-01.log 2>&1
PATH="$PWD/validator-dscan/raw/X1-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/X1-check-bin:$PATH" git diff --cached --check
```

[observed] `npm run check` passed in 6.71 s: all budgets, 22/22 caps
regressions, issue formatting, and 130 LLP documents / 9,106 references
with zero errors and zero unchecked. Both whitespace checks passed.
The final invocation, after refreshing the isolated index with all five
deliverables, writes its result to `raw/X1-check-final.log`:

```sh
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/X1-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/X1-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git add -- validator-dscan/SDscan/Split/Bridge/SliceX1 validator-dscan/SDscan/Split/Bridge/SliceX1.lean
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/X1-check-bin:$PATH" npm run check > validator-dscan/raw/X1-check-final.log 2>&1
```

[observed] A local source scan passed: all five deliverables are under
1,500 lines, local documentation links resolve, and the new Lean files
contain no forbidden proof shortcut, axiom declaration or broad proof
umbrella import. `git diff --exit-code` and `git diff --cached --exit-code`
passed against the real index. Its SHA-256 still matches the pre-check hash.

[observed] Proof construction and the first complete validation finished
by `2026-10-31T17:54:39Z`, 3 minutes 7 seconds after the initial clock check.
Including final documentation and repeated validation, this slice used
approximately 5 minutes of wall time. No commit, agent, network access,
remote command, clone or stash was used. All X1 goals are closed.
