# caltrain/data in Laser K

Target interface at the Exact3 pin. See coverage.csv for what is implemented and verified.

| Rust surface | K counterpart and owner |
|---|---|
| Station (id, name, zone, lat, lon, offset_min), STATIONS | ct_station and immutable string table |
| DAY_START_MS, DEFAULT_LOCATION | CT_DAY_START and station 6 coordinates |
| distance_m | ct_distance, synchronous scalar result |
| Caltrain, Default, DataSource::app_id, canvas_surfaces, draw_2d, query | stateless ct_query and ct_draw own validation, sorting, schedule, widget, metadata and reply publication |
| map::train_progress, draw | ct_progress and ct_draw issue ordered commands to the caller's canvas |

Calls borrow inputs synchronously. A caller lends storage, publishes only successful
output and discards unpublished work on a trap. The host owns OS handles and closes them.
Indices are u32 and portable byte totals are u64.

Set RUST_TREE to the pinned workspace and supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR. Run ./check.sh for evidence or
./check.sh bench for raw paired samples. Run ./check.sh build to build K
without RUST_TREE. The integration gate additionally uses Cargo, rustup,
Python 3, clang and Node.js. The generated inputs are in oracle/vectors.txt.

## Scaffolding

The adapter includes the station constant declarations. The check rebuilds
the original caltrain app against the adapter and executes its ten tests.

The Rust reference and benchmark total 620 lines. The adapter totals 287 Rust
lines. The shell, Python, Node and K test helpers total 469 lines. All of
these counts exclude generated vectors and bindings.

## Portable math

The Rust math oracle in oracle/math uses libm 0.2.16 offline. The platform
comparison is separate in evidence.json. Finite test outputs use exact
bits including signed zero. The platform probe treats two NaNs as equal.
The nonfinite application inputs exercise the original validation paths.

## Mutation replay

Run the following from the crate root for each implementation file,
substituting its name for FILE. The command builds the joined K and runs
the committed vectors and private tests in the temporary copy. The full
check also regenerates the vectors and runs three native arms.

```sh
kmutate FILE.lsrk --root . --run 'python3 oracle/replay.py' --max MAX --seed 2 --out "$TMPDIR/FILE.tsv"
```

MAX is every condition and arithmetic fault kmutate can seed in the file
plus 30 constants. The resulting samples, one per implementation file,
are kept under oracle/kmutate. They were taken before the tests that now
refuse their survivors. To reapply every survivor and timeout to the
current source, run `python3 oracle/recheck.py oracle/kmutate/*.tsv`.
It finds each fault again by class, line and text, so it does not depend
on the seed. It exits nonzero when a fault still passes and
mutation-survivors.tsv gives no reason the changed program is the same
program. Its last output is oracle/rechecked.tsv. A Node time limit
refuses a nonterminating mutant. The vendored base, libm and Markdown
files are shared copies and are not mutated here.

The seven samples ran under compiler 91ed8193, before Update 6 of
COMPILER.md. The recheck in oracle/rechecked.tsv ran under 335a4d45.

## Archived checkout

Set LASER_PIN or K_PIN from the compiler environment. Run `./check.sh`
with the pinned Rust tree. The check compares freshly harvested vectors
with oracle/vectors.txt. All generated files including evidence.json
and vectors.txt go under `$CARGO_TARGET_DIR/app-caltrain-data/`.
Copy those files back only after reviewing a deliberate refresh.
The check never rewrites this checkout. `./check.sh build` needs no
Rust tree or Cargo artifact. `./check.sh bench` measures peak child RSS
in KiB with Python resource usage and prints paired elapsed times.

The public adapters check lengths before conversion to u32. The ABI
also checks each slice length. An out-of-range count fails explicitly
at the adapter boundary. The standalone limits test exercises the last
representable count and the first rejected one without allocating 4 GiB.
The native, sanitizer, Pilot and Wasm runs use the normal compiler output.
Afterwards oracle/trace.py adds counters to a separate copy of the
generated C test unit and checks that every application K function ran.
This measures function entry and does not establish full branch coverage.

The portable query oracle compiles the original Rust modules in scratch
with distance_m delegated to the locked Rust libm helper. The platform
comparison, original tests and dependent use the pinned sources. The
all-scalar check compares the snapshot 006 lowercase table with Rust.
