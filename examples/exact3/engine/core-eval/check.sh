#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source oracle/env.sh
export CARGO_PROFILE_RELEASE_LTO=false
python3 oracle/base.py | tee "$S/base.log"
printf '%s\n' "${K_PIN:-${LASER_PIN:?}}" > "$S/compiler-pin"
rustc --version > "$S/rust-version"
source oracle/build.sh
if [[ ${1:-} == build ]]; then exit; fi
: "${RUST_TREE:?}"
python3 oracle/proofs.py
if [[ ${1:-} == bench ]]; then
  python3 oracle/harvest.py
  source oracle/run.sh bench
  exit
fi
"$LASER" test "$S/redirect.lsrk" --target=native64 2>&1 | tee "$S/redirect-parity.log"
python3 oracle/share.py --check
"$LASER" test shared/eval_example_test.lsrk --target=native64 2>&1 | tee "$S/shared-eval.log"
"$LASER" test shared/redirect_example_test.lsrk --target=native64 2>&1 | tee "$S/shared-redirect.log"
rustc --edition=2021 -O oracle/debug_table.rs -o "$S/debug_table"
"$S/debug_table" > "$S/debug_ranges.lsrk"
cmp debug_ranges.lsrk "$S/debug_ranges.lsrk"
source oracle/collect.sh
python3 oracle/corpus.py
# The published shared API against Rust, through the vendored files only.
python3 oracle/shared_cases.py "$S/shared-cases" "$S/ref/vectors/shared.bin" | tee "$S/shared-cases.log"
"$LASER" test "$S/shared-cases/cases_test.lsrk" --target=native64 2>&1 | tee "$S/shared-replay.log"
# The stock crates' own suite is the control for every other suite.
python3 -B oracle/suite.py run stock "$S/../rust" -- \
  cargo test -p exact-core-eval -p exact-core-data --offline --locked --no-fail-fast
CE_FIELD_TRACE="$S/reference-fields" python3 -B oracle/suite.py run rust-tests "$S/ref" -- \
  cargo test --offline --locked --tests --no-fail-fast
source oracle/run.sh
"$LASER" verify "$S/ce.lsrk" --target=native64 --lean > "$S/verify.log"
python3 oracle/replay.py text number quadratic rem lists record bounds wire calls routes traps marks debug link "fmt-*"
"$LASER" test "$S/replay.lsrk" --target=native64 2>&1 | tee "$S/replay.log"
cp "$S/counts.json" "$S/replayed.json"
python3 -u oracle/mutate.py | tee "$S/fault.log"
python3 oracle/guards.py | tee "$S/guards.log"
source oracle/adapter/control.sh
source oracle/adapter/run.sh
cmp "$S/reference-fields" "$S/linked-fields"
source oracle/adapter/settings.sh
python3 oracle/evidence.py
