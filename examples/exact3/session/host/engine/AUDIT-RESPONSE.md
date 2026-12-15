# Engine host audit response

The independent verdict for this crate was **verified with gaps**.
The implementation stays partial. Rust owns the live client, scene,
callbacks, OS handles, file operations, opaque payloads, typed response
matching and error conversion. Both Rust test modules remain replayed.

## F3 · Shared base

Replaced the six files in vendor/base/004 with byte copies of fields,
json, number, pull, radix and text from snapshot 006. The engine does
not use the map sorter. The API response covers its scaling test.
Both runners and the paired installer check the actual files against
the join list and the newest published snapshot. Scratch trials with
the old json.lsrk and an edited copy both failed the check.

## F6 · Boundaries and mutation tests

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

## Paired workspace hygiene

oracle/pair.py restores both crates' reference sources and original
build-script state in a finally block. The paired run records the K source
digests, snapshot versions and cleanup result. An external comparison
also checks the restored src directories against RUST_TREE.

## Verification

Run ./check.sh build with RUST_TREE unset, then set it to the reference
export for ./check.sh and ./check.sh pair. See README.md for the tool
environment. The standalone run passed 180 tests on each native arm,
Pilot and Wasm. It compared one million generated inputs per decoder,
rejected all 46 directed mutations and caught all 34 suppressed native
bindings. The original host and conformance suites passed 14 and 36
tests. evidence.json and oracle/paired.json record the runs.
