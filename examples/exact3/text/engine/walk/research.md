# Walk study

## Cell progression

The reference uses cell count equality to select a direct, clamped byte
index. That branch can rewind a stale hint. On other flows a forward scan
stops at the first cell starting at or after the target. The standalone advance function requests one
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

The caller lends the immutable PreparedCore for one synchronous walk. K holds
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

The original compact adapter over the walk module shares stock producers with
the Rust control. At 100 repetitions of four offers per sample, the first
11 paired release medians were 1,192,875 ns Rust and 3,253,708 ns K with
a 1,183,250 ns Rust repeat. Peak requested heap above the prepared state
was 16 bytes on both paths. Memory ran separately with the engine's
allocator meter. That compact build had no allocation entry points in its C output.
Stack use and RSS are unmeasured. The run includes repeated ABI crossings
for dependency reads. Attribution to any one cause needs profiling.
The comparison does not support shipping a replacement.

The earlier audit run measured 1,230,625 ns Rust, 3,476,583 ns K
and 1,271,583 ns for the Rust repeat. K was slower in all 11 pairs.
The median paired increase was 179.23%, with a range from 108.74% to
248.14%. The same 16-byte peak appeared in all three memory rounds. The workload uses a
single prepared plain paragraph. It cannot establish the cost of
contextual shaping, cancellation or the full renderer.

The [new run](bench.json) includes the storage session, the cell and
break copies on each probe and the adapter's style flags. Over 11 pairs,
medians were 1,936,250 ns Rust, 7,053,291 ns K and 2,097,041 ns Rust
repeat. K took longer in all pairs. The median paired increase was
222.95% with a range of 85.19% to 449.23%. Peak additional requested
bytes were 16, 5,457 and 16. The separate memory run meters the Rust
allocator and the native owner. A longer untimed paragraph exercises
arena growth because the short input fits the inline buffer. The session
itself still has a cost. Reusing a prepared projection could remove
repeated copies. These measurements cannot isolate that effect.

## Integration and limits

The driver keeps its twelve choice words and scalar progress records.
The generated owner binding runs beside it under the lead's compact ABI.
Session zero holds dense cells, columns and compact breaks, one lease,
a refit ticket and visited IDs. Source endpoints can reference distinct
fragments. A mapped column keeps their original order. Compact breaks
have no saved lookahead or restart. K reads prepacked safety words and
searches logical cluster keys, including at RTL edges. The prepared
producer supplies the raw trim bounds. The K job consumes plain prefix
bounds through the paint end cursor. The plain header excludes places,
positions and discretionary hyphens.

The caller retains the full core and invokes its closure. Selection and
paint supply their own typed jobs. Walk never receives an IsolatedShape
directly. Its wait ticket matches the LineJob poll to the starting cell.
The owner closes both holds and cancels pending work on unwind. The
optional arena.lsrk consumer checks rollback for retained lines. The
native binding passes the current line directly to the callback.
The input boundary is prepared numerical data. No raw UTF-8 parser,
text grammar or source lexer is part of this row.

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

For each of ten compact entries and nine storage methods, the negative binding first skips the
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
  The lead switched to counting newlines. All nine assignments now pass.
- After splitting the panic details, the first replay reported
  `test_te_walk_private_scan` failed on all three arms. The internal
  refit helper now returns detail 36 for a missing line. The test
  checks that detail and separately requires status 3 at the ABI.
  Both stock and integrated probes also caught the same malformed
  provider panics with zero callbacks.

## Published interfaces and controls

Only owner.lsrk changed the K program in this pass. Its native driver
checks 156 stock offset cases, all 256 cell tags, independent source
positions, break coalescing, empty and long safety keys, invalid styles,
bad dimensions, repeated delivery, pending and cancelled jobs, stale
replies and saturating height. The driver links once against each new
owner implementation. The harness checks the generated Rust signatures
before translating the source-specific C symbol prefix. All 41 builds
including the control linked. The final sweep refused 38 of 40 with
no timeouts. Both survivors affect only unobserved hyphen state in a
plain prefix. The four earlier manifests cover 155 refusals out of 160
on the same compiler. The check verifies the receipts and the unchanged
K and vector inputs. See [all seven explanations](mutation-survivors.tsv).

- The owner ABI refused an editable record argument with
  `owner methods take named values, slices or edit slices`. Fixed-size
  replies use length-checked edit slices. LSR1003 rejected reading
  visit.count alongside an exclusive edit. A local ID precedes that
  edit. LSR0105 required consuming the cancellation result.
- The Rust crate rejected the generated wrapper with
  `usage of an unsafe block`. Linking the generated module as its own
  rlib preserves the crate's unsafe code lint.
- `te_driver_trace` failed its `data.as_slice() == include_bytes!(...)`
  comparison when phase 22 recorded the normalized trim. The tape now
  preserves the raw provider response and independently checks the
  trimmed output against the reference bounds. No vector changed.
- The first native sweep control failed with `Undefined symbols for
  architecture arm64` after a symbol prefix change. A later mutant
  with `lo<=hi` stalled on a cluster search. Both runs were discarded.
  The empty-key test now runs first and catches that mutant immediately.
- The first memory link failed with E0463 on exact_text. The metered
  build uses a separate Cargo configuration and the same rlib name.
  The counter check then failed with `left: 0, right: 1`. The longer
  warm-up verifies the meter before resetting it for the short case.
- The first archive stopped at `ValueError: production sources missing
  from joined program: ['itemize/buffer.lsrk']`. Walk adds the missing
  owner to the in-memory file list for this join. See [NOTES.md](NOTES.md).
