# Session archive audit, round 2

The independent review of 03cc742837 confirmed one partial source at
rung 2 and found no wrong result. Its 368 decoder inputs and 17,992
store queries are review results. The counts below come from this
lane. The earlier response is preserved at bd55940b57.

## 1. Unfiltered comparison

Run `./check.sh compare` for the whole gate. Both builds run the
original archive tests and the dependent exact-session-host-engine.
The comparator requires identical test names, targets, outcomes,
failure sets, statuses and counts. Two negative controls change a
failure name and an inventory digest. The stock failure set and the
adapter failure set stay visible in evidence.json. A matched failure
set does not earn rung 3. The strict mode still requires green suites.

## 2. Adapter queries and answer use

The differential gate builds the ordinary adapter and a second copy
with the pool overflow route forced at admission. oracle/queries.rs
uses the actual Rust store to compare has_ram_ticket, get_ram,
is_evicted_holder, has_reference and lookup_why on both. It checks
the returned projections, qualified and newest lookup, holder identity
and both forms of expiry. All five result categories must occur.

For each query and route, oracle/probes.py skips the binding, changes
the result after a successful call, then checks the sensitivity of the
comparison by substituting the original Rust answer after K runs.
This last substitution masks the discrepancy. The gate rejects that
missing signal. The integrated gate separately enumerates every
binding in the adapter and checks its inventory against bindings.txt.
It skips each binding and substitutes a wrong successful answer
in a separate invocation of the selected unmodified test. A marker
confirms the substitution actually changed the value. Failure to close
can leave a directory even when the test returns success.

The authorization fixture still returns StaleGeneration if the held
generation is stale and get_ram is forced to miss. This masked result
is reported separately. Both direct Rust comparisons must detect it.
No other integration replacement is allowed to pass without a leak.

## 3. Independent page expectations

oracle/resident.rs adds three portable Rust vectors. Every edit in
oracle/resident-mutants.tsv must fail a Rust-derived test by name.
The original private tests remain.

| Review edits | Rust source for the expectation | Required test |
|---|---|---|
| M1, M2, M4, M6 | The minimum positional header, two real tape sizes, slice chunks and a truncated page table accessed with get | rust_chunks |
| M3 | A Durable entry evicted by the original store, then read back as a tombstone with the actual spill sequence | rust_compact |
| M5 | Stock get_ram before and after the second insertion displaces the first | rust_displaced |

The stock store has no page directory. The chunk expectations verify
the K representation against independent Rust slice operations. The
additional native comparison covers actual values on either side of
page boundaries and one million logical addresses.

## 4. Surviving edits

M8 has a reachable counterexample in private state. serial_wrap starts
one below u64::MAX and checks issuance, idle, wrap and the next request.
Checked addition fails this test. M11 is equivalent. The active read
sets ERROR first, and decide maps missing with ERROR to the same
unreadable result. active_read checks clean and failed reads, a
qualified miss and hit in the active filter, and an unqualified
lookup. Removing the refusal now fails. See mutation-survivors.tsv
for the exact equivalence and the other unchanged outcomes.

## 5. Limits and storage

K now calculates the page count directly, avoiding allocation of an
arena proportional to the number of pages at admission. The last
legal ID and first excess byte are tested. Actual page lookup uses
the published K helpers on a single row.

windows.lsrk selects complete lines and rebases offsets in u64.
The adapter retries partial lines and clips doubling at u32::MAX.
The final and non-final windows are each compared with Rust on a
million generated inputs. Tests include a malformed last line,
short metadata and scratch, offsets over 4 GiB and u64 overflow.
A multi-gigabyte file was not allocated.

The single resident row loan, individual wire records and per-segment
metadata table remain bounded. Rust provides raw storage, typed
projections and the stable get_ram borrow, directory entropy, mutex and
OS calls. The exact outstanding API request is in NOTES.md. These
limits keep the only row partial. All seven base files match 007
and the Studio table matches its provider byte for byte.

## 6. Failure diagnostics

A failed laser test now reports every failing name and entry error
from the version 2 JSON and the full log path. Running the review's
M13 in a scratch copy printed trace_1, trace_10 and trace_11.
A rejected or invalidated test file cannot satisfy a mutation check.

## Mutation samples

The compiler for the second review is 3214567e. The 80 samples used
seed 20261217. No sample timed out. [The raw log](oracle/sweeps.tsv)
includes the full compiler pin and the input hash for each edit.
oracle/identity.py hashes the compiler pin, K files, vendor files,
shared providers, source order, vectors, tests and mutation driver.
The first two runs used the same corpus. The window run added
windows.lsrk and its private tests. The last run includes the revised
page planner and the additional boundary cases.

| File and stage | Refused | Follow-up test | Equivalent |
|---|---:|---:|---:|
| resident before direct count | 18 | 2 | 0 |
| spill | 15 | 4 | 1 |
| windows | 19 | 0 | 1 |
| resident after direct count | 20 | 0 | 0 |

The two resident checks cover an uninitialized generation with old
backing and the final page ID. The four spill checks cover an empty
active segment, cancellation with a pending entry, a six-word
acknowledgment and a 47-byte directory loan. The active-read AND
change and the zero-length window comparison are equivalent as
explained in mutation-survivors.tsv. M11 is separate from the sample.
The audit's other 13 edits already failed the portable replay.
The earlier audit of filters, ring, pool, schema, encode and decode
used 91ed8193, seed 20261215 and 12 samples per file at d17d7ef11.
Those historical results are not used in the current gate.

## Full run on 3214567e

`./check.sh compare` exited 0. [The evidence](evidence.json) records
the commands and both suites. The two session builds each passed
432 cases, failed the same 11 and ignored 73. Both passed all six
archive cases and all 14 dependent tests. Both Cargo session runs
exited 101, so the strict requirement for rung 3 remains unmet.

Each adapter matched 28,800 Rust answers. All 30 query controls
detected their intended faults across the two routes. Integration
detected all 33 skipped calls, including a leaked directory on close,
and 32 of 33 changed answers. Section 2 describes the masked getter.

All 137 cases passed on optimized native, ASan/UBSan, Pilot and Wasm.
Of these, 96 came from Rust. All 65 directed edits caused test
failures. Lean approved 1,248 sites and retained 849 checks.

The million generated lines yielded 502,818 valid decodes and 497,182
refusals. The run also checked one million logical page addresses and
one million pool insertions, with 406,199 replacements, 593,764 spills
and 37 remaining entries. The wide-loan reproducer still emits a
checked u32 conversion for the length of every byte loan.
