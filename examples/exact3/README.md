# Combined Exact3 framework trial

These are local experimental overlays on Exact3
`d446a92f8d1c2ada8818030356a47d1a8decef19`. The
[study](../../llp/0040-exact3-port.research.md) records what stays
in Rust, including tests, ABI adapters and scheduling. The
[game](../../llp/0040.001-game-workspace.research.md) has a separate
workspace. Use Bash on Apple Silicon, the dependencies of Exact3
locally available, the pinned Rust toolchain, Clang with the
elementwise square root builtin, a deterministic archiver and the
matching Lean checker. Set EXACT3 to the local Exact3 repository.
Use a scratch path without spaces.

## Assemble the experiment

From the K root, follow [the text recipe](../line_break/README.md#try-it)
through building laser_balance with the revision above in the archive
command. Include laser_clusters and laser_styles. Continue in the same
shell with the [shape instructions](../shape_exclusions/README.md#try-it)
from applying the shape patch through adding laser_exclusions to the
flags. Retain the absolute laser executable path, the scratch directory
d and RUSTFLAGS from those steps. For the commands below, set K_ROOT
to the absolute K repository root. Run on the clean export only.

```bash
set -euo pipefail
cd "$d"
for package in unit flex flex_axes decimal color grid motion spring columns; do
    src="$K_ROOT/examples/$package"
    out="$d/native-$package"
    mkdir -p "$out"
    git apply "$src/overlay.patch"
    "$laser" build "$src/$package.lsrk" --release --lean \
        --emit-abi "$out" --static-lib "$out/lib$package.a" --json
    { echo '#![no_std]'; cat "$out/$package.rs"; } >"$out/api.rs"
    rustc --edition 2024 -O --crate-name "laser_$package" --crate-type rlib \
        "$out/api.rs" -Lnative="$out" -lstatic="$package" --out-dir "$out"
    RUSTFLAGS="$RUSTFLAGS -Ldependency=$out --extern=laser_$package=$out/liblaser_$package.rlib"
done
git apply "$K_ROOT/examples/exact3/float-uses.patch"
export RUSTFLAGS RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --offline --locked --release --no-fail-fast \
    -p exact-num -p exact-text -p exact-text-balance -p exact-layout-shapes \
    -p exact-layout-unit -p exact-color -p exact-layout-flex -p exact-motion \
    -p exact-layout-grid -p exact-layout-block -p exact-layout-columns
cargo test --offline --locked --release -p exact-layout-flex \
    --test fast_path_equal -- --ignored
```

## Compare the optional inventory

The float inventory covers Rust source. The patch records which host
operations moved, the remaining reference functions and the new shape
adapter. It does not extend the audit to generated bindings or K.
Run this command once on the untouched export with no additional flags
and once in the experimental shell. Compare the reported items, including
the five failures already present in the untouched revision.

```bash
cargo test --offline --locked --release -p exact-layout-unit \
    --test unit_throughout -- --ignored
```
