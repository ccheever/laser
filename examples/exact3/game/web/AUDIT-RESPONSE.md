# Independent audit response for exact-game-web

The audit of aa4e82d684 confirmed the status and evidence rung of all
23 Rust files. [Coverage](coverage.csv) keeps those classifications.
This response addresses the five gaps on compiler 3214567e. The earlier
response and its original counts remain in the history at aa4e82d684.

## 1. Registration after an earlier nested shape

The ordering test now calls gw_collision with the same spelling, a
known previous shape and no incoming shape. It expects reuse. With a
different incoming shape the existing check still expects refusal.

[The Rust probe](oracle/edges.rs) registers Outer before Inner, with
Outer containing an Inner. Stock and linked schema::render at seed 1
both return Ok. The [vector](oracle/edges.txt) checks 1,827 bytes and
FNV-1a 7703305144668223682. Dropping the has guard (A05) failed
test_ordering on optimized native, ASan/UBSan and Pilot.

## 2. A caller that discards K's answer

[The control generator](oracle/runtime.py) instruments the emitted
bindings in scratch. For each direct native binding it runs a successful
caller again with an early error and again with a change *after* K
returns successfully. It changes a scalar, a record field or a written
loan. The harness requires an observed substitution and a failed caller
or a changed deterministic example result. It rejects missing entries.
The native set contains 106 bindings. The 20 internal helpers and two
release-only diagnostics are outside these native controls.

The reconciliation check also predicts the exact public result. A game
holds right for player 0. Stock reconciliation for player 0 keeps it,
while a player 1 row releases it. The control changes only the first
player in the successful gw_actions triples from 0 to 1. The linked
caller must succeed and print the stock player 1 result, `held []`.
A crash cannot satisfy that assertion. In a separate scratch build,
substituting Rust's original line parser at step 17 still called K but
printed the player 0 bytes. The new comparison rejected that substitution.

Other new observations cover the held action immediately after clock
flush, the raw device flag, restart policy, stamp reset, look refusal
text, payload diagnostics and both compact and full maps. The release
decision and allocation size have direct host checks. The per-binding
controls test dependence on each result in at least one caller. They
do not exhaust every caller or every field of a returned record.

## 3. Idle Walk

test_walk_edges checks that 0x070104 remains unchanged when neither
direction is pressed and when both are pressed. Single-direction cases
remain. A06 failed this test on all three builds. All fourteen sampled
changes A01 through A14 now have corresponding [named faults](oracle/mutations).

## 4. Sweep provenance

All 22 executable sources, including the fixture formatter, were
swept on 3214567e. The declarations in rows.lsrk contain no operations.
The [ledger](mutation-audit.tsv) records the source digest, compiler
pin, selected tests and vector inputs, sweep scripts, shared declarations
and transitive K bodies, and every vendored K file. The runner compares
the fingerprints before and after each batch. The full check recomputes
them and rejects stale rows. See [fingerprint.py](oracle/fingerprint.py)
and [review.py](oracle/review.py).

The fast step runs just the affected assertions through a checked
native library. Surviving faults go to laser test. Each pass uses two
jobs and at most 40 faults per file. New tests caught a missing second
escape byte guard, a past-end action read and a missing triple capacity
check. Of 860 final trials, 845 were refused and 15 were equivalent.
[Explanations](mutation-survivors.tsv) include the separate historical
M03 change outside those trials. No final trial timed out.

## 5. Native sizes above one ABI loan

A scratch probe of the old sizing checks failed all five assertions
for the wide header, reason, action capacity, cumulative holding output
and schema output. The new paths keep total offsets wide.

| Field | Change | Regression evidence |
|---|---|---|
| Adoption | gw_header requests four length bytes and then the seed at its 64-bit offset. The session receives the remaining save directly. | test_header_loans covers short, truncated, narrow overflow and the exact 4,294,967,307-byte header with maximum argument count. |
| Refusal and holding text | K emits fixed punctuation once. gw_marker and gw_piece substitute bounded UTF-8 loans with JSON, Debug or raw spelling. No allocation uses six times the total input length. | test_splice and generated json_chunks and holding_chunks compare control escapes, delimiters and literal marker bytes. |
| Reconciliation | gw_lines carries player, grammar state, previous CR and absolute byte ranges. Rust lends bounded arrays and publishes only after all chunks succeed. | test_line_loans crosses 2^32 and checks CRLF, overflow and bad UTF-8. Generated lines use small variable windows. The linked case has over 8,000 leading zero digits. |
| Schema | K streams labels, exports, shape fields and diagnostics. gw_segment combines validation across chunks. gw_seek maintains a sorted permutation without concatenating all registry keys. | test_segments, test_seek, generated labels and segment checks, the 65,506-byte name boundary, split emoji, marker characters and both map modes. |

The tests use logical 64-bit lengths and forced chunk boundaries.
They do not allocate multi-gigabyte objects. Node counts and row
indices still use u32. Host memory exhaustion was not exercised.

## Remaining files and dependencies

The queue now carries an opaque caller value and function pointer with
no extra FnOnce wrapper. The bridge uses the K request tag to select
message delivery directly and retains the reader. Generic Rust games,
arbitrary captured data and downstream symbol-generating macros still
block four partial files and the platform-only Wasm entry.

The stale-base list named digest, number and radix. All three and the
other three vendored base files already matched snapshot 007 at the
merged revision. Both check modes compare the actual bytes and publish
all matching snapshots. See [evidence](evidence.json) and
[research](research.md) for counts and remaining limits.
