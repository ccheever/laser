#!/usr/bin/env bash
set -euo pipefail
src="$CORE"
out=$(mktemp -d "$TMPDIR/timing.XXXXXX")
cd "$RUST_TREE"
cargo build --offline --locked --release -p exact-core
compiler=$(rustup which rustc)
cd "$out"
cat "$src"/{shared/style,types,lead/window2d,lead/window_storage,oracle/bench}.lsrk > scroll.lsrk
"$LASER" build scroll.lsrk --release --lean --target=native64 --emit-abi native > build.log
clang -std=c11 -O3 -ffp-contract=off -c native/scroll.c -o scroll.o
clang -std=c11 -O3 -ffp-contract=off -c "$src/oracle/heap.c" -o heap.o
export CORE_BINDINGS="$out/native/scroll.rs"
args=(--edition 2021 -C opt-level=3 -C codegen-units=1 -C panic=abort
      --extern exact_core="$CARGO_TARGET_DIR/release/libexact_core.rlib"
      -C link-arg="$out/scroll.o" "$src/oracle/bench.rs")
"$compiler" "${args[@]}" -o run
uptime
./run
if [[ $(uname -s) == Darwin ]]; then
    echo "Heap probe skipped on Darwin. It requires the GNU linker --wrap option."
    exit 0
fi
"$compiler" "${args[@]}" --cfg memory -C link-arg="$out/heap.o" \
    -C link-arg=-Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc,--wrap=free -o heap
./heap
