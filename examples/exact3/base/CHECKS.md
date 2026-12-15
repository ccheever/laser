# Replaying snapshot 006

## Base

Start in examples/exact3/base with the environment in the
[README](README.md#reproduction). Supply the toolchain commit as K_PIN
or LASER_PIN and a writable WORK directory outside the checkout.
Use a fresh target for each suite. Cargo builds with the locked
versions offline. Set SERDE_TEST_CARGO_HOME for a required upstream
test rerun. The base tests need no Exact3 checkout.

```sh
export RUSTUP_TOOLCHAIN=1.100.1
export TMPDIR="$WORK" CARGO_TARGET_DIR="$WORK/base/target"
./check.sh
./check.sh bench
./check.sh bench-merge
./check.sh bench-json
rustc --edition=2024 -O oracle/merge_space.rs -o "$WORK/merge-space"
"$WORK/merge-space"
```

Keep the path printed after `scratch` as BASE_WORK. The base runner
prints the package and version if a locked dependency is missing.
The optional upstream suites use the registry copy of serde_json's
own manifest and lock. To populate a missing dev cache, copy that
package directory to WORK and use Cargo's locked fetch there with
CARGO_HOME set to the desired SERDE_TEST_CARGO_HOME. Rerun
`./check.sh upstream` to require those suites alone. The full check
records any missing dev package in the default cache as a skip.
A failed test fails the stage.

The native comparison instruments copies of the generated bindings.
A second run for each public entry returns a default value immediately
from that binding. The runner requires a failed assertion for each
missing call. Timing builds use the original generated bindings.
Generated K in the library is committed. The optional
`python3 -B oracle/ucd.py "$UCD"` checks the four Unicode files
listed with hashes in [research.md](research.md#unicode-18).

## Refresh checks

From the base directory, run `python3 -B oracle/refresh_test.py` with
TMPDIR set to writable scratch. It copies all six sets of K files,
checks the signatures by module, exercises copying twice and tests
the refusal paths. See [adoption](ADOPT.md) for the per-lane command.

## Vector replay on Wasm

Use the complete run above or `./check.sh vector codec json`. Set
BASE_WORK to the path printed after `scratch`. For the three scoped
faults the runner compiles a mutated Wasm module and checks that Node
names the expected failed test. A build failure or unrelated trap does
not count. The positive replays always have to pass.

The runner first tries stock Wasm. This passes on 91ed8193.
The test heap and boundary probe below apply only to older builds
that lack LaserArena. On the specific LaserArena error
it retains `$BASE_WORK/vector/wasm-error`, records the first diagnostic
in evidence.json and adds a test header. [arena_cc.py](oracle/arena_cc.py)
forwards the original flags to LASER_WASM_CC or clang from PATH with
an extra forced include. The header uses the emitted laser_rt.h in
freestanding mode plus its unchanged Arena section and a test heap.
The runner records both hashes. The [Node driver](oracle/wasm.js)
checks release after each test and requires actual heap growth.

For this test configuration run the supplemental boundary probe too.

```sh
node oracle/arena_rollback.js "$BASE_WORK/vector/test.wasm"
```

It calls the two K exports directly with their Wasm32 slice descriptors.
Each accepts exactly 64 KiB. Adding one more element must leave the
previous element intact, report status 4 and allow the next extension.
The 64 KiB limit belongs to this probe's heap. It is independent of
the caller's logical capacity and the hosted runtime's growth limit.

## Math and TOML

Use RUST_TREE at the Exact3 pin for the dependent suites. Run the
integrated checks in scratch copies. This keeps the independent
directories and their recorded evidence unchanged. LIBM_TEST_HOME
can point to the dev cache for the packaged libm tests.

```sh
cp -R libm toml "$WORK/"
mkdir -p "$WORK/math/target" "$WORK/config/target"
CARGO_TARGET_DIR="$WORK/math/target" "$WORK/libm/check.sh"
CARGO_TARGET_DIR="$WORK/config/target" "$WORK/toml/check.sh"
# Stage the original 13-word oracle from the snapshot publication commit.
mkdir -p "$WORK/base006"
git -C "$(git rev-parse --show-toplevel)" archive b6a81e6169d91c39d3323d5f899e74ed0ca6469b:examples/exact3/base | tar -x -C "$WORK/base006"
(cd "$WORK/base006" && CARGO_TARGET_DIR="$WORK/release/target" python3 -B oracle/toml_snapshot.py)
```

Set SCALAR_WORK to the scalar work directory printed by libm.
Use the last command's first output line for TOML_SOURCE. Set TOML_WORK
to the directory containing its fresh evidence.json. It uses the
[snapshot reader](snapshot/006/toml/reader.lsrk) and the 006 dependencies
with the TOML owner's original oracle, Rust tests, adapters and fixtures.
The staging script joins fields with number, adds edge cases, tests both
array-link sites, and isolates the reused-buffer mutation. A stale link
can otherwise cycle inside the broken program. The live 16-word reader uses a different oracle. The archive
step requires the publication commit in the local Git history. The
main base check has no Git dependency.

```sh
CARGO_TARGET_DIR="$WORK/release/target" python3 -B oracle/toml_scale.py "$TOML_SOURCE" "$TOML_WORK"
```

This compares document and sorted order with Rust for three key orders
and four sizes. It times sorted reading, alternating the first build in
each pair. The output columns match [the measurements](oracle/toml006.csv).

## Additional mutations

Run the supplementary check on the three work directories above.

```sh
python3 -B oracle/mutation_replay.py "$BASE_WORK" "$SCALAR_WORK" "$TOML_WORK"
```

It uses `kmutate FILE.lsrk --root DIR --run COMMAND` with seed 1 and
up to 40 trials per file. Each command joins the actual changed file in
the copy with its dependencies and tests. An unchanged control must
pass. The generated base vectors must match [the committed
answers](oracle/frozen006.json.gz). The record file has no mutation
sites. The JSON mutation join includes the entire number module. A
second vector loop forces failure during a partial extension and
checks rollback. The math trials include the owner's branch probes
and additional [rounding decisions](oracle/math_boundaries.py).
These probes supplement public numerical comparisons.

The default command uses laser test. For the recorded supplementary
sweep only, FAULT_PILOT selected [a small driver](oracle/fault_pilot.rs)
linked against the installed compiler's Pilot libraries. It uses the
same fuel and result conventions as laser test. The following build
uses the version of Rust that produced those libraries. All reference
values and benchmarks use Rust 1.100.1. Set the optional variables
before running the mutation command.

```sh
d=$(dirname "$LASER")/deps
rustc +1.97.0 --edition=2024 -C lto=thin -C codegen-units=1 -O -L dependency="$d" \
  --extern laser_syntax=$(echo "$d"/liblaser_syntax-*.rlib) \
  --extern laser_ir=$(echo "$d"/liblaser_ir-*.rlib) \
  --extern laser_pilot=$(echo "$d"/liblaser_pilot-*.rlib) \
  oracle/fault_pilot.rs -o "$WORK/probe"
export FAULT_PILOT="$WORK/probe" MUTATION_JOBS=2
```

See the [trial list](oracle/kmutate.tsv), [per-file summary](oracle/kmutate.json)
and [survivor explanations](mutation-survivors.tsv). A refusal can be
a compile error, trap or failed test. The additional sweep rejects
timeouts and unexplained survivors. The base runner's deliberate
mutations must fail a runtime test.
