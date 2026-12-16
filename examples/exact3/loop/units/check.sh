#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/loop/unit-check/tmp"
mkdir -p "$TMPDIR"
if [[ ${1:-} == step || ${1:-} == message ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    if [[ $1 == message ]]; then
        cat diagnostic.lsrk escapes.lsrk > "$probe/source.lsrk"
        cp ../vendor/base/text.lsrk "$probe"
    else
        cp triggers.lsrk "$probe/source.lsrk"
    fi
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/triggers.js "$probe/check.wasm" "$1" oracle/triggers.jsonl
    exit
fi
if [[ ${1:-} == copies ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk budget.lsrk copy_keys.lsrk copies.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/copies.js "$probe/check.wasm" oracle/copies.jsonl
    exit 0
fi
if [[ ${1:-} == warning_order ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    sed '/^fn lo_units_command_cmp/,$d' budget.lsrk > "$probe/source.lsrk"
    cat warning_order.lsrk >> "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/warning_order.js "$probe/check.wasm" oracle/warning_order.jsonl
    exit 0
fi
if [[ ${1:-} == workspaces ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    sed '1{/^from "text.lsrk"/d;}' ../process/policy.lsrk > "$probe/process.lsrk"
    cp workspaces.lsrk "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/workspaces.js "$probe/check.wasm" oracle/workspaces.jsonl
    exit 0
fi
if [[ ${1:-} == timing ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk resource_lines.lsrk timing_paths.lsrk timing_words.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/timing.js "$probe/check.wasm" oracle/timing.jsonl
    exit 0
fi
if [[ ${1:-} == decode ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    for f in ../vendor/base/fields.lsrk ../vendor/base/number.lsrk ../vendor/base/text.lsrk ../vendor/toml/reader.lsrk ../vendor/toml/position.lsrk ../vendor/toml/diagnostic.lsrk ../vendor/toml/render.lsrk ../vendor/toml/projection.lsrk ../vendor/toml/map.lsrk decode.lsrk; do
        sed '/^from "/d' "$f"
    done > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/decode.js "$probe/check.wasm" oracle/decode.jsonl
    exit 0
fi
if [[ ${1:-} == declared ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk game_scope.lsrk timing_paths.lsrk declared.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/declared.js "$probe/check.wasm" oracle/declared.jsonl
    exit 0
fi
if [[ ${1:-} == selection ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk > "$probe/source.lsrk"
    sed '/^fn lo_units_command_cmp/,$d' budget.lsrk >> "$probe/source.lsrk"
    cat resource_lines.lsrk timing_paths.lsrk select_widen.lsrk select.lsrk select_reason.lsrk >> "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/selection.js "$probe/check.wasm" oracle/selection.jsonl
    exit 0
fi
if [[ ${1:-} == definition ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../vendor/base/text.lsrk "$probe"
    echo 'from "text.lsrk" import base_scalar, base_whitespace' > "$probe/source.lsrk"
    cat catalog.lsrk resource_lines.lsrk >> "$probe/source.lsrk"
    sed '/^from /d' diagnostic.lsrk >> "$probe/source.lsrk"
    cat escapes.lsrk >> "$probe/source.lsrk"
    sed '/^from /d; /^fn lo_units_allowed/,$d' command.lsrk >> "$probe/source.lsrk"
    cat definition_paths.lsrk definition.lsrk definition_message.lsrk >> "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/definition.js "$probe/check.wasm" oracle/definition.jsonl
    exit 0
fi
if [[ ${1:-} == limits ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../schedule/admission.lsrk "$probe/schedule.lsrk"
    cp ../types.lsrk "$probe"
    cp limits.lsrk "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/limits.js "$probe/check.wasm" oracle/limits.jsonl
    exit 0
fi
if [[ ${1:-} == projection ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk timing_paths.lsrk projection.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/projection.js "$probe/check.wasm" oracle/projection.jsonl
    exit 0
fi
if [[ ${1:-} == settings ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../vendor/base/text.lsrk "$probe"
    cp ../schedule/admission.lsrk "$probe/schedule.lsrk"
    cp ../types.lsrk "$probe"
    echo 'from "text.lsrk" import base_scalar, base_whitespace' > "$probe/source.lsrk"
    echo 'from "schedule.lsrk" import lo_schedule_defaults, lo_schedule_early_name' >> "$probe/source.lsrk"
    cat catalog.lsrk lookup.lsrk resource_lines.lsrk >> "$probe/source.lsrk"
    sed '/^from /d' diagnostic.lsrk >> "$probe/source.lsrk"
    cat escapes.lsrk >> "$probe/source.lsrk"
    sed '/^from /d; /^fn lo_units_allowed/,$d' command.lsrk >> "$probe/source.lsrk"
    sed '/^fn lo_units_command_cmp/,$d' budget.lsrk >> "$probe/source.lsrk"
    sed '/^from /d' definition_paths.lsrk limits.lsrk settings_match.lsrk settings.lsrk settings_message.lsrk >> "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/settings.js "$probe/check.wasm" oracle/settings.jsonl
    exit 0
fi
if [[ ${1:-} == endpoints ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk endpoints.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/endpoints.js "$probe/check.wasm" oracle/endpoints.jsonl
    exit 0
fi
if [[ ${1:-} == index ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk index_order.lsrk index_ranges.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/index.js "$probe/check.wasm" oracle/index.jsonl
    exit 0
fi
if [[ ${1:-} == membership ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat membership.lsrk oracle/membership_limits.in > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/membership.js "$probe/check.wasm" oracle/membership.jsonl
    exit
fi
if [[ ${1:-} == chain ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    sed -n '/^fn lo_units_arg_is/,/^$/p' scope.lsrk > "$probe/source.lsrk"
    cat chain.lsrk >> "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/chain.js "$probe/check.wasm" oracle/chain.jsonl
    exit
fi
if [[ ${1:-} == covered ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../vendor/base/text.lsrk covered.lsrk "$probe"
    "$LASER" build "$probe/covered.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/covered.js "$probe/check.wasm" oracle/covered.jsonl
    exit
fi
if [[ ${1:-} == route ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk game_scope.lsrk route.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/route.js "$probe/check.wasm" oracle/route.jsonl
    exit
fi
if [[ ${1:-} == review ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../vendor/base/{number,fields}.lsrk "$probe"
    { head -1 margin.lsrk; cat catalog.lsrk table_checks.lsrk resource_lines.lsrk review.lsrk; } > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/review.js "$probe/check.wasm" oracle/review.jsonl
    exit
fi
if [[ ${1:-} == scope ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk game_scope.lsrk table_checks.lsrk > "$probe/source.lsrk"
    sed -n '/^fn lo_units_numeric/,/^fn lo_units_tokens/{ /^fn lo_units_tokens/!p; }' command.lsrk >> "$probe/source.lsrk"
    cat scope.lsrk >> "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/scope.js "$probe/check.wasm" oracle/scope.jsonl
    exit
fi
if [[ ${1:-} == margin ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../vendor/base/{text,number,fields}.lsrk "$probe"
    { head -1 margin.lsrk; cat diagnostic.lsrk escapes.lsrk resource_lines.lsrk; tail -n +2 margin.lsrk; } > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/margin.js "$probe/check.wasm" oracle/margin.jsonl
    exit
fi
if [[ ${1:-} == command ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cp ../vendor/base/text.lsrk "$probe"
    cat command.lsrk files.lsrk command_lines.lsrk catalog.lsrk table_checks.lsrk resource_lines.lsrk flags.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/command.js "$probe/check.wasm" oracle/command.jsonl
    exit
fi
if [[ ${1:-} == wide ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk budget.lsrk resource_lines.lsrk wide.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/wide.js "$probe/check.wasm" oracle/wide.jsonl
    exit
fi
if [[ ${1:-} == lookup ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk lookup.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/lookup.js "$probe/check.wasm" oracle/lookup.jsonl
    exit
fi
if [[ ${1:-} == flags ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk resource_lines.lsrk flags.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/flags.js "$probe/check.wasm" oracle/flags.tsv
    exit
fi
if [[ ${1:-} == resources ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk resources.lsrk resource_lines.lsrk > "$probe/source.lsrk"
    "$LASER" build "$probe/source.lsrk" --dev --lean --target=wasm32 -o "$probe/check.wasm"
    node oracle/resources.js "$probe/check.wasm" oracle/resources.jsonl
    exit
fi
if [[ ${1:-} == graph-fault ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    "$LASER" build closure.lsrk --dev --lean --target=wasm32 -o "$probe/graph.wasm"
    node oracle/graph.js "$probe/graph.wasm" oracle/graph.jsonl
    exit
fi
if [[ ${1:-} == rank-fault ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    sed '/^fn lo_units_command_cmp/,$d' budget.lsrk > "$probe/rank.lsrk"
    cat rank.lsrk >> "$probe/rank.lsrk"
    "$LASER" build "$probe/rank.lsrk" --dev --lean --target=wasm32 -o "$probe/rank.wasm"
    node oracle/rank.js "$probe/rank.wasm" oracle/rank.tsv
    exit
fi
if [[ ${1:-} == price-fault ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk budget.lsrk > "$probe/price.lsrk"
    "$LASER" build "$probe/price.lsrk" --dev --lean --target=wasm32 -o "$probe/price.wasm"
    node oracle/budget.js "$probe/price.wasm" oracle/events.jsonl
    exit
fi
if [[ ${1:-} == report ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    python3 -B oracle/stage.py "$probe"
    "$LASER" build "$probe/units.lsrk" --dev --lean --target=wasm32 -o "$probe/units.wasm" >/dev/null
    node oracle/report.js "$probe/units.wasm" oracle/report.jsonl
    exit
fi
if [[ ${1:-} == fault ]]; then
    probe=$(mktemp -d)
    trap 'rm -rf -- "$probe"' EXIT
    cat catalog.lsrk game_scope.lsrk table_checks.lsrk > "$probe/units.lsrk"
    "$LASER" build "$probe/units.lsrk" --dev --lean --target=wasm32 -o "$probe/units.wasm"
    node oracle/wasm.js "$probe/units.wasm" oracle/vectors.jsonl
    exit
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
: "${RUST_TREE:?}"
python3 -B oracle/check.py "$@"
