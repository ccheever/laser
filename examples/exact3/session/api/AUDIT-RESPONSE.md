# Session API audit response

## Round 5

### F1. Positional diagnostics and peer drift

I first harvested the new Rust answers in 3302a98e74. Exactly eight
of 317 tests failed with the old reader. Cases 200–203 and 210–213
exercise the positional finding, a nested consequence, WorkHandle and
Reply containing OpenDone. Each appears once at EOF and once with LF.

The fix in c1504851cf uses the integrated diagnostic reader and its
dependencies unchanged. The old object-only reader rejected a positional
array. Both packages now compare the complete vendor inventory, including
files outside the join, against base 007 and the provider paths in
aa4e82d684. The checks cover 47 peers and eight base files in the API
and 77 peers and seven base files in the engine. The API no longer ships
the removed diagnostic SHA source. The engine uses the session host's
own vendored copy for its launch helper. Only the scratch join strips
imports and normalizes indentation.

The installed reader must expose a changed byte from the K diagnostic
and detect deliberate corruption that falls back to the original frame.
The independent generated comparison varies the diagnostic identifier,
direct versus nested positional findings and both frame endings on
one million inputs.

### F2. Ended field and positional cursor

M5 skips a token starting with 0 even if it is a floating point number.
The new Rust cases cover 0, 0.5, 0e0, 0.0, 1 and 0E+1 with and without
LF. test_wire205 rejects M5. The installed probe compares the original
error kind, message, position and unread bytes. A separate success
probe changes the normalized Ended bytes and compares the typed value.
The generated loop also checks zero, float spellings and the upper
integer boundary one million times.

M6 is rejected by test_sa_member_end_cursor. Generated schema rows
have no trailing separator. After scanning the last name the cursor
ordinarily reaches length plus one. The private test passes a final
separator, so the cursor equals the length. One value is accepted and
an extra value must be rejected. Public vectors also test positional
Ended rows at and beyond their arity.

### Further boundaries and remaining scope

A sampled change let the absent-handler sentinel reach an out-of-bounds
load. test_sa_missing_handler now checks a valid value, the end position
and the failure sentinel. A mutation that removed an arena push stalled
an early sweep. I stopped it and bounded growth by the number of missing
bytes. A missing push now fails test_format_record. The redundant
postcondition survivor is explained in mutation-survivors.tsv.

Output and temporary storage requests now saturate at the u32 limit
before exhaustion. The tests exercise the last growth and refusal using
lengths only. I did not allocate multi-gigabyte values. The native Rust
Vec can still exceed the K slice limit. The three source rows remain
partial. Rust owns the open Serde bridge, 16 derives, foreign payloads,
error construction, stream effects, large loans and original-frame
recovery. See coverage.csv for each source and research.md for results.

### Clean rerun

The archive at d107cc1037 passed the standalone K build without
RUST_TREE. The full check passed 319 cases on native O3, ASan/UBSan,
Pilot and Wasm, followed by verification of the recorded 93 directed
refusals and 36 sampled changes. The unmodified reply-limit test
and all 14 dependent engine tests passed. All 279 Rust answers matched.
The check caught skips of 15 required bindings and 61 isolated skips
across 25 operations. No ordinary read needed original-frame recovery.
It caught all six deliberate corruptions. All four coverage rows now
have rung 3 evidence. The test stays replayed.

## Round 4

The reviewer found no different answer. The fourth audit refuted
the checkpoint integration evidence. All three source rows remain
partial. No claim includes the public Serde derives.

### F1 · Base snapshot

Both checks stopped with `fields.lsrk must match base 007` because
the unchanged bytes were under 006. The seven API base files now
come from 007. All peer files match the integrated tree at e8e8008207.
The build checks the ordered file set and compares every file against
the newest publication by bytes. A new snapshot containing identical
bytes no longer blocks the check. Edited or superseded bytes fail.

### F2 · Checkpoints and refusals

