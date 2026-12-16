# Session command findings

## Clock walk

The first 16 vectors reconstruct the captured deadline sequence from
state_tests.rs and the explicit seeks from scroll_clock.rs, then exercise
a settle, a different event, a refused seek and a refused firing. Rust
materializes the Turn objects. K updates the time. The release oracle
requires rustc -Cpanic=abort to match the workspace. Its initial link
reported “the crate exact_engine_api requires panic strategy abort which
is incompatible with this crate's strategy of unwind”.

[Raw pairs](bench.json) include one generated binding call per turn.
Both readers borrow 3,584 bytes of inline Turn storage and need no extra
heap allocation by inspection. These counts exclude fixture construction
and the already allocated firing payloads. In the first ten pairs,
200,000 walks took roughly 3 ms in Rust and 8 ms through K. This is a
baseline on a shared machine. It conflates projection and call costs
with arithmetic and provides no evidence of shipping parity.

## Command arguments and close text

Snapshot 007 supplies integer conversion, decimal parsing and output,
Unicode properties and UTF-8 validation. The oracle lifts private
expressions from the pin and records the external request at the file
read or condition compiler. That evidence stops at dispatch. The
first replay failed four dial cases because it lent a nonempty name
when the target was absent. The projection now observes presence
independently. The first Rust harness link for style needed an explicit
StyleChange<String> where the enclosing Op normally infers the type.
The next run passed 444 cases including short output loans on all
four arms. Exact-length successes check every byte.

## Transactions

The lead's SesRequest and SesCompletion records travel by reference in
the generated bindings on this pin. The imported definitions avoid a
duplicate descriptor. The synchronous host lends a single invocation
slot, choosing the operation solely from the current K request. K
orders the initial connection, launch and child reap, checkpoint probe
and undo fallback. The host-open path reads the checkpoint even after
a failure. On a wrong cancellation answer it consumes the URL call.
Stale completions cannot advance the request. The additional private
tests check these paths separately from the external Rust cases.

The first sample allowed deleting the prior-failure check before a
number write and weakening validation of a handle field. The initial
loans were only one byte short, so all earlier fields fit. Added a
one-byte lease buffer and individual malformed handle fields.

## Differential results

The final five files verify on native64 and wasm32 with 158 sites
approved and 19 residual on each. [The command check](evidence.json)
regenerates 648 Rust answers from the pin. Its 760 tests include private
completion checks and output-capacity cases. The optimized and sanitizer
executables, Pilot and freestanding Wasm agree. The unmodified crate
supplies public answers. Private expressions are lifted with
[private.py](oracle/private.py). Their surrounding requests and answer
projections are harness code. A projection of a read or a wait condition
proves which operation was selected. It gives no evidence that K can
issue the operation or compile the condition by itself.

The fixed seed in generated.rs supplies one million trials each for
wait, scroll, clock, ticket, readiness, token dial and a source span.
The text workload mixes generated numbers, extreme exponents, symbols,
Unicode, whitespace and explicit valid words. Some checks use a Rust
primitive directly, including splitting a host name and slicing a str.
The 33 early returns and 33 result substitutions are negative controls
at the generated binding. The harness also checks the set of linked
call sites. The probes do not demonstrate that every production caller
consumes each return value correctly.

The final [mutation ledger](oracle/mutations.json) covers all five files
with seed 37. Four supplied 20 samples each and clock supplied 14.
All 94 were rejected on Wasm. There are no survivors in the sample.
The [joined library](joined.json) links 11 modules with 3,987 Lean
approvals and 2,079 residual sites on each target. Its 763 tests on
each execution path include the command replay and checks on the real
driver failure counts, a presentation number above 32 bits and named
web and iOS families from inspect. Production dispatch still needs
the shared owners in [the lead notes](NOTES.md).

## Native integration and traces

The stock and linked packages have the same digest over every file in
session/tests. Each default run first builds exact-cli. It then executes
the complete unfiltered package and exact-session-host-engine with one
libtest thread. [The report](evidence.json) keeps filtered child
summaries separate, with output for every failing target. Both versions
have two selection failures, a three-versus-four Notes test count,
a diagnostic fixture, the named-host and engine Notes walks, a launcher
wait and four record failures. The 11 names agree. The dependent passes
all 14 cases. An exit code of 101 remains a failing package even when
the other binary failed in exactly the same way.

