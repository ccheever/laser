# Walk study

## Cell progression

The reference uses cell count equality to select a direct, clamped byte
index. That branch can rewind a stale hint. On other flows a forward scan
stops at the first cell starting at or after the target. K requests one
byte offset at a time, so the adapter need not flatten the paragraph or
retain a table. This exchanges foreign calls for constant storage.
The 156 cases include offsets inside a UTF-8 sequence, the terminal byte,
past-end hints and a seeded sequence. The adapter originally converted
the cursor and target to u32 before calling K. This could reject an
otherwise valid usize. Thirty-six additional comparisons exercise wide
values through both native entry points and K replay. The K return now
keeps the cursor separate from the continuation flag. Changing either boundary comparison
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

The [audit run](bench.json) measured 1,230,625 ns Rust, 3,476,583 ns K
and 1,271,583 ns for the Rust repeat. K was slower in all 11 pairs.
The median paired increase was 179.23%, with a range from 108.74% to
248.14%. The same 16-byte peak appeared in all three memory rounds. The workload uses a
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
that field before the lookup exposed the missing write. The audit reran the three changed files using the
committed vectors on Wasm first. Eleven changes survived the first
pass. Tests for run exhaustion, signed zero, the paint fallback and the
private scanner now catch six. The remaining five preserve the result
on reachable states. See [mutation-survivors.tsv](mutation-survivors.tsv).
The new sweeps refused 115 of 120 faults with no timeouts. The unchanged
retained visitor kept its earlier 40 of 40 with the original input
manifest and compiler pin. Its current tests and proofs ran again.

For each of ten native entries, the negative binding first skips the
call, then in a separate process corrupts a successful return. A stock
fallback that masks the changed answer would make the latter control
fail. Both controls require a specific injected marker and a failed test.
The three-arm controls also change 31 K expressions. The coordinator
owns the independent review rung.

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
- After splitting the panic details, the first replay reported
  `test_te_walk_private_scan` failed on all three arms. The internal
  refit helper now returns detail 36 for a missing line. The test
  checks that detail and separately requires status 3 at the ABI.
  Both stock and integrated probes also caught the same malformed
  provider panics with zero callbacks.
