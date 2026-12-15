# Response to the two clock audits

The later audit numbers appear first below. The earlier report is
AUDIT-2. I kept both rows partial while repairing the findings.
The old implementation passed 55/62 on the expanded replay. All three
arms failed the same minimum, wrapping weekday, two unordered deadline,
NaN payload and two shortened-zone checks. The old Unicode copy also
failed a separate 0/1 test before the refresh.

## Live time results

- **F1 and AUDIT-2 F1.** A clean node ticks only on a true due <= now
  comparison. The Rust stage vectors include NaN on either side. At
  5,000 ms followed by NaN the text remains 00:05, the deadline stays
  at 6,000 ms and the second turn reports no change. The unordered
  deadline and equality seeds reject the old comparison and a strict
  boundary.
- **F2 and AUDIT-2 F2.** Epoch and offset keys now compare all NaNs
  alike and distinguish signed zeros. Different offset NaN payloads
  retain a 3,601,000 ms deadline after a backward turn to zero. A
  dedicated seed restores raw payload inequality. Result NaNs in the
  snapshots compare by class.
- **F3 and F4 A/B.** The stage replay now passes both encoded contexts
  to K. Python no longer supplies the change decision. Rust records
  epoch-only and offset-only changes including 12:00 AM to 2:00 AM
  at offset 120. Two mutations drop one field at a time. F4 H is
  equivalent at 2^64 and is documented in mutation-survivors.tsv.
- **F9.** The reported slash ambiguity is reproducible in the stored
  shape and reservation. After UTC/0/0 shortens to UTC the two-digit
  shape persists across a zero-hour and one-hour turn. K compares
  the new reservation prefix with the old slash-delimited string.
  The replay compares shape and raw reservation bytes. Additional
  inputs distinguish 2.5 from 2.50 and exercise a prefix extending
  into the previous numeric suffix. The prefix and growth mutations
  check both retention and replacement.
- **AUDIT-2 F5 and F7.** A two-slot minimum now checks recovery from
  a first NaN and both orders of signed zero. Four new frame values
  straddle 0x8000000000000401. The minimum, signed-zero and sticky-bit
  seeds exercise these boundaries.

## Failure and cost

- **F5 and AUDIT-2 F3.** All base copies match snapshot 006, including
  the libm license. oracle/vendor.py compares the bytes with the
  newest snapshot. The K case test checks U+A7DD and U+0277 in both
  directions. `./check.sh unicode` compared both operations for every
  scalar with rustc 1.100.1, passing 2,224,128 mappings.
- **F6.** The runner now times out a whole command and its descendants.
  I verified a sleeping child raises TimeoutExpired. The mutation
  driver also limits execution to five seconds. The private stall
  probes exercise both lost counter precision and zero interval.
  Rust's nonprogressing loop has no return value. K retains the guard.
  Step status 5 maps to ActionError::ClockOutOfRange. The gate error
  path has a separate trap mapping.
- **F7 and AUDIT-2 F7.** Checked K staging signals the day overflow
  and signed negation overflow. The adapter raises the same debug
  messages as Rust. A separate optimized Rust oracle compares 45
  calendar, wall, relative and duration cases. The date at offset
  1e30 starts with Tuesday. This also exposed and fixed a missing
  minus sign for the wrapping absolute value of i64::MIN.
- **F8 and AUDIT-2 F4.** A digital search tree, leaf promotion,
  swap removal and six stable byte passes replace the quadratic
  shifts. The generated BTreeMap comparison checks 1,048,576 updates
  with slot reuse, explicit erasure, ancestor pruning and publication.
  The raw timings in baseline.txt include 4,000 before and after,
  plus 65,536 with the new implementation.

## Calling K

**F10 and AUDIT-2 F6.** In the scratch probe only, the generated
bindings log successful K returns after the FFI call. Each module has
a required set of returns. A separate copy of the original Rust live
module runs the identical probes, returns the same answers and must
fail the missing-call check. All 16 early returns must independently
change an answer. The integration stage restores the generated bindings
and unmodified tests. Stock and adapted Cargo targets are isolated.
See evidence.json for the actual traces and commands.

The two modules still use the host session for owned backing memory and
external callbacks. Rust supplies TimeContext carrier traits, including
Debug and PartialEq, and the boot diagnostic's Debug text. The adapter
cannot pass a combined locale and zone longer than a u32 slice. The
group does not claim complete Rust ownership transfer or rung 3.

## Additional mutations

The first seed-41 pass exposed eight surviving changes in live_time
and one in format. Added tests cover a suffix that crosses the old
zone boundary, stale index bytes on an empty store, duplicate ids,
the already-sorted fast path, copying an active candidate, zero-sized
output, a removal without capacity, an unchanged tag and the lower
date-format boundary. The survivor ledger distinguishes historical
equivalences from the current sample. Only current sample rows can
satisfy the exact-set comparison in oracle/survivors.py.

The fresh run rejected all 40 live, 40 timer and 40 formatter mutations.
No mutation timed out. The five private guards and loan probes passed
on the three test arms. See [mutations.json](mutations.json) and
[the full report](REPORT.md) for the pin and integration outcome.
