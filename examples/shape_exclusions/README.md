# Exact3 shape exclusions in K

This experiment implements [band queries](exclusions.lsrk) for the
Exact3 shapes crate. The [study](../../llp/0038-exact3-line-breaking.research.md#shape-exclusions)
records the results, including the regressions. Shipping Rust remains
the implementation to use.

## Try it

Use Bash on a native host with Clang supporting the elementwise
square root, the Laser Lean tools and the dependencies of Exact3
available offline. Set EXACT3 to a local checkout. From the K root
the following builds the kernel and runs a disposable Exact3 copy.

```bash
set -euo pipefail
cargo build --offline --release -p laser-cli
laser=$PWD/target/release/laser
src=$PWD/examples/shape_exclusions
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive 4069962b88 | tar -xf - -C "$d"
cd "$d"
git apply "$src/overlay.patch"
cp "$src/query.rs" "$src/parity.rs" layout/shapes/src/
mkdir -p "$d/exclusions"
out=$d/exclusions
"$laser" verify "$src/exclusions.lsrk" --lean --json
"$laser" build "$src/exclusions.lsrk" --release --lean --emit-abi "$out" \
    --static-lib "$out/libexclusions.a" --json
{ echo '#![no_std]'; cat "$out/exclusions.rs"; } >"$out/api.rs"
rustc -O --edition 2024 --crate-name laser_exclusions --crate-type rlib \
    "$out/api.rs" -Lnative="$out" -lstatic=exclusions --out-dir "$out"
export RUSTFLAGS="${RUSTFLAGS:-} -Ldependency=$out --extern=laser_exclusions=$out/liblaser_exclusions.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --offline --locked --release -p exact-layout-shapes
cargo test --offline --locked --release -p exact-layout-block \
    --test end_to_end_reuse_and_receipts --test inline_repairs
```

To combine the ports, start with the [line breaking recipe](../line_break/README.md#try-it)
through its balance module. In that shell keep the archive, compiler,
native dependencies and working directory. Reset src to the absolute
path of this example and resume at git apply. The combined run in the
study used the earlier text overlays on the shapes pin. The two text
trees match. This tests composition of the modules. The Shapes solver
uses square corners and the Balance solver has its own policy.

## Calling contract

Use the [Rust adapter](query.rs) with the [overlay](overlay.patch).
It takes signed raw layout units, clamps the margin to zero or above,
and preserves the shape coordinates as finite binary64 values. Polygon
rows come from the original sorted nonhorizontal edges, including the
first of a tied group. Host calculations use the same FP environment
as [square root](../../llp/0038.010-binary64-square-root.rfc.md#square-root).
Only safety of the portable K code was checked by Lean.

A nonempty exclusion word has a left endpoint in the upper half and a
positive right endpoint in the lower half. For mask responses the lower
half counts initialized words. A nonzero upper half gives one plus the
first byte of the first unwritten run. The same input remains immutably
borrowed. Only the output buffer may grow, after the call. Polygon slab
overflow instead returns the required size and retries that entire slab.
The host sorts by packed word and lends one extra slot to gaps. The
minimum signed coordinate is an empty next-edge accumulator because
an answer must be strictly greater than a signed cursor.

[Tests](parity.rs) cover saturated edges, both fill rules, tied crossings,
malformed and partial masks, caller storage, resumptions and generated
comparisons with the Rust fallback. The fallback shares the slab split.
The study also compares with a completely unmodified polygon selector.