The installed runner has four new isolated public probes. Each output
must first equal the unmodified Rust output. Then oracle/observe.py
changes just one part of a successful binding result. The public
output must equal the corresponding changed answer. Each process
must also leave a marker from that binding.

| Probe | Original Rust answer | Independently challenged results |
|---|---|---|
| checkpoint(12, 0xdead) | 12.000000000000dead | 72.000000000000dead and 12.000000000000dea |
| parse_checkpoint("+12.+DeAd") | Some((12, 57005)) | Some((77, 57005)), Some((12, 33)) and None |
| parse_checkpoint("1.g") | None | Some((21, 34)) |
| Refused::new | EditRefused failure 1 | Busy failure 1 and EditRefused failure 7 |

Refused::new converts K's returned discriminant to the public Code
and uses the returned UTF-8. A binding failure on parse maps to None.
For an invalid input this looks the same as the Rust answer. The
forced acceptance above checks that path independently.

I installed three substitutions separately in scratch. Each still
called K. The first returned Rust format!, the second used split_once
and from_str_radix, and the third returned the incoming refusal
message. Each matched the initial probe. The corresponding change
checks failed on digit, turns and message respectively. The standard
check runs these change checks on every installation. See
rung3.result_changes_verified and rung3.entry_skip_rejected.

### F3 · Original-frame recovery

Foreign error locations and nested ignored fields remain Rust work.
The adapter can still try the original frame after a deep schema
refusal or when the foreign visitor rejects normalized bytes. The
installed observer records every successful recovery in the ordinary
suites, vectors, probes and million-case comparisons. Any recovery
there fails the check. For each of the four positive read probes the
runner separately injects an invalid first byte into an otherwise
successful K result. It checks the captured byte, original public
answer and recovery marker. The four expected recoveries have their
own markers. They cannot hide a recovery during ordinary use.
This establishes the distinction for the tested inputs. It does
not establish full foreign visitor equivalence.

### F4 · Linker and mutation coverage

The audit host's Darwin 27 linker rejected the SDK and wasm-ld was
unavailable. The checks still require native -O3, ASan/UBSan, Pilot
and wasm32. I used Linux x86-64. An invalidated or rejected entry in
a version 2 report fails the run, including during directed mutations.

All ten proposed API faults appear in oracle/mutations.tsv in audit
order after the original 62. The optional last column selects the
last matching span for the second empty-digest guard and the hex
digit check, avoiding a different guard or vendored radix helper.
The final two mutations target the new local storage paths.
test_checkpoint_and_frame_edges covers the empty suffix after plus,
g, 9, overflow, the last refusal code at exact capacity, and a
one-byte frame and write. Existing tests cover exact formatting
capacity and interrupted flush. test_owned_render and test_local_wire
check row-size arithmetic, a rendered mount, and 256 versus 257 bytes.

### Verified on 3214567e

The archive at 46215c253b built without RUST_TREE. The full run
passed 286 cases on each of the four builds and rejected all 74
directed changes. All 254 Rust answers matched the installed adapter.
The 12 binding and 29 isolated skips failed as expected. The ordinary
runs recorded no successful original-frame recovery. Each of the
four deliberate corruptions was observed. The generated inputs,
numeric send and receive sweeps and DeliveryReport refusal sweep
each reached one million. The paired run passed all 51 Rust tests.

## Round 3

The reviewer confirmed the three previous public regressions were
fixed. The third audit found two new failures in this crate. The
three source rows remain partial.

### F1 · Numeric tokens in pass-through values

I first added two K cases and 20 public comparisons in
oracle/probe.rs. At fec7c50a3 both K cases failed on all three arms
and every public comparison differed. A send of 26237218680.016754
lost the final 4. On receipt of 118446744073709551615 the result
changed from 1.1844674407370955e+20 to 1.1844674407370957e+20.
The cases include arrays, nested objects, WorkHandle, Answer::Handle
and Answer::OpenDone.

