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
| clock::handoff | web_clock_handoff and web_clock_handoff_wide | K writes the ordered index array and deadline transfer |
| clock::wire | web_clock_emit | K owns hook validation, ordering, rows, keys, helper selection, elapsed and origin scripts |
| clock::retire | web_clock_retire | K selects the static retirement text |
| wall_time::SOURCE | WEB_TIMERS_SOURCE | K constant shared with resource selection |
| wall_time::admit | web_wall_time_admit | K validates the row and fields in declaration order |
| wall_time::reads | web_wall_time_reads | K selects fields in lexical order. Facts retains the answer |
| wall_time::row | web_wall_time_emit and web_wall_time_emit_wide | K owns defaults, projection, validity checks and gates |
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

Source the port environment and set `RUST_TREE` to the pinned Exact3
tree, or use the environment's `EXACT3_BASE` default. Run `./check.sh`
in this directory. It writes [evidence.json](evidence.json)
and returns a failure if either package fails. Keep Cargo offline. The
workspace copies and all generated bindings live in
`$CARGO_TARGET_DIR/webtimers`. Set `TIMER_PRUNE=1` on a space-constrained
builder to discard the web integration test executables in this scratch
target after each batch. The command retains the logs. With `TIMER_JOBS=1`
one isolated mutation worker runs alongside integration. The mechanism
matrix runs separately from the other Cargo targets and contributes its
last test summary once to the web package totals.

* `./check.sh k` needs no Exact3 sources. It joins the files in [order](order),
  checks the unchanged base 007 files, builds both targets with Lean and
  runs the committed vectors and WebAssembly misuse checks. Keep the
  lead oracle helper and base snapshots in the checkout.
* `./check.sh harvest` regenerates [vectors](oracle/vectors.tsv) from Rust.
  The default check compares them without overwriting the fixture.
* `./check.sh generated` compares the native library to Rust on a seeded
  stream. It also tests 35 adapter boundary cases and checks all 15
  entries for both early returns and substitutions of the Rust result.
  The probe records each expected K export in the generated test binding.
* `./check.sh seeds` and `./check.sh audit` test deliberate and sampled
  changes in isolated copies. `TIMER_JOBS` sets the mutation worker count.
  The full check retains the prior turn sweep with its compiler pin when
  the turn source and all its input and answer rows still match.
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
For the wide handoff function each pair of u32 words gives the low and
high halves of one unsigned value. For a wide wall row the high word is
a separate argument and the original descriptor holds the low word.
The narrow entry points still accept their original descriptors.
Slice lengths, byte positions and actual array indices remain u32.
The adapter cannot transfer a single input or output larger than the
addressable u32 slice range.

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

Scaffolding is excluded from coverage. The adapter has 212 lines,
including 105 lines of input packing. The oracle and runner have 1,433
lines including 617 Rust lines, 603 Python lines, 179 JavaScript lines,
12 K lines for rendering returned field IDs and 22 shell lines.
