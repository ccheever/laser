#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export S="${CARGO_TARGET_DIR:?}/game-audio"
export TMPDIR="$S" K_BINDINGS="$S/abi/audio.rs" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$S/bin"
export GA_CLANG="${GA_CLANG:-$(command -v clang)}"
# Upstream Clang can look for a versioned linker. Rustup also ships wasm-ld.
linker=$(command -v wasm-ld || true)
if [[ -z $linker ]]; then
  host=$(rustc -vV | sed -n 's/^host: //p')
  linker="$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld"
fi
[[ -x "$linker" ]] || { echo 'wasm-ld not found' >&2; exit 1; }
major=$("$GA_CLANG" --version | sed -n '1s/.*clang version \([0-9]*\).*/\1/p')
ln -sf "$linker" "$S/bin/wasm-ld"
if [[ -n "$major" ]]; then ln -sf wasm-ld "$S/bin/wasm-ld-$major"; fi
export PATH="$PWD/oracle:$S/bin:$PATH"
source oracle/prepare.sh
cat "$S/expand.lsrk" "$S/definitions.lsrk" $(cat modules) oracle/replay.lsrk oracle/fixtures.lsrk oracle/digest.lsrk >"$S/audio.lsrk"
python3 oracle/audit.py "$S/audio.lsrk"
"$LASER" verify "$S/audio.lsrk" --lean --json > "$S/lean.json"
"$LASER" build "$S/audio.lsrk" --lean --release --target=native64 --emit-abi "$S/abi" --static-lib "$S/libaudio.a" >"$S/build.log"
if [[ ${1-} == build ]]; then
  "$LASER" build "$S/audio.lsrk" --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=8388608 -o "$S/audio.wasm"
  exit
fi
export R="${RUST_TREE:?set RUST_TREE to the reference checkout}/game/audio"
(cd "$R"; rustc --version) > "$S/rustc.version"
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
cmp oracle/reference.lsrk "$S/vectors.lsrk"
cp "$R/src/refusal.rs" "$S/refusal.rs"
cp oracle/reasons.rs "$S/"
(cd "$R"; rustc --edition 2021 "${deps[@]}" "$S/reasons.rs" -o "$S/reasons")
"$S/reasons" >"$S/reasons.lsrk"
cmp oracle/reasons.lsrk "$S/reasons.lsrk"
cat oracle/storage.lsrk oracle/reasons.lsrk oracle/limits.lsrk >>"$S/vectors.lsrk"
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
