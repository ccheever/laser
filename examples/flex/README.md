# Exact3 flex distribution experiment

The CSS §9.7 general solver borrows an exclusive slice of generated
`FlexTarget` records for one budgeted call. The stack shortcut and
synchronous inline solver use scalar operations from the same K module.
Exact3 retains frame ownership, storage, scheduling and publication.
See LLP 0040, Flex distribution. Production keeps Rust.

## Run against a clean source export

Use Bash with EXACT3 pointing to a local Exact3 repository. Set
LASER_LEAN_CHECK to the matching executable. Use a Laser checkout with
numeric conversions, f64_round and mutable slices of plain records.
Ensure a deterministic ar and the pinned Rust toolchain are installed.
The patch is a complete alternative to the earlier scalar overlay.

```bash
set -euo pipefail
cargo build --locked --offline -p laser-cli --release
laser=$PWD/target/release/laser
src=$PWD/examples/flex
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive 4069962b8878224da2907e374f9bf40420952079 | tar -xf - -C "$d"
cd "$d"
git apply "$src/overlay.patch"
out="$d/native"
mkdir -p "$out"
"$laser" verify "$src/flex.lsrk" --lean --json
"$laser" build "$src/flex.lsrk" --lean --release --emit-abi "$out" --static-lib "$out/libflex.a" --json
{ echo '#![no_std]'; cat "$out/flex.rs"; } >"$out/api.rs"
rustc -O --edition 2024 --crate-name laser_flex --crate-type rlib \
    "$out/api.rs" -Lnative="$out" -lstatic=flex --out-dir "$out"
export RUSTFLAGS="-Ldependency=$out --extern=laser_flex=$out/liblaser_flex.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test -p exact-layout-flex --locked --offline --release
cargo test -p exact-layout-flex --locked --offline --release --test fast_path_equal -- --ignored
cargo test -p exact-layout-flex --locked --offline
RUSTFLAGS="$RUSTFLAGS --cfg exact_core_no_std" cargo build -p exact-layout-flex --locked --offline --release
```

## Calling contract

Use fresh rows and a cursor from `flex_start`. Preserve the same line
and row order between calls. The frame can finish resolving minima before
the first credit. Keep these records private to the frame. No pointer
survives a return. The host enforces the u32 slice-length limit.

Use the normal IEEE environment with round-to-nearest-even and
gradual underflow. The native API inherits the caller's floating-point
environment. It cannot preserve subnormals if flush-to-zero is enabled.

Pass only the credits available under both limits. On ordinary returns
read progress, including on a refused line. Each attempt is charged
before its row or boundary.

| Status | Effect |
|---|---|
| 0 | Invalid cursor or transition, refuse the job |
| 1 | Incomplete, resume with the same storage |
| 2 | Complete, subsequent calls spend zero |
| 3 | Signed overflow, refuse with InvalidLength(Saturated) |

An unexpected native trap also refuses the job. In that case progress,
cursor and rows have no usable guarantees. The host reads none of them.
Only the ordinary scheduler rule for a frame that spent nothing remains
available. No exact charge can be promised for an unexpected native trap.

Never replay or publish partial rows from a rejected call. Prior edits
may survive in unpublished storage. Exact3 retires that work. The
synchronous shortcut returns None and retains the original hypothetical
size for reuse. The stack charges each step before calling K.

The raw ABI validates local invariants but cannot authenticate cursor
history. The tests cover overflow, terminal calls, late rejection,
cancellation, direction changes and checked bounds. The shipping
optimized solver may wrap on unrepresentable synthetic inputs. The
experimental port refuses unrepresentable size arithmetic. Its
comparison of absolute magnitudes intentionally follows the optimized
Rust MIN behavior. The optional float audit covers the Rust adapter only.
