# Contract lowering · sources

The synchronous interface follows [PLAN](../PLAN.md). The caller lends a
checked syntax and type generation and disjoint output and work slices.
Text ranges use UTF-8 byte offsets, ordinals are u32, CL_NONE is absent.
K chooses rows and order. The job owns the buffers, commits the indicated
prefix on success and drops scratch on return. A failed capacity request
discards unpublished output. The entry and expression groups supply the
builder, checked scopes and expression code. No pointer outlives a call.

## Interface and ownership

These are the group interfaces. [Coverage](coverage.csv) records the
highest passed rung. Names in the right column are the K owners.

| Rust module and item | K operation and state |
|---|---|
| root_names::first, slots | cl_root_names_first, cl_root_names_slots build first-declaration indices, state before mutation |
| fetches::Fetch (method, url, origin, params, headers, body, document, pointer, paging, secret) | ClFetch in the frozen schema, cl_sources_check builds the request, ordered diagnostics and paging |
| fetches::header_secrets | cl_header_secrets owns ordered secret ranges and originating line indices |
| fetches::send_using | cl_send_using owns statement selection including nested calls and optional command sends |
| fetches::check, Lowerer::declared_sources | cl_sources_untyped, cl_sources_check, cl_declared_sources own declaration admission, signatures and served restrictions |
| Lowerer::declare_module_sources | cl_declare_module_sources owns used declarations, conflicts, sorted source and module publication. cl_sources_substitute extracts owner and scheme. cl_sources_options builds the options shape name |
| module_sources::mark_compiled_effects | cl_mark_compiled_effects owns substitute selection and edits |
| Lowerer::resource_args | cl_resource_args owns resource order, keep and scope decisions, argument, gate, page and context requests |
| Lowerer::lower_pages | cl_lower_pages owns page checks and request sequence |
| SurfaceType | ClSurfaceType tags 0–11 in order Number, String, Enum, Bool, Unit, Option, List, Record, NestedRecord, NestedList, Action, Unknown. cl_sources_checked owns expansion and payload order |
| Lowerer::surface | cl_surface owns call form, signature capture, argument compilation order and publication |
| Lowerer::timers, sequences | cl_declare_timers, cl_sequences own action selection, intervals, options, defaults, gates and sequence rows |
| tools::SKIPPED, RUN | cl_sources_command classifies immutable command names |
| Lowerer::tools | cl_tools owns root and condition checks, reachability, first refusal and row order |

Run `./check.sh` in the environment in PORTING.md. The benchmark
`./check.sh bench` compares RFC 6901 acceptance on the same mixed set of
UTF-8 strings with valid and invalid pointer syntax.
Time alternating batches of both optimized implementations, retaining raw
nanoseconds and process peak RSS. No parity inference from shared-host times.

