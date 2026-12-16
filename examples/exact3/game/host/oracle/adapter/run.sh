# check.sh already built the exact API archive used for the integration.
python3 "$H/oracle/workspace.py" integrated
python3 "$H/oracle/adapter/prepare.py"
diff -r "$RUST_TREE/game/host/tests" integrated/host/tests
diff -r "$RUST_TREE/game/mount" integrated/mount
for build in stock integrated; do
    tree="$RUST_TREE/game"
    if [[ $build == integrated ]]; then tree="$GH_WORK/integrated"; fi
    (
        cd "$tree"
        export CARGO_TARGET_DIR="$GH_WORK/$build-target"
        if [[ $build == integrated ]]; then export RUSTFLAGS="${RUSTFLAGS:-} -Lnative=$GH_WORK"; fi
        rustc --version > "$GH_WORK/$build-rustc"
        cargo --version > "$GH_WORK/$build-cargo"
        cargo build --offline --locked --release -p exact-game-host --message-format=json > "$GH_WORK/$build-artifacts.jsonl"
        for profile in debug release; do
            flags=()
            if [[ $profile == release ]]; then flags+=(--release); fi
            for member in host mount; do
                log="$GH_WORK/$build-$profile-$member.log"
                cargo test --offline --locked -p "exact-game-$member" ${flags[@]+"${flags[@]}"} > "$log" 2>&1 || { tail -80 "$log"; exit 1; }
                grep 'test result' "$log"
            done
        done
    )
    python3 "$H/oracle/link.py" "$build"-constants
    "./$build-constants" > "$build-constants.log"
    python3 "$H/oracle/link.py" "$build"-probes-only
    "./$build-probes" | tee "$build-probes.log"
done
cmp stock-constants.log integrated-constants.log
cmp stock-rustc integrated-rustc
cmp stock-cargo integrated-cargo
python3 -u "$H/oracle/adapter/mutations.py" | tee integrated-mutations
python3 -u "$H/oracle/adapter/skips.py" | tee skipped-entries
