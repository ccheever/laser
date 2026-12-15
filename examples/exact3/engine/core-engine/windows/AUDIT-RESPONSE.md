# Windows response to the independent audit

The scope remains the 742 lines of app.rs and the 1,181 lines of
multi_window_1212.rs. The source is complete and the test is replayed at
rung 2. The full Rust crate gate remains blocked. The check uses
compiler 2f0700f0, rustc 1.100.1 and Exact3 fa6a2bcc. The original Rust
sources, tests, dependency fixtures and shared K declarations are unchanged.

## F1. Registration and parameter growth

The previous callback allocator searched all live rows for each possible
free slot. K now allocates the next dense slot, caches live byte usage,
and merges power-of-two runs of sorted session indices. Collection
merges the runs in session order. Deletion fills a hole with the last
live lease and repairs the index. Snapshot decode heapsorts each entry's
key and value pairs, breaks ties by byte offset, and keeps the last
duplicate. Segmented decoding uses stable merges.

[Measurements and limits](research.md#f1-growth-measurements) give all
eight sizes. With the same compiler, median K registration for 2,000
sessions went from 1,096.68 to 0.36 ms. Decoding 8,000 reverse keys went
from 76.83 to 2.36 ms. [scale.rs](oracle/scale.rs) checks count and
canonical bytes. The K run-order tests insert and remove permutations
and check every intermediate wake order.

## F2. Bypassing K

[integrate.py](oracle/integrate.py) instruments successful returns from
generated native bindings in a disposable checkout. Both the actual
assigned test process and the linked reference executable must reach
the functions in their respective committed call lists. The negative
control installs the stock app.rs in that same overlay. It must pass
the assigned tests and match the 372 records while emitting no K
markers. The normal gate must reject it. The adapter is then restored
and must pass both the result and call checks. Returning defaults also
loses required markers or changes results. The check never edits a stock
file. JSON in the boundary serves the separate K route ABI. The EXNV
codec and route decisions have no Rust serde implementations in the adapter.

## F3. Generated grammar

[stress.rs](oracle/stress.rs) uses seed 1212 and compares 1,000,000
constructed snapshots plus one corruption of each with stock Rust.
Inputs include nested tabs, empty stacks and duplicate keys, control
bytes, long and multibyte strings, maximal length and count words, bad
signatures, invalid UTF-8, truncation and suffixes. It checks each
segmented field against the flat result and independently compares
canonical output bytes on success. The two million cases produced
1,075,684 successful decodes and encodes, 119,264 magic errors, 515,368
truncations, 189,671 UTF-8 errors and 100,013 suffix errors. All four
public error strings are compared. A mismatch reports its case and input.

## F4. Mutation survivors

[replay.lsrk](oracle/replay.lsrk) tests the actual growth arithmetic
through ce_windows_growth. M3 crosses the last representable row count
by adding a session to 1,431,655,764. M4 checks the exact doubling
threshold at 715,827,882 rows and its upper neighbor. M4b exercises
incoming byte lengths immediately below, at and above 2,147,483,647.
A malformed pool and a matching invalid query distinguish M2 from
ordinary unequal strings. [faults.py](oracle/faults.py) requires all
four changes to fail value tests.

The eight implementation files have a [seeded trace](oracle/mutations.tsv).
Of 286 mutations, 282 are refused. The four equivalent changes have
individual explanations in [mutation-survivors.tsv](mutation-survivors.tsv).
The directed set also checks 38 changes separately. The sample counts
build errors, traps and failed tests as refusals. Directed changes must
produce an actual failing test.

## F5. Join and dependencies

[join.list](join.list) resolves the local text file. Both base files
equal the latest published snapshot 006. The driver prints matching
versions and checks each route dependency byte for byte. The compiler
now accepts the original loop invariants. The old rewrite is gone.
[Both unchecked restoration cases](oracle/route_regressions.tsv) failed
on the old library in commit 73530b190 before the refresh. Stock Rust
and current K accept the /:x fallback and reject /a/../b for /b with
the same no-route message. The lead's full assembly verifies on both
targets with the new manifest.

## F6. Dynamic equality

The production lookup and both replay helpers use ce_windows_equal.
It checks the offset and remaining length before taking any slice and
uses base_compare on bounded bytes. Tests cover unequal equal-length
values, empty values at the end, a start past the end and a short pool.
All remaining eq_at calls in the local implementation use literals.

## F7. Allocation and native lengths

The page header tracks live bytes. K chooses when to shrink loans and
the host releases empty directory paths. Dense removal keeps the leases,
target loans and row storage aligned. The high 34 session bits determine
the page. At most 2^30 sessions share a page, so the triple array fits
the slice ABI. Large targets and any value that would overflow the
pool use independent chunked loans. Fences use whole UTF-8 chunks
with one common starting epoch. Transfer counts and handles are u64.

[wide.lsrk](wide.lsrk) directs segmented wire reads, writes, parameter
merges and digest updates. The adapter retains original string slices
and can switch away from flat text without a narrowing unwrap.
[segmented.py](oracle/segmented.py) forces 16-byte thresholds in scratch.
That test exposed and fixed a mismatch in the sequence of section
counts sent to K. [loans.rs](oracle/loans.rs) exercises all page
boundaries, callbacks, a long UTF-8 target and fence, and release after
1,024 removals. K tests the u32 limits using numeric inputs.
[Two supplementary probes](oracle/probes/run.py) matched stock Rust
on 20,000 mixed operations and on real sparse 4 GiB and 4 GiB plus
40 byte input lengths. The check does not allocate billions of callbacks or materialize a valid
multi-gigabyte document. The separate route dependency still takes
one JSON request in a u32-addressable ABI.

## Reproduction and gates

Run `./check.sh` with the environment in [README.md](README.md).
The K source is committed. The Rust checkout is for the oracle and
the disposable integration test only. The evidence reports the native
and Wasm checks and preserves failures. The stock contract target
cannot build because core-link/tests/fixtures/body.expr omits
Links.clipboard. This host also lacks Lake for four semantics tests.
No local stand-in or excluded test qualifies the crate for rung 3.

The [recorded run](evidence.json) passed 144 replay tests on each arm,
including Wasm. The negative control had zero observed K returns in
both processes and was rejected. Both adapter variants matched 372
records and passed all eight tests. The worker passed 41. The library
and other runnable targets reported 244 passes, six ignored tests
and the four failures also observed on stock Rust. The full command
exited 1 and retained the diagnostics.
