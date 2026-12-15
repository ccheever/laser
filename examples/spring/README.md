# Spring sampling and pointer velocity

[LLP 0040](../../llp/0040-exact3-port.research.md#spring-sampling)
records the evidence for this experimental Exact3 overlay. It can run
alone or alongside the color and motion overlays. It leaves production
sources alone.

## Reproduce

Use Bash at the Laser K root with an optimized Laser compiler, a Lean
checker, Clang, a deterministic ar and cached Exact3 dependencies.
Set EXACT3 to a local checkout containing the pinned commit.

```bash
set -euo pipefail
src="$PWD/examples/spring"
laser="$PWD/target/release/laser"
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive 4069962b8878224da2907e374f9bf40420952079 | tar -xf - -C "$d"
cd "$d"
mkdir -p motion/examples native
cp "$src/parity.rs.in" motion/examples/spring_parity.rs
spring_trace() (
    cp motion/src/transition.rs transition.before
    trap 'mv transition.before motion/src/transition.rs' EXIT
    cat "$src/trace.rs.in" >> motion/src/transition.rs
    cargo test --release --offline --locked -p exact-motion --lib spring_transition_trace -- --nocapture | grep '^track '
)
spring_trace >before.trace
cargo run --release --offline --locked -p exact-motion --example spring_parity >prior
git apply "$src/overlay.patch"
"$laser" verify "$src/spring.lsrk" --lean --json
"$laser" build "$src/spring.lsrk" --lean --release --emit-abi "$d/native" \
    --static-lib "$d/native/libspring.a" --json
{ echo '#![no_std]'; cat native/spring.rs; } >native/api.rs
rustc -O --edition 2024 --crate-name laser_spring --crate-type rlib \
    native/api.rs -Lnative="$d/native" -lstatic=spring --out-dir "$d/native"
export RUSTFLAGS="-Ldependency=$d/native --extern=laser_spring=$d/native/liblaser_spring.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --release --offline --locked -p exact-motion
cargo run --release --offline --locked -p exact-motion --example spring_parity >revised
cmp prior revised
spring_trace >after.trace
cmp before.trace after.trace
if rustc --edition 2024 --crate-name rejected --crate-type lib --emit metadata \
    --extern "laser_spring=$d/native/liblaser_spring.rlib" "$src/rejected.rs.in" 2>rejected.log
then
    exit 1
fi
for code in E0515 E0502 E0506
do
    grep "$code" rejected.log
done
```

The 113,112-line witness compares binary64 values bitwise after
canonicalizing NaNs. It includes all three regimes, coefficient errors,
oversized releases, signed zeros, malformed samples, pointer jitter,
rest times, keyframes and live engine interruption. A further 183,260
lines compare private velocities, retry subsets, first rest and lowered
frames. The compile-fail test rejects an escaping stack slice, a retained
mutable alias and concurrent mutation during a shared borrow.

## Boundary

K returns SpringCurve coefficients. Rust computes the pinned
libm 0.2.16 basis at the requested time. K then evaluates a single
coordinate or the four active coordinates together. A retry mask on
overflow requests the stable overdamped basis. Only failed components
are replaced. The first instant each component meets the rest test
is remembered even if that component would subsequently move. The
last component to meet the test determines settlement.

Rust owns public types, clocks, first-rest masks, Vec storage,
CSS lowering, keyframe allocation, validation errors and the calls
to libm. The pointer tracker lends at most 48 stack doubles until the
call returns. K never stores a pointer. None of the portable safety
checks prove floating-point equivalence or the behavior of the host.

The C driver uses `-ffp-contract=off -fno-fast-math`. Keep both flags
when rebuilding from emitted C. This experiment targets Apple arm64.
The Rust tests check record sizes, alignments and offsets on this target.

## Internal interface

Use the Rust adapter to pair each curve with its exact time basis.
The raw interface cannot detect a stale basis or an unrequested,
well-formed overdamped retry. Unknown regime and retry tags on active
coordinates produce NaNs. Only enabled, successfully evaluated lanes
count toward the rest mask. Rust merges only lanes that requested retry.

An insert with zero capacity or a count above capacity is ignored.
Velocity input is zero to sixteen complete triples of time, x and y.
Incomplete and oversized packets return a zero slope, as do fewer than
two events. Two distinct times can round to the window boundary with
zero weights and produce NaNs. The overlay preserves that Rust behavior.
