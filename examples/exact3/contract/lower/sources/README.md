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
| fetches::check, Lowerer::declared_sources | cl_sources_check, cl_declared_sources own declaration admission, signatures and served restrictions |
| Lowerer::declare_module_sources | cl_declare_module_sources owns used declarations, conflicts, sorted source and module publication |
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

Source the lane environment and run `./check.sh`. Outside the lane
supply `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`,
`RUST_TREE`, `LASER_PIN` and `EXACT3_PIN`. Use the Rust tree at the
published Exact3 pin. The check requires Cargo's offline dependencies,
the pinned Rust toolchain, Node and Python 3. It builds and tests in
`$CARGO_TARGET_DIR/sources-check`. This includes the disposable
`integration` copy, which the check replaces. The actual Rust tree
remains unchanged.

* `python3 -B oracle/join.py` prints the production source without
  reading Rust. The lead supplies the common declarations and
  foundation. The manifests list the extra sources for the group build.
* `./check.sh harvest` prints the pinned vectors. The normal check
  regenerates and compares them byte for byte before running parity.
  It runs the native generated comparison, all replay cases on the three
  Laser test builds and the Wasm exports under Node. It requires a real
  failed test for each change in [seeds.tsv](oracle/seeds.tsv).
* After a normal check, `python3 -B oracle/mutate.py` runs the separate
  kmutate sample of three faults per implementation file. Set
  `CL_FAULTS` to change the sample size. Each focused suite retains
  private-state checks and the relevant Rust inputs. The last sample
  is in [kmutate.tsv](oracle/kmutate.tsv). The default check reports
  this sample separately from the faults it reruns.
* The integration driver links the native library through Laser's
  generated Rust bindings. It runs the two default Cargo suites before
  installing the separate pages, timer and surface test target.
  It records post-call files for reached modules and rejects missing
  module traces. Each marker identifies a module, not a branch count.
* [evidence.json](evidence.json) records commands, approved sites,
  runtime checks, pins and outcomes. [research.md](research.md) records
  failure history, assumptions and limits.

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
lookup, Plan bytecode and builder, extension discovery, and the origin
attachment from the other groups. It walks the Rust enums to construct
input rows and reconstructs the caller's HashMap, BTreeMap, SurfaceType,
Fetch and LowerError values. The Plan and checked generation own the
resulting objects. K gets disjoint writable storage from the caller.
It controls the used extents, indices, explicit stacks and admission.
There is no persistent allocation in these entry points. Traces and
generated bindings are test machinery only.

Only the 1,808 lines of production K in this directory are the group
implementation. The 2,743 vendored lines are dependencies. The oracle
has 2,475 source lines outside adapter/ and the adapter has 1,734,
including projection code shared with the Rust differential. The
eight-line shell launcher, vectors, results and generated build output
are excluded from those source counts. All scaffolding is excluded
from port coverage.
