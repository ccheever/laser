#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
OVERLAY=$(mktemp -d "$W/overlay.XXXXXX")
export OVERLAY
python3 oracle/adapter/prepare.py
cd "$OVERLAY/game"
stock_target=$CARGO_TARGET_DIR
export CARGO_TARGET_DIR="$W/adapter-target" CARGO_ENCODED_RUSTFLAGS="-Lnative=$W"
cargo test --offline --locked -p exact-game-input > "$W/adapter.log"
grep 'test result:' "$W/adapter.log"
cargo test --offline --locked -p exact-game-arena-shooter > "$W/dependent.log"
grep 'test result:' "$W/dependent.log"
cargo test --offline --locked --release -p exact-game-input > "$W/adapter-release.log"
grep 'test result:' "$W/adapter-release.log"

# This private test is conditionally compiled and incompatible with the
# ordinary suggestion tests. Build just the test crate with the extra cfg.
cd "$R"
args=()
while read -r dir; do args+=(-L "dependency=$dir"); done < <(find "$stock_target/debug" -type d \( -name out -o -name deps \))
for name in core data; do
    lib=$(find "$stock_target/debug" -name "libexact_game_$name-*.rlib" -print -quit)
    args+=(--extern "exact_game_$name=$lib")
done
for mode in stock overlay; do
    file="$R/input/src/lib.rs"
    if [[ $mode == overlay ]]; then file="$OVERLAY/game/input/src/lib.rs"; fi
    CARGO_PKG_NAME=exact-game-input rustc --test --edition=2021 --crate-name exact_game_input -L "native=$W" --cfg exact_input_delivery_refusals "${args[@]}" "$file" -o "$W/$mode-delivery"
    "$W/$mode-delivery" delivery_unknown_control | tee "$W/$mode-delivery.log"
    for variant in surface normal seeded; do
        cfg=()
        driver="$D/oracle/surface.rs"
        if [[ $variant != surface ]]; then
            cfg+=(--cfg exact_input_delivery_refusals)
            driver="$D/oracle/delivery.rs"
        fi
        if [[ $variant == seeded ]]; then cfg+=(--cfg exact_input_seed_refusal); fi
        dst="$W/$mode-$variant"
        lib="$W/lib${mode}_${variant}.rlib"
        common=(--edition=2021 -C overflow-checks=yes -L "native=$W" "${args[@]}" ${cfg[@]+"${cfg[@]}"})
        CARGO_PKG_NAME=exact-game-input rustc "${common[@]}" --crate-type rlib --crate-name exact_game_input "$file" -o "$lib"
        rustc "${common[@]}" --test "$driver" --extern "exact_game_input=$lib" -o "$dst"
        "$dst" | tee "$dst.log"
    done
done