The type 06 visitor now calls base_index for validation and key
links. sa_value_bytes walks those links, canonicalizes strings and
copies every surviving scalar span directly from the source. It
preserves the sign of zero, exponent case, trailing zeros and digits
past u64. No floating-point printer runs on this path. Array order,
decoded key ordering and last-key-wins behavior are retained. The
published base files are unchanged.

test_sa_verdict_number_bytes and test_sa_verdict_send_number cover
the original failures. test_sa_verdict_spelling checks sorted keys,
overwritten members, empty containers and number spelling together.
The direct generator checks one million exact decimal records across
both directions. For noncanonical numeric tokens the Value checks
also compare the typed visitor's result with Rust, preserving the
byte comparison of the rest of each record. The public number_sweep
runs on both installations. It compares a million finite f64 sends
byte for byte and a million receives of 16 to 25 significant digits
by bits, Value and unread suffix. The Rust parse of the original
token is the oracle for each receive.

### F2 · Discarded receive output

oracle/observe.py now observes the successful sa_encode output for
all four isolated reads. It changes a single digit in a second run.
Both the K payload and the caller's typed result must reflect that
change. The original frame never changes. With the reviewer's seed
that parses K's bytes and returns the original Rust parse, the
installed check failed with `('K record discarded', 'receive',
'sa_encode')`. The separate early-return and send tests remain.

Foreign Serde visitors and original-frame errors still belong to
Rust. A record rejected by the strict reader and K schema may use a
Rust visitor for deep unknown fields. If a visitor rejects the K
form it retries the input frame for the original result or location.
These paths are outside the claim of K ownership.

### F3 · ABI guards

| Audit mutation | Coverage |
|---|---|
| A2 | With tag 6 base_jstring returns 6 or at least 18. The two comparisons are equivalent. See mutation-survivors.tsv. The directed fault accepts error 28 and is caught by invalid UTF-8. |
| A4 | test_sa_stalled_pull checks a retreating, unchanged and advancing cursor through the guard used by sa_validate_record. |
| A6 | test_sa_output_loan_boundary checks a loan one byte short and an exact loan on invalid outbound input, distinguishing capacity and validation errors. |
| A8 | test_sa_partial_pair checks one slot with no write and two slots with a successful parse. |
| A10 | test_sa_output_scanner checks byte values 47, 48, 57 and 58 and distinguishes 0.1e309 from 1e309. |

### Fresh samples

I ran the following command on each local implementation file,
substituting its basename for FILE.

```sh
kmutate FILE.lsrk --root . --run 'python3 -B oracle/replay.py' --seed 593 --max 3 --jobs 1 --timeout 200
```

The initial record.lsrk sample forced a completion line even when
the ticket was absent. test_display140 and test_display141 now compare
the Rust display of the same turn with no completion and with a
completed ticket zero. The final sample refused all 27 changes.

See oracle/initial593.tsv for the superseded sample and
oracle/review593.tsv for the final samples. A kmutate refusal may
include a compiler failure. Each directed fault must fail a test.

### Current verification

Run ./check.sh build with RUST_TREE unset, then ./check.sh with it
pointing to the Rust export. The clean run on compiler 91ed8193
passed 283 cases per native build, Pilot and wasm32. All 62 directed
changes caused test failures. The installed API matched 254 Rust
answers, the reply limit test and all 14 engine tests. All 12 global
and 26 entry-specific skips were detected. The four isolated readers
and four writers passed the unchanged and modified return checks.
The paired installation passed 51 tests. The coordinator plans to
rerun the independent generators at the freeze.

## Round 2 history

The independent reviewer refuted the previous revision. These repairs
were confirmed in round 3. The three source files remain
partial. Rust still supplies the public Serde traits, foreign visitors,
input and output streams and error conversion.

### F1 · Deep sends

Before changing K, I compared the installed and original public APIs
on the same inputs in oracle/probe.rs. Twenty sends differed. In
particular, the original OpenVerdict with 127 arrays around 1 wrote
294 bytes, while the adapter returned InvalidData without writing.
The probe compares exact bytes and status for bare Value, OpenVerdict,
Answer::Host and Op::Host at depths 126, 127, 128, 129, 200 and 512.
The committed K vectors cover both sides of the reader's limit.

