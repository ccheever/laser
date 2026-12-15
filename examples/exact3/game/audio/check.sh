#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
export S="${CARGO_TARGET_DIR:?}/game-audio"
export TMPDIR="$S" K_BINDINGS="$S/abi/audio.rs" PYTHONDONTWRITEBYTECODE=1
export K_PIN="${K_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}"
export EXACT3_PIN="${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}"
mkdir -p "$S/bin"
ln -sf "$(command -v llvm-ar || command -v ar)" "$S/bin/ar"
ln -sf "$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld/wasm-ld" "$S/bin/wasm-ld"
ln -sf wasm-ld "$S/bin/wasm-ld-21"
export GA_CLANG="$(command -v clang)"
export PATH="$PWD/oracle:$S/bin:$PATH"
source oracle/prepare.sh
export GA_CLANG
cat "$S/expand.lsrk" "$S/definitions.lsrk" $(cat modules) oracle/replay.lsrk oracle/fixtures.lsrk oracle/digest.lsrk >"$S/audio.lsrk"
python3 oracle/audit.py "$S/audio.lsrk"
"$LASER" verify "$S/audio.lsrk" --lean --json > "$S/lean.json"
"$LASER" build "$S/audio.lsrk" --lean --release --target=native64 --emit-abi "$S/abi" --static-lib "$S/libaudio.a" >"$S/build.log"
if [[ ${1-} == build ]]; then
  "$LASER" build "$S/audio.lsrk" --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=8388608 -o "$S/audio.wasm"
  exit
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export R="$RUST_TREE/game/audio"
(cd "$R"; cargo build --offline --locked --release -p exact-game-audio --message-format=json) | python3 oracle/paths.py release
deps=(-L "dependency=$CARGO_TARGET_DIR/release/deps")
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out; do deps+=(-L "dependency=$d"); done
for dep in core audio; do
  deps+=(--extern "exact_game_$dep=$(cat "$S/release-$dep.path")")
done
cp oracle/{main,vectors,boundaries}.rs oracle/adapter/rows.rs "$S/"
mkdir -p "$S/adapter"
cp oracle/adapter/reverse.rs "$S/adapter/"
cp "$R/tests/common/stream.rs" "$S/stream.rs"
driver="$S/main.rs"
(cd "$R"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$driver" -L "native=$S" -l static=audio -o "$S/oracle")
if [[ ${1-} == bench ]]; then
  "$S/oracle" bench
  exit
fi
"$S/oracle" > "$S/vectors.lsrk"
cat oracle/storage.lsrk >>"$S/vectors.lsrk"
cmp oracle/fixtures.lsrk "$S/fixed.lsrk"
rustc --edition 2021 -O oracle/example.rs -L "native=$S" -l static=audio -o "$S/example"
"$S/example" | tee "$S/example.log"
(cd "$R"; cargo run --offline --locked -p exact-game-audio --example audio_digest) >"$S/reference-example.log"
cmp "$S/reference-example.log" "$S/example.log"
cat "$S/audio.lsrk" "$S/vectors.lsrk" >"$S/suite.lsrk"
python3 oracle/audit.py "$S/suite.lsrk"
"$LASER" test "$S/suite.lsrk" | tee "$S/test.log"
"$LASER" build "$S/suite.lsrk" --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=8388608 -o "$S/suite.wasm"
node oracle/wasm.mjs | tee "$S/wasm.log"
(cd "$R"; cargo test --offline --locked --no-fail-fast -p exact-game-audio -p exact-game-music) > "$S/reference.log" 2>&1 || { tail -60 "$S/reference.log"; exit 1; }
bash oracle/adapter/run.sh
bash oracle/harvest.sh
python3 oracle/check.py
