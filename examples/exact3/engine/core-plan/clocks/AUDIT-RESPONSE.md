# Clocks audit response

## Shared interfaces after review

The lead published the three requested providers at 9103dc16d5.
The live clock now imports shared/context.lsrk and
shared/presentation.lsrk and uses the session's immutable page bank.
Separate split offsets distinguish equal slash-delimited strings.
The K cursor checks the slot generation and preserves failed replies.
The [new binding sweep](bindings/sample.json) refused 12 changes and
left four equivalent initializers recorded in mutation-survivors.tsv.
The original production fragments and replay inputs are unchanged.

The timer now calls shared/boot_error.lsrk with the core-eval writer.
It matched all 112 typed errors, including every wire opcode and all
combinations of reader and question frames in the session corpus.
Each error was tested with an empty buffer, one byte short, exactly
enough space and one extra byte. The generated stream checks raw
malformed text and escaping as well. A nested error in the actual
initialization path exceeds the initial 128-byte buffer. The extra
entry brings the adapter controls to 18 in the current run.

## Independent review of the 411-vector run

The audit reported no wrong answers in its 2.59 million comparisons.
The gaps were five mutations that the tests accepted and incomplete
sample provenance. Both files remain partial at rung 2.

### F1. Live calendar and offset transitions

The Rust stage harness supplies the expectations in
[oracle/vectors.tsv](oracle/vectors.tsv). Each replay checks display,
reservation, duration shape, presence, deadline and mutation status.

- M4, lines 184–186. Start a date-long clock at zero, repeat zero and
  write only datetime 86,400,000. The repeat is unchanged. The final
  display and reservation are January 2, 1970, with shape 2.
- M6, lines 187–189. A time-short clock moves from NaN to offset 120
  and back to NaN. It prints 12:00 AM, 2:00 AM and 12:00 AM. Other
  vectors change the NaN payload alone.
- M20, lines 190–193. Four consecutive dates have 26, 27, 29 and 28
  bytes. Wednesday, September 27, 2023 requires all 29. This also
  corrects the review's estimate of 28 bytes for the longest label.

### F2. Countdown rewriting

M1 fails on lines 194–197. A countdown starts one second from the
deadline. The next turn writes span then time and moves the clock back
an hour. The display widens to 1:00:00 and the reservation stays at
65 bytes with shape 0. The paired timer grows to shape 1.
`test_cp_clocks_countdown_rewrite` also checks the sole display effect
directly in K.

### F3. Change task admission

M12 fails on the 1 ms initialization in lines 207–209. The Rust test
in [timer_cases.rs](oracle/timer_cases.rs) authors keyed one-shot
change rows with intervals 0, 1 and 2 ms and encodes them. The pinned
wire decoder accepts only zero and replies TimerWait for both nonzero
rows. The test checks those outcomes and passes all three Plan values
directly to the original init. At 1,000 ms the armed deadlines are
1,000, 1,001 and 1,002 ms. K must reproduce all three.

### F4. Sample provenance and counts

The old message counted just the two resampled files (80 faults).
The old file included a third 40-fault result from an earlier compiler.
The [new manifest](mutations.json) covers all 120 on 3214567e. Each
sample records the actual changed-file digests, original file, vector
and test inputs, scripts, schema, vendor files, pin and compiler binary
digest. The main check verifies the pin and input hashes. Compiler binary
digests describe the host that ran the sample. In a separate check
I replaced each of the 31 hashes for each sample in memory. All 93
stale records failed verification.

The first pass exposed three additional test gaps. The updated tests
exercise two checked rows with different overflow orders, distinguish
numeric zero from Boolean false as a key and test the flags boundary at
31 and 32. The final fast stage rejected 13 live, 19 timer and 38 format
changes. Of all 120 faults, 113 failed an executable comparison, three
created invalid range syntax and three stopped making progress. The
10-second executable timeout was reproduced on each of the latter
three changed sources after a passing control. One equivalent removal
flag survived. See [mutation-survivors.tsv](mutation-survivors.tsv)
for the explanation and the review's equivalent M5 and M10 edits.
The [41 targeted faults](seeds.json) separately name each failed test,
including all five audit edits and the three additional gaps.

### Adapter and integration checks

The original probe enumerated 17 entries. Each early return must change a Rust
observation. Changing a successful K reply must also affect the answer.
A separate build calls K from each selected original Rust entry and
then returns the Rust result. Its trace confirms the discarded call.
All 17 fail the dependence check as required. The long-context probe
also caught an incorrectly assembled control during development. The
final control uses the stock types and bodies.

