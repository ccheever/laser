# exact-js-ibex-compile in Laser K

Experimental port of `js/ibex-compile/src/lib.rs`. The Rust source is the oracle.
The table fixes the intended interface before implementation. See coverage.csv
for what has actually been demonstrated.

| Public Rust item | K counterpart | Ownership |
| --- | --- | --- |
| `compile_module(module_name, source)` | `jic_compile_module` | Caller lends UTF-8 name and source. K runs app admission before selecting TS by suffix, requesting a namespace and constructing the result. |
| `BundleInput<'a>` | `JicBundle` | The caller retains the immutable source for the lifetime of the admitted byte range. K checks and publishes the range. Bindings do not survive admission. |
| `BundleInput::admit(source, range, bindings)` | `jic_admit` | K checks source, range and each local in order. It ignores public aliases and publishes nothing on failure except the first fault. |
| `compile_bundle(module_name, input, range)` | `jic_compile_bundle` | K compares the optional range against the admitted one before requesting a JavaScript namespace. The source stays borrowed. |
| `PACKAGE_MAX_FUNCTIONS` | `JIC_PACKAGE_MAX_FUNCTIONS`, `jic_package_max_functions()` | K constant. Only the graph uses this larger budget. |
| `compile_module_graph(entry, modules)` | `jic_compile_module_graph`, `jic_resolve` | Caller lends ordered names and sources. K skips app admission and selects the first exact match, with ES module, app package, side effects and no injected globals. |

Portable offsets and lengths are u32. Rust range endpoints arrive as u64
and are checked before narrowing. Each call has one publisher. K owns scratch
layout, ordering, errors and output extents. The caller provides the backing
storage and drops it on trap. Unpublished scratch has no meaning after a call.
The result carries js/api's Ibex format or the first RuntimeFault with its
UTF-8 payload. No mutable global state.

## Measurement plan

Measure successful bundle admission including source and local scans, range
validation and result checks. Alternate release Rust and native K in separate
processes on identical input batches. Report raw elapsed nanoseconds, peak RSS
and a Rust repeat for noise. No shipping or parity decision follows.

## Current compiler boundary

The adapter in `oracle/adapter` calls K at run time. It lends slices, retries
short workspace, retains the original source, looks up the source at the row
K selected and constructs the public Rust types. A build probe reads the
constant limit from K. The adapter has no Rust compiler fallback.

`jic_lower` recognizes a subset of single-module ES and TS. It emits compact
IBC v2 for empty exports, one nonnegative signed 32-bit constant and some
one-parameter functions. The latter include length and scaling, a guarded
loop, a captured counter, a shaped result and string interpolation. K writes
atom references, pooled strings, instruction operands, exception records,
function tables and source positions into caller storage. These paths can
run through any of the three compilation APIs subject to admission and
language options. No import traversal or general JS compiler is available.
Unsupported inputs leave status 6 outstanding. The adapter surfaces this
as an explicit unsupported-fragment error. This differs from the Rust API
on those inputs. See research.md for bounds and evidence.

## Running the checks

From this directory run `./check.sh` with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and the pinned Rust toolchain
selected. Set RUST_TREE to the original Exact3 workspace if it is not a
sibling named rust. Cargo uses offline locked dependencies. Python 3, a C
compiler and Node are required. The script builds the archive and bindings,
regenerates the oracle vectors, compares the committed TSV, replays K,
tests Wasm, applies targeted mutations and runs generated comparisons and
the Rust adapter tests. Build products, logs and fresh evidence.json land
in `$CARGO_TARGET_DIR/jic`. The checked-in evidence is a copy of that file.

* `./check.sh build` only needs K and the vendored files.
* `./check.sh replay` runs the three builds against committed vectors.
* `./check.sh bench` prints seven paired samples and writes bench.json
  alongside the evidence. Each process admits the same 20,000 bundles.
* Reproduce a sampled sweep for each implementation file with
  `kmutate FILE.lsrk --root . --run 'python3 -B oracle/mutate.py' --out PATH`.
  The all-in-one check keeps deterministic targeted seeds as its fast gate.

## Size accounting

There are 864 handwritten implementation lines in five K files, plus 3,017
lines of unchanged dependencies. Scaffolding accounts for 186 lines in the
Rust adapter and 1,286 lines in the harness, including the shell driver,
Rust oracle, probe, generator, Python drivers, K replay, C size check and
Wasm runner. Data, documentation and generated bindings are excluded.
