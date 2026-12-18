# Checking a row update through its caller

[LLP 0049.014.001](../../../../llp/0049.014.001-edit-outcomes.rfc.md)
describes the caller proof. [LLP 0049.014.002](../../../../llp/0049.014.002-schedule-proofs.rfc.md)
records the [schedule trials](schedules/replays.txt). This replay uses a new build. The
[original frozen comparison](../README.md) stays separate.

## Reproduce on Apple silicon

Run from the repository root with Rust, Xcode command line tools,
Python 3 and the repository Lean toolchain available through elan.
Use fresh output directories. The compiler and checker paths must
be absolute because the trial runs in a separate directory.

```sh
root=$(pwd)
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/target"
cargo build --offline --release -p laser-cli
(cd lean/LaserCheck && lake build && lake build LaserCheck.EditBlock)
export LASER="$CARGO_TARGET_DIR/release/laser"
export LASER_LEAN_CHECK="$root/lean/LaserCheck/.lake/build/bin/laser-lean-check"
export LASER_CACHE_DIR="$work/cache"
cd examples/crossing/integral/outcomes
python3 -OBu run.py "$work/results" --schedules
python3 -OBu driver_tests.py "$work/results" --schedules
python3 -OBu controls.py "$work/changes"
```

Omit `--schedules` from both commands to check only the two
originals. The full run adds `delta` and `placed` for the window,
`early` and `rebound` for the scan. It also tests mixing the
original link evidence with each alternate. To check just one
candidate, use a fresh directory and an explicit graph.

```sh
python3 -OBu run.py "$work/single" --slide "$PWD/schedules/delta.lsrm"
```

Use `--scan` for an integral row. To replay the independent
trial against the original frozen proof, copy `delta.lsrm`
outside the tree and run the single candidate command in a
separate checkout of `ff5253f4d` with that file. The frozen
driver accepts `--slide` and `--scan`. It predates `--schedules`.

Inspect `results/slide` and `results/extend` under `$work`. Each
has a test link report, a standalone body question, the larger
caller question, a byte image reconstructed from the region
listing, and a combined Lean file and log. The fragments here
rely on definitions in those questions. Replay either combined
file with `lean -j2 -M2048 -DwarningAsError=true` using the
toolchain pinned in `lean/LaserCheck/lean-toolchain`.

To see what an author receives before supplying a proof, run

```sh
"$LASER" query region ../jade/area.lsrk ../jade/tree.lsrm --value-input --caller extend
```

## What to check

1. `run.py` runs the original K caller through a private test link.
   It compares source identities and BLAKE3 digests for the two
   exact questions and the direct body. `matchedImage` checks in
   Lean that the numeric words used by the decoder equal the words
   reconstructed from the listing. The linked digest and direct
   site check come from the existing test driver.
2. [EditBlock.lean](../../../../lean/LaserCheck/LaserCheck/EditBlock.lean)
   steps through blocks in the decoded image, including the branch
   and its exact successor. `Common.lean` checks the supplied order of views. `SlideProof.lean`
   relates four counted iterations to one vector iteration.
   `ScanProof.lean` checks the mathematical shape and exact decode.
   `ScanMath.lean` gives a scalar recurrence and proves the packed
   sums. `ScanArm.lean` covers the prologue, both loops and return.
   `ScanK.lean` checks the quoted command list, proves the source
   loops and derives a formula for each output column.
3. Read the `equivalent` and `verified` results under `Window` and
   `Prefix`. The first is the standalone procedure claim. The second
   checks the outer decision for every admissible parent, including
   status and unchanged storage on early return. Both computations
   have to terminate successfully on a transfer. `Prefix.readResult`
   exposes a single column for reuse by a consumer.
4. `driver_tests.py` feeds stale evidence into the normal acceptance
   path. `controls.py` changes one input at a time and checks the
   expected failure or successful replay. It only queries changed
   graphs. Neither script executes a changed body. A refused old
   proof alone says nothing about whether a different proof exists.

The modeled views are word-aligned, initialized and in range.
Shared inputs can overlap. The edit has exclusive storage. A
successful return compares the full logical heap. The proofs rely
on the checked IR quotation, instruction semantics, link report
and call convention. They cover neither ordinary executable
selection nor the entire table constructor and query. The trial
must continue to report `test_only` with `proved` and `selectable`
false.