## Running the checks

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR`, `RUST_TREE`, `K_PIN` (or `LASER_PIN`) and `EXACT3_PIN`
in the environment. Use the pinned Rust checkout and toolchain with
the Cargo dependencies available offline. Node and Python 3 are required.
The launcher disables Cargo release LTO so the standalone Rust drivers
can link native objects on macOS and Linux. It checks all four private
base files and the five used from the lead against the newest published
snapshot, currently 007. Snapshot matches go to standard error so that
the harvest remains a TSV stream.
The normal run replaces the disposable `integration` copy in
`$CARGO_TARGET_DIR/sources-check` and writes fresh `evidence.json` there.
It leaves the checkout unchanged. The lead also runs a copy under the
target directory with its evidence removed. That copy receives a fresh
report only after a successful check.

* `./check.sh k` verifies and builds the K library without `RUST_TREE`.
  It writes the native archive, ABI and a Wasm build with a pointer
  export under `$CARGO_TARGET_DIR/sources-k`. `python3 -B oracle/join.py`
  prints the production source. The lead supplies the common declarations
  and foundation.
* `./check.sh harvest` prints Rust vectors. Every full run compares the
  regenerated vectors byte for byte before running the native generated
  comparison, three-arm replay and Wasm exports under Node. Each of the 20 changes
  in [seeds.tsv](oracle/seeds.tsv) must cause an actual failed test.
  The timer API returns an integer result or a diagnostic, including
  the Rust spelling of NaN. No floating-point NaN payload is an output.
* `python3 -B oracle/mutate.py` runs the kmutate campaign independently.
  It builds the Pilot driver offline from the current Laser checkout.
  Each fresh group copy joins its own source and committed vectors
  with the staged foundation. The driver runs relevant cases and
  private tests under Pilot. The default sample is 40 faults per
  implementation file. Set `CL_FAULTS` to change it and `CL_JOBS` for
  concurrency. Unexplained survivors and timeouts fail the run.
  Results go to `$CARGO_TARGET_DIR/sources-mutation/kmutate.tsv`.
  Pass implementation stems as arguments to select a subset.
* The normal check validates the [sample](oracle/kmutate.tsv), its
  [equivalence notes](mutation-survivors.tsv) and the [per-file hashes
  and pins](oracle/kmutate-inputs.json). Changed source or focused
  replay text requires a fresh sweep in a full checkout with kmutate
  on PATH. The check compares all selected seeds and outcomes, excluding
  elapsed time. It records the rerun list and the compiler used for
  each file. An unchanged checkout can validate the sample even in the
  lead's reduced stage. After a successful refresh, copy the new
  `kmutate-inputs.json` from the check output to `oracle/` alongside
  the sample and copy the new `evidence.json` to the group root.
* The integration driver links the native library through Laser's
  generated Rust bindings. It runs both default Cargo suites before
  installing the extra test target. The same probes run against the
  unmodified Rust library. The driver compares refusal IDs, messages
  and spans. In scratch it instruments the bindings after successful
  K calls. Each of the 34 host entries must run. The driver then reruns
  a traced test binary for each entry, returning a default before that
  foreign call. The control must reach the bypass, exit with test failure
  and name at least one failing test. K calls four other exports
  internally, namely `cl_sources_checked`, `cl_sources_command`,
  `cl_sources_readonly` and `cl_sources_walk_message`.
* [evidence.json](evidence.json) records commands, site counts, pins
  and outcomes. [research.md](research.md) records failure history,
  assumptions and limits.

## Data ownership at the boundary

The synchronous entry points operate on columns of borrowed ranges,
indices and scalar tags. They never retain Rust objects. The API comments
give field order. In particular `cl_sources_check` returns the number of
ordered issues, each with a reason, line ordinal and two operands. A
successful request returns method and body tags, text ranges, origin
length, paging and secret data followed by ordered header indices.
`cl_sources_link_message` operates on the same type display spellings
the caller supplies to the type checker. The return value of
`cl_resource_args` counts pairs of operation and operand. A terminal
refusal can follow earlier operations. The caller stops at the first
operation that fails.

K chooses the ordered names, effects and work. The Rust bridge provides
the job's expression compiler, type resolution and unification, scope
lookup, checked Ty display and Debug strings, Plan bytecode and builder, extension discovery, and the origin
attachment from the other groups. It walks the Rust enums to construct
input rows and reconstructs the caller's HashMap, BTreeMap, SurfaceType,
Fetch and LowerError values. The Plan and checked generation own the
resulting objects. K gets disjoint writable storage from the caller.
It controls the used extents, indices, explicit stacks and admission.
There is no persistent allocation in these entry points. Traces and
generated bindings are test machinery only.

The group implementation has 1,830 lines of production K. The
2,787 vendored lines are dependencies. The oracle has 3,657 source
lines outside adapter/ and the adapter has 1,829, including projection
code shared with the Rust differential. The shell launcher, vectors,
results and generated build output are excluded from those source
counts. All scaffolding is excluded from port coverage.
