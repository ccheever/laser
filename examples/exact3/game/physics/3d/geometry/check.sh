#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
name=geometry
export P3_BUILD="${P3_BUILD:-${CARGO_TARGET_DIR:?}/$name}"
export TMPDIR="$P3_BUILD"
mkdir -p "$P3_BUILD"
version=$("$LASER" --version)
[[ "$version" =~ git=([0-9a-f]{40}) ]]
export K_PIN="${BASH_REMATCH[1]}"
live=$PWD
case "${1:-integrated}" in
    integrated|differential|mutate)
        python3 -B geometry/oracle/isolated.py
        export P3_BUILD="$(realpath "$P3_BUILD")"
        narrow="$P3_BUILD/narrow"
        cd "$narrow" ;;
esac
case "${1:-integrated}" in
    integrated|differential)
        python3 -B geometry/oracle/differential.py
        python3 -B geometry/oracle/exchange.py
        python3 -B geometry/oracle/bank.py
        python3 -B geometry/oracle/retained_sweep.py verify
        python3 -B geometry/oracle/packet.py verify
        cd "$live"
        python3 -B geometry/oracle/seam_check.py accepted verify
        python3 -B geometry/oracle/seam_check.py visits verify
        if [[ "${1:-integrated}" == integrated ]]; then
            export P3_BUILD="$P3_BUILD/native"
            mkdir -p "$P3_BUILD"
            python3 -B geometry/oracle/suite.py
            python3 -B geometry/oracle/query_controls.py
        fi
        if [[ -f geometry/sweep.json ]]; then
            (cd "$narrow" && python3 -B geometry/oracle/mutate.py verify)
        fi
        python3 -B geometry/oracle/publish.py "${1:-integrated}" ;;
    bench) exec python3 -B geometry/oracle/bench.py ;;
    mutate)
        python3 -B geometry/oracle/mutate.py
        python3 -B geometry/oracle/retained_sweep.py run
        python3 -B geometry/oracle/packet.py mutate
        cd "$live"
        python3 -B geometry/oracle/seam_check.py accepted mutate
        exec python3 -B geometry/oracle/seam_check.py visits mutate ;;
    *) exec python3 -B oracle/group.py "$name" "$@" ;;
esac
