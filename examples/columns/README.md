# Exact3 column balancing and geometry

The [study](../../llp/0040-exact3-port.research.md#column-layout)
applies [columns.lsrk](columns.lsrk) to the column solver pinned at
d446a92f8d. The [overlay](overlay.patch) runs in an exported tree.
Shipping Exact3 keeps its existing Rust implementation.

## Ownership and progress

K chooses track count and geometry, intrinsic content sizes, row height,
alignment and every trial of the balancing search. Each run or probe
credit triggers one Rust cut. The host releases it before passing the
result to K. A separate seed credit chooses the first height using
a borrowed slice of run lengths. When there are at least as many runs
as columns, their maximum suffices. No pointer survives a call.

Rust owns the solver frame, continuations, vectors and fragment arena.
It computes exact CSS gap sums, finds unbreakable boxes, fragments
content, manages positioned children and records and publishes results.
The generated ABI is internal. Rust initializes the state and supplies
reachable continuations and matching run lengths. Unexpected native
errors become UnsupportedSpace. The pass limit retains its specific
fragmentation refusal.

## Reproduce

Use Bash from the K checkout with EXACT3 pointing at a checkout containing
the pin. Set up Clang, the archive tool, the Lean checker and the offline
dependencies of both repositories.

```bash
set -euo pipefail
cargo build --offline --release -p laser-cli
laser=$PWD/target/release/laser
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
src=$PWD/examples/columns
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive d446a92f8d1c2ada8818030356a47d1a8decef19 | tar -xf - -C "$d"
cd "$d"
out=$d/columns-native
mkdir "$out"
git apply "$src/overlay.patch"
cat "$src"/{columns.lsrk,checks.lsrk.in} >"$out/checks.lsrk"
"$laser" test "$out/checks.lsrk" --json
"$laser" build "$src/columns.lsrk" --release --lean \
    --emit-abi "$out" --static-lib "$out/libcolumns.a" --json
{ echo '#![no_std]'; cat "$out/columns.rs"; } >"$out/api.rs"
rustc -O --edition 2024 --crate-name laser_columns --crate-type rlib \
    "$out/api.rs" -Lnative="$out" -lstatic=columns --out-dir "$out"
export RUSTFLAGS="-Ldependency=$out --extern=laser_columns=$out/liblaser_columns.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
rustc -O --edition 2024 --test "$src/parity.rs" \
    --extern=laser_columns="$out/liblaser_columns.rlib" -o "$out/parity"
"$out/parity"
cargo test --offline --locked --release -p exact-layout-columns -- --include-ignored
```

The [K tests](checks.lsrk.in) run under Pilot, optimized native code and
sanitizers. The [differential tests](parity.rs) compare against the greedy
split, the original i128 offsets and the row and probe formulas. Repeat
the build with `--force-all-checks` in a separate output directory for
the runtime-checked comparison.
