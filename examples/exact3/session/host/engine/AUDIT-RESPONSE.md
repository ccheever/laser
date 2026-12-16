# Engine host audit response

## Round 5

### F3 and the successful revision fallback

The old check could change the boolean from se_digest while ignoring
the 16 bytes it wrote. I reproduced the reviewer's substitution in
the installed scratch adapter. It kept the ordinary digest e89a6ad7454ece7a
for design A and source test. When the wrapper filled the returned bytes
with 16 sevens, the probe still printed the ordinary digest. The new
check failed with `adapter ignored or misused K output` for se_digest.
The production adapter continues to return the K bytes.

The clean installed probe passed 18 data challenges. Every challenge
requires a marker from the successful call. Changing the manifest name
selects a second real file and its independently calculated revision.
The read failure, stale preimage and diagnostic comparisons require
the exact changed text. Editing a launched contract distinguishes
the captured bytes from the current file. se_capture changes a byte,
se_slice shortens the returned span and se_copy skips the restore
action. The last two return a span and a step respectively.

The other ten controls check reconstructed scroll bits, reply status,
a header byte, cleared journal length, launch serial, public presentation
counters, journal count, candidate serial and the reopen reset. They
require the specific mismatched value in a failed assertion. The
existing 36 skip checks and 36 scalar changes also passed, including
the checkpoint, directory and token effect observations.

### E7 and the incomplete rerun

test_row_claim_exceeds_storage supplies a two-row header with room
for one row. It checks row zero, the next index, a one-word shortage
and unchanged output on refusal. Deleting the storage bound now fails
this test in a complete three-arm report. The 74 directed faults all
failed a test. The six seed 971 storage mutations were refused by
the focused driver. Earlier samples for unchanged modules are historical.

The clean archive at f2ba369965 built without RUST_TREE. The full
run passed 194 tests on each native arm, Pilot and Wasm, one million
generated iterations, 14 unmodified engine tests and 36 conformance
tests. The 92 observed transitions and 60 direct Rust answers matched
the corpus. The 77 peer and seven base files match their providers
at aa4e82d684, including files outside the join. The source remains
partial at rung 3. Rust owns the live client, scene and callback,
OS effects, backing allocations, typed conversions and foreign errors.
Both Rust test files are replayed at rung 3.

## Round 4

The reviewer confirmed the three engine rows with gaps. The source
remains partial. The two test modules are replayed unchanged.

### F1 · Base snapshot and peer refresh

I reproduced `fields.lsrk must match base 007` with the previous
vendor directory. The old bytes were current. The directory name
check failed after snapshot publication. The build compares the
entire ordered base set with the latest published bytes and reports
each match. Edited and superseded files fail. All seven base files
are from 007. I refreshed the peers at e8e8008207, including the
current host stage, identity and shared ignored-value reader.

### F2 and F3 · Sibling API

These findings concern the API. Its check now challenges successful
checkpoint and refusal results and detects original-frame recoveries.
The engine check uses the unmodified API. The pair run installs both
ports under separate native symbol prefixes.

### F4 · Linker and mutation coverage

The reviewer could not link the native baselines on Darwin 27 and
lacked wasm-ld. I used Linux x86-64. All four builds are required.
A version 2 test report must have the intended path, a complete entry
and all test statuses. A timeout or compile error cannot stand in for
a failed test.

The seven proposed mutations E1 through E7 follow the inline scroll
mutation in oracle/mutations.tsv. test_journal_transitions checks
failed typing, the inclusive clock boundary, applied versus presented
revisions, style replay, both reset values and the session match
with different owner and session IDs. test_inline_scroll checks
the stored spans, exact scalar bits and absence of an external slot.
The installed probe also round-trips all four ScrollMotion variants
through Journal and checks signed zero and a NaN payload by bits.
This extra probe runs separately from the original Cargo test cases.

K stores typed scroll entries inline. Reply still uses an opaque
slot. The adapter supplies the journal allocation across invocations,
holds the client and scene, performs OS calls and invokes captured
callbacks. Private named K functions cannot store or move an arbitrary
Rust closure. The generated owner still fails the Send bound.

### Verified on 3214567e

The archive at 46215c253b built without RUST_TREE. The full run
passed 189 cases on each of the four builds and rejected all 61
directed changes. The generator matched one million inputs. All
34 binding skips and 34 successful return changes were rejected.
The engine and conformance suites passed 14 and 36 cases. Both
adapters together passed 51 cases including the API reply limit.

## Round 3

The reviewer reproduced the engine answers and found a gap in
evidence that the adapter uses them. The engine source remains
partial. Rust still holds live resources and performs foreign calls.

### F3 · One past the journal

test_walk_previous_at_live_end allocates two rows and publishes
only the first. A previous action on the first row succeeds. Both
action codes 1 and 2 on the second row must refuse. Publishing the
second row permits its action and preserves its high index word.
This catches E6 without relying on a bounds trap.

### F4 · Discarded native results

oracle/observe.py changes the return of each required generated
binding in a scratch build after the native call succeeds. The ABI
status stays successful. A marker must show that an actual return
changed. The exercising command must expose the difference through
a public probe result, an assertion, a failed Rust test or an
observed effect. No other binding changes in that run. Early-return
checks still run separately.

The public probe now prints the JournalReceipt disposition, a
diagnostic ID and whether replay copied the contract before failing
on a bad manifest. It also exercises a token edit. For se_checkpoint,
se_directory and se_token, the reply can stay identical while the
host work changes. The observer records the actual client checkpoint,
directory read or token source read in a normal and a changed run.
The two runs must differ on that effect.

