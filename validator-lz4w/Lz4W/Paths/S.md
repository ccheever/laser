[observed] Lane `sc-lz4w-S`, 2026-10-31. Slice S is closed by
`Lz4W.Paths.S.shortRunShortcut : Lz4W.Split.ShortRunShortcut` in
`SShortcut.lean`. There are no additional hypotheses and no open S goals.
`S.lean` is the umbrella; `Lz4W.lean` imports it.

[observed] The proof covers the 16-byte literal transfer and its exact logical
prefix, little-endian offset loading, zero/prehistory offset refusal, the long
match departure at word 123, the small-offset departure at word 152, and the
completed shortcut at word 19. The 8+8+2 transfers use the memory left by each
preceding store. `match18_prefix` proves all 18 physical bytes, including
offsets 8–17; `match18_take` discards the speculative suffix. Every departure
supplies actual execution, access safety, frames, the frozen shared invariant,
abstract steps, and the shared credit inequalities. No E/X proof is imported
or assumed, and no other lane's frozen statement is proved here.

[observed] Reusable helpers are under `Lz4W.Paths.S`, in new `Paths/` files so
the orchestrator can hoist them later:

- [observed] `SMemory.lean`: `match_transfer` connects sequential transfers to the
  periodic specification. `Prefix`, `bytes_get`, `prefix_of_bytes`, `bytes_of_prefix`,
  `write_prefix` and `transfer_prefix` now live in `Machine/Prefix.lean`
  (hoisted 2026-11-01).
- [observed] `SData.lean`: `snapshot_byte`, `snapshot_half`, `literal_store`,
  `match_initial`, `match18_prefix`, and `match18_take` connect snapshots,
  literal writes, and the shortcut's speculative match to logical bytes.
- [observed] `SAbstract.lean`: `steps_trans` and phase-specific step lemmas
  preserve the remaining answer. `Machine/AbstractRank.lean` now supplies the
  shared rank, `walk_stable`, and `resume_phase_step` (hoisted 2026-11-01).
- [observed] `SWords.lean`: `words_segment` converts a locally checked instruction list
  into a frozen `Segment`; pointer and width-specific flag facts are also
  available there. `SCommon.lean` supplies `restore`, `shortcut_credit`, and
  `invalid_match`.

[observed] The umbrella prints the axioms of all 90 S theorem declarations.
Only `propext`, `Quot.sound`, and `Classical.choice` occur. There are no
admitted proofs or forbidden proof shortcuts. The longest source file is
256 lines. Frozen `Statement.lean`, `Split/Statements.lean`,
`Split/Assembly.lean`, and `Abstract.lean` retain all four hashes in `SPLIT.md`.

[observed] Final Lean checks, run serially inside `validator-lz4w/`:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/S-umbrella.log lake build Lz4W.Paths.S
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/S-root.log lake build Lz4W
python3 check_image.py
```

[observed] Both builds pass: the final incremental umbrella build takes 0.6 s
and peaks at 0.68 GB; the root build takes 0.5 s and peaks at 0.66 GB.
`raw/S-audit.log` confirms 90 inventories and the exact frozen abbreviation.
The image check passes at 250 words / 1,000 bytes and SHA-256
`0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44`.

[observed] Repository validation uses the root-scoped isolated-index method
from `SPLIT.md`, with lane-prefixed ignored paths. The adapter is
`validator-lz4w/raw/S-check-bin/git`; it sets the following variables only
when the physical current directory is the repository root and otherwise
executes `/usr/bin/git` without changing its environment:

```sh
GIT_INDEX_FILE="$PWD/validator-lz4w/raw/S-check-index"
GIT_OBJECT_DIRECTORY="$PWD/validator-lz4w/raw/S-check-objects"
GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
```

[observed] Exact repository-root check commands after creating that adapter:

```sh
(
  export GIT_INDEX_FILE="$PWD/validator-lz4w/raw/S-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-lz4w/raw/S-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES=/Users/ccheever/projects/laser/.git/objects
  git read-tree HEAD
  git add -- validator-lz4w/Lz4W/Paths/ validator-lz4w/Lz4W.lean
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-lz4w/raw/S-check-bin:$PATH" npm run check > validator-lz4w/raw/S-check.log 2>&1
PATH="$PWD/validator-lz4w/raw/S-check-bin:$PATH" git diff --check
PATH="$PWD/validator-lz4w/raw/S-check-bin:$PATH" git diff --cached --check
```

[observed] The isolated-index `npm run check` passes all budgets, 22/22 caps
regressions, issue formatting, and LLP metadata/reference validation, with
zero errors and zero unchecked references. Both whitespace checks pass.
New proof sources and this note are included in the isolated index. The real
index remains unchanged.

[observed] Work began at 2026-10-31T10:14:58Z. Proof development and final
Lean/image validation took approximately 30 minutes through 10:44:26Z.
Total elapsed lane work, including repository validation, was approximately
31 minutes through 10:45:58Z. A development `SExec` invocation briefly
overlapped an unfinished `SData` invocation. Subsequent scheduling and the final Lean builds were serial.
No commit, real-index staging, agent, clone, network, remote command, or stash
was used.
