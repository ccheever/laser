#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export S="$CARGO_TARGET_DIR/store-faults"
mkdir -p "$S"
export CARGO_TARGET_DIR="$S/reference-target"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
if [[ ${1:-} == build ]]; then exec bash oracle/cutbuild.sh; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
source oracle/workspace.sh
if [[ ${1:-} == bench ]]; then exec bash oracle/bench.sh; fi
python3 oracle/evidence.py start
run() { python3 oracle/evidence.py "$@"; }
run 0 python3 ../../base/refresh.py vendor/base/006
run 0 cargo test --manifest-path "$W/Cargo.toml" --offline --locked --release -- --test-threads=2
run 0 rustc --edition 2021 -C panic=abort -O @"$S/rust-link.args" oracle/harvest.rs -o "$S/fvec"
"$S/fvec" >"$S/fvec.txt"
python3 oracle/vectors.py
run 2 "$LASER" test "$S/faultsv.lsrk"
run 2 python3 oracle/mutate.py "$S/faultsv.lsrk" oracle/mutations.tsv
run 1 bash oracle/masks.sh
run 0 bash oracle/limits_rust.sh
run 1 bash oracle/wasm.sh "$S/faultsv.lsrk" faultsv
run 0 bash oracle/disk.sh
run 1 bash oracle/build.sh
run 1 rustc -O --edition 2021 oracle/replay.rs -L "$S" -l static=faults -o "$S/freplay"
run 1 "$S/freplay" "$S/disk.bin"
run 2 python3 -B oracle/disk_vectors.py
python3 -B oracle/disk_mutations.py
run 2 "$LASER" test "$S/diskmut.lsrk"
run 2 python3 oracle/mutate.py "$S/diskmut.lsrk" oracle/disk.tsv
run 0 bash oracle/cuts.sh
run 1 bash oracle/cutbuild.sh
run 1 bash oracle/base_case.sh
run 1 rustc -O --edition 2021 oracle/cut_replay.rs -L "$S" -lstatic=cut -o "$S/cutreplay"
run 1 "$S/cutreplay"
run 0 python3 oracle/cuts.py
# One cut trace (test_sf_cuts_7) needs more than the 5M Pilot steps laser test
# gives and passes with 10M; the stage allows 200M.
run 2 "$LASER" test "$S/cutv.lsrk" --pilot-fuel 200000000
run 2 python3 oracle/mutate.py "$S/cutv.lsrk" oracle/cuts.tsv --pilot-fuel 200000000
bash oracle/extended.sh
# The committed vectors kmutate compares with, replayed with no Rust tree.
run 2 python3 oracle/regression.py
run 2 python3 oracle/mutants.py oracle/audit-mutations.tsv
python3 oracle/evidence.py finish