The adapter sets the high bit of the schema ID for serialized output.
A shallow value follows the existing schema visitor. If the strict
reader cannot consume the serialized document, sa_encode checks the
structure with base_ignore and validates the individual strings and
numbers. Its stack uses the unpublished destination loan. The number
of open containers cannot exceed the byte length. K copies the
validated representation and sa_send constructs the LF-terminated
line. Neither operation needs a fixed depth budget on this path.
The input reader retains its own depth rules. Rust owns the initial
Serialize operation, including the field order of deep output.

### F2 · Error locations

The three DeliveryReport cases originally reported columns 12, 12
and 20 in place of 13, 26 and 10. When the foreign visitor rejects
the normalized value, receive now invokes that visitor on the original
frame to return its actual error. The probe compares the three full
messages against the original crate. The delivery_errors operation
also runs a million seeded failures in each installation, checking
the error kind, displayed text and stream position against the Serde
visitor on the input. It varies whitespace, field order, escaped keys,
array forms and invalid verdicts.

### F3 · Discarded K output

For four isolated sends the observer saves the successful sa_encode
payload and sa_send line at the native binding. The harness compares
the complete line with the bytes collected by Write. Three probes
force Interrupted and short writes. Every probe also runs twice with
a one-byte change in just one successful binding return. Changing
sa_encode must change both the sa_send line and the wire. Changing
sa_send must change the wire while leaving the payload alone.

I seeded the auditor's substitution in the scratch adapter, calling K
as usual but writing serde_json::to_vec(record) and LF. The isolated
send check failed with `('K line discarded', 'send', 'sa_encode')`.
The original 12 binding suppressions and the now 26 operation-specific
suppressions run separately. oracle/observe.py instruments only a
scratch copy of the generated binding.

### F4 · Unit payloads and list EOF

The unit check rejects design with an array or number, close with
an object and record.last with true. A valid null payload now emits
the canonical bare tag. The initial Rust harvest caught that extra
difference. test_wire124 through test_wire129 include those inputs
and the truncated mounted list. The event classifier checks 15, 16
and 17 directly. A second progress guard refuses a stalled reader,
so changing the event threshold cannot leave a native loop spinning.
The directed table also changes code 9 to an accepted refusal code
and checks that an invalid call leaves its destination untouched.
The checkpoint scan change M2 is equivalent as explained in
mutation-survivors.tsv.

### Fresh sampling

For every local implementation file I ran the following command
with FILE replaced by the file's basename.

```sh
kmutate FILE.lsrk --root . --run 'python3 -B oracle/replay.py' --seed 491 --max 3 --jobs 1 --timeout 200
```

The added tests cover nullable strings, non-object selections,
propagated pack failures and short mount output after a prefix.
The final sample refused 26 of 27 changes. The remaining comparison
is unreachable at the end sentinel for an arrival. See
mutation-survivors.tsv, oracle/initial491.tsv and oracle/review491.tsv.
The directed table requires actual failed tests. The external tool
also counts nonzero exits such as compiler errors as refusals.

### Current verification

Run ./check.sh build without RUST_TREE, then set it to the reference
export and run ./check.sh. With compiler 9d7587d8 the API passed 274
tests on each native build, Pilot and wasm32. All 55 directed changes
caused test failures. The installed adapter matched 252 Rust answers
and passed the reply limit test and all 14 engine tests. The paired
installation passed 51 distinct Rust tests, including 36 conformance
tests. Round 3 confirmed the fixes for F1, F2 and F3.

## Round 1 history

The following counts and commands describe the earlier audit response.

### F1 · Trailing defaults

I added the Rust inputs and their answers before changing K. The old
visitor failed test_wire100 through test_wire106 on all three arms.
These include Wait, StartVerify, both Ended lengths, Noded and
DeliveryReport. sa_member now distinguishes a missing positional slot
from a present null. Required fields and ordinary nullable fields still
need slots. StartVerify.merge defaults to null. The omission rules for
None, zero and false still apply. The cases through test_wire118 cover
short, extra, defaulted and out-of-range values. They run through both
the raw K visitor and the installed Rust receive and send functions.

