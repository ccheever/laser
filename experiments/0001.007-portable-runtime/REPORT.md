# Portable execution experiment report

[inferred] Carry an existing no-JIT engine and an actual product slice to the
next device experiment. Wasm interpretation is a viable candidate; this screen
does not justify a custom permanent ISA or establish a reason to replace an
existing JavaScript host. The faster Wasm lowering reverses the hand-written
kernel comparison, while custom bytecode remains faster in host-heavy tests.
Representation, lowering, and host crossings must be investigated separately.

[observed] This is a real run on one Linux x86-64 AMD EPYC 9454 machine
(`expo-build-1000`, hostname `expose-builder-pixel`), using Rust 1.93.1,
wasmi 0.46.0, QuickJS-NG 0.11.0 through rquickjs 0.11.0, and clang/wasm-ld 18.1.3.
The table/raw arm ID `quickjs` denotes that QuickJS fork. The engine version
comes from the bundled `quickjs.h` macros recorded in metadata.
It is not Laser compilation or Laser language conformance. No browser or iPhone
was tested. Neither wasmi nor QuickJS is a performance ceiling for its format.

## What ran

Four synthetic workloads each process 4096 events, three input seeds, and
64 designated integer state slots. Native Rust, generic register bytecode,
hand-generated checked Wasm, optimized C-to-Wasm, and JS source run the same
integer recurrence and produce identical result/state/host-call counts against
an independent Python reference. JS source is loaded into QuickJS; no raw
QuickJS bytecode is delivered. wasmi translates Wasm to internal interpreter
instructions eagerly and never generates native machine code in this harness.
The C-to-Wasm control uses clang -O3 and the same wasmi engine as hand Wasm.

The native capability is one unchanged, precompiled, non-inlined Rust function:
`3 * value + count` with checked arithmetic. Every interpreted host call enters
that function. Heavy calls it 4096 times; batch accumulates values locally and
calls it once with the count. Their results agree. The reducer updates the
bounded slots and calls the same capability for each event. The integer loop
uses input-dependent multiplication, XOR, branch and masks. Arithmetic is signed
32-bit checked before explicit masks; Wasm's default wrapping is not silently
substituted. Rust black boxes and validated results keep native work observable.

The custom format has a header and fixed 8-byte instructions: constants, move,
checked add/multiply, AND/XOR, comparisons, branches, indexed load/store, host
call and return. No instruction runs an entire workload. Its ISA is only this
small integer subset; the interpreter has a per-call fuel bound. It does not
implement functions, allocation, strings, ownership, exceptions or Laser types.

## Execution results

[observed] Thirty measured samples per cell after five warmups, shuffled by
seed 1007; each sample starts with zeroed state. Times include state reset,
export/function lookup and invocation, and exclude runtime preparation. Seeds
1, 1007 and 65521 rotate across samples. Values below are median and nearest-rank
p95, in microseconds for a whole 4096-event workload.

| Arm | Workload | Median µs | p95 µs |
|---|---|---:|---:|
| bytecode | kernel | 98.66 | 104.34 |
| bytecode | reducer | 141.36 | 147.57 |
| bytecode | heavy | 102.11 | 109.23 |
| bytecode | batch | 98.66 | 106.91 |
| native | kernel | 7.10 | 7.27 |
| native | reducer | 24.96 | 25.10 |
| native | heavy | 24.94 | 26.94 |
| native | batch | 7.15 | 7.49 |
| quickjs | kernel | 1845.05 | 1865.50 |
| quickjs | reducer | 3670.81 | 3721.06 |
| quickjs | heavy | 2334.20 | 2360.85 |
| quickjs | batch | 1857.74 | 1881.86 |
| wasmi | kernel | 219.13 | 227.08 |
| wasmi | reducer | 476.87 | 486.37 |
| wasmi | heavy | 374.26 | 385.62 |
| wasmi | batch | 219.52 | 224.60 |
| wasmi-clang | kernel | 50.33 | 54.29 |
| wasmi-clang | reducer | 293.79 | 301.22 |
| wasmi-clang | heavy | 213.16 | 218.16 |
| wasmi-clang | batch | 50.41 | 55.44 |

[observed] Optimized Wasm heavy/batch is 213.16/50.41 µs with matching output;
custom bytecode is 102.11/98.66 µs; native is 24.94/7.15 µs. This isolates a
practical batching effect, but the delta is not a universal per-call ABI price:
loop code, engine dispatch and optimization also change. Host counters include
4096 versus one call and are recorded in every raw sample.

