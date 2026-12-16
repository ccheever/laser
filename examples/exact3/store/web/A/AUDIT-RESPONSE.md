# Store web A audit response

The audit reviewed 31a620780c. The lane merged that revision, reproduced
F1 in 61367794fc and committed the fixes in b3a3b58b25. All six coverage
rows keep their audited statuses at rung 3. The coordinator assigns any
higher rung after independent review.

## F1 · File-zero list root

The writer used a nonzero file number to infer that a list root was
present. Rust accepts a present root in file zero when the unhydrated
list has a positive count. Its reader rejects the reference.

[The Rust collector](oracle/list_roots.rs) records the entire 4,096-byte
result with store 7, commit 2, one run numbered 20 with ID 1, no tables,
one list entry and an unhydrated root at offset 4,096 with checksum 9.
Before the fix both file-zero writes failed on all three arms. The six
controls passed. The cases now run in the shared layout suite as
`test_sw_layout_20` through `test_sw_layout_27`. They compare the bytes,
header status, slot acceptance and layout acceptance for root and head
writes with file zero, file 3, no list or the largest u32 file number.

[The write projection](oracle/adapter/write_layout.rs) appends the
Rust Option discriminant after the existing layout words. The adapter
passes it to K through the same export. [sw_a_listed](layout.lsrk)
reads it both when checking the inline count and when writing the list
record. The original decoded layout representation and wire format
stay unchanged. The parent adapter needs the A installation step in
[NOTES.md](NOTES.md) to use the extended loan.

The generator now includes zero-file references among listed layouts.
The targeted `root_presence` and `root_record` mutations restore the
fault separately at the decision and write sites. The per-entry check
also sends file zero through the installed adapter. Replacing just
`write_layout_loan` with the old projection in a scratch copy made
`control_pass` fail at the sw_layout_slot_bytes assertion.

## F2 · Python 3.9 and checkout portability

[host_vectors](oracle/inputs.py) checks the block counts before using
positional zip. The check rejects both missing and extra blocks, and
still compares all values and the allowed host-dependent differences.
The default run exercises both length failures. With a positional-only
zip the previous code raised a TypeError. The new comparison accepted
the unchanged vectors and rejected length and content mismatches.
All group Python scripts parsed under the Python 3.9 grammar. This
machine only had Python 3.12, so a native 3.9.6 rerun remains for review.

[check.sh](check.sh) takes the tools, output directories and reference
tree from the environment. The full check uses a clean clone with
`LANE_ROOT` unset and separate, initially empty build and cache directories.
A standalone build from the joined K with no Rust tree variable and
an empty compiler cache also passed. All CRC data is committed in K.
There are no vendored base files in A or the shared prefix.

## F3 · Generated input streams

The original million trials were deterministic. The full run keeps
the original seed `0xb10c1ea5ebadf00d` and also runs a million trials
with the reviewer's seed `0x5eeda0d170000001`. The two seeds and actual
counts are recorded separately. Each comparison reports the seed, trial
and state on failure. Use `./check.sh generate 0x1234` for another
reproducible stream paired with the original. The updated grammar also
exercises F1, so the trial contents can differ from the earlier audit.

## Additional mutation coverage

The changed layout suite is used by layout, slot and format. The
first survey passed 40 of 40 for each of slot and format and exposed
three gaps in layout. New Rust vectors cover 271, 272 and 273 bytes of
an empty layout and exactly 135 inline files with a list. A private
loan test leaves a nonzero word beyond the declared table count.
All three mutations now fail. The final survey rejected all 120 sampled
changes to these three files using the fast stage with two jobs. The
six other surveys retain their original reports, compiler pins and
launcher digest. Their effective K, tests, vectors, dependencies and
drivers still match. No current survivor requires an equivalence claim.

## Clean checkout result

The Linux x86-64 run of `./check.sh` exited 0 after 25 minutes 46 seconds
with Python 3.12.3, Rust 1.100.1 and Laser 3214567e. Only
[evidence.json](evidence.json) changed in the clone. The branch matches
its join, recorded vectors, vendor bytes, actual pins and six unique rows.

| Check | Result |
|---|---|
| 32 suites on native-o3, native-asan-ubsan, Pilot and Wasm | 425 passed per execution |
| Lean on native64 and wasm32 | 556 of 869 approved, 313 residual per target |
| Generated comparisons | 1,000,000 matched on each seed |
| Targeted mutations | 107 refused, including both new faults at test_sw_layout_20 |
| Sampled mutations | 360 refused across nine recorded reports |
| Adapter entry controls | 55 matched and 55 Rust substitutions refused |
| Overflow controls | 12 passed per policy |
| Ordinary integration | 347 store, 3 allocations, 106 web-host |
| Observe integration | 348 store, 3 allocations, 106 web-host |
| Scheduled integration | 100 store and 41 web-host, exact ignored set |
| Bypass controls | All five failed their designated test when disabled |

All nine cases in the three assigned Rust test files passed. The original
audit exercised ARM instructions. This rerun used x86-64 and left the
ARM-only IEEE operation inactive. The replay retains an additional saved
case when a host feature query differs. Logical lengths above the u32
limit were tested without allocating a 4 GiB input. The three source
rows remain partial at the thread-local, observer and CPU boundaries
named in [coverage.csv](coverage.csv).
