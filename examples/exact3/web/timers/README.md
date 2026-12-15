# Timer and wall clock emitters

This group owns the three crate-private modules below. See [the web plan](../PLAN.md)
for publication and [coverage](coverage.csv) for current evidence. There are
no public exports outside the crate.

| Rust item | K counterpart | State owner |
|---|---|---|
| clock::enabled | web_clock_enabled | Plan lends the selected timer count |
| clock::requirement | web_clock_requirement | K selects the first refusal in plan order |
| clock::action_clock | web_clock_action | K checks decoded instructions and reachable roots. Facts retains the answer |
| clock::cold_origin | web_clock_cold_origin | K compares all timer reads with the cold selection |
| clock::handoff | web_clock_handoff | K writes the ordered index array and deadline transfer |
| clock::wire | web_clock_emit | K owns hook validation, ordering, rows, keys, helper selection, elapsed and origin scripts |
| clock::retire | web_clock_retire | K selects the static retirement text |
| wall_time::SOURCE | WEB_TIMERS_SOURCE | K constant shared with resource selection |
| wall_time::admit | web_wall_time_admit | K validates the row and fields in declaration order |
| wall_time::reads | web_wall_time_reads | K selects fields in lexical order. Facts retains the answer |
| wall_time::row | web_wall_time_emit | K owns defaults, projection, validity checks and gates |
| wall_time::sample | web_wall_time_sample | K emits the sampler, locale search and development lookup |
| wall_time::events | web_wall_time_events | K selects listeners and cleanup |
| turn_work::instrument | web_turn_work_emit kind 0 | K counts and splices the turn hook |
| turn_work::number | web_turn_work_emit kind 1 | K counts and splices the parse hook |
| turn_work::rows | web_turn_work_emit kind 2 | K counts and splices the row hook |

The caller lends immutable plan tables, decoded bytecode, expression results
and UTF-8 bytes for one synchronous call. Only the parent publishes the returned
prefix. Negative lengths discard all scratch bytes. Retry capacity failure
with a larger destination. A domain refusal returns diagnostic bytes with
status 5. No views survive return. The emitted browser code owns the timer
queue, visibility listeners and time samples at execution.

## Running the checks

Source the port environment and run `./check.sh` here. Set `RUST_TREE`
to the pinned Exact3 tree to override the lane copy or, outside a lane,
the port environment's reference checkout. It writes [evidence.json](evidence.json)
and returns a failure if either package fails. Keep Cargo offline. The
workspace copies and all generated bindings live in
`$CARGO_TARGET_DIR/webtimers`. Set `TIMER_PRUNE=1` on a space-constrained
builder to discard the web integration test executables in this scratch
target after each batch. The command retains the logs. With `TIMER_JOBS=1`
one isolated mutation worker runs alongside integration. The mechanism
matrix runs separately from the other Cargo targets and contributes its
last test summary once to the web package totals.

* `./check.sh k` needs no Exact3 sources. It joins the files in [order](order),
  checks the unchanged base 006 files, builds both targets with Lean and
  runs the committed vectors and WebAssembly misuse checks. Keep the
  shared web types, lead oracle helper and base snapshots in the checkout.
* `./check.sh harvest` regenerates [vectors](oracle/vectors.tsv) from Rust.
  The default check compares them without overwriting the fixture.
* `./check.sh generated` compares the native library to Rust on a seeded
  stream and checks that bypassing each of the 15 functions is observable.
* `./check.sh seeds` and `./check.sh audit` test deliberate and sampled
  changes in isolated copies. `TIMER_JOBS` sets the mutation worker count.
* `./check.sh integrate` installs the forwarding modules only in a scratch
  copy. It runs the assigned tests, the routes dependent and the web
  package, including the original in-module tests. Linux runs use the
  lead's offline runner. The static library has no host timer dependency.
* `./check.sh bench` checks byte equality and prints ten alternating pairs
  of optimized Rust and K times for inserting a turn counter in mutation.js.
  See [the raw samples](baseline.json) and [study](research.md).

## Calling convention

A synchronous writer returns its initialized length or -1 for capacity,
-2 for malformed UTF-8 and -3 for an invalid descriptor. Status 0 means
normal output. With status 5 the prefix is the domain error. The reads
entry counts returned field indices. The declaration comments describe
the packed tables. The caller checks u32 offsets on conversion. The
writer uses base_validate, base_find, base_compare and base_digits.
The K handoff writer emits the JSON list of integer indices directly.

The adapter packs the selected Plan view, obtains decoded instructions
and reachable operations from their existing owners, and supplies
expression, gate, key, bake and locale tokens from sibling modules.
It calls K preflight before expression lowering. The plan's existing
Facts object caches the clock bit and the K-selected wall fields.
The Rust types require a BTreeSet there and static string references
for reason and retirement labels. The adapter materializes those
representations and retains the constant source name. The emitted
scripts contain the actual browser work. No job suspends or retains
a borrow between calls.

Scaffolding is excluded from coverage. The adapter has 211 lines,
including 105 lines of input packing. The oracle and runner have 1,194
lines including 454 Rust lines, 541 Python lines, 163 JavaScript lines,
12 K lines for rendering returned field IDs and 24 shell lines.