The separate [Notes](oracle/notes_cli.jsonl) and
[interface](oracle/interfaces_cli.jsonl) transcripts use the built
libtest binaries including ignored cases. The observer sits at the
hard-linked executable path and forwards arguments, bytes and exit
status. It skips schema discovery, keeps all command arguments except
the per-copy checkpoint hash, and compares verdict, turn, finding IDs,
URL, cancellations, texts, close result, applied state and ordered
ticket, method and URL triples where present. The original Rust tests
still check full answers, schemas and equality of live checkpoints.

The first chronological comparison printed `interfaces_cli matches True`
and `notes_cli matches False`. Rows 64–65 and 167–168 exchanged start
order. In walk.rs the main thread answers while a separate thread
waits for the failure. Their start order is unconstrained. The check
preserves the six observed start orders per binary in evidence.json.
It permits only adjacent instances of those exact two commands to be
reported in publication order and requires two passes on turn ten.
All 253 Notes and 1,045 interface actions then match.
[Order controls](oracle/order.py) independently swap the six adjacent
pairs. They accept both legal orders and reject 78 altered, missing,
duplicated or incorrectly reordered observations.

The pin refuses lookup of app.contract:80 before the engine reaches
its token edits. [The continuation](after.json) is a separate experiment.
It first runs the original walk and requires that specific failure at
action 34. It uses the actual checkpoints from this execution, calls
the original private token and typed-edit helpers on the same live app,
replays the remaining steps extracted from walk.rs and calls close.
All 36 subsequent observations agree, including byte restoration and
the diagnostic after close. The first combined build had two scratch
inputs called walk.rs. rustc failed with E0753, "expected outer doc
comment". The supplementary module now uses notes.rs.

A second issue was that support::isolated did not propagate --ignored.
[Direct child runs](hosts.json) require a named result in a new process
for each case. Both builds passed eight and failed two. One fails at
the lookup above, the other at the refused-write seed. The 12 Notes
cases have six passes and six failures, and the 26 interface cases
have 24 passes and two failures. These are supplementary totals and
overlap the default package. See [the failure record](BLOCKERS.md).

## Timing and memory

In the latest ten pairs each side processed 200,000 copies of the
same prebuilt 16-turn input. Elapsed times in milliseconds were
7.13–18.06 (median 11.62) for Rust, 14.75–49.49 (median 29.44) for K
and 4.94–21.51 (median 11.68) for the second Rust run. The ranges measure
sample spread on a busy machine. All sums were 150,000. The linked
path pays for 3.2 million projections and binding calls per sample.
A borrowed turn table and a single K traversal could isolate that cost
once a shared turn pool is available. The 3,584 input bytes are measured
with size_of_val. The zero incremental heap estimates come from reading
both folds. A separate memory pass used ten fresh processes per side, alternating
order. Linux VmHWM after the walks had a median of 2,360 KiB for
Rust and 2,362 KiB for K. Each peak rose by 68 KiB after construction
on both sides. The peak includes startup, input, measurement and loaded
pages. This cannot identify the cost of a single call or count heap
allocations. The large shift from an earlier timed median of 5.12 ms
and 14.26 ms shows the cost of shared-machine noise. The shipping Rust
implementation remains in place.

## Scope of replay

Each of the 12 cases in notes_cli.rs launched the K-linked executable.
Replayed means that the case inputs reached the executable, including
the faults the pin refuses early. No proxy seed that stops at lookup is
credited with proving its later assertion. The separate test-support
files have no independent libtest cases. For interfaces.rs the inputs
are the Feed and Notes specifications, the engine and web walks that
consume them, and the engine mutations. The two anchor panic cases
exercise walk-fixtures.rs before any CLI operation. Other callers of
that file drive host records directly. Some callers of mod.rs test a
Rust socket or proxy without a command. walk.rs is also imported by
session/ios/tests/cli.rs, whose ignored case creates an iOS simulator.
There is no simulator on this Linux host. Those three support files
therefore have no whole-file replay claim.

[The additional web run](web.json) compares the three exact-session-web
CLI tests that use these helpers. Both binaries pass feed_four_rows_web
and notes_four_rows_web. They require 116 and 16 commands respectively.
Each notes_cli_web run reaches 79 commands before failing at the same
unmounted lookup. The standalone host-record tests do not use the CLI.
