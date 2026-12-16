# Streaming music

Use the same pinned export, APFS workspace, compiler and shell setup as
[the game guide](../README.md). Set G to the directory containing build.sh
in the current delivery. The music build is independent of the Drift stages.
It leaves game/math and game/audio in Rust for attribution.

```bash
M=$(mktemp -d "$GAME_ROOT/scratch/music.XXXXXX")
export LASER_CACHE_DIR="$M/cache" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
bash "$G/build.sh" "$M/lib" music
bash "$G/overlay.sh" "$M/experiment" "$M/lib"
cp -cR "$GAME_ROOT/base" "$M/reference"
mkdir -p "$M/reference/game/music/examples"
cp "$G/music/"{blocks,music_trial}.rs "$M/reference/game/music/examples/"
(
  set -e
  cd "$M/reference/game"
  unset RUSTFLAGS
  export CARGO_TARGET_DIR="$M/reference-target"
  cargo test --release -p exact-game-music
  cargo build --release -p exact-game-music --example blocks --example music_trial
)
(
  set -e
  cd "$M/experiment/game"
  export CARGO_TARGET_DIR="$M/experiment-target" RUSTFLAGS="-L native=$M/lib"
  cargo test -p exact-game-music
  cargo test --release -p exact-game-music
  cargo run --release -p exact-game-music --example music_diff
  cargo run --release -p exact-game-music --example music_edges
  cargo clippy --release -p exact-game-music --lib --no-deps -- -D warnings
  cargo build --release -p exact-game-music --example music_trial
  cargo build --release -p exact-game-music --target wasm32-unknown-unknown
  cargo test --release -p exact-game-music --target x86_64-apple-darwin --no-run
)
R="$M/reference-target/release/examples"
K="$M/experiment-target/release/examples"
bash "$G/music/check.sh" "$M/lib" "$R/blocks"
python3 "$G/compare.py" "$R/music_trial" "$K/music_trial" "$M/vs-rust" \
  encode decode queue mix integrated tracks gap smooth silence impulse digest
```

The build runs the standalone K acceptance test. Exit output 0 means the
two-slot underrun, wrap, stale-prefix, refusal and clock probes passed.
The separate block executable reads one raw EXM1 block on stdin and takes
1 or 2 for channel count. check.sh compares its checksum and the wasm
encoder and decoder against 96 blocks from Rust. It requires Bun and
wasm-ld. The wasm harness owns three nonoverlapping buffers. It compares
all bytes before moving on. It does not exercise wasm playback.

For the strongest Rust control make a fresh copy, then run the following.

```bash
cp -cR "$GAME_ROOT/base" "$M/matched"
(
  set -e
  cd "$M/matched/game"
  unset RUSTFLAGS
  export CARGO_TARGET_DIR="$M/matched-target"
  for change in flat strong batch; do
    patch -s -p1 < "$G/music/$change.patch"
  done
  mkdir -p music/examples/control
  cp "$GAME_ROOT/base/game/music/src/"{codec,scheduler,stream}.rs music/examples/control/
  cp "$G/music/"{music_trial,music_diff}.rs music/examples/
  cargo run --release -p exact-game-music --example music_diff
  cargo test --release -p exact-game-music
  cargo build --release -p exact-game-music --example music_trial
)
python3 "$G/compare.py" "$M/matched-target/release/examples/music_trial" \
  "$K/music_trial" "$M/vs-batch" encode decode queue mix integrated tracks gap
```

For the intermediate controls apply only flat.patch, or flat.patch then
strong.patch. These give Rust a contiguous queue, then an inlined predictor
and pre-sized output. The last patch gives Rust contiguous sample runs.
The first scheduler case uses identical track signals. The tracks case
inverts the second waveform. The gap case repeats a deliberately missing
block with a full queue of future blocks. Use the optional repeat count
(`music_trial tracks 350`) for sampling, outside paired measurement runs.
All original Rust modules and tests remain available in the pin.
