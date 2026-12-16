# Resumable Exact3 grid placement

This [study](../../llp/0040-exact3-port.research.md#grid-placement)
applies [grid.lsrk](grid.lsrk) to the placement, automatic repeat
and named-line parts of layout/grid at d446a92f8d. The
[overlay](overlay.patch) leaves shipping Exact3 untouched.

## Ownership and progress

K computes line ranges and groups, cursor motion, limits, occupancy
masks, work per credit, repeat requests and named-line decisions.
The Rust frame dispatches one phase at a time. It owns styles, child
access, vectors, sparse maps, retirement, resolution of CSS lengths,
string storage and public errors. The layout job still owns publication
and cancellation. Sizing and final positioning remain separate work.

A probe borrows the narrow row bits for the duration of one synchronous
call. When K needs an overflow word, the host supplies that word by value.
The unpaid cell stays current. A mark emits a mask for one word, sometimes
several masks per charge. A probe or mark consumes at most 64 cells per
charge. K retains no borrowed pointer. Long templates and identifiers
stream in bounded windows. The host constructs the states and tags in
the generated bindings. Those functions depend on initialized cursors,
ordered lines and valid item extents and are internal to this adapter.

## Reproduce

Run in Bash from the K repository with EXACT3 pointing to a checkout
containing the pin. Set up Clang, a deterministic archive tool, the
Lean checker and both repositories' offline dependencies.

```bash
set -euo pipefail
cargo build --offline --release -p laser-cli
laser=$PWD/target/release/laser
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
src=$PWD/examples/grid
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive d446a92f8d1c2ada8818030356a47d1a8decef19 | tar -xf - -C "$d"
cd "$d"
out=$d/grid-native
mkdir "$out"
for part in placement repeat named_lines; do
    cp "layout/grid/src/$part.rs" "layout/grid/src/reference_$part.rs"
done
git apply "$src/overlay.patch"
cat "$src"/{grid.lsrk,checks.lsrk.in} >"$out/checks.lsrk"
"$laser" test "$out/checks.lsrk" --json
"$laser" build "$src/grid.lsrk" --release --lean \
    --emit-abi "$out" --static-lib "$out/libgrid.a" --json
{ echo '#![no_std]'; cat "$out/grid.rs"; } >"$out/api.rs"
rustc -O --edition 2024 --crate-name laser_grid --crate-type rlib \
    "$out/api.rs" -Lnative="$out" -lstatic=grid --out-dir "$out"
export RUSTFLAGS="-Ldependency=$out --extern=laser_grid=$out/liblaser_grid.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --offline --locked --release -p exact-layout-grid -- --include-ignored
cp "$src/parity.rs" layout/grid/src/laser_grid_parity.rs
printf '\n#[cfg(test)]\nmod laser_grid_parity;\n' >>layout/grid/src/lib.rs
cargo test --offline --locked --release -p exact-layout-grid --lib laser_grid_parity
```

[Direct tests](checks.lsrk.in) exercise Pilot, optimized native and
sanitizers. [Differential tests](parity.rs) compare the two implementations
at each placement and repeat credit, including refusals, plus final
ranges, absolute edges, named spans, long tokens and signed limits.
Run the build with `--force-all-checks` in a fresh directory to repeat
the comparison with runtime checks enabled.
