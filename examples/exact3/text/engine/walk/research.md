# Walk study

## Cell progression

The reference uses cell count equality to select a direct, clamped byte
index. That branch can rewind a stale hint. On other flows a forward scan
stops at the first cell starting at or after the target. K requests one
byte offset at a time, so the adapter need not flatten the paragraph or
retain a table. This exchanges foreign calls for constant storage.
The 120 cases include offsets inside a UTF-8 sequence, the terminal byte,
past-end hints and a seeded sequence. Changing either boundary comparison
failed replay. The pin supplies layout units and base 007 integral math
through the engine vendor tree. No private dependency copy was needed.

## Scan and line driver

The loan of PreparedRef ends on each synchronous adapter call. K holds
the request phase, serial, search interval, choice counters, run hints,
prefix totals, vertical bounds and publication state. The scan asks for
only one offset or dependency operation per transition. It calls
selection's te_candidate directly. The group build also stages the landed
prepare, paint and selection adapters. The lead's joint stage installs
those adapters once.

Twenty-one additional fixtures compare stock line ranges, tags, metrics
and cursor movement against a recorded exchange with the other groups.
The input tape carries their actual replies and a signature of the request
indices. It never supplies the walker's result. Each run computes the
outputs again in Rust, replays the exchange in K and checks that a new
live adapter trace equals the assembled vector. This separates a bad
answer from a change in request order. The signature is a diagnostic
checksum and can collide. Exact range fields are compared individually.

## Measurement

The standalone adapter over the walk module shares stock producers with
the Rust control. At 100 repetitions of four offers per sample, the first
11 paired release medians were 1,192,875 ns Rust and 3,253,708 ns K with
a 1,183,250 ns Rust repeat. Peak requested heap above the prepared state
was 16 bytes on both paths. Memory ran separately with the engine's
allocator meter. No allocation entry points occur in the emitted walk C.
Stack use and RSS are unmeasured. The run includes repeated ABI crossings
for dependency reads. Attribution to any one cause needs profiling.
The comparison does not support shipping a replacement.

After moving the closing-edge allowance into the K request, the retained
[run](bench.json) measured 1,306,542 ns Rust, 3,321,375 ns K and 1,250,042 ns
for the Rust repeat. K was slower in all 11 pairs. The median paired
increase was 154.12%, with a range from 124.10% to 456.00%. The same
16-byte peak appeared in all three memory rounds. The workload uses a
single prepared plain paragraph. It cannot establish the cost of
contextual shaping, cancellation or the full renderer.

## Integration and limits

The reference's single-call locals fit in fixed records and twelve
choice words. Direct K record arguments make the bridge easier to
inspect than a single packed buffer. Provider reads still cost one
call per request. There is no measured case for changing the language
from this trial. A future performance experiment could pass the prepared
arenas directly and batch read-only requests.

The ABI takes a synchronous closure. The K consumer in arena.lsrk can
instead keep ranges, with lease checking and rollback on a failed visitor
append. Its tests cover stale, empty and full storage. The Rust bridge
uses the immediate closure and does not exercise this optional retained
history. Cached glyph safety, shaping tickets and paint trims remain
behind their producer APIs. The sharing boundary for a K-only paragraph
is wider than the current ABI join. See NOTES.md.

The extra recording of the five original tests compared 33,025 ordered
ranges, 3,707 walk calls, 4,071 block measurements, 244 solver calls
and 3,974 targets reported by the counting and widening shapers. This
larger corpus comparison runs natively. The three-arm and Wasm replays
use the focused recordings, including 21 complete exchanges. The full
Unicode data files required by four ignored conformance tests were
absent. The checked-in samples ran with the ordinary suite.

## Failure checks

The first sweep left 16 of 120 changes alive across the three portable
files. The arena sweep left another six. Adding exact ties, rejected
upper bounds, cursor exhaustion, stale hints, per-run bounds and a failed
append in metrics mode caught the behavioral changes. One earlier
arena test already had the expected predecessor in its reply. Clearing
that field before the lookup exposed the missing write. The final four
sweeps refused 158 of 160 changes with no timeouts. Both surviving
comparisons are equivalent on the full domain. See
[mutation-survivors.tsv](mutation-survivors.tsv).

The runtime controls suppress one entry at a time in a second binding,
then run the same probe. Each of the ten was observed before the
injected error stopped the probe. The three-arm controls independently
change 31 K expressions. They do not measure the probability of a missed
bug. The independent review rung belongs to the coordinator.

## Problems found during the port

- The first Rust link rejected repeated borrowing of the optional
  shaper with E0502 and E0499. The adapter now keeps the trait object
  lifetime independent of each short-lived loan.
- During initial capture, reading driver.bin before recording the stock
  answers produced FileNotFoundError. The check records before replay.
- A prototype left the extra walk_trace.rs in scratch between runs.
  Cargo reported `test result: FAILED. 0 passed; 4 failed; 1 ignored`
  and `called Option::unwrap() on a None value` for its absent capture
  directory. The extra probe now unlinks its file on exit and the check
  cleans up an interrupted capture. A clean rerun passed.
- The cross-group inventory reported `AssertionError: .../text/engine/src/bidi.rs`.
  See NOTES.md. The group checks and the combined Lean build passed.
