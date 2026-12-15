# Session API audit response

The independent audit refuted this crate. The fixes below are local
results pending re-audit. All three source rows remain partial. Rust
still runs the public Serde conversions, user-defined visitors, stream
operations and error conversion. coverage.csv lists the affected types.

## F1 · Trailing defaults

I added the Rust inputs and their answers before changing K. The old
visitor failed test_wire100 through test_wire106 on all three arms.
These include Wait, StartVerify, both Ended lengths, Noded and
DeliveryReport. sa_member now distinguishes a missing positional slot
from a present null. Required fields and ordinary nullable fields still
need slots. StartVerify.merge defaults to null. The omission rules for
None, zero and false still apply. The cases through test_wire118 cover
short, extra, defaulted and out-of-range values. They run through both
the raw K visitor and the installed Rust receive and send functions.

## F2 · Escaped subject prefix

The same run failed test_escaped_node_0 through test_escaped_node_3.
Together with F1 the initial result was 231 of 242. sa_why now uses
the decoded JSON string matcher for the prefix. All seven cases compare
the original bytes directly with Rust Why display, including an escaped
initial n, a fully escaped prefix and a nonbreaking space. The generator
also tests one million escaped subjects and one million positional
records. It compares exact bytes or refusal and prints the first mismatch.

## F3 · Shared base and large objects

Replaced base 004 with unmodified base 006, including the shared merge
sort. The runner compares every vendored base file with published
snapshots, checks the join list and rejects stale or edited copies.
Both negative trials failed in scratch. The generator compares 5,000,
10,000 and 20,000 ordered keys plus a repeated escaped key against Rust.
One Linux run took 3.25, 5.73 and 10.66 ms in K. The matching Rust
times were 2.55, 4.69 and 8.54 ms. These timings describe one shared
machine run. The regression checks the bytes without a time threshold.

## F4 · A receive bypass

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

## F5 · Boundary checks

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

## Verification

Run ./check.sh build with RUST_TREE unset, then set it to the pin for
./check.sh. README.md lists the environment. The installed adapter
matched 236 Rust answers, the original reply-limit test and all 14
engine tests. All 253 tests passed on native -O3, ASan/UBSan, Pilot
and Wasm. Each of the 49 directed mutations failed at least one test.
evidence.json records the local commands and counts.
The combined installation is checked by ../host/engine/check.sh pair.