### F2 · Escaped subject prefix

The same run failed test_escaped_node_0 through test_escaped_node_3.
Together with F1 the initial result was 231 of 242. sa_why now uses
the decoded JSON string matcher for the prefix. All seven cases compare
the original bytes directly with Rust Why display, including an escaped
initial n, a fully escaped prefix and a nonbreaking space. The generator
also tests one million escaped subjects and one million positional
records. It compares exact bytes or refusal and prints the first mismatch.

### F3 · Shared base and large objects

Replaced base 004 with unmodified base 006, including the shared merge
sort. The runner compares every vendored base file with published
snapshots, checks the join list and rejects stale or edited copies.
Both negative trials failed in scratch. The generator compares 5,000,
10,000 and 20,000 ordered keys plus a repeated escaped key against Rust.
One Linux run took 3.25, 5.73 and 10.66 ms in K. The matching Rust
times were 2.55, 4.69 and 8.54 ms. These timings describe one shared
machine run. The regression checks the bytes without a time threshold.

### F4 · A receive bypass

oracle/probe.rs isolates four typed reads, a send and a display in
separate processes. Each result must match the unmodified Rust oracle.
oracle/observe.py checks successful binding calls for each process,
then forces each required call to return early in a separate run.
The 17 operation-specific checks supplement the 12 binding checks.
Replacing receive's wire call with serde_json::from_slice in scratch
failed with `('K binding skipped', 'receive', ['sa_encode'])`.

The deep-field probe also requires sa_encode. Before the fix,
test_wire119, test_wire122 and test_wire123 failed on all three arms.
When a strict Value parse fails, the record reader now identifies
unknown root keys from the same schema and uses base_skip_field with
growable scratch. The tests include depth 500, an ignored lone surrogate,
a malformed ignored array and a deep known result with an escaped key.
Nested or foreign cases outside this reader may still require Rust.

### F5 · Boundary checks

| Fault | Regression |
|---|---|
| A5 | sa_write with the cursor exactly at total, including interrupted writes |
| A6 | Until::State plan bytes 255 and 256 in test_wire115 and test_wire116 |
| A7 | The actual visitor push helper accepts the last triple at 381, refuses 384 and checks short loans |
| A8 | StartVerify depth at u32 maximum and one beyond |
| A12 | Embedded LF refused before a send |
| A13 | The frame classifier below, at and above 16 MiB, plus the original full-buffer integration test |

oracle/mutations.tsv repeats all six changes. A9's old raw prefix
guard is gone. A10's shifted low nibble is zero. The equivalence
arguments are in mutation-survivors.tsv.

I ran this command on each of the nine local implementation files,
substituting its basename for FILE.

```sh
kmutate FILE.lsrk --root . --run 'python3 -B oracle/replay.py' --seed 237 --max 4 --jobs 1 --timeout 200
```

New tests guard the upper render tag, root lookup range and tuple end
cursor. A mutation that repeatedly visited the cancellation end sentinel
timed out. The loop now stops on exhausted output and the directed
suite explicitly advances the comparison to include that sentinel.
The final samples refused 34 changes. The two remaining changes return
the same result on equality in sa_end and the short row check in
build.lsrk. See mutation-survivors.tsv, oracle/initial237.tsv and
oracle/review237.tsv. The timeout is recorded separately.

### Verification

Run ./check.sh build with RUST_TREE unset, then set it to the pin for
./check.sh. README.md lists the environment. The installed adapter
matched 236 Rust answers, the original reply-limit test and all 14
engine tests. All 253 tests passed on native -O3, ASan/UBSan, Pilot
and Wasm. Each of the 49 directed mutations failed at least one test.
evidence.json records the local commands and counts.
The combined installation is checked by ../host/engine/check.sh pair.