K now owns public context equality, the streaming cutoff, local timer
boot errors and the first arithmetic fault. Rust supplies other nested
Trap payloads and applies the native overflow policy. A 1.5 million
input stream compares raw bytes for context equality and diagnostic
assembly. The optimized driver independently toggles overflow checks
and debug assertions. A caught stage panic leaves the previous clock
observations unchanged. The integrated comparison uses complete stock
and adapted suites, including the failing census. See [REPORT.md](REPORT.md)
for counts, remaining providers and the stock failure.

## Previous independent review

- F1. The vendor check used to require snapshot 006 to be the newest.
  It now compares bytes under the existing paths with the newest
  available snapshot and lists every match. All six base files match
  007. The three num providers remain unchanged.
- F2. The Rust harvest includes a datetime with no semantic tag and
  one with a span tag. The direct K test inspects the full effects
  prefix for unreserved and previously reserved nodes. An unconditional
  clear and a missing required clear each fail the test.
- F3. The loan tests check empty names and buffers of exactly the
  required length, one byte short and one byte longer. Changing the
  comparison from greater than to greater than or equal fails.
- F4. The numeric suffix cannot include a zero byte. When the old
  suffix is exhausted exactly, an extra comparison would read a zero
  from the initialized padding. This gives the same rejection. See
  the M4 row in mutation-survivors.tsv.
- The combined locale and zone formerly had to fit one binding loan.
  The long-name path now compares bounded chunks and preserves the
  previous name separately from the mutable public context. Probes
  cross the cutoff, shorten a slash prefix and replace the public
  context before settlement. Multi-gigabyte inputs were not run.

The first selective live_time sweep found six surviving mutations.
Added tests distinguish unchanged from same-length changed bytes,
compact a retained row after a dropped row, reject a completed prune
cursor with a matching id, preserve a mismatch across chunks and
exercise stream staging with all three mismatch flag inputs 0, 1
and 2. Seed 41 then rejected all 40 sampled changes.

The first timer sweep found three survivors. The added test checks
the sign of both zero ties, the highest valid flags and phase, and
the absence of rearming for non-live, failed, one-shot or disarmed
callbacks. Its first fixture used a zero beat counter and failed
the unmodified implementation's slot validation. With a valid counter
the unchanged control passed and all 40 timer changes were refused.
Only live_time and timers were resampled. The format result in that
earlier manifest retained its original compiler and command.

## Earlier reviews

The later audit numbers appear first below. The earlier report is
AUDIT-2. I kept both rows partial while repairing the findings.
The old implementation passed 55/62 on the expanded replay. All three
arms failed the same minimum, wrapping weekday, two unordered deadline,
NaN payload and two shortened-zone checks. The old Unicode copy also
failed a separate 0/1 test before the refresh.

### Live time results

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

### Failure and cost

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

### Calling K

**F10 and AUDIT-2 F6.** In the scratch probe only, the generated
bindings log successful K returns after the FFI call. Each module has
a required set of returns. A separate copy of the original Rust live
module runs the identical probes, returns the same answers and must
fail the missing-call check. The 16 early returns in that run each changed an answer. The suite later added public context equality and the timer diagnostic. The integration stage restores the generated bindings
and unmodified tests. Stock and adapted Cargo targets are isolated.
See evidence.json for the actual traces and commands.

The previous audit found host-owned backing buffers and a single
combined locale and zone loan. The owner and paging changes above
address those findings. Public carrier traits and callbacks remain
with Rust, as does the Debug spelling of other evaluator Trap payloads.

### Additional mutations

The first seed-41 pass exposed eight surviving changes in live_time
and one in format. Added tests cover a suffix that crosses the old
zone boundary, stale index bytes on an empty store, duplicate ids,
the already-sorted fast path, copying an active candidate, zero-sized
output, a removal without capacity, an unchanged tag and the lower
date-format boundary. The survivor ledger distinguishes historical
equivalences from the current sample. Only current sample rows can
satisfy the exact-set comparison in oracle/survivors.py.

The earlier run on 91ed8193 rejected all 120 sampled mutations.
That run recorded no timeouts. Its five private guards and loan probes
passed on all three test arms. The current sample and its three
reproduced stalls are described under F4 above.
