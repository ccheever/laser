# Four-channel summed-area tables

Read the [brief](brief.md), [frozen trial](../../../llp/0049.014-integral-images.research.md)
and [follow-up](../../../llp/0049.014.000-modular-lanes.rfc.md).
Opal and Jade submitted K. A third author submitted natural and
tuned Rust. The original notes reference disposable working
directories. Use the commands below for the retained sources.
`jade/add.lsrm` and `opal/machine.lsrk` are historical probes,
including rejected code. Only `area.lsrk` under each author
and `rust/area.rs` enter the primary timed libraries. The machine
regions never enter these timings.

## Read the results

From this directory, with Python 3 and assertions enabled, run

```sh
python3 -B results.py
python3 -B components.py
```

[Samples](samples.csv) are ns per call or integrated iteration.
Height zero denotes standalone rows. For each position in each
[link order](positions.csv), replace each forward/reverse pair by
its mean within the process. Estimate ratios from these paired
means. The ns columns in [ratios.txt](ratios.txt) are pooled
medians and so their quotient need not equal a paired ratio.
Use the unrounded interval decision. Duplicate `repeat` calls
Opal. `raw_repeat` repeats the direct libyuv row. In
[components](parts.csv) phase 1 measures rows and builds, phase
2 batches 64 queries. The grouped Rust variant replaces only
the natural Rust scan in a temporary source copy.

## Reproduce on Darwin Arm64

The run used macOS 27.2.1, M5 Ultra, Homebrew LLVM 22.1.8
(including llvm-nm and llvm-objdump), Rust 1.97.0, Xcode tools
and the repository's pinned Lean. Run the following from the
repository root. Set `YUV` to a clean local libyuv checkout
at `bf53e344621b84b0f1fa9245a59e1ab4b641bf3a`. The build
checks the row source digest. Allow virtual address space for
two lazy 16 GiB mappings in the length rejection test and about
610 MB of storage for the largest positive controls.

```sh
set -eu
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
root="$PWD"
work="$(mktemp -d)"
mkdir "$work/frozen"
git archive 4460357a995b4f9e01bf4b249725e3edf41d91ab | tar -x -C "$work/frozen"
export CARGO_TARGET_DIR="$work/objects"
(cd "$work/frozen" && cargo build --release --offline -p laser-cli)
(cd "$work/frozen/lean/LaserCheck" && lake build)
export LASER="$work/objects/release/laser"
export LASER_LEAN_CHECK="$work/frozen/lean/LaserCheck/.lake/build/bin/laser-lean-check"
export LASER_CACHE_DIR="$work/cache"
cd "$root/examples/crossing/integral"
python3 -Bu build.py "$work/trial" "$YUV"
python3 -Bu measure.py "$work/trial"
python3 -B results.py "$work/trial/samples.csv"
python3 -Bu components.py "$work/trial"
```

Default mode requires both original tool hashes. If local
builds differ, run `build.py` with a new directory and a final
`--replication` argument, then measure that directory. Such
a run is marked separately. All builds retain tool hashes in
`tools.json`. `check.c` covers overflow in both full groups and
tails. The large inputs do not enter private replay.

## Replay the later experiment

In the same shell use the compiler that includes modular lanes.
Keep a separate output directory for these records.

```sh
cd "$root"
export CARGO_TARGET_DIR="$work/new"
cargo build --offline --release -p laser-cli
(cd lean/LaserCheck && lake build && lake build LaserCheck.RegionBlocks)
export LASER="$work/new/release/laser"
export LASER_LEAN_CHECK="$root/lean/LaserCheck/.lake/build/bin/laser-lean-check"
export LASER_CACHE_DIR="$work/new-cache"
cd examples/crossing/integral
python3 -Bu replay.py "$work/post"
```

`replay.py` runs a separate sliding-window update, then the
submitted `scan.lsrm` and my `short.lsrm` and `tree.lsrm` follow-ups
through the real K entry points in private test links. It runs
[prove.py](prove.py), which compiles the independent decoder
from source, inserts all 40 words from the region query into
[Table.lean](Table.lean) at the image marker and checks that
their byte digest matches both direct links. The negative case
changes one add to subtract for proof checking only. Examine
`post/jade/Table.log` and `post/jade/Changed.log`. These lemmas
cover the arithmetic on complete groups with abstract loads
and stores. They do not authorize selecting a region.

For full caller, source and direct-body proofs of the sliding
window and the 40-word single-row scan, see the separate
[edit outcome replay](outcomes/README.md).
