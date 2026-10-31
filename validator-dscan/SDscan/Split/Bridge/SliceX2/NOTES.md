# X2 quote macro footprints

[observed] Lane `sc-dscan-X2`, Studio B, 2026-10-31. Started at
17:51:33 UTC (`date -u`). The first complete umbrella build finished before
17:59:45 UTC. No existing source file was changed.

[observed] The public theorem is
`SDscan.Split.Bridge.x2_slice : SDscan.Split.Bridge.X2Slice`, exported by
[`../SliceX2.lean`](../SliceX2.lean). It has exactly the frozen type, with no
extra hypotheses. The successful audit reports only `propext`,
`Classical.choice`, and `Quot.sound`.

[observed] The proof includes entry/setup, classifier Q loads, zero-mask
backedges, the scalar hit byte, both physical exhaustion routes, refusal,
saved-return reload, and caller recovery. Its outcomes re-establish the
existing `Quote.ContextBoundary` at 3677 or 761 on the same target list that
carries the footprint policy. The recursion consumes the actual source
future using the existing `MoreStep` and its strict decrease.

[observed] Reusable lemmas live in `BlockPolicies.lean` and
`HitPolicy.lean`. `frame_public` derives the exact public-byte predicate
from canonical frame/image separation. `frame_policy` accepts only bounded
frame reads, direct frame stores, and instructions without data accesses;
the existing semantic reserved-register checker preserves x6 at every
step. `classify_policy` uses `Bridge.quote_qload_public` for all sixteen
bytes. `hit_policy` uses the checked guard distance to place its scalar
byte inside that same sixteen-byte range.

[observed] `Actions.lean` augments the existing HitAction and ExhaustAction
constructions; `Traversal.lean` augments the existing entry-exhaustion,
block, composition and finite-future loop constructions; `Macro.lean`
augments the existing Macro entry construction. These new constructors
reuse the row's semantic, located-path, safety, ghost and contextual join
lemmas. Existing existential action statements do not expose the chosen
code list, so the small outcome constructions are repeated with their code
and footprint evidence retained together. No row library is edited.

[observed] The stronger local `macro_policy` lemma works for arbitrary
slot lists and needs no supplied source suffix footprint: all stores in
these specific target blocks are direct frame stores, while their reads
are bounded frame/source reads. The exact public slice still accepts all
of its frozen arguments. This removes no premise from, and makes no change
to, the frozen statement or shared contextual relation.

[observed] Governing context: foundation is empty; the root/current LLPs
remain Draft. The scoped constraints are LLP 0002.003
[§3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
The caller contract, images, observation, ABI, frozen interfaces and all
existing files remain unchanged. Hand-off: none for LLP maintenance.

[observed] Successful complete build, from `validator-dscan/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X2-umbrella-01.log lake build SDscan.Split.Bridge.SliceX2
```

[observed] Result: PASS, 22.7 seconds, peak 3.16 GB. The printed public type
is exactly `X2Slice`; the printed axiom set is the three standard axioms
listed above. All Lean commands were guarded, serialized, and run inside
`validator-dscan/` with one job and one thread.

[observed] Development logs are `raw/X2-blocks-01.log` through
`raw/X2-blocks-03.log`, `raw/X2-hit-01.log` through `raw/X2-hit-03.log`,
and `raw/X2-actions-01.log`. Early checks exposed reserved/ambiguous Lean
names, a bit-vector representation rewrite, and excessive symbolic
reduction of add-with-carry. Explicit semantic rewriting repaired them.
The final successful build has no proof placeholder or nonstandard axiom.

[observed] Repository validation commands and final results follow below.

[observed] Exact isolated-index setup, from the repository root (the shim
scopes the override to this worktree so caps fixtures use their own indexes):

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import subprocess
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
(raw / 'X2-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'X2-check-objects').mkdir(parents=True, exist_ok=True)
(raw / 'X2-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/X2-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/X2-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'X2-check-bin/git').chmod(0o755)
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/X2-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/X2-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-dscan/SDscan/Split/Bridge/SliceX2.lean validator-dscan/SDscan/Split/Bridge/SliceX2
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/X2-check-bin:$PATH" npm run check > validator-dscan/raw/X2-npm-check.log 2>&1
PATH="$PWD/validator-dscan/raw/X2-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/X2-check-bin:$PATH" git diff --cached --check
```

[observed] Final clean umbrella command (after formatting the public export):

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/X2-final.log lake build SDscan.Split.Bridge.SliceX2
```

[observed] Result: PASS, 8.7 seconds, peak 3.14 GB; exact `X2Slice` type and
only `propext`, `Classical.choice`, `Quot.sound` in the axiom inventory.

[observed] Isolated-index `npm run check`: PASS in 6.09 seconds; 22/22 caps
regressions, issue formatting passed, 130 LLP documents / 9,108 references /
13,171 files, zero errors and zero unchecked. Log: `raw/X2-npm-check.log`.
Both worktree and isolated staged whitespace checks passed. The isolated
index contains exactly the seven intended new deliverables; the real Git
index's SHA-256 is unchanged.

[observed] Source audit: every new file is below 1,500 lines; no forbidden
proof shortcut, axiom declaration, opaque declaration or unsafe declaration
occurs in the new Lean files. Notes links resolve. `Statements.lean`,
`Slices.lean`, `IdentifierRelation.lean`, `Rows.lean` and `Assembly.lean`
are byte-identical to HEAD, and Git reports no modified existing files.

[observed] Proof and validation complete at 2026-10-31 18:02:01 UTC;
elapsed 10.5 minutes from the initial clock check. No open X2
goal remains. No commit, stash, agent, clone, network access or remote
command was used. The orchestrator owns committing and assembly with the
other frozen slice proofs.
