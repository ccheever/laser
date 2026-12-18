# Four-level texture pyramid

Read the [decision](../../../llp/0049.015-frozen-pyramid.research.md)
and [shared brief](brief.md). Two independent authors received the
same public task. Fern supplied [K](fern/pyramid.lsrk) and private
machine alternatives. A separate author supplied [Rust](rust/pyramid.rs).
They could tune against their own tests. The [K](fern/notes.md) and
[Rust](rust/NOTES.md) notes describe their own working directories and
exploratory tests. Use the instructions below for the retained sources.
The rejected mixed tail is included as a historical probe only.

## Recompute

From this directory, run the following with Python 3 and assertions enabled.

```sh
python3 -B measure.py
python3 -B -c 'import measure as m; m.report(m.HERE/"apple/samples.csv")'
python3 -B diagnose.py
python3 -B sensitivity.py
```

[Primary](samples.csv), [Apple](apple/samples.csv) and
[diagnostic](diagnostic/samples.csv) runs have separate samples,
positions, linked symbol extents and ratio reports. Times are ns
per public construction, plus 64 reads if indicated. In each process
pair the two calls to each arm by taking the arithmetic mean.
Use paired ratios within that process and size. The estimator is the
median of four position medians per order. Resample positions, then
processes within each sampled position 4,000 times. The ns fields are
pooled medians. Dividing them need not reproduce the paired ratio.
Ratios above one favor the denominator. Keep only within-run comparisons.

## Replicate

The original used macOS 27.2.1, M5 Ultra, Rust 1.97.0, Homebrew
LLVM 22.1.8 including llvm-nm and llvm-objdump, Xcode and the pinned
Lean. Set `YUV` to an absolute path to a clean local libyuv checkout
at `bf53e344621b84b0f1fa9245a59e1ab4b641bf3a`. The harness checks
both translation unit hashes and trusts the headers. Start at the
repository root. The original binaries are identified in the LLP.
Rebuilding after the commit changes the embedded revision, so use
`--replication` in a fresh directory. Omit it for identical tools.

```sh
set -eu
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
work="$(mktemp -d)"
mkdir "$work/frozen"
git archive 07338ae5664a32fabde194977ca64176ea8e9992 | tar -x -C "$work/frozen"
export CARGO_TARGET_DIR="$work/objects"
(cd "$work/frozen" && cargo build --release --offline -p laser-cli)
(cd "$work/frozen/lean/LaserCheck" && lake build)
export LASER="$work/objects/release/laser"
export LASER_LEAN_CHECK="$work/frozen/lean/LaserCheck/.lake/build/bin/laser-lean-check"
export LASER_CACHE_DIR="$work/cache"
cd examples/crossing/pyramid
python3 -Bu measure.py "$work/primary" --libyuv "$YUV" --replication
python3 -B linked.py "$work/primary"
primary="$work/primary"
clang -O3 -mcpu=native -std=c11 -Wall -Wextra -Werror -I"$primary" null.c \
  "$primary/fern/native/lib.a" "$primary/rust.o" "$primary/scale_neon64.o" \
  "$primary/scale_common.o" -Wl,-dead_strip -o "$work/null"
"$work/null"
"$LASER" verify fern/pyramid.lsrk --explain
python3 -Bu diagnose.py "$work/primary"
python3 -B linked.py "$work/primary/diagnostic"
PATH="/usr/bin:$PATH" LASER_CACHE_DIR="$work/apple-cache" \
  python3 -Bu measure.py "$work/apple" --libyuv "$YUV" --replication
python3 -B linked.py "$work/apple"
```

The Apple run used Apple Clang 21.0.0. The primary
[build identities](contest.txt) and [Apple identities](apple.txt)
include K archives and comparator objects. `linked.py` checks
addresses and contiguous words against the Darwin executable.
Extents include any alignment words up to the next label.
They identify the observed builds and do not prove source correspondence.

## Separate diagnostic

Only [diagnose.py](diagnose.py) assembles Fern's private leaf
words into an experimental harness. It requires the exact reviewed
questions and the frozen tools' ordinary `test-region --exact-body`
admission. It checks all linked body words before execution. Both
leaves are self-contained. The platform passes top, bottom, destination,
output count and group count in x0, x1, x2, w3 and w4. They use only
caller-saved registers, return 1 and have no stack or external calls.
The caller validates all lengths, passes two adjacent complete rows
and an exclusive output, and advances once per row.

`four` and `eight` use these bodies. `paired` calls a Rust row using
the independent author's SIMD operations through the same five
arguments and [C traversal](traverse.c). `sliced` uses checked Rust
slices with fixed-size SIMD inputs, scalar remainders and the checked
reader. Its FFI, SIMD loads and initialization boundary still use
unsafe Rust. `tuned` is the original Rust source in the extended
crate. All except `sliced` share its reader. The recorded diagnostic
uses the original four-implementation log label. The replay script now prints five. The count of
35,190,000 reads and the generated loop cover all five arms.
No C traversal is a K submission or a production selector.

## Register byte tables

The [post-trial comparison](tables/README.md) uses a later compiler,
a new helper and separately pinned proof questions. It preserves the
historical trial above. Neither private comparison selects a K row
for ordinary callers.
