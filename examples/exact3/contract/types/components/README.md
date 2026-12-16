# Component checking

The four Rust files share 31 K exports. Each name in the middle
column takes the prefix `ct_components_`.

| Rust entry | K entries | What K decides |
|---|---|---|
| closed::select_unexpanded | attr, candidate, closed | Attribute policy, reachability, use count, eligibility and depth |
| uses::check_uses | view, uses, argument | Child scopes and visits, declaration lookup, argument order and type errors |
| uses::check_action_binding, computed_action | binding, computed | Permitted expression shapes and derived targets |
| uses::prefer_call_sites | provisional, prefer | Slot updates, diagnostic precedence and suppression |
| component::derives::Dependencies | dependencies, settle, strict, literal, derive_error | Read order, cycles, refinement and cause locations |
| component::check_component, check_component_with, check_component_expanded | pipeline, duplicates, declare, hides, probe | Phase order, single namespace, conflicts, retries and writes |
| component::first_free, initializer_scope, state_type | free, initial, path, state | Lexical binding, read order, path selection, wrappers and later writes |
| component::action_call, Expansion::checked | curry, expanded | Capture counts, argument requests and scope loans |
| Component handlers and final publication | control, payload, unify, captures, signature | Event payloads, type constraints, shared parameters and source refusals |

## Boundary and ownership

The caller projects well-formed syntax, declaration spans, inferred
types and source names with `oracle/cp_input.rs`. The first slice
contains u32 fields and ranges into the byte slices. Up to three
other byte slices carry names, type renderings and neighboring
diagnostic text. K borrows this data for one invocation. It initializes
the writable words for its stacks, hash tables, marks and edge lists.
The second writable loan receives an ordered result. No pointer or
mutable loan survives return.

The upper 32 bits give a status or selector. The lower 32 bits give
the actual result length. A result of all ones asks for a larger
loan. The adapter discards the partial plan and retries before
publishing a change. Integer selectors in the result use little
endian. In particular the low five bits of a pipeline instruction
name the operation and the remaining bits index its input.

The Rust adapter keeps the caller's existing parsed objects, shared
scope frames, owned type values and sink. It invokes neighboring
operations such as type unification, expression inference, resource
checking and view checking. It performs the requested slot writes
using the frame's copy-on-write representation. The four original
inline tests stay with the adapted module in the test build.

## Replay

Run `./check.sh` with the environment described in the parent
README. It harvests the pinned Rust observations, compares the
committed vectors, runs native, sanitizer, Pilot and Wasm tests,
rejects directed faults and builds the original and adapted
applications. It also checks each suppressed export independently
and compares both implementations over a million generated inputs.

`./check.sh build` accepts an absent Rust tree. `./check.sh audit`
runs the seeded mutation sample. `./check.sh bench` prints paired
timings and separate allocation counts. The parent checker installs
all completed groups together and also replays the vectors directly
against the joined Wasm exports.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 2934 |
| Rust projections | 1025 |
| Rust adapter | 1585 |
| Rust benchmarks | 102 |
| Python | 845 |
| K private probes | 264 |
| Shell | 24 |
