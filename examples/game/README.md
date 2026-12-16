# Exact3 game experiment

This is a partial port of Exact3 at `d446a92f8d1c2ada8818030356a47d1a8decef19`.
[LLP 0040.001](../../llp/0040.001-game-workspace.research.md) records results,
gaps and reviews. The overlays keep world ownership in Rust and build against
an independent copy. The standalone commands need only Laser and the sources
here. No production target depends on them.

## Host and inputs

Use an Apple Silicon Mac with APFS, Xcode SDK, LLVM 22 including llvm-ar,
the Laser experimental release with binary32 square root and bit conversions,
its Lean checker, Python 3, Bun 1.4.5 and the pinned game Rust toolchain
(1.100.1 with wasm32-unknown-unknown and x86_64-apple-darwin). Use Cargo's
normal dependency cache. The recorded host also used rustc 1.97.0 for the
direct, non-Cargo tests. From the supplied private workspace run these lines
in Bash. If moving the experiment, set GAME_ROOT to an equivalent directory
with the full Exact3 export at base/ and the commit ID in pin. Set G to this
directory and point LASER and LASER_LEAN_CHECK at the tools. Use fresh paths
without spaces.

```bash
source ./env.sh
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
export LASER="$GAME_ROOT/tools/laser-f32"
G="$GAME_ROOT/checkpoint-spatial/deliver/examples/game"
W=$(mktemp -d "$GAME_ROOT/scratch/repeat.XXXXXX")
export LASER_CACHE_DIR="$W/cache" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
bash "$G/build.sh" "$W/lib" motion
"$W/lib/drift" 600 </dev/null
bash "$G/overlay.sh" "$W/native" "$W/lib"
bash "$G/test.sh" "$GAME_ROOT/base" "$W/native/game" "$W/lib" "$W/check"
```

The K command prints 1399667720. It folds body positions, velocities and
reach in the 64-body script. It omits events, resources and schema. The
engine world hash is 0x7efc745c7cd2ed23. The separate K digest command
reads raw stdin and takes argument 0 or 1 for low or high 32 bits.
Build stages are cumulative. Use `canonical` or `geometry` in place of
`motion` with fresh output paths to stop earlier. Motion joins the sources
in build order to keep record signatures local. The generated Rust crate
contains the compiler's safe bindings and link declarations. The exported
C names start with laser_game_. The C cross builds use -O3 -ffp-contract=off.

## Integrated checks and controls

```bash
set -e
cp -cR "$GAME_ROOT/base" "$W/rust"
cp "$G"/{projection,trace,game_trial,geometry_trial,motion_trial}.rs "$W/rust/game/fixtures/drift/examples/"
for lane in rust native; do
  (
    set -e
    cd "$W/$lane/game"
    export CARGO_TARGET_DIR="$W/$lane-target"
    unset RUSTFLAGS
    if [[ $lane == native ]]; then export RUSTFLAGS="-L native=$W/lib"; fi
    cargo build --release -p exact-game-drift --example projection --example trace \
      --example game_trial --example geometry_trial --example motion_trial
    "$CARGO_TARGET_DIR/release/examples/trace" > "$W/$lane.trace"
    "$CARGO_TARGET_DIR/release/examples/geometry_trial" diff > "$W/$lane.geom"
    cargo test --release -p exact-game-math -p exact-game-data -p exact-game-drift
    cargo test -p exact-game-core -p exact-game-drift -p exact-game-math --tests
  )
done
cmp "$W/rust.trace" "$W/native.trace"
cmp "$W/rust.geom" "$W/native.geom"
R="$W/rust-target/release/examples"
K="$W/native-target/release/examples"
python3 "$G/projection.py" "$R/projection" "$W/lib/drift"
(
  cd "$W/native/game"
  export CARGO_TARGET_DIR="$W/native-target" RUSTFLAGS="-L native=$W/lib"
  scripts/three-architectures
)
```

The architecture script fails if any leg cannot execute. This Mac built
x86-64 but could only execute arm64, wasm and optimized wasm. The separate
release core suite has a known copy-statistics failure on both controls.
Use the full development suite for registration and copy counters.

For the slow checks, run the following after the integrated checks.

```bash
"$W/check/differential" --ignored
"$W/check/edge_test" --ignored
(
  set -e
  cd "$W/native/game"
  export CARGO_TARGET_DIR="$W/native-target" RUSTFLAGS="-L native=$W/lib"
  cargo test --release -p exact-game-math --test bits -- --ignored
  export GAME_TURN_BINDINGS="$W/lib/game/game.rs"
  m=$(find "$CARGO_TARGET_DIR/release" -name 'liblibm-*.rlib' | head -1)
  rustc --edition 2021 -Awarnings -O -C overflow-checks=yes "$G/turn_test.rs" \
    --extern libm="$m" -L native="$W/lib" -l static=game_game_arm -o "$W/check/turn"
  "$W/check/turn" all
  rustc --edition 2021 --cfg fused -O -C overflow-checks=yes "$G/turn_test.rs" \
    --extern libm="$m" -o "$W/check/fused"
  "$W/check/fused" all
)
```

The turn test uses a million random inputs plus four regressions. Argument
`all` also tests every binary32 input, comparing NaNs by class and all other
bits exactly. The second executable checks libm's shared reduction against
the separate shipping functions.

## Paired measurements

The following are cumulative comparisons. Use a stage-matched K binary to
repeat the reported canonical and geometry rows. Repeat against the previous
stage by changing the first executable. For the shared-reduction Rust control
make another clean copy, change only `(sin(x), cos(x))` in game/math/src/lib.rs
to `libm::sincosf(x)`, then rebuild and compare the trace before timing.
The first geometry run used the four-channel adapter archived in
evidence/geometry-source. The current adapter has a one-channel entry.
The updated dense harness checks every output before summing.

```bash
python3 "$G/compare.py" "$R/game_trial" "$K/game_trial" "$W/data" stream word codec roll drift
python3 "$G/compare.py" "$R/geometry_trial" "$K/geometry_trial" "$W/math" vector pose drift
python3 "$G/compare.py" "$R/motion_trial" "$K/motion_trial" "$W/motion" ordinary wide pinned dense
```

Each CSV retains a warmup and 31 randomized triplets with a second Rust
invocation. The summary reports separate time medians, paired percentage
changes, ranks 8 and 24, median process peaks in bytes and instructions.
Use `game_trial word long` for a 128-repeat diagnostic. All comparisons
include the host ABI. Shared-host timings cannot establish adoption.

The [streaming music experiment](music/README.md) builds separately to
isolate the codec, queue and scheduler from changes to game math.

The [spatial experiment](spatial/README.md) isolates bounding boxes,
distances, rays, grid operations and table probes. It includes separate
Rust arithmetic and slot-layout controls.
