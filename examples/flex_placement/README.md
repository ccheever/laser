# Exact3 Flexbox line packing and placement

See LLP 0040, Flex axes. This overlay implements packing, static alignments,
prefix apportionment, writing and flex reversal, border and padding sums,
physical coordinates and cross-axis stretch eligibility in K.
This trial adds line packing and complete flow coordinates in both
resumable and synchronous placement. Exact3 still owns traversal,
CSS size resolution, keyword translation, scheduling, relative insets,
scrolling, baselines from fragments and publication. Keep shipping Rust.

## Run against a clean source export

Use Bash with EXACT3 pointing to a local Exact3 repository. Set
LASER_LEAN_CHECK to the matching executable. Use a Laser checkout with
the K native ABI.
Ensure a deterministic ar and the pinned Rust toolchain are installed.
This patch replaces the earlier axes overlay. Start from the clean pin.

```bash
set -euo pipefail
cargo build --locked --offline -p laser-cli --release
laser=$PWD/target/release/laser
src=$PWD/examples/flex_placement
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive 4069962b8878224da2907e374f9bf40420952079 | tar -xf - -C "$d"
cd "$d"
sed 's/^ use crate::distribution::factor;/ use crate::distribution::{factor, PhaseShares};/' \
    "$src/overlay.patch" >"$d/placement.patch"
git apply "$d/placement.patch"
out="$d/native"
mkdir -p "$out"
"$laser" verify "$src/flex_axes.lsrk" --lean --json
"$laser" build "$src/flex_axes.lsrk" --lean --release --emit-abi "$out" --static-lib "$out/libflex_axes.a" --json
{ echo '#![no_std]'; cat "$out/flex_axes.rs"; } >"$out/api.rs"
rustc -O --edition 2024 --crate-name laser_flex_axes --crate-type rlib \
    "$out/api.rs" -Lnative="$out" -lstatic=flex_axes --out-dir "$out"
export RUSTFLAGS="-Ldependency=$out --extern=laser_flex_axes=$out/liblaser_flex_axes.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test -p exact-layout-flex --locked --offline --release
cargo test -p exact-layout-flex --locked --offline --release --test fast_path_equal -- --ignored
cargo test -p exact-layout-flex --locked --offline
RUSTFLAGS="$RUSTFLAGS --cfg exact_core_no_std" cargo build -p exact-layout-flex --locked --offline --release
```

## Numeric boundaries

Use legal CSS tags from the exhaustive Rust mappings and indices of the
current line. Positive-space apportionment rounds a logical prefix before
reversal. The signed rule also matches the truncation toward zero of the
reference formula for negative free space. Use the full signed range for
tests. A nonempty allocation cannot describe the extreme artificial u64
counts exercised by the standalone prefix probe.

Padding and border additions saturate separately. Physical coordinates
sum in checked signed 64-bit arithmetic before narrowing. If that overflows,
the frame refuses the job. Placement errors release a child reference
transferred from the frame. Borrowed child answers remain with the caller.

The module requires a nonempty partition and a prefix at or before the
last boundary. Item positions must be strictly inside the line. Invalid
arguments return ContractViolation. The coordinate bias is summed before
the checked final operation to allow cancellation. A true out-of-range
i64 result is an explicit difference from wrapping release arithmetic.
The test-only layout probe forces both coordinate and relative-position
errors in actual owned and borrowed placements after a previous sibling.


## Placement contract

One packing call returns the next line offset, saturated cross size
and cursor. A placement call borrows three immutable records. Only a
successful call returns the next cursor, automatic-margin index and
physical point. A rejected child refuses the frame before transfer
to the placed list. The synchronous path preserves its separate
saturation order and returns None on failure.

The automatic-margin cursor must be at or before the margin count,
and the current item must fit the remaining automatic-margin slots.
A scheduled line and a scheduled item each have an in-range index.
The host supplies the actual CSS values, order and writing mode.
K does not validate the full history of the line.

## Combine with the separate distribution trial

The checked-in placement patch expects the revised distribution overlay
to have been applied first. Use git apply directly in that case. The
single context-line adjustment above is for a clean stock checkout.
Build both generated Rust crates and libraries, append the distribution
flags to RUSTFLAGS and RUSTDOCFLAGS and run the tests. Include the
unchanged dependency check for process-local state as well.

```bash
cargo test --locked --offline --release -p exact-layout-block \
    --test end_to_end_reuse_and_receipts no_process_state_and_interleaved_sessions
```

The test-only fault injector lives in tests/support. The frame pulls in
that module only in unit-test builds with the standard library.
