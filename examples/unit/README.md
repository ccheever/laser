# Exact3 geometry and free space in K

The [study](../../llp/0040-exact3-port.research.md#layout-units)
describes this experimental overlay. [unit.lsrk](unit.lsrk) implements
the arithmetic of both source files in Exact3's layout/unit package.
[overlay.patch](overlay.patch) keeps Rust callers and the independent
Rust tests usable. It passes the rule and plain values across the
generated ABI. Rust retains the public const methods `add` and `sub`,
including direct runtime calls to those methods. The `+` and `-` operators
use K. A downstream fixture evaluates the methods in const expressions
and compares them with the runtime operators.

The flex routine here is the integer reference in layout/unit. The
resumable browser solver in layout/flex has its own rounding rules.
The input rows for this routine use a generated type, copied from the
public Rust values. The factors slice is borrowed directly. The host
owns initialization, allocation, lifetime, and the final vector. Calls
use disjoint buffers with lengths up to u32::MAX. The adapter checks lengths before
allocating or packing. A longer slice trips a host assertion because
the public Rust result has no capacity-error variant.
The host translates numeric diagnostics and retains the assertion on
nonpositive display scales.

## Try it

From the K repository on a native host, set EXACT3 to a local checkout.
Use Bash with Clang, an archive tool supporting rcsD, the K Lean checker,
and both repositories' dependencies available offline.

```bash
set -euo pipefail
cargo build --offline --release -p laser-cli
laser=$PWD/target/release/laser
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
src=$PWD/examples/unit
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive d446a92f8d1c2ada8818030356a47d1a8decef19 | tar -xf - -C "$d"
cd "$d"
out=$d/unit-native
mkdir "$out"
rustc -O --edition 2024 --crate-name reference --crate-type rlib \
    layout/unit/src/lib.rs --out-dir "$out"
git apply "$src/overlay.patch"
cat "$src"/{unit.lsrk,checks.lsrk.in} >"$out/checks.lsrk"
"$laser" test "$out/checks.lsrk" --json
"$laser" verify "$src/unit.lsrk" --lean --json
"$laser" build "$src/unit.lsrk" --release --lean \
    --emit-abi "$out" --static-lib "$out/libunit.a" --json
{ echo '#![no_std]'; cat "$out/unit.rs"; } >"$out/api.rs"
rustc -O --edition 2024 --crate-name laser_unit --crate-type rlib \
    "$out/api.rs" -Lnative="$out" -lstatic=unit --out-dir "$out"
flags=("-Ldependency=$out" "--extern=laser_unit=$out/liblaser_unit.rlib")
rustc -O --edition 2024 --crate-name candidate --crate-type rlib \
    layout/unit/src/lib.rs "${flags[@]}" --out-dir "$out"
rustc -O --edition 2024 --test "$src/parity.rs" \
    --extern reference="$out/libreference.rlib" --extern candidate="$out/libcandidate.rlib" \
    "${flags[@]}" -o "$out/parity"
"$out/parity"
export RUSTFLAGS="${flags[*]}" RUSTDOCFLAGS="${flags[*]}"
cargo test --offline --locked --release -p exact-layout-unit
```

The original Rust arithmetic, float audit tests and their seeded Rust
example are still present in the test tree. [checks.lsrk.in](checks.lsrk.in)
exercises eight groups of native and Pilot assertions. [parity.rs](parity.rs)
compares both revisions, including extreme inputs, dirty scratch reuse,
failure paths and all public rounding modes. The optional workspace-wide
float audit has unrelated failures on the pinned Rust revision. Its typed
Rust tree covers the Rust boundary only.
