#!/bin/bash
set -euo pipefail
test ! -e "$S/overlay"
python3 - <<'COPY'
import os, shutil
from pathlib import Path
shutil.copytree(os.environ['RUST_TREE'], Path(os.environ['S'])/'overlay',symlinks=True,
                ignore=shutil.ignore_patterns('.git','target','node_modules'))
COPY
here=$PWD
python3 oracle/adapter/overlay.py
python3 oracle/adapter/bypass.py prepare
compile_client() {
    python3 "$here/oracle/artifacts.py" debug exact-game-data > "$S/client.args"
    local paths=()
    while IFS= read -r flag; do paths+=("$flag"); done < "$S/client.args"
    local case
    for case in probe wide; do
        rustc --edition=2021 "$here/oracle/adapter/$case.rs" "${paths[@]}" -L "dependency=$S" -L "native=$S" -o "$S/$1-$case"
    done
}
(cd "$RUST_TREE/game"; compile_client original)
diff -r "$RUST_TREE/game/data/tests" "$S/overlay/game/data/tests"
diff -r "$RUST_TREE/game/input" "$S/overlay/game/input"
cd "$S/overlay/game"
"${AR:-ar}" rcs "$S/libgd.a" "$S/gd.o"
rustc --crate-type rlib --edition=2021 --crate-name gd_ffi -Copt-level=3 "$S/guarded.rs" \
    -L "native=$S" -l static=gd -o "$S/libgd_ffi.rlib"
export CARGO_TARGET_DIR="$S/target"
export RUSTFLAGS="${RUSTFLAGS:-} -Ldependency=$S --extern gd_ffi=$S/libgd_ffi.rlib"
export RUSTDOCFLAGS="${RUSTDOCFLAGS:-} -Ldependency=$S --extern gd_ffi=$S/libgd_ffi.rlib"
compile_client adapter
"$S/original-wide" > "$S/original-wide.log"
"$S/adapter-wide" > "$S/adapter-wide.log"
diff -u "$S/original-wide.log" "$S/adapter-wide.log"
"$S/adapter-wide" limit
python3 "$here/oracle/adapter/bypass.py" run | tee "$S/bypass.log"
for crate in exact-game-data exact-game-input; do
    cargo test --offline --locked -p "$crate" | tee "$S/$crate.log"
done
