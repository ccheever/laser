# Exact3 CSS color in K

[LLP 0040](../../llp/0040-exact3-port.research.md#color-values) records the
scope, limits and paired measurements. This is an experimental replacement
for color calculations and syntax inside a disposable copy of Exact3. The
public crate, pinned math and decimal conversion still use Rust.

## Reproduce

From the Laser K root, use Bash with a release Laser compiler containing
the binary64 conversions, Lean checker on PATH, Clang, an ar supporting
deterministic archives and the Exact3 offline dependencies. Set EXACT3
to a local checkout. This example reads a commit from that checkout.

```bash
set -euo pipefail
src="$PWD/examples/color"
laser="$PWD/target/release/laser"
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive 4069962b8878224da2907e374f9bf40420952079 | tar -xf - -C "$d"
cd "$d"
mkdir -p color/examples native
cp "$src/names.txt" color/examples/
cp "$src/parity.rs.in" color/examples/parity.rs
cargo run --release --offline --locked -p exact-color --example parity </dev/null >prior
git apply "$src/overlay.patch"
"$laser" verify "$src/color.lsrk" --lean --json
"$laser" build "$src/color.lsrk" --lean --release --emit-abi "$d/native" \
    --static-lib "$d/native/libcolor.a" --json
{ echo '#![no_std]'; cat native/color.rs; } >native/api.rs
rustc -O --edition 2024 --crate-name laser_color --crate-type rlib \
    native/api.rs -Lnative="$d/native" -lstatic=color --out-dir "$d/native"
export RUSTFLAGS="-Ldependency=$d/native --extern=laser_color=$d/native/liblaser_color.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --release --offline --locked -p exact-color
cargo run --release --offline --locked -p exact-color --example parity </dev/null >revised
cmp prior revised
```

The witness emits 119,017 comparison lines. Each additional standard input
line exercises parsing, diagnostics and a profiled parse. The numeric
comparison collapses NaN payloads and signs, preserving both signs of zero.
Fixture generation includes all 148 names, edge cases around transfer
thresholds and half turns, and a deterministic mixed workload.

## Interface

The adapter keeps the public enums. Their declaration order supplies K's
space and hue method tags. ColorFields describes byte offsets into the
original input. The caller lends slices for each call and passes numbers
from exact_num back to K. Scratch for CSS and repair output belongs to
the caller. A failed write discards the entire private buffer. The ABI
accepts slice lengths up to u32::MAX, so inputs above that limit are an
open compatibility issue.

ColorStep with zero op finishes a transfer. A nonzero op requests an
operation on selected lanes using libm 0.2.16. Each reply is a Triple.
The adapter allows at most two replies for a conversion. Never substitute
the system math library or contract multiply-adds. Those changes could
alter folding and application output. The Lean safety checks cover the
K module under its entry assumptions, leaving decimal and math libraries,
result reconstruction, native execution and semantic equivalence outside
their scope.

## Shipping behavior under test

The witness includes all 256 pairs of parsed missing masks in each mixing
space and hue method, half-turn and chroma neighbors and alpha endpoints.
The randomized cases also include nonzero payloads in missing components.
Those are robustness probes outside the documented Wide invariant.

Two results from the pinned Rust crate need separate contract decisions.
The midpoint between two `hsl(none 100% 50%)` endpoints is cyan with the
longer arc. At weight one, interpolating from opaque linear sRGB black to
red of alpha 2⁻⁵⁵ yields alpha zero with red 2⁻⁵⁵. The overlay preserves
both results so that a language change cannot silently alter CSS behavior.