I also applied the reviewer's Rust recomputation of se_disposition
to the scratch adapter. It kept the ordinary probe output but discarded
the changed successful return. The observer failed with
`('installed adapter ignored changed K answer', 'se_disposition')`.

### Fresh samples

I ran the following command on each local implementation file,
substituting its basename for FILE.

```sh
kmutate FILE.lsrk --root . --run 'python3 -B oracle/replay.py' --seed 593 --max 3 --jobs 1 --timeout 200
```

The diagnostic.lsrk sample accepted a short preimage digest as a
match. test_preimage_short_digest now compares loans of 15 and 16
bytes and checks the refusal leaves the first byte alone. The final
sample refused all 18 changes.

See oracle/initial593.tsv for the superseded sample and
oracle/review593.tsv for the final samples. A kmutate refusal may
include a compiler failure. Each directed fault must fail a test.

### Current verification

The clean run with compiler 91ed8193 passed 187 cases per native
build, Pilot and wasm32. All 53 directed changes failed tests.
The installed host passed all 14 original and 36 conformance tests.
The 34 early returns and 34 changed successful returns were all
detected. The isolated probe caught 23 changes and the engine tests
caught 11. The three host effect comparisons showed an extra client
checkpoint read and the loss of directory and token source reads.

## Round 2 history

The round 2 verdict was **verified with gaps**. The host source
remains partial. Rust owns live resources and the calls into the OS,
session and scene, plus typed response matching and error conversion.
Both original test modules remain replayed.

### F5 · Replay and storage

| Fault | Regression in oracle/private.lsrk |
|---|---|
| N2 | test_first_secure_survives_later_input puts an admitted event between two secure inputs and requires the first index to stay zero |
| N4 | test_no_recorded_verdict distinguishes an absent expected verdict from a recorded mismatch |
| N5 | test_foreign_slot_limit checks the final valid transfer and verifies that the refused append leaves the header, row and byte storage untouched |
| N7 | test_no_recorded_verdict rejects a match without a previous item, including at count zero |
| N8 | test_walk_tag_and_row_limits exercises 715827880, 715827881 and 715827882 rows without allocating a large table |
| N10 | test_walk_tag_and_row_limits distinguishes tags 26 and 27 before dispatch and after act |

The directed table contains the five behavior-changing faults.
The N8 change is equivalent. The only extra count passed to
se_capacity requires 4,294,967,301 words and still yields SE_NONE.
See mutation-survivors.tsv.

### Fresh sampling

I ran the following command on each of the six implementation files,
replacing FILE with its basename.

```sh
kmutate FILE.lsrk --root . --run 'python3 -B oracle/replay.py' --seed 491 --max 3 --jobs 1 --timeout 200
```

Two initial changes survived. test_present_and_style_entry now checks
the apply step and distinguishes staged from direct edits. The final
samples refused all 18 changes. See oracle/initial491.tsv and
oracle/review491.tsv. The directed suite requires actual test failures.

### Current verification

Run ./check.sh build without RUST_TREE and ./check.sh with it set.
The fresh engine check passed 185 cases per arm and on Wasm, one
million generated inputs, 51 directed mutations and 34 binding
suppressions. The unmodified host and conformance suites passed
14 and 36 tests. The evidence records compiler 9d7587d8.

## Round 1 history

The following counts and commands describe the earlier audit response.

### F3 · Shared base

Replaced the six files in vendor/base/004 with byte copies of fields,
json, number, pull, radix and text from snapshot 006. The engine does
not use the map sorter. The API response covers its scaling test.
Both runners and the paired installer check the actual files against
the join list and the newest published snapshot. Scratch trials with
the old json.lsrk and an edited copy both failed the check.

### F6 · Boundaries and mutation tests

| Fault | Regression in oracle/private.lsrk |
|---|---|
| E1 | test_audit_journal_ceiling advances to the largest u32 count, refuses a further append and checks the non-append path |
| E4 | test_audit_dispatch_edges distinguishes tags 26 and 27 |
| E5 | The same test distinguishes original-only and changed-only copy inputs |
| E13 | The same test checks steps 10, 11 and 12 at launch termination |
| E16 | test_audit_verdict_limit rejects verdict 22 before writing and accepts 21 |

The last five rows of oracle/mutations.tsv repeat the audit faults.
Each caused a test failure. E6 and E7 produce the same sentinel at
the changed boundary. See mutation-survivors.tsv for the arithmetic.

I ran the following command on each of the six local implementation
files, substituting its basename for FILE.

```sh
kmutate FILE.lsrk --root . --run 'python3 -B oracle/replay.py' --seed 237 --max 4 --jobs 1 --timeout 200
```

Five additional changes survived initially. test_capture_ceiling_and_finish
covers one-sided capacity failure, the end of spawn and the token
error branch. test_se_note_4 and test_se_note_6 check the exact messages.
The last samples rejected all 24 changes. oracle/initial237.tsv and
oracle/review237.tsv retain the superseded and final runs respectively.

### Paired workspace hygiene

oracle/pair.py restores both crates' reference sources and original
build-script state in a finally block. The paired run records the K source
digests, snapshot versions and cleanup result. An external comparison
also checks the restored src directories against RUST_TREE.

### Verification

Run ./check.sh build with RUST_TREE unset, then set it to the reference
export for ./check.sh and ./check.sh pair. See README.md for the tool
environment. The standalone run passed 180 tests on each native arm,
Pilot and Wasm. It compared one million generated inputs per decoder,
rejected all 46 directed mutations and caught all 34 suppressed native
bindings. The original host and conformance suites passed 14 and 36
tests. evidence.json and oracle/paired.json record the runs.
