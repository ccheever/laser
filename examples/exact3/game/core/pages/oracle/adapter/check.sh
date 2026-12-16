set -euo pipefail
pin=$(node -p "require(process.env.RUST_TREE+'/package.json').packageManager.split('@')[1]")
if [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
stock_target=$CARGO_TARGET_DIR
export CARGO_TARGET_DIR="$w/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
python3 "$g/oracle/adapter/trace.py" "$w"
export PROJECTION_ABI="$w/projection-traced.rs"
export PAGES_ABI="$w/pages-traced.rs" RUSTFLAGS="-Lnative=$w"
export PAGES_CONSTANTS="$w/page_constants.rs"
rustc --edition 2021 -Lnative="$w" -lstatic=pages "$g/oracle/adapter/constants.rs" -o "$w/constants"
"$w/constants" > "$PAGES_CONSTANTS"
python3 "$g/oracle/adapter/overlay.py" "$w"
cd "$w/integrated/game"
if ! PAGES_TRACE=once cargo test --offline --locked -p exact-game-core --lib --test suite paged -- --show-output > "$w/probe.log" 2>&1; then
    grep -m1 -A12 -E 'error:|error\[|FAILED' "$w/probe.log" || tail -45 "$w/probe.log"
    exit 1
fi
grep '^test result:' "$w/probe.log"
python3 "$g/oracle/adapter/probe.py" "$w/probe.log"
# A real stream test must stop passing when a successful K reply is
# changed. An ignored call leaves it green and fails the probe.
for op in sorted hint read put take memo key commit resume label; do
    case_name=paged_range::streaming_updates_revalidate_relocated_and_reused_rows
    if [[ $op == label ]]; then case_name=paged_comparison::a_key_is_compared_as_it_is_stored; fi
    if [[ $op == take ]]; then case_name=paged_bulk::due_prefix_matches_the_ordered_entries_and_keeps_the_snapshot; fi
    if [[ $op == memo ]]; then case_name=paged::paged_resources_save_hash_restore_diff_and_do_not_warn; fi
    log="$w/challenge-$op.log"
    rc=0
    PAGES_TRACE=challenge PAGES_ACTIVE="$op" cargo test --offline --locked -p exact-game-core --test suite "$case_name" -- --exact > "$log" 2>&1 || rc=$?
    [[ $rc == 101 ]]
    grep -F "test $case_name ... FAILED" "$log"
    grep -m1 "^PAGES_CHANGED $op " "$log"
    grep -F 'test result: FAILED. 0 passed; 1 failed;' "$log"
done
for profile in debug release; do
    flags=(--no-fail-fast)
    if [[ $profile == release ]]; then flags+=(--release); fi
    for package in exact-game-core exact-game-physics-kinematic; do
        for side in stock- ''; do
            stem="$w/$side$profile-$package"
            rc=0
            if [[ -n $side ]]; then
                (cd "$RUST_TREE/game"; unset RUSTFLAGS PROJECTION_ABI PAGES_ABI PAGES_CONSTANTS
                 CARGO_TARGET_DIR="$stock_target" cargo test --offline --locked -p "$package" "${flags[@]}") > "$stem.log" 2>&1 || rc=$?
            else
                cargo test --offline --locked -p "$package" "${flags[@]}" > "$stem.log" 2>&1 || rc=$?
            fi
            echo "$rc" > "$stem.rc"
            if [[ $rc != 0 ]]; then
                if grep -qE 'could not compile|error: linking|error\[' "$stem.log" || ! grep -q '^test result: FAILED' "$stem.log"; then
                    tail -40 "$stem.log"
                    exit 1
                fi
                grep -E '^test .*FAILED$|^error: Bun |^  left:|^ right:' "$stem.log" || true
            fi
            grep '^test result:' "$stem.log"
        done
    done
done
(cd "$w"; python3 "$g/oracle/adapter/profiles.py")
cargo build --offline --locked -p exact-game-core --release --message-format=json > "$w/linked.jsonl"
source "$g/oracle/adapter/clients.sh"
python3 "$g/oracle/adapter/compare.py"
