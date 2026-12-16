# Indexed sampling

The crate has no local tests. The dependent supplies a generated fixture and a zero-allocation constraint. In the first slice the only available clips code was ID hashing. After the coordinator merge I removed the local curve search, interpolation, Jacobi mean and blending implementation. The joined library now calls ga_curve from game asset and gcx_first, gcx_next, gcx_interpolate and gcx_curve_blend from clips. The normal blend seed is zero. The cursor supplies only indexed 56-byte keys, so there is no allocation or alignment requirement on the EXAR bytes.

## Ownership and evidence

The overlay appends two read-only accessors to the asset module for checked private slices. The adapter loans the caller's repr(C) poses to generated bindings and retains no references. No temporary pose array or callback allocation is needed. The K counters are populated even in optimized builds although release Work has no fields in Rust. This adds work to the K baseline. The port depends on the fixed layout of the asset and math types. A different format requires a new loan contract.

The 48 pair cases cover stale IDs and lengths, nonfinite and negative weights, signed zero and seeded bit patterns. The 69 sample cases use the real dependent fixture generator with three interpolation modes, duplicate palette entries, bad ranges, zero, negative and nonfinite weights and changed length. The vector-only generator clears one track for the two-node linear bake. One case per mode borrows a one-node third clip to test validation before publication. Replay passes a one-node directory extent there because its bytes cannot be read before refusal. Checks compare status, work and output bits including sentinels. Four ignored dependent tests are outside the default Cargo run. The adapter ran the other 99 tests including indexed sampling and the allocation test.

## Authoring

Math, game data, core, asset and clips providers are unchanged copies. The join includes the full upstream game/math/shaders/definitions.lsrk and its shader functions. Snapshot 007 supplies the text provider. The fixed join supplies private helpers and generated definitions, including the transitive provider of gcx_abs from motion. The first verification with the new curves failed certify no_alloc until that provider was present. A nested test cursor failed Wasm Lean cutpoint verification. Using offsets from one row and a separate group loop passed.

The shared clips implementation costs more than the earlier inline sampler on this host. It copies endpoint lanes into generic interpolation and blend inputs even when one curve wins. Launching with comparable workloads and isolating those copies would be the next performance experiment. Correctness and use of shared providers took priority.

## Input boundaries

The private replay supplies a two-word metadata loan for an entry that requires three. It also names joint one in a single-node skeleton. Both must fail before touching a sentinel pose. A blend is reached only with one to three positive finite contributions. The shared provider cannot refuse those exact array lengths and weights.

## Baseline

The workload is 4,000 linear samples of 64 nodes, summing the last rotation w bits. Six alternated release pairs in [oracle/bench.csv](oracle/bench.csv) have equal checksums. The timer covers the workload. Peak RSS covers the whole process including host initialization. Cargo release and optimized rustc are compared with Clang -O3 and contraction disabled. Shared-machine timings are descriptive.

| Engine | Median ms | Range ms | Peak RSS range KiB |
|---|---:|---:|---:|
| Rust | 46.99 | 39.85–57.19 | 9984–10752 |
| K | 110.14 | 106.69–120.99 | 9984–11520 |

## Recorded checks

[Evidence](evidence.json) records 117 Rust comparisons in 2 groups. Optimized native, forced sanitizer checks and Pilot agreed. Node passed both WebAssembly groups. The matching three-arm receipt records 17 refused source mutations. Lean approved 780 sites with 515 residual sites on each target, including the joined providers. Residual sites retain runtime checks. The package has no local tests. Clips passed 99 tests and ignored four. No ignored result counts toward parity.

## Generated comparisons

The seeded run compared 3,000,006 results across 3 operations. Inputs are shared across related operations. [The generator](oracle/generated.rs) defines the grammar and seed. [The run log](evidence.json) lists per-operation totals, the entries reached by the original integration suites and the test binary used to reject each of 2 skipped calls.


## Adapter result controls

The unmodified tests and generated comparisons run first. An additional scratch binary builds the original Rust body and the adapter together. For each binding, [the control](oracle/answers.py) observes the successful call, changes one scalar or output buffer and requires a different public result or a failed reference assertion. A second run catches the changed operation and returns the original Rust scenario result. The control must reject this fallback even though the completed K call was observed. Each process selects exactly one binding from the same instrumented build.

This proves dependence on the selected output for the exercised inputs. It does not show that every individual output field is consumed. The original workspace checks integer overflow in both development and release. The standalone Rust comparisons also enable overflow checks. Timing results omit the trace and fault hooks.
