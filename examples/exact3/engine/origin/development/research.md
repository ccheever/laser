# Development engine port study

## First slice

The [oracle](oracle/vectors.rs) recompiled the Notes fixture before and after
the opacity edit. The same node traced to line 14 and then returned the
changed-source refusal. K compared the complete encoded plans, with a length
guard before dynamic `eq_at`. The helper has no heap or continuing state.
Seven boundaries and 24 seeded pairs brought the slice to 33 checks on each
arm. Two targeted faults and five generated faults were rejected.

The [first baseline](oracle/first-bench.txt) measures equality only. It
includes the K binding and excludes compilation and plan encoding. Across
13 pairs K's median elapsed change was −38.6%. Resident sizes reached
2,312 KiB on each side. The Rust controls varied even between adjacent
processes on this shared host. These samples establish no shipping advantage.

## Dependency boundary

The production join uses the unchanged engine API types and viewport.
The [order](order) is identical for Pilot, native and Wasm. The engine API's
floating viewport and private constructor need a join. Integer-only record
imports do not help this call. Other vendored files preserve the shared
contract, core engine, plan and style interfaces from the same snapshot
(57ddbe47c). Their owners still hold the opaque objects. Calling a style
helper on a fabricated engine or copying the plan into a second owner would
change those contracts.

The origin snapshot at 9a723f226 supplies clocks and field numbering.
Its planned eo_for_admitted_plan and open session guard have no K bodies
yet. This leaves one local selection rule in [origin.lsrk](origin.lsrk).
`eod_admitted_links` gives Notebook precedence, then adds paging when present.
The admission reader, link constructors and checked selection are dependency
calls. The fourth integration test calls origin directly. Its matching and
mismatching inputs also run through the local `eod_same_session` predicate.
That predicate supplies no runtime replacement for the origin crate.

[Development](development.lsrk) uses the request form from the port guide for
the remaining dependency calls. Each request tag is the continuation for one
synchronous operation. Core engine supplies mapped construction, account
classification comes from the opened collection plan, and Contract supplies
the compile and map operations. Origin owns the selection, the engine, the
running-plan transform and publication after a style read. The StyleRead
callback and StyleTrace values belong to style and its API. None of these
dependencies' implementations are included in this crate's coverage.
The frozen contract and core engine layouts do not yet provide callable K
compilation or live engine callbacks. The adapter borrows their actual Rust
values. No stand-in pretends that a compile, admission or style read succeeds.

The K signatures use scalar tags and exact byte loans. Session, node, property
and the path prefix pass unchanged through the typed binding. Rust's &str
already guarantees UTF-8. The K leaf name and refusal are ASCII. OS path
joining stays on Path, including non-UTF-8 directory names. No K allocation
survives the call. The adapter moves the directory into the mapping callback
and drops the table after the trace. A failure before that trace causes no
publication through style_traced. A style read that returns an error still
goes through origin's publication step.

## Verification limits

The three-arm replay checks the local policy with the results of dependency
calls. It compares the actual encoded plans and changed-source text. The
native overlay additionally compares whole traces, ordered scene rows, page
counts, URLs, original dependency errors and session IDs. The Rust error
containing the randomly named app directory uses `<dir>` for that prefix.
Some invalid typed handles cannot be minted through the public Rust API.
The K protocol tests inject failed completions at every request and check
the constructor tags, refusal order, short buffers, retry and invalid tags.
The Wasm execution covers K and its replay. It does not run an Exact3 engine.

The first expanded Rust harness assumed session 0 could open. It failed at
`examples/eod.rs:174:51` with
`called Result::unwrap() on an Err value: "session or generation is zero; supply nonzero identities"`.
The corrected harness asserts that exact rejection and retains the boundary.
An early attempt to sandbox the whole command also failed with
`development: failed to spawn laser-lean-check: Permission denied (os error 13)`.
The test runner now gets the private temporary mount separately.

## Expanded baseline

[Raw paired samples](oracle/bench.txt) cover 34 pairs, with Notes, altered
Notes and served running plans, seven boundary pairs and 24 generated pairs.
The harness compiles Rust with opt-level 3 and links the release K archive.
It alternates the first arm across 13 rounds after one warmup each. Each
process checks every result on 100,000 passes. K's median paired change
was −37.2%, with quartiles −52.2% and −13.9%. The peak process sizes were
2,384 KiB for Rust and 2,340 KiB for K. These figures include the executable,
vector decoding and process startup in RSS. The timed loops exclude startup.
Both use the same allocated input slices and perform no per-pair allocation.
One Rust control pair measured 156 ms and 53 ms. CPU contention dominates
that pair. This workload cannot establish a benefit for opening or tracing
a whole engine. Shipping Rust stays in place.

## Check development

A hand-seeded path edit initially printed
`{"ok":true,"passed":58,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":2748.085}`.
The mutator replaced both copies of the filename, including the assertion.
It now requires exactly one match in production and replaces only that first
occurrence in the join. The assertion retains the original filename.
