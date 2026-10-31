# Slice P

[observed] Lane `sc-dscan-P`, Studio B, 2026-10-31. The deliverable is
`SDscan.Split.Bridge.p_slice : PSlice`, in [the umbrella](../SliceP.lean).
It has exactly the frozen type, with no additional hypotheses. There are no
remaining P goals and no dependency on another open slice.

[observed] Work started with `date -u` at 2026-10-31T17:51:28Z.
The first successful umbrella build finished before 17:57:01Z. The proof and
repository validation use only local files; there was no commit, real-index
staging, stash, agent, clone, network access or remote command.

## Governing context

[observed] Read RESPLIT, SLICES in full, Statements, Slices, and
IdentifierRelation in the requested order. Applied `llp-orient` and read
`style`. Foundation is empty and root/current design remains Draft.
The governing constraints are
[LLP 0002.003 §3.1](../../../../../llp/0002.003-validated-native-backend.rfc.md#31-the-theorem-and-its-trusted-base)
and [§3.3](../../../../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary):
retain the exact image and actual execution, every data byte, common
observation and complete ABI. This slice changes no statement, image,
caller contract or existing source file. Hand-off: none.

## Proof and reusable lemmas

[observed] [Scope.lean](Scope.lean) exports `borrowed_scope` and
`classified_scope` for every `GoodSlots slots`. For an external event,
protected-byte bounds contradict the existing private-frame exclusion.
For a borrowed event, `SPromote.BorrowedFacts.slot` supplies its aligned
bounded cell, and `GoodSlots` excludes it from the protected set;
`SPromote.Scope.direct_slot` then separates all eight bytes.

[observed] [Public.lean](Public.lean) exports `region_public`,
`ordinary_public`, `pool_public`, `byte_domain_public`, and
`frame_byte_public`. Ordinary fixed regions are disjoint from the whole
24,420-byte image. Pool provenance is restricted to exactly 309 bytes,
without extending it to Quote's three padding bytes.

[observed] [Static.lean](Static.lean) kernel-checks `frame_forms` over every
instruction in the frozen shaped image. Every memory operand with base x6
uses an offset whose entire access fits in the 25,904-byte frame. Pair and
literal accesses are absent. This check concerns operand shapes only;
it does not infer dynamic provenance from permissions.

[observed] [Shape.lean](Shape.lean) exports `direct_read_public`,
`primitive_footprint`, `path_footprint`, and `shaped_policy`. It imports the
narrow `HelperIdent.ShapeScope` module to reuse `ShapeScope.shaped` and
`SShape.Split.Control.Proof` to obtain actual shape instruction locations.
`ShapeScope.shaped` is stronger than `WriteScope.shaped`: it already retains
both the non-frame read domain and the frame classification for indirect
stores. Consequently no Line proof family or copied shape traversal is
needed.

[observed] Saved-link reads are handled by the explicit x6 branch of
`primitive_footprint` through `direct_read_public`. That argument applies
to every destination register, including x30. It uses the actual x6 frame
pointer, the checked operand bound, frame no-wrap and frame/image region
separation. It does not use the ordinary byte-value relation, which masks
relocated saved-link cells. Shape placement's reserved-instruction theorem
preserves x6 while the actual instruction list is traversed.

[observed] The umbrella exports `p_slice : PSlice`, prints its exact type,
and prints axioms for it and the pre-existing `quote_qload_public`. Both
axiom inventories are exactly `propext`, `Classical.choice`, `Quot.sound`.
All proofs use standard kernel-checked tactics. Every new source file is
under 1,500 lines.

## Lean commands and results

[observed] Commands run inside `validator-dscan/`, with one job/thread and
one Lean process at a time. Successful umbrella command:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/P-umbrella-01.log lake build SDscan.Split.Bridge.SliceP
```

[observed] Result: PASS, 6.8 seconds, peak 3.15 GB. The final declaration
printed is `theorem SDscan.Split.Bridge.p_slice : PSlice`. The imported
monitors and the new proof have only standard axioms. Existing dependency
warnings are replayed; the new successful source has no warning or error.

[observed] Earlier successful shape command:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/P-shape-02.log lake build SDscan.Split.Bridge.SliceP.Shape
```

[observed] Result: PASS, 11.6 seconds, peak 3.11 GB. Development logs
`raw/P-adapters-01.log`, `raw/P-adapters-02.log`, and `raw/P-shape-01.log`
record repaired simplifier/case-handling errors and an incorrect initial
entry projection. `raw/P-wrong-cwd.log` records a mistaken Lake invocation
from the repository root, which exited before launching Lean; its log was
moved into the permitted raw directory and the empty root directory removed.
Every actual Lean compilation ran inside `validator-dscan/` under the guard.

## Isolated-index repository validation

[observed] Use RESPLIT's root-scoped index shim so caps fixture repositories
keep their own indexes. The exact setup below runs at the repository root:

```sh
python3 - <<'PYSETUP'
from pathlib import Path
import subprocess, hashlib
root = Path.cwd()
raw = root / 'validator-dscan/raw'
common = Path(subprocess.check_output(['git', 'rev-parse', '--git-common-dir'], text=True).strip())
common = (root / common).resolve()
index = Path(subprocess.check_output(['git', 'rev-parse', '--git-path', 'index'], text=True).strip())
index = (root / index).resolve()
(raw / 'P-real-index-before.sha256').write_text(hashlib.sha256(index.read_bytes()).hexdigest()+'\n')
(raw / 'P-check-bin').mkdir(parents=True, exist_ok=True)
(raw / 'P-check-objects').mkdir(parents=True, exist_ok=True)
(raw / 'P-check-bin/git').write_text(f'''#!/bin/sh
if [ "$(pwd -P)" = "{root}" ]; then
  GIT_INDEX_FILE="{raw}/P-check-index" \\
  GIT_OBJECT_DIRECTORY="{raw}/P-check-objects" \\
  GIT_ALTERNATE_OBJECT_DIRECTORIES="{common}/objects" \\
  exec /usr/bin/git "$@"
else
  exec /usr/bin/git "$@"
fi
''')
(raw / 'P-check-bin/git').chmod(0o755)
(raw / 'P-git-common-dir').write_text(str(common)+'\n')
print('Isolated index shim created; real index hash recorded.')
PYSETUP
(
  export GIT_INDEX_FILE="$PWD/validator-dscan/raw/P-check-index"
  export GIT_OBJECT_DIRECTORY="$PWD/validator-dscan/raw/P-check-objects"
  export GIT_ALTERNATE_OBJECT_DIRECTORIES="$(cat validator-dscan/raw/P-git-common-dir)/objects"
  git read-tree HEAD
  git add -- validator-dscan/SDscan/Split/Bridge/SliceP validator-dscan/SDscan/Split/Bridge/SliceP.lean
  git diff --cached --check
)
env -u GIT_INDEX_FILE -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES PATH="$PWD/validator-dscan/raw/P-check-bin:$PATH" npm run check > validator-dscan/raw/P-npm-check.log 2>&1
PATH="$PWD/validator-dscan/raw/P-check-bin:$PATH" git diff --check
PATH="$PWD/validator-dscan/raw/P-check-bin:$PATH" git diff --cached --check
```

[observed] Result: PASS. `npm run check` completed in 6.56 seconds:
22/22 caps regressions, issue formatting passed, 130 LLP documents,
9,107 references, zero errors and zero unchecked references. Both worktree
and isolated staged whitespace checks pass. Local checks confirm all six
new files are within their line caps, local documentation links resolve,
there are no prohibited proof shortcuts or axiom declarations in the new
Lean source, and every tracked file remains byte-identical to HEAD.
The real Git index SHA-256 is unchanged. The isolated index contains only
the six intended additions. A final rerun after recording these results uses
the same commands, refreshing the isolated additions first.

[observed] Time spent through report finalization at
2026-10-31T17:58:20Z: 6 minutes 52 seconds.
No P goal remains open. Integration can import `SDscan.Split.Bridge.SliceP`
and supply `SDscan.Split.Bridge.p_slice` to the frozen assembly.
