# Replaying snapshot 005

The [main runner](check.sh) checks the 17 base modules. Use the
environment in [README](README.md#reproduction) with the pinned
compiler and Rust toolchain. Use an isolated target for each suite.
The base and TOML oracles both create a binary named vectors. Run
the commands from this directory with an empty scratch directory
in WORK, the Exact3 pin in RUST_TREE and both toolchains on PATH.

```sh
export RUSTUP_TOOLCHAIN=1.100.1
export TMPDIR="$WORK" CARGO_TARGET_DIR="$WORK/base/target"
export COMPILER_PIN=$(git -C "$(dirname "$LASER")" rev-parse HEAD)
export LASER_PIN="$COMPILER_PIN"
./check.sh
./check.sh bench
./check.sh bench-merge
rustc --edition=2024 -O oracle/merge_space.rs -o "$WORK/merge-space"
"$WORK/merge-space"
```

The optional SERDE_TEST_CARGO_HOME holds the dev dependencies of the
packaged serde_json tests. Set it to include the five Rust suites.
The base work directory is printed on the line beginning with scratch.
K builds use the committed tables. The optional independent
`python3 -B oracle/ucd.py "$UCD"` reads the four Unicode 18 files
listed with hashes in [research.md](research.md#unicode-18).

## Integrated suites

Run the two checks in copies to keep the owners' evidence unchanged.
Use the Cargo caches with the locked packages, including no-panic
for libm tests and toml-test-data for TOML. Set LIBM_TEST_HOME if the
libm dev dependencies are cached separately. The Rust reference must be
available for the dependent tests. Set RUST_TREE to its absolute path.
An inherited lane environment can reset CARGO_TARGET_DIR in the TOML
entry point, so keep its target separate.

```sh
cp -R libm toml "$WORK/"
mkdir -p "$WORK/math/target" "$WORK/config/target"
CARGO_TARGET_DIR="$WORK/math/target" "$WORK/libm/check.sh"
env -u LANE_ROOT CARGO_TARGET_DIR="$WORK/config/target" "$WORK/toml/check.sh"
```

Read the scalar work directory printed by libm. TOML writes a fresh
toml-* directory beside its target. With these directories in SCALAR_WORK
and TOML_WORK, and the base run in BASE_WORK, replay the new graph
and the additional faults.

```sh
python3 -B oracle/toml_snapshot.py "$TOML_WORK"
python3 -B oracle/mutation_replay.py "$BASE_WORK" "$SCALAR_WORK" "$TOML_WORK"
```

The TOML check first runs the owner’s original vendor graph. The extra
replay then uses the 005 siblings with the same vectors plus the partial
UTF-8 column and exact-capacity checks. A successful run prints the
import, native, Wasm and Lean counts. The integrated reruns are in
[snapshot/005/libm](snapshot/005/libm/evidence.json) and
[snapshot/005/toml](snapshot/005/toml/evidence.json).

## Additional mutations

The replay uses `kmutate FILE.lsrk --root DIR --run COMMAND`, seed 1
and up to 40 trials per file. It stages the original source, joins its
dependencies and Rust-generated tests, and runs an unchanged control
first. The record-only file has no mutation sites. The JSON join in
this supplementary pass uses the complete number module. The vector
test also forces a failed second push to exercise rollback. Math
tests include private decisions with fixed intermediate operands from
[math_boundaries.py](oracle/math_boundaries.py). These tests evaluate
the actual condition on both the original and changed K. They check
routing at rounding thresholds separately from the libm bit comparisons.
The first pass found 92 math survivors. The additional checks leave 17.

The default driver uses laser test. For the reported kmutate sweep,
FAULT_PILOT selected [a small driver](oracle/fault_pilot.rs) linked
to the installed compiler's Pilot libraries. It uses the same fuel,
boolean and integer conventions as laser test. The following build
uses the Rust version that produced those installed libraries. The
reference, test vectors and timings all use Rust 1.100.1.

```sh
d=$(dirname "$LASER")/deps
rustc +1.97.0 --edition=2024 -C lto=thin -C codegen-units=1 -O -L dependency="$d" \
  --extern laser_syntax=$(echo "$d"/liblaser_syntax-*.rlib) \
  --extern laser_ir=$(echo "$d"/liblaser_ir-*.rlib) \
  --extern laser_pilot=$(echo "$d"/liblaser_pilot-*.rlib) \
  oracle/fault_pilot.rs -o "$WORK/probe"
export FAULT_PILOT="$WORK/probe"
```

Run the mutation command after setting the variable. The [full trial
list](oracle/kmutate.tsv) distinguishes refusals from survivors. A
refusal can be a compile error, trap or failed test. The replay rejects
timeouts and new survivors and checks the source hashes in
[the summary](oracle/kmutate.json). Every retained survivor must have an
[explanation](mutation-survivors.tsv). These extra trials are separate
from the deliberately chosen runtime mutations in the main runner.
