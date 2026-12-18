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
(cd lean/LaserCheck && lake build && lake build LaserCheck.EditBlock LaserCheck.EditClient)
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

## Countdown schedules

The [countdown trial](../../../../llp/0049.014.002-schedule-proofs.rfc.md#countdown-dependencies)
came after the frozen experiments. From the same directory,
reuse the output of `controls.py` to run the previously refused
graph through the private link and full proof.

```sh
python3 -OBu run.py "$work/moved" --scan "$work/changes/separated/tree.lsrm"
```

For the complete four-instruction experiment, this enumerates
the eight orders preserving both dependencies of the AND and
both choices of input order for each. Each run needs a fresh
output directory. Run these separately from the repository gate.

```sh
python3 - "$work" <<'PY'
from itertools import permutations
from pathlib import Path
import subprocess, sys
work = Path(sys.argv[1])
source = Path("../jade/tree.lsrm").read_text()
ops = ["lsr w3, w3, #0", "mov x5, #3", "and x3, x3, x5", "lsr w4, w4, #0"]
join = "\n    ".join
old = join(ops)
if source.count(old) != 1:
    raise ValueError("expected original scan setup")
for order in permutations(range(4)):
    if any(order.index(i) >= order.index(2) for i in (0, 1)):
        continue
    for flip in (0, 1):
        name = "".join("NMAG"[i] for i in order) + str(flip)
        chosen = ops.copy()
        if flip:
            chosen[2] = "and x3, x5, x3"
        graph = work / (name + ".lsrm")
        graph.write_text(source.replace(old, join(chosen[i] for i in order)))
        subprocess.run([sys.executable, "-OBu", "run.py", work / name,
                        "--scan", graph], check=True)
PY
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

## Compose the clients

[LLP 0049.014.003](../../../../llp/0049.014.003-composed-edits.rfc.md)
adds a further question for portable K clients of a guarded edit.
With the same setup and directory as above, run

```sh
"$LASER" query region ../jade/area.lsrk ../jade/tree.lsrm \
  --value-input --caller extend --clients construct,query > "$work/clients.lean"
python3 -OBu clients.py "$work/composed" --controls
```

The first command writes a question, suitable for appending a proof.
The second obtains its own questions. It checks the existing scan proof
on each of three linked bodies, imports the fresh Lean result and adds
the exact suffix after the guarded question. For each `construct`
replay it checks the source, graph, leaf question and leaf bytes against
the corresponding `extend` replay. Only the leaf is decoded. The
constructor question comes from the compiler's checked IR. It is
not a decoding of the caller's compiled instructions.

The client list is ordered. `Direct.client0` is the constructor,
`Direct.client1` the reader. Each client uses plain u32 arguments
and u32 slices and returns u32 or u64. No client contracts, imported
functions, fallible results or arbitrary call graph. Only the named
guarded caller can be invoked. The current quotation covers a subset
of scalar expressions, checked and wrapping arithmetic, branches,
loops, view aliases, splits and calls. It fails on unknown forms.
The prefix remains byte-for-byte identical without `--clients`.

- [Image](clients/Image.lean) starts from the initial bytes and
  expresses a table invariant and frame independent of the schedule.
- [Construction](clients/Construction.lean) follows the actual
  commands, including the first row, splits, guards and counted loop.
  `oneSite` factors the only supplied service call out of a row step.
- [Consumer](clients/Consumer.lean) proves indexing, refusal and the
  sum over the requested half-open rectangle, modulo 2³². Retaining just
  table words suffices between calls. The caller may replace the source.
- `Table.application` uses those arguments and works with every total
  service satisfying the same guarded problem. The existing proof
  supplies one. [Recorded results](clients/replays.txt) include the
  three links and the axiom reports.
- [Witness](clients/Witness.lean) evaluates an independent argument
  packet without the client theorem. With `--controls` each changed
  program must produce its specified wrong result or failed completion
  and refuse the existing proof at the expected declaration. These
  tests use Lean's model and never execute altered native code.

The driver requires three distinct linked images, identical client
extensions and an explicit axiom report. It does not install a kernel,
delete checks or authorize any release selection.
