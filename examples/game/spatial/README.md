# Spatial experiments

Use the setup in [the game guide](../README.md) through the assignment
of G. The spatial build runs the K root test as a standalone executable,
then builds the library for all three targets. The Rust overlay keeps
the pinned math, core, data and store implementations. The reference
module in the differential is copied from the original export.

```bash
M=$(mktemp -d "$GAME_ROOT/scratch/spatial.XXXXXX")
export LASER_CACHE_DIR="$M/cache" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
bash "$G/build.sh" "$M/lib" spatial
bash "$G/overlay.sh" "$M/k" "$M/lib"
(
  set -e
  cd "$M/k/game"
  export CARGO_TARGET_DIR="$M/k-target" RUSTFLAGS="-L native=$M/lib"
  export SPACE_BINDINGS="$M/lib/shape/shape.rs"
  for probe in root grid; do
    rustc --edition 2021 -O -C overflow-checks=yes "$G/spatial/$probe.rs" \
      -L native="$M/lib" -l static=game_shape_arm -o "$M/$probe"
    "$M/$probe"
  done
  cargo run --release -p exact-game-spatial --example space_diff
  cargo build --release -p exact-game-spatial --example space_wasm --target wasm32-unknown-unknown
  raw="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/examples/space_wasm.wasm"
  bun scripts/optimizer.mjs "$raw" "$M/opt.wasm"
  bun "$G/spatial/check.mjs" "$raw" "$M/opt.wasm"
  cargo test -p exact-game-spatial
  cargo clippy --release -p exact-game-spatial --lib --no-deps -- -D warnings
  cargo build --release -p exact-game-spatial --example space_trial
)
```

The differential compares 300,000 box placements and 100,000 sets of
queries. It counts exit sign differences separately and fails on any.
For the explicit sign cases the masks are 14 on arm64 and 12 on wasm.
The native executable prints the two nibbles together in hexadecimal.
The Rust min tie convention can vary by toolchain. A hit-only query
does not expose that sign. The root probe tests both restoring and
estimate-corrected implementations. The grid probe makes repeated
deletions in wrapping clusters and compares every slot. K borrows two
words per entry. Host tables over the u32 slice limit retain Rust
lookup and removal. The overlay retains checked Rust fallbacks for
out-of-range ordinals and radii.

Build the controls below. Each includes the same trial harness. The
packed variant uses the limb root and the same two-word slot layout.
The floats variant restores the integer and predicate paths to Rust
while keeping K for the numerical kernels.

```bash
for lane in rust wide limbs packed floats; do
  cp -cR "$GAME_ROOT/base" "$M/$lane"
  (
    set -e
    cd "$M/$lane/game"
    unset RUSTFLAGS
    export CARGO_TARGET_DIR="$M/$lane-target"
    if [[ $lane == packed ]]; then patch -s -p1 < "$G/spatial/limbs.patch"; fi
    if [[ $lane != rust ]]; then patch -s -p1 < "$G/spatial/$lane.patch"; fi
    if [[ $lane == floats ]]; then
      python3 "$G/link.py" "$M/floats/game" "$M/lib"
      export RUSTFLAGS="-L native=$M/lib"
    fi
    cp "$G/spatial/space_trial.rs" spatial/examples/
    cargo build --release -p exact-game-spatial --example space_trial
    cargo test --release -p exact-game-spatial --lib the_root_is_the_integer_root
  )
done
K="$M/k-target/release/examples/space_trial"
R="$M/rust-target/release/examples/space_trial"
for lane in rust wide limbs packed; do
  python3 "$G/compare.py" "$M/$lane-target/release/examples/space_trial" \
    "$K" "$M/vs-$lane" root place reach clip swarm root_shuffled swarm_long
done
python3 "$G/compare.py" "$R" "$M/floats-target/release/examples/space_trial" \
  "$M/floats" swarm swarm_long
```

For independent diagnostic profiles, run each trial with arguments
`swarm 450` and sample its PID with macOS sample for two seconds at
a two-millisecond interval. Keep that run outside comparisons.

The two remaining checks had nonzero exits on the recorded host. Run
both explicitly. Rust and K failed the same release layout assertion,
624 bytes vs 672. Each script agreed with the 0xb69420f927aa4289 pin
on arm64, wasm and optimized wasm. This Mac could build the x86-64
binary and could not execute it.

```bash
for lane in rust k; do
  (
    cd "$M/$lane/game"
    unset RUSTFLAGS
    if [[ $lane == k ]]; then export RUSTFLAGS="-L native=$M/lib"; fi
    export CARGO_TARGET_DIR="$M/$lane-target"
    cargo test --release -p exact-game-spatial --no-fail-fast
    bash spatial/scripts/three-architectures
  )
done
```
