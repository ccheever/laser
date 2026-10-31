# Slice E: exhausted identifier endpoint

[observed] Lane `sc-dscan-E`, Studio B, 2026-10-31. Base commit:
`a0118b6b36afefbbf63a636c7e532e19c10c26ef`. The initial `date -u` was
`2026-10-31T17:51:31Z`; the endpoint umbrella passed at approximately
`17:53:11Z`. Validation and handoff time are recorded below.

## Closed statement

[observed] Import `SDscan.Split.Bridge.SliceE` for either exact theorem:

```lean
SDscan.Split.Bridge.SliceE.proof : SDscan.Split.Bridge.ESlice
SDscan.Split.Bridge.e_slice : SDscan.Split.Bridge.ESlice
```

[observed] These have no additional hypotheses. All three `ReplayEndpoint`
fields refer to the supplied exhausted target state and the context's fixed
shape observation. There is no open proof goal or dependency on another
unproved slice.

## Proof and reusable lemmas

[observed] `Endpoint.lean` imports the frozen `Bridge.Slices` and the narrow
shape `Control.Proof`, `Memory.Proof`, and `Values.Proof` modules that declare
the three row theorems it uses. It does not import a checkpoint, audit, or
whole-proof umbrella. The shape safety row is unnecessary for this endpoint
extraction: the existing `SShape.Endpoint.observation` and `.abi` theorems
compose directly with the three relevant closed rows.

[observed] The new reusable lemmas are in `SDscan.Split.Bridge.SliceE`:

- `shape_endpoint`: the closed shape return, observation, and ABI on its
  actual `Word.execute old.shaped old.target` state.
- `exit_callee_demand`: every scalar register x18 through x30 is demanded
  by the unchanged `InlineIdent.replayExit` mask.
- `entry_register`, `entry_stack`, `entry_vector`: the exact shared
  context's scalar overlay and admitted image-2 entry agree on entry GP
  registers, SP, and full vectors, respectively.

[observed] `proof` eliminates the impossible interior-boundary alternative
at exhaustion. It transports return PC with `IdentifierRelated.pc`; output
counts with `replay_live_register`; token/refusal bytes and initialized bits
with `SPromote.Observation.checked`; and the ABI with exit register liveness,
`IdentifierRelated.stack`, and `IdentifierRelated.vectors`. The explicit
full-vector premise is used for v8–v15.

[observed] The umbrella prints an axiom audit for every new theorem.
The final theorem uses exactly `propext`, `Classical.choice`, and `Quot.sound`.
No new axioms or forbidden proof shortcuts are introduced.

## Governing context and scope

[observed] `llp-orient` and `style` were read. Foundation is empty and the
root/current design remains Draft. The governing scope is LLP 0002.003
[§3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
The endpoint retains the common observation and complete ABI. There is no
design change, new process apparatus, or required LLP handoff.

[observed] Only the new `SliceE/Endpoint.lean`, `SliceE/NOTES.md`, and
`SliceE.lean` are deliverables. Existing row files, assembly files, frozen
bridge statements, and images are unchanged. No commit, real-index staging,
stash, agent, clone, network access, or remote command was used.

## Reproduction

[observed] The one Lean command ran from `validator-dscan/`, with one job and
thread, under the supplied guard:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/E-build-01.log lake build SDscan.Split.Bridge.SliceE
```

[observed] Result: PASS on the first run, exit 0, 13.2 seconds, peak 3.16 GB.
`SliceE.Endpoint` compiled in 6.5 seconds and the umbrella in 1.5 seconds;
all prerequisites were cached. The full axiom inventory is in
`validator-dscan/raw/E-build-01.log`. No failed Lean attempt preceded it.

[observed] Repository validation uses RESPLIT's root-scoped isolated-index
method. The exact setup command, from the repository root, is:

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import os
import subprocess
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
(raw / 'E-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'E-check-objects').mkdir(parents=True, exist_ok=True)
shim = raw / 'E-check-bin/git'
shim.write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/E-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/E-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
shim.chmod(0o755)
env = dict(os.environ, GIT_INDEX_FILE=str(raw / 'E-check-index'),
           GIT_OBJECT_DIRECTORY=str(raw / 'E-check-objects'),
           GIT_ALTERNATE_OBJECT_DIRECTORIES=str(common / 'objects'))
subprocess.run(['/usr/bin/git', 'read-tree', 'HEAD'], env=env, check=True)
subprocess.run(['/usr/bin/git', 'add', '--',
                'validator-dscan/SDscan/Split/Bridge/SliceE.lean',
                'validator-dscan/SDscan/Split/Bridge/SliceE'], env=env, check=True)
subprocess.run(['/usr/bin/git', 'diff', '--cached', '--check'], env=env, check=True)
PYSETUP
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" npm run check > validator-dscan/raw/E-check.log 2>&1
PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" git diff --cached --check
```

[observed] The shim changes only Git calls made from this exact worktree
root; regression fixture repositories retain their own indexes. Temporary
index, object, shim, and log artifacts stay ignored under `raw/`.

[observed] The first repository check passed at `2026-10-31T17:54:27Z`,
2 minutes 56 seconds after the initial clock check. `npm run check` passed
in 6.14 seconds: 22/22 caps regressions, issue formatting, and 130 LLP
documents / 9,104 references with zero errors and zero unchecked. Worktree
and isolated staged whitespace checks also passed.

[observed] After recording these results, the isolated index was refreshed
and the same repository check repeated for the final notes:

```sh
PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" git add -- validator-dscan/SDscan/Split/Bridge/SliceE.lean validator-dscan/SDscan/Split/Bridge/SliceE
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" npm run check > validator-dscan/raw/E-check-final.log 2>&1
PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/E-check-bin:$PATH" git diff --cached --check
```

[observed] Source scans check the three deliverables' line counts and the
Lean sources' proof shortcuts. All existing tracked row/assembly/bridge
files match HEAD, including these frozen SHA-256 values:

```text
Statements.lean         e01d9498d1210125e653597cc53174b46b7499db332af2f5b30409d9bae0ef16
Slices.lean             ce5c31267e8af2439c253b03896fcc1054cc32959d88726ebd119e3738d604e1
IdentifierRelation.lean 5183bc4ea2f13ef9531726b338397a3e3df08974ec947fc2984aaf67b38690f2
```

[observed] The repeated repository check passed in 5.94 seconds with the
same 22/22 regressions and zero LLP errors/unchecked. The final source and
index audit at `2026-10-31T17:55:17Z` passed: all three deliverables satisfy
the line cap, proof-shortcut and documentation-link scans pass, all existing
tracked files are unchanged, the isolated index has exactly the three
deliverables, and the real index's SHA-256 is unchanged. Time spent through
that audit: 3 minutes 46 seconds; recording this result adds under a minute.
