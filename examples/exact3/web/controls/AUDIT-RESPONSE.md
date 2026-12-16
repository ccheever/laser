# Controls audit response

The review used 335a4d45. The follow-up uses 3214567e with Exact3
fa6a2bcc and Rust 1.100.1. The audit confirmed all six implementations
and all three replayed files at rung 2. The nine paths occur only in
this group's coverage table. No partial or untouched row remains.

## F1, router without interactivity

The existing answer was correct. test_web_controls_router_alone now
exercises all eight document masks on an empty site list. It checks
both bit 512 of needs and the decision word at the start of the
report. Mask 2 retains the decision. Masks 0 and 1 omit it. The
directed mutation m5 tests only bit 4 and loses the routed case.

## F2, selected and reader flags

test_web_controls_selected_dispatch checks the exact input
17384359680 and both adjacent decisions. It checks bit 512 and the
press bytes, changing only selected for the positive case and also
checking selected without readers. m9 removes the selected guard.
The negative output is node._press(e). The selected reader emits
controlRun(node,e,e=>node._press(e)).

## F3, malformed test lengths

test_web_controls_tested_limit checks the single-row audit input
[1, 4294967295] against ab. It also consumes a byte before the
oversized row. This matters because adding the length to a nonzero
offset overflows in m6. Both malformed rows must return -3 normally.
An exact final byte emits if(ab) and one byte too many returns -3.
The wasm trial asserts the ABI status as well as the returned value.

## Additional survivor m8

test_web_controls_exact_range_walk passes the same binding with
lengths two, three and four. Only the three-instruction conversion
binds to slot 9. This rejects n>=3 even on a synthetic plan with
instructions after Return. The four audit mutations are in
oracle/mutate.py alongside the earlier directed faults.

## F4, reader index width

The Rust vector came first. Either(4294967296) joined with Single
preserved the index in Rust, while the original K test failed in
native-o3, native-asan-ubsan and Pilot. The failure report is in
scratch/red7/failure.json in the lane. A change to the shift bound
alone would still lose the high eight bits of a usize.

The adapter now sends a separate u64 payload with each tag. K chooses
the variant and the source of the result index. Input formatting and
text rows take the full payload and use a 20-digit writer. The compact
entry accepts the 56 bits that fit in its own interface. It refuses
unknown tags and payloads on unit variants. oracle/reader.tsv covers
625 pairs including the audit case. oracle/wide.rs compares the actual
adapter's joins and emitted strings with the original methods through
usize::MAX. The direct K tests exercise the high-bit choices, maximum
decimal value, and malformed tags.

## F5, mutation provenance

The check rejects an old compiler pin before considering cached
counts. The sweep identity includes the per-file K hashes, shared
types, every vendor file, committed TSV and JSONL vectors, private
K tests, the wasm replay and the mutation trial. Each unchanged copy
must first pass in the sampler's working directory. Any new survivor
must have a matching explanation or fail a strengthened replay.

The first update 7 sample found a previously unguarded and-to-or
change at rows.lsrk line 43. test_web_controls_split_flags tests both
flags separately and together. The mutation is in oracle/regress.tsv.
I restarted the sample with the additional test. The earlier compiler
sample and the interrupted first attempt supply no counts.

One new fault in facts.lsrk survived wasm for a different reason.
Deleting the parent<0 guard lets -1 become index 4294967294. At
length 4294967295 this is a valid row. The native test in
oracle/limit.py reserves two anonymous mappings and touches only
the end rows. The copy with the guard dropped accepts an armed
node only at that maximum length. The original rejects it both
there and one row below. This vector reruns independently of the
wasm cache and has its own report in oracle/limit.json. It cannot
fit in wasm32 and is excluded from the equivalent edits.

## F6, adapter methods sharing one entry

The build compares the methods installed in the disposable Rust
tree with the reviewed bodies in oracle/entries.json. It derives
the inventory from coverage.csv and the installed sources. One at a
time, it substitutes the untouched Rust body for every changed
method with a Rust counterpart. This is a source check before Cargo.
It covers the field and helper methods that only some plans reach.
Review a changed method before replacing its digest.

For the nine callers of control_bit and control_fragment there is
also an executable test. oracle/shared_entries.py extracts those
actual methods and compiles an unchanged build and one faulty build
per caller. For each, normal delivery must agree with the original
Rust. A second call supplies different flags at the K boundary.
The method must then deliver the answer for those flags. Each mutant
still calls K successfully, discards its answer and returns Rust's
original answer. Only the assertion for that specific caller counts.

For each K entry observed in the assigned and private Cargo tests,
the harness selects a passing case and reruns its real linked binary
with just that entry returning early. It checks for a positive
omission marker and the missing return. The separate binding test
includes exports absent from those particular suites. Neither an
unexecuted omission nor a timeout counts as a refusal.

## F7, evaluator snapshot

I copied the upstream modules file, all 42 listed inputs and the
wasm test runner from 03cc742837. The build checks each digest in
vendor/engine/core-eval/snapshot.json. All thirteen evaluator base
files and all seven controls base files match the latest snapshot,
007. The local directory 006 contains the same bytes for those seven.
The evaluator passed 84 tests on each native build, Pilot and wasm.

## Other checks

The ancestry bridge now follows one K request at a time. It copies
no node table. A cycle still terminates at the plan size. Buffer
growth saturates at u32::MAX before refusing another increase. The
checks exercise the capacity arithmetic without allocating gigabytes.
Plan and report tables still use the u32 K slice interface.

The K-only mode reads committed vectors and needs no Rust tree.
The three laser test drivers require a complete report for the named
file, successful positive tests and real failures in the negative
runs. The integrated comparison repeats failing test names on stock
Rust, checks the failure counts and requires matching panic sites.
Raw Cargo exits are retained separately from the comparison.

## Update 7 results

I ran `CONTROL_MUTATION_JOBS=2 ./check.sh` at b7f818fb6d. The final
sweep used the refreshed range fixture and the restored hooks entry.
All 16 unchanged controls passed. Wasm rejected 592 of 602 edits.
The native limit test distinguished the missing parent guard. The
other nine are equivalent for the reasons in mutation-survivors.tsv.
All 12 directed faults failed the replay, including m5, m9, m6 and
m8. The 53 stored regression rows covered 61 token positions. Every
replacement failed an assertion. Replaying oracle/sweep.json matched
the raw results. A changed vendor digest or compiler pin invalidated
the cache in a separate check.

The full-width reader matched 729 Rust pairs and the compact entry
matched 625. The unchanged adapter passed 90 assigned and ten private
cases. It refused all nine compiled shared-method substitutions and
detected 47 of 47 real entry omissions. The source check separately
rejected 43 restored bodies and the binding checks detected 59 early
returns. See evidence.json for the case and entry lists.

## Integrated result

The full check exited zero on update 7. I raised the nine rows to
rung 3 using the coordinator's comparison by test name. The audit
itself covered rung 2. Only the coordinator can assign rung 4.

| Unmodified suite | Passed | Failed | Ignored | K returns | Same failures and sites on stock |
| --- | ---: | ---: | ---: | ---: | ---: |
| exact-static-web | 1,038 | 46 | 250 | 3,829,065 | 46 |
| exact-web-routes-check | 85 | 6 | 21 | 93,837 | 6 |

Both full Cargo runs exited 101. Both filtered stock reruns exited
101. The check found no new failure or different panic site. The raw
logs in oracle/failures and all_tests_passed=false in evidence.json
preserve that distinction. The earlier mechanism matrix failure did
not recur. A separate K-only run from a Git archive at 307a15ab61
matched the joined hash, Lean counts, tests and wasm comparisons.
