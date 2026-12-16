# Vulkan walk findings

## What ran

The four model profiles below use the pinned Rust alphabet, transition
model, visit and count_states. For each prefix visit starts again at the
root. The count and set of reached states agree with the independent
recursive enumeration before adding continuations. State counts in the
table include continuations. Abandonments count paths, including those
with an unarmed fence. The five witness paths per profile run separately.

| Fenced | Images | Order | Depth | First events | Prefixes | Compound calls | States | Abandonments |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| yes | 3 | 0,1,2 | 2 | 280 | 70,154 | 512 | 699 | 1,090 |
| no | 3 | 0,1,2 | 2 | 266 | 60,760 | 418 | 707 | 414 |
| yes | 2 | 1,1,0 | 2 | 275 | 65,452 | 483 | 752 | 1,046 |
| yes | 64 | 63,0,63 | 1 | 1,012 | 1,012 | 0 | 48 | 5 |

The two three-image profiles exercise the fenced and busy starts. The
two-image order forces immediate reuse. The one-step 64-image run checks
the high fence bit and the larger creation alphabet. None is a device
probe. The [model](oracle/model.rs) compares only the available K operations.
It evaluates recovery admission and idle release against the pre-call state
and records each typed result in order. Successful reconstruction must
use the proposed generation. Changes of a used current chain within one
generation must retain that revision in the retired slot. On a present,
the pending bit of the affected image and the held acquisition come from
the Rust state. The boundary supplies the queue class independently.
Held, completed and failed flight queries use the original Rust reap
method with the queue owner's scripted context. They are separate loans
derived from the busy flag and dealt result. The remaining Rust state
in the digest is a future comparison target.

In total, 883,076 comparisons ran natively. The 437 distinct calls plus
guards and the pending worker trace passed 44 tests per Laser arm and
44 Wasm tests. The worker uses the pinned thread, deadline and receiver
against scripted ash. Its seven operations include timeout, retention,
late delivery and collection. The Rust simulated-signal guard also ran
in isolation. Its rejection belongs to the Rust lifetime checker.

## Ownership and omissions

The [portable production overlay](oracle/integrate.py) replaces acquisition,
enqueue classification and fence/retention outputs, extent validation,
the generation admission and increment, and the fault publication prefix.
The original blocking sample checks each answer, native return, surviving
handle, generation, window size, fence mask and idle coverage. Its 171
sequences and the 978 image-order sequences passed. Corrupting any one
of the five K results failed the original blocking sample. The idle-only
driver probe captures the pending bit after idle, lets Rust refuse early
destruction and compares after the real wait in the double.

The walk group publishes no production implementation. No vendor snapshot
or local replacement for an Exact3 dependency is needed. K imports the
lead's rows unchanged and joins present, queue and the submit operation
in scratch. Rust retains the oracle, windows and ledger, acquisition
resources and host effects, physical diagnostics and full closure/recovery.
The overlay loans up to 256 serials at once. K selects the publishable
prefix of each chunk until the queue empties or a serial blocks. The
bounded loan keeps the slice length representable for any Rust queue.
This test cannot establish allocation behavior of the final K queue.

## Refusals and fallback checks

The original 12 tests still pass in five builds that restore a single
Rust body. The runtime log rejects each missing call. Conversely, a
call that always discards K's answer would leave the blocking sample
passing when we corrupt the returned result. All five corruptions
failed that sample. The driver probe now records its vector from the
successful run before the negative control.

Three further tests run first with the original modules and then with
the overlay. A live device at the last generation gets the live error.
A lost device there gets the exhaustion error. Neither rejection changes
the generation or loss. Recovery from one below the limit succeeds.
A three-slot acquisition catches the original panic text and verifies
unchanged slots, no pending image and no driver calls. Pending reuse and
an exact completion then succeed. A 513-entry fault queue verifies
reply order at both chunk boundaries, through the first blocked entry
and up to the maximum serial threshold.

The 48 Wasm checks include short and long loans, invalid native points,
oversized words, flags and status values. A malformed shape or point
returns contract status 4. A well-shaped request with a malformed scalar
returns operation status 3 before any writes. The point contract takes
precedence over a malformed flag. Inputs keep the original 32-bit Vulkan
result bits, including negative results.

## Remaining physical work

The macOS crate gate lists zero physical tests. Native image order,
rendering, waits, validation, actual releases, real idle-worker teardown
and the missed-settle panic remain unverified. The model inputs for
credit, stale resize, use after timeout and retained-window seeds do not
exercise their physical executor mutations. The physical tests and the
Linux gpu-census dependent need the lead's integrated queue. No rung 3
claim follows from the portable overlay.

## Timing and memory

[First run](oracle/bench.csv) and [repeat](oracle/bench-repeat.csv) each
exclude one warm pair. Seven alternating pairs each classify one million
results, with ten result cases and both fence flags. Each uses optimized
Rust and K in separate executions of one binary. All checksums agree.
Median elapsed times in the first run were 1,581,291 ns Rust and 2,118,583
ns K. The repeat gave 953,208 ns Rust and 2,088,417 ns K. Median peak RSS
was 2,162,688 bytes for both arms in both runs. RSS includes the process
and harness. The benchmark includes the K loan and generated binding.
The reference classifier can inline. The first run has substantial
variation. The [archive preparation run](oracle/bench-audit.csv) used
the isolated library and repeated the same seven-pair protocol. Median
times were 767,209 ns Rust and 1,926,709 ns K, with 2,162,688 bytes
median peak RSS for each. K was slower in all three runs.

## Negative controls and friction

The original check failed with FileNotFoundError for vulkan_present/prefix.
The lead's history API takes a scratch path, so this check supplies its
own. The archived present sweep retains its original compiler identity.
One driver overlay inherited compare! calls without the macro. Restoring
the original present.rs isolated the probe. A failed negative comparison
triggered “panic in a destructor during cleanup” on the live fence.
Recording before the wait and asserting afterwards removed the second
panic. Staging the queue excerpt required importing std::io::Write in
the nested module for the trace. The local benchmark module was renamed
after Python found the lead's bench.py first.

K required the published record field order and rejected an unused import.
The graph build prints a different Lean summary than the single-module
build. The first Wasm invocation left probe.wasm in the working directory
and the Node reader reported ENOENT. The build now runs in scratch.

The first 40-change sweep refused 33. A pending index mutation survived
because two output sentinels both held 77. Distinct 77 and 88 sentinels
exposed the fault. The previous sweep refused 34 with six unused
metadata changes. Adding width checks and refusal tests changed the
sample. The new sweep refused 39 of 40 at the fast Wasm stage. One
[change](mutation-survivors.tsv) to unused context metadata also passed
the full native replay. The checker stopped at
`assert recorded == result["equivalent"]` until that result had been
reviewed and the ledger updated. All nine targeted owner mutations
failed named Wasm assertions. The present sweep retains pin 2f0700f0.

A contract combining a length check and a slice read failed with
LSR0107, “contract expression cannot discard a call or checked read”.
A helper checks the full-width point before conversion. The first
standalone build parsed the graph format on a single-module result
and raised AttributeError on a missing match. The runner now handles
the two Lean report formats separately. See [evidence](evidence.json)
and the [K-only run](k-only.json) for commands, pins and counts.

The first archive comparison passed both checks and preserved all 622
Vulkan files. The full evidence byte comparison differed at line 264.
Only the Cargo executable hashes varied with the scratch directory.
The command log now uses $BUILD_ID for that part of the path. The
runner still executes the exact path Cargo reports.
