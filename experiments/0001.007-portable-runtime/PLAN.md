# Portable runtime experiment plan

Written before timing (2026-10-20). This is a bounded implementation experiment,
not Laser compilation, full Laser semantics, a production runtime, or an iOS test.

[confirmed] The user authorized this experiment through the orchestrated task.
[observed] Repository context: foundation is empty; root LLP 0000 and target
contract LLP 0001.004 are Draft. Their lockstep/trap/boundary questions motivate
this experiment; they impose no implementation gate. The parent owns the RFC.

## Hypotheses and decision limits

[inferred] Wasm interpreted by wasmi is the first provisional investigation if
it executes these workloads correctly, supports the explicit replacement policy,
and its costs are intelligible. A custom interpreter might improve small-module
costs but this tiny ISA cannot establish a permanent ISA choice. Heavy host
crossings should cost more than batching. No x86 result proves iPhone or browser
feasibility, store policy acceptance, security, or application performance.

Real arms: Rust native, wasmi 0.46.0 (no JIT), generic register bytecode in Rust.
Try rquickjs 0.11.0 (QuickJS, no JIT); if unavailable record the missing arm.
All capability calls enter the same precompiled Rust function. The bytecode
instruction stream contains arithmetic, branches, loads/stores and calls; no
opcode represents a whole workload. No machine-code patching is performed.

## Inputs and samples

Seed 1007 drives deterministic ordering; test input seeds 1, 1007, 65521.
Four workloads: integer branch/loop; event reducer with 64 bounded state slots;
host-heavy and batched calls with matching result. Every timed call processes
4096 events with a fresh zeroed designated state. v2 changes reducer increment
from 1 to 2. Thirty measured samples per arm/workload, five warmups; arm order
is shuffled independently each round with deterministic generator seed 1007.
Known fixtures and an independent Python reference check outputs and state.

## Definitions

Steady execution includes clearing the 64 slots and invoking one workload on a
prepared instance; engine construction, artifact parsing, and instantiation are
excluded. Preparation samples separately time artifact validation/translation,
instantiation and first call. Wasmi engine is shared across prepared instances;
QuickJS runtime construction, if present, is included in preparation. Native
preparation has no dynamic loading and is labelled accordingly. Times use
monotonic clocks; report raw nanoseconds, medians and nearest-rank p95.

Replacement pause includes preparing candidate, schema/API checks, copying only
64 designated integers, and committing a generation update; body replacement is
separate from migration (schema migration is refused). Failed candidates must
leave old code runnable. Generation tokens fence stale callbacks in shared host
policy; this is not an engine-specific guarantee. No arbitrary heap, thread,
closure, async-frame or external-effect migration is attempted.

Raw and gzip payload sizes are separate from shared runner executable footprint.
Linux process VmHWM is coarse combined-runner peak RSS, not per-engine memory.
Optional process startup is a separately measured fresh-process first call.
All correctness checks precede recorded timings. Corrupt/truncated bytecode,
checked overflow and bounds traps are tested; validation is no security proof.

## Bounds and reproducibility

Use expo-build-1000 only, isolated lane directory, CARGO_BUILD_JOBS=4, no system
installs, clones, unrelated worktrees, or background processes without PID
records. Build dependencies and target cache remain remote; source, Cargo.lock,
raw records, generated tiny payloads, versions and SHA-256 manifests return here.
No new CI check. The recorded commands reproduce generated artifacts and run.

## Amendment after exploratory run, before final timings

The initial WAT used out-of-line checked arithmetic helpers. A second run
inlined equivalent widened checks, exposing strong lowering sensitivity.
Both exploratory runs and original helper payloads are retained. The generator
recreates the original with `FIRE_WASM_HELPERS=1`. A preinstalled clang 18 /
wasm-ld optimized C-to-Wasm control is added as a fifth arm (`wasmi-clang`),
using the same engine, algorithms and checked operations. This is a lowering
control, not a second engine or Laser compilation. No engine tuning is attempted.
Main-arm 30-sample/5-warmup protocol remains unchanged. The final report must
show both Wasm lowerings and avoid attributing lowering effects to an ISA.