[observed] The initial out-of-line checked-helper WAT gave a kernel median
696.72 µs. Inline checked WAT gave 235.20 µs in the second exploratory run;
final inline WAT is 219.13 µs. Optimized C-to-Wasm is 50.33 µs, faster than
custom bytecode's 98.66 µs in that workload. The exploratory raw records and
original helper payloads are retained. `FIRE_WASM_HELPERS=1` recreates the
original helper WAT; its bytes are the auditable source snapshot. This large
reversal demonstrates a lowering confound, not a discovered Wasm limit.
QuickJS still uses ordinary JS checked helper functions and Number checks;
no optimized JS emitter or second JS engine was tested.

## Lifecycle, payload and memory

[observed] Median / p95. Preparation includes warm-cache artifact file reads,
validation/translation and instantiation; it excludes first invocation. The
shared wasmi Engine already exists. QuickJS preparation includes its own runtime
and context creation, source parsing/bytecode compilation and top-level setup.
Bytecode preparation reads/validates all four programs and creates zeroed state;
its separate instantiation column is zero by definition. Native preparation and
replacement only initialize/switch preinstalled Rust behavior: neither measures
native dynamic loading or native OTA delivery. Fresh-process wall time includes
Python process creation, process exit and pipe collection, plus first kernel;
it is not a cold-disk or mobile startup measurement.

| Arm | Preparation µs | First call µs | Replacement µs | Fresh process ms |
|---|---:|---:|---:|---:|
| native | 0.11 / 0.17 | 7.12 / 7.24 | 0.17 / 0.25 | 1.15 / 2.16 |
| wasmi | 68.01 / 96.98 | 218.97 / 225.76 | 44.46 / 77.02 | 1.61 / 3.04 |
| wasmi-clang | 71.69 / 114.75 | 50.34 / 58.33 | 110.08 / 115.37 | 1.43 / 2.90 |
| bytecode | 31.66 / 55.71 | 98.69 / 103.70 | 27.99 / 29.78 | 1.29 / 2.71 |
| quickjs | 241.90 / 254.82 | 1861.95 / 1937.56 | 283.50 / 302.59 | 3.50 / 5.11 |

Detailed validation/load, instantiate and first-call distributions are in
`generated/summary.csv`; raw nanoseconds are preserved. Replacement includes
candidate load/preparation, copying 256 designated bytes, generation commit,
and dropping the old engine instance. It excludes application quiescence waiting,
network download, authenticity verification and arbitrary migration.

| Complete v1 workload set | Raw bytes | Gzip bytes |
|---|---:|---:|
| Hand Wasm module | 1663 | 416 |
| Optimized C-to-Wasm module | 1191 | 635 |
| QuickJS JS source module | 811 | 448 |
| Four bytecode files, summed | 1064 | 605 |

Gzip is deterministic Python gzip (`mtime=0`); bytecode gzip is the sum of four
independently compressed files, without cross-file deduplication or a bundle
container. Wasm/JS each contain all four workloads, plus their test helpers;
bytecode files each contain one workload. Tiny payloads differ in helper/export
metadata and are not representative application size estimates. No transport
manifest, signature, standard library or full Laser semantics is counted.

The stripped combined Linux executable is 4,427,472 bytes. It includes native
baseline, both interpreters, QuickJS, JSON handling, WAT parser/generator and
harness. It is not an individual engine footprint, minimum mobile embedding,
or an OTA payload. No per-engine linked footprint is established. Combined
process VmHWM/VmRSS was 6400 KiB at the end: a coarse Linux high-water mark
including all arms, allocator retention and coexistence during replacement,
not isolated engine allocation or transient per-replacement peak. The remote
build directory was 137,165,065 bytes, below the 3 GB bound. Initial dependency
build completed in 25.47 s; final incremental build in 1.07 s, with at most four
Cargo jobs. No system install, clone or unrelated worktree mutation occurred.

## Correctness and replacement boundaries

[observed] Each arm passed 24 result/state/call-count fixtures (two versions ×
three seeds × four workloads). v1-to-v2 replacement changes the reducer increment
from 1 to 2. A continued v2 run after copying designated state agrees with a
separate Python continuation fixture. Failed schema and API checks leave the
old state, generation and callable old code intact. Dynamic-arm truncated
bytecode/Wasm and syntactically malformed JS candidates fail fallible preparation;
old code remains callable. Generation-1 callback tokens are rejected after the
successful generation-2 commit.

These properties belong to the shared single-threaded host `Slot` policy.
Schema/API numbers are trusted host metadata stand-ins, not authenticated module
manifests or proof of ABI equivalence. Wasm function export types and bytecode
header/instruction bounds are additionally checked. The callback token test
models a generation fence; it does not exercise OS callbacks, retained host
pointers, engine closure reclamation or concurrent callbacks. Candidate startup
has no irreversible host effects here because the capability is pure. A real
loader needs a policy for candidate initialization effects and quiescence.

