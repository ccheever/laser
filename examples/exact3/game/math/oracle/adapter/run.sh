#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$RUST_TREE/game"
rustc --edition 2021 -O "$here/text.rs" -C link-arg="$O/math.o" -o "$O/materialize"
cd "$O"
./materialize
python3 "$here/prepare.py"
python3 "$here/controls.py"
llvm-ar rcs "$O/libgmath.a" "$O/math.o"
export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"native=$O"$'\x1f-l\x1fstatic=gmath'
export CARGO_TARGET_DIR="$O/adapter-target"
cd "$O/integrated/game"
cargo test --offline --locked -p exact-game-math -p exact-game-audio
cargo test --offline --locked --release -p exact-game-math
cargo test --offline --locked --release -p exact-game-math --test bits -- --ignored