All bytecode prefix truncations and corrupt magic/opcode/register/jump fixtures
are rejected. VM checked add/mul and out-of-bounds load/store fixtures return
errors; Wasm exported overflow helpers and a linear-memory out-of-bounds load
trap; QuickJS checked helpers and an invalid state index throw. Native checks
exercise the same Rust checked-arithmetic and bounds primitives, not a faulting
native workload with demonstrated recovery. The harness catches interpreter
errors but does not establish uniform Laser trap scope. Wasm linear memory has
64 KiB (hand module) or 128 KiB (clang); its bounds are not the 64-slot logical
state bounds. The valid reducer masks its index on every arm.

[observed] The custom validator is a prototype, not a security proof. Memory,
fuel and resource policies differ across arms; malicious host-call inputs or
arbitrary hostile code were not tested. No arbitrary heap, async frame, active
stack, resource ownership or schema migration is attempted. Schema migration
is refused rather than conflated with body replacement.

## Interpretation limits and next work

[inferred] The plan's initial “correct and intelligible cost” condition is too
weak to select a product representation. The interpretation is narrowed here:
this is a synthetic interpreter/lowering/boundary screen. Existing engines
already execute replaceable portable modules with this narrow host policy;
there is no evidence here requiring a new ISA. Next, take an actual reducer or
application module, its native capabilities and representative retained state
to a real target, with product latency/size budgets declared before measurement.
Wasm and the product's existing JS host remain candidates. App review policy,
iPhone execution permissions, signing, browser integration, real closures and
full Laser semantics are separate unresolved questions.

The machine was shared, CPU frequency was not pinned, there was no core affinity,
and samples span one short run. p95 is descriptive, not a confidence interval.
Input seeds change but workload shape and state capacity are tiny and fixed.
The native implementation uses runtime kind dispatch; clang can specialize its
four exported wrappers and prove away checks. Hand WAT, compiler-generated Wasm,
Rust op dispatch and JS helpers are distinct lowerings. Results do not generalize
to strings, allocation, GC, parsing, suspension, threads, OS SDK calls or games.

## Reproduce and audit

From this directory on Linux with Rust/Cargo, Python 3, clang + wasm-ld supporting
wasm32, and network/cache access for the locked Rust dependencies:

```sh
bash src/run.sh
```

This runs the actual checks and all measurements, overwriting primary raw
results; use an isolated directory to preserve this record. No Node benchmark
or JIT result is substituted for interpretation. The exact clang flags and
bounded build commands are in `src/run.sh`; generator and independent reference
are `src/generate.py`; generic interpreter is `src/bytecode.rs`; execution adapters
and shared loader are `src/engines.rs` and `src/main.rs`.

`Cargo.lock` fixes dependency resolution. `raw/metadata.json` records UTC,
hostname, CPU/memory/disk, compiler/linker versions, dependency tree, linked
libraries, executable size, and SHA-256 hashes for source and payloads. Raw
results are `raw/runner.jsonl` and `raw/startup.jsonl`; derived values can be
recomputed with `python3 src/summarize.py`. `raw/exploratory-helper/`,
`raw/exploratory-inline/` and `raw/pre-review/` retain earlier runs, explicitly
excluded from final summaries. Original helper WAT/Wasm is under
`generated/exploratory-helper/`. PID records and build logs are under `raw/`.
No process was killed. The parent task owns repository checks and the RFC.

### Comment-only review verification

After the primary timing run, review requested two precise LLP references in
`src/main.rs` for shared replacement policy and measurement boundaries. No
executable logic changed. `raw/pre-review-source-sha256.json` preserves all
original source/executable hashes and primary result hashes. Removing only those
two comment lines reproduces the original main source hash. The primary raw
samples and reported numbers remain unchanged. A fresh locked build and full
runner verification passed; its separate output and build log are under
`raw/comment-only-verification/`. Current `raw/metadata.json` describes the
commented source and rebuilt executable. The verification timings are excluded
from the report and generated summaries.

[observed] Independent [Sol review](../../llp/reviews/0001.007-portable-runtime.code-sol.md)
and [Grok review](../../llp/reviews/0001.007-portable-runtime.code-grok.md)
of the same frozen code/report packet returned no material findings. The Grok
artifact distinguishes the completed retry from a first invocation that
returned only an intention to review. Separately, the parent recomputed all 50
summary rows from the primary raw records: sample counts, medians and p95
matched. Review does not expand the claims or limits above.
