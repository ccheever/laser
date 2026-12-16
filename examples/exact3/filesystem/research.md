# Filesystem experiment

See the [current run](#current-run) and [machine evidence](evidence.json) for the latest results. Older entries preserve failures and measurements in order.

## Initial port

[observed] The first slice checked the ASCII put guard on the 12
case variants, the permitted blob path and 99 additional inputs. The
112 decisions matched the pinned executable. The K test passed all
three arms and Lean approved 7 of 11 sites, leaving 4 checked. Rust
still owned actual writes in this comparison. See oracle/slice.sh.

[inferred] Match end-to-end CLI reads with both binaries on Linux.
Time paired warm resident get batches including transport, alternate
order and compare every response. Report median ratio, range, an
identical-binary noise control and peak process RSS. Keep startup and
transport visible. No adoption claim on this baseline.

[observed] The local codec uses the SHA round constants from Laser
std/sha256.lsr. Base64, SHA compression, padding, UTF-8, unsigned
conversion and the JSON parser are K. A contiguous byte loan with
length-prefixed spans permits embedded zero bytes. JSON retains linked
sorted object slots and replaces duplicate keys. An Arena[u8] probe
failed with "[LSR0107] unknown Arena method `as_slice`". The node
arena needs no byte view. Three tests passed. First verification said
"Lean cutpoint check failed. Function not proved." for fs_decode,
fs_sha and the codec test. Binding division and cast results before
the loops cleared all three (253/478 sites approved). These checks
do not establish codec correctness. The CLI comparison will cover
larger buffers.

[observed] Directory traversal and enumeration passed five tests
including bounded selection and filtering. Lean approved 346/660
sites. Linux directory records are parsed in K. The host still needs
to supply descriptor effects. Replay keeps prior read bytes in a
monotone byte loan. Shortening a reservation after a short read is
safe only for its unused suffix.

[observed] After merging the revised lane rules the scratch overlay
includes the original tests.rs verbatim in a test module that records
operate and read_request calls around the unmodified stock functions.
The Rust library and main.rs are unchanged during harvest. The first
harvest passed 1 library and 18 binary tests including seeded cases.
The racing test records calls without snapshots because a pathname
snapshot cannot track a held descriptor through atomic exchanges.
Direct library-only cases also require live adapter tests.

[observed] 121 pre-retention responses and resulting disk images matched.
The first vector test failed "FAIL test_fs_vector_0: pilot=Ok(0)
arm1=`test_fs_vector_0 0 0` arm2=`test_fs_vector_0 0 0`". A diagnostic
returned 100001 (grow request). Reserving the actual completed read
length and sizing the harness for the largest body gave 126/126 across
the three arms. The harness stores OS-provided byte ranges and completion
rows, never the derived K workspace. Rust produces the expected replies.

[observed] All 158 captured stock images and replies including
retention matched natively. The replay suite passed 163/163 across
all three arms, with 749/1153 sites certified in the joined library.
Cache totals reuse only the immediately prior valid 68-byte completion.
Payload creation occurs after admission and prior to the envelope.
Failed writes can leave linked payloads. Captured snapshots check these
partial effects and the live lock record.

[observed] The first integration run failed at the bounded test's root
open with "Os { code: 9, kind: Uncategorized, message: \"Bad file
descriptor\" }". Assigning the return slot on suspension overwrote
the pending call's fd. Publish fd and offsets only on ordinary success.
All 18 live filesystem tests and all 110 contract library tests then
passed. Rust owns the API conversion (including the lifetime of Files
returned to clients), syscall and callback execution. The caller lends
the session and buffer to K. Replaying a callback consumes its receipt,
so a FnOnce runs exactly once.

[observed] The revised lane contract replaces the earlier timing plan
with one smoke workload. Run check.sh bench once, alternating order
across three pairs of 256 resident gets of the same 4096-byte file.
Include process launch and pipes, use wall-clock nanoseconds and peak
KiB from GNU time, and check every response byte. No timing gate,
noise study or claim of adoption parity.

[observed] The initial 24 mutations rejected 22. Inverting release kept
the same removal count for two candidates, while changing which file
survived. Changing the missing-head refusal escaped the stale-present
case. Add a single referenced candidate and an absent head with a
non-null previous digest to the Rust harvest. Keep the two-candidate
case, the stale-present case and disk image comparisons. The live
snapshot suite also checks both stable sides of the symlink exchange.
The original race runs independently.

[observed] Sharing one Cargo target between the overlay and reference
reused a harvested test binary in the stock run ("NotPresent", 16
failed). A separate target-dir under scratch/target/reference fixes
that collision. The overlay holds a copy of the workspace. Its lib.rs
is replaced only for integration. The stock comparator restores all
source files before running the dependent.

[observed] Compiler dc92ac9b shares public records with flat integer
fields. A boolean in FsKind and a record argument in a two-module
probe both failed (see lane BLOCKERS.md). No repeated declarations
could be removed. The fixed join still serves nested records and edit
parameters. The base directory had no numbered snapshot at this merge.
Local helpers include fs_utf8, fs_cmp, fs_decimal, fs_uint, fs_sorted,
the Base64 and SHA-256 code and the JSON object arena. There are no
other Exact3 crate dependencies to vendor.

## Earlier Linux results on dc92ac9b

[observed] The joined native64 build on dc92ac9b passed Lean with
786 of 1,198 sites approved and 412 residual checks. The 173
non-racing JSON snapshots, including both stable sides of a swap,
matched the live K executable for reply bytes and postimages. Replaying
the completions gave 178/178 under laser test including five earlier
K tests. All 25 seeded mutants failed their named tests. The standalone
spelling check still matches 112 stock decisions. The adapter passed
the 18 unmodified tests and a separate direct API trace with 18
observations. The latter compares held parent behavior, cancellation
and retry, visibility during the callback, bounded refusals, name order,
link identity, rename, lock contention and visitor progress.

[observed] One check.sh bench run used the default release Cargo
profiles and clang -O3 -ffp-contract=off. Numbers include the Linux
request driver. Peak RSS is for the process, without per-object
allocation counts.

| Pair | First | Rust ns | K ns | Rust KiB | K KiB |
|---|---|---:|---:|---:|---:|
| 1 | Rust | 12159868 | 23585404 | 1536 | 1536 |
| 2 | K | 11283533 | 23765324 | 1536 | 1536 |
| 3 | Rust | 11308051 | 22907547 | 2304 | 1536 |

[observed] K was slower on all three pairs. This run does not support
replacement. The repeat-until-next-effect implementation reparses a
request after each host completion and retains all borrowed read bytes
through the request. Inventory uses 64 KiB reads but buffers complete
files for hashing. A byte loan has u32 offsets, so large requests can
fail even where a streaming Rust inventory succeeds. A caller-owned
Vec supplies physical storage and the receipt log. K owns span layout,
the allocation cursor, result object, names, traversal stack and
publication plan. The kernel owns locks and descriptors. The host
executes close requests and releases storage on teardown.

[inferred] This design favors a small auditable host boundary over
bounded replay time. Repeated work can become quadratic with the number
of effects. A continuing K owner with explicit checkpoints could reduce
it. This trial separates neither allocator cost nor repeat computation
from I/O. There is no evidence for Wasm or Windows execution, general
JSON equivalence, large-tree streaming, arbitrary allocation failure,
or survival of a native trap. The tests supply trusted receipt streams,
and Lean does not validate the system call ABI.

[observed] Additional first-line probes found that a request missing
its root returned JSON with exit 0. Stock returned exit 1 and
`Error: Custom { kind: Other, error: "missing root" }` on stderr.
The missing path and token in an initial lock request had the same
distinction. The K step now returns a fatal message for those fields
after cleanup, while the read server retains its per-line responses.
All five live probes matched the stock exit and streams. This change
followed the one baseline run and does not change the read workload.

## Earlier evidence boundary

[observed] On the earlier CLI path, Lean approved 788 of 1,201 sites,
leaving 413 runtime checks. 178 live vectors (173 captured snapshots
and five fatal argument cases) and 183 three-arm tests passed. The
first fully paired contract run passed 2,275 tests, failed 116 and
ignored four on each backend. The two failure name sets matched. An
earlier standalone stock run also failed
`forma_serve::check::tests::the_newest_job_is_built_and_a_failure_under_the_key_stands`
with "broken again: the newest build fails". See evidence.json for the
latest comparison. The port stops at rung 2. Passing the library tests
alone would miss these dependent failures.

[inferred] Existing failures prevent a clean integration claim even
when the same names fail with stock. The differential evidence covers
the Linux operations and traces exercised here. It cannot certify
the behavior of all possible interleavings. The per-effect history is
trusted and comparison of a reply alone can miss a wrong target, as
the first release mutation showed. Comparing postimages and testing
an unambiguous single candidate address that particular gap.

The earlier suite rejected all 26 mutants including the fatal-field
change. The original 18 filesystem tests and public API trace passed
again after that change. Line totals in coverage.csv follow BRIEF.md
and count the final empty segment in each newline-terminated file.

[observed] The last contract run on dc92ac9b passed 2,274 tests with K and 2,275 with
stock. Four tests were ignored in each. All 116 stock failures also
failed with K. The additional K failure was
`forma_serve::check::tests::the_newest_job_is_built_and_a_failure_under_the_key_stands`.
It passed in the first paired run and failed in an earlier stock run
(scratch/stock-dep.log). The cause remains unresolved.

## Earlier run on 91ed8193

[observed] The branch fast-forward to 0b618a2e6 included the compiler
sources for Update 4. Neither SILENT-FINDINGS nor STALE-BASE listed
this crate. All comparisons before the update used literal needles.
The joined implementation had no undefined calls, duplicate names,
f32 arithmetic or signed i64 slice declarations. The largest local
arrays were the replay harness's 512 KiB byte store and 8,192 u64
words of receipts. The Wasm command reserves a 2 MiB stack and runs
the exports in Node. No large local array is in the host ABI.

[observed] Update 2 corrected dynamic eq_at. fs_eq checks equal lengths
and compares the actual byte needle. The put, lock and invalid-path
vectors exercise both outcomes. The repro files for close and
RtlNtStatusToDosError now produce LSR0102. Update 4 supplied the local
arena views needed for separate writable codec output. The first
attempt to write a tail of a mutable byte slice got LSR0105. Keeping
a shared tail alive over the final write got LSR1003. End the view
inside fs_convert or fs_hash_span, then copy into the K-owned span.
The explicit K stack now reserves a child frame before enumerating.
An exhausted stack closes the acquired handle. The bounded-stack
test exercises the corrected arena budget in all three engines.

[observed] Snapshot 006 supplies JSON events, string unquoting, number
validation, UTF-8, SHA-256 and Base64. The eight copies are unchanged.
The source join takes the transitive dependency closure and converts
the digest indentation in the output. The local code owns the Value
projection, sorted object nodes, duplicate replacement, length-prefixed
spans, decimal padding, escaped reply writes and directory sorting.
It has no floating-point output or platform math to compare. The
private test bridge converts Values supplied by tests. Runtime Rust
executes effects and handles line transport and ABI conversions.
It contains no serde-derived filesystem type.

[observed] The generator starts with seed 1030002. For each of a
million iterations it compares JSON including errors and byte
positions, a retained index against indexed_blobs, byte and path
predicates, Base64 encoding and decoding, and SHA-256. Invalid UTF-8
participates in the byte comparison. Relative paths, stream guards,
generation keys, digest names, token and completion record checks
also receive a valid str on every iteration. Invalid raw inputs are
checked first, then a repaired string is passed to both implementations. The Rust executable
is also the process oracle on malformed data and every byte tag.
The number of JSON, index and Base64 refusals was 615,549, 689,280 and
448,258 respectively. All 846 process outcomes matched.

[observed] The coordinator advanced the compiler again during the
audit. Update 5 changed the Lean checker, so the complete check began
again with the new compiler and Rust 1.100.1. The native library with
its probes approved 1,090 of 1,552 sites. The 462 residuals comprise
224 nonlinear or wrapping expressions, 209 missing certificates,
17 untracked fields and 12 recursive or forward call sites. In fs_join
the u64 sum guard precedes u32 offsets, whose bounds remain checked.
The Wasm build includes fs_replay and approved 1,101 of 1,593 sites.
All 16 private tests and 178 committed receipts passed in Wasm.
The 173 live snapshots and five first-line error vectors passed too.
The three-way test runner passed 194 tests.

[observed] The original live Linux enumeration used getdents64. The
updated K uses fdopendir, readdir and closedir on both hosts. K chooses
the flags from an explicit ABI argument and handles alias expansion,
read limits, name validation, truncation, sort order and cleanup.
The host holds an opaque DIR pointer, invokes one operation per
request and copies the name before the next request. The Darwin code
uses F_GETPATH during harvest. Only Linux was available for execution.
The scratch location became a symlink during the update. The stock
test refused it with "path must be a real directory or regular file".
Resolving the target directory with pwd -P fixed the fixture roots.

[observed] The first copy mutation pass exposed seven visitor, six API
and thirteen directory survivors. Cases now check actual pending
operations, lock release, named and raw identity, sticky errors,
enumeration output, a special entry under quota accounting, invalid
parents, immutable copy policy and cancellation on frame allocation
failure. A later pass found two gaps at the delegation of leaf errors
and quota overflow. The tally test accumulates two maximum positive
stat sizes, then one or two bytes. A scratch disk exhaustion interrupted
a preliminary mutation run. The full check starts each pass from
the unmodified copy and requires its result file.

[inferred] A replayed completion does not prove that the correct effect
was requested. Live postimages and synthetic suspension tests complement
the receipt checks. The single byte workspace and its replay cost are
still real limitations. Inventory retains previously read blocks and
can fail where Rust can stream. The wide-storage reproducers document
the ABI issue. A bounded streaming implementation would require
different continuation state and a segmented result. The historical
timing sample predates these changes and is included only as the
one requested baseline.

[observed] The first full run on the new pin rejected all 26 named
mutants and 118 of 120 copy mutations. Moving the result assignment
under false in the direct operate entry still passed. That path had
tests for the pending effect only. The direct reply probe now calls
the generated ABI with the stock put refusal from case 14 and compares
the published length and bytes. Repeating the exact edit at api.lsrk
line 104 failed with "AssertionError: operate reply". The other edit
makes the loop guard inclusive after validating a relative path.
The last component returns from the loop and the guard never sees
the end offset. See mutation-survivors.tsv.

[observed] The initial comparison on 91ed8193 used TMPDIR under the
Cargo target. The unmodified gallery test at gallery.rs line 296
explicitly assumes that none of the components in its temporary path
is named target or node_modules. It reached a package-lookup refusal
instead of the expected destination check. Both variants now use the
same separate temporary directory under LASER_CACHE_DIR. Bindings
and archives use FS_BUILD_DIR irrespective of the test temporary path.


## Earlier integration on 91ed8193

[observed] The branch merge d25442609 contains the Update 5 compiler.
The crates tree matches the pin and the merge left the filesystem
sources and base 006 unchanged. The rerun rejected 119 of 120
isolated edits with zero timeouts. The sole equivalent change is
documented in mutation-survivors.tsv. The adapter passed all original
filesystem tests and the public trace. All 22 bypasses were detected.
The gallery fixture passed on both backends.
In the full contract package, each backend passed 2,274 tests,
failed 117 and ignored four. The sets of failing test names matched
exactly. The 10 ms write test measured 13.149619 ms with K and
10.796689 ms with stock Rust.
The 110 dependent library tests passed on each backend. The failure
names and commands are in evidence.json. Rung 3 requires the whole
dependent package to pass. The evidence stops at rung 2.

## Response to the independent audit

[observed] The review found no wrong output on completed inputs. It
timed out at 300 seconds on 4,000 flat names. The old visitor replayed
the entire log, reconstructed a sorted prefix by shifting offsets and
scanned each growing object again. K now owns a persistent traversal
cursor with return indices, pending leaf, completion position, held
directory chain and unpublished output nodes. It builds each sorted
stream with a heap in a local arena and saves the ordered offsets in
the byte store. A K continuation advances reads and enumeration
without starting the enclosing call over on each chunk. Sorted keys
can append directly to a JSON object.

[observed] The inventory path now stores its eight SHA-256 words,
pending block and a single 64 KiB read window in the loan. The byte
total is u64. The final hash overwrites the same region after close.
The recorder saves a completion position with each inventory write so
the replay can run K before the next write. Storing only the finished
digest in a receipt would have tested the host instead of the K hash.

[observed] While checking the replacement reader I found that I had
copied the interrupted-read retry from the read-to-end entry. Inventory
uses File::read with error propagation. Adding an interrupted completion
produced this failure before the correction.

~~~
  FAIL test_fs_inventory_interrupted: pilot=Ok(0) arm1=`test_fs_inventory_interrupted 0 0` arm2=`test_fs_inventory_interrupted 0 0`
~~~

[observed] A synthetic interrupted inventory now returns errno 4 after
closing the file. The ordinary reader retries at the same offset and
propagates errno 5. The mkdir and size probes exercise 17 versus 18
and the two sides of the signed file size limit. Synthetic span headers
exercise a sum of 2³² without allocating 4 GiB. See the
[audit response](AUDIT-RESPONSE.md) for the controls and test names.

### Scale after the traversal change

[observed] Fresh processes, one measurement each in seconds on the
shared Linux machine. The sizes are directory entries for the first
eight samples and bytes for the final three. Both status and bytes
must match. The full set is in evidence.json.

| Operation | Size | Rust | K |
|---|---:|---:|---:|
| names | 500 | 0.0041 | 0.0055 |
| inventory | 500 | 0.0077 | 0.0159 |
| names | 1,000 | 0.0044 | 0.0065 |
| inventory | 1,000 | 0.0130 | 0.0333 |
| names | 2,000 | 0.0121 | 0.0177 |
| inventory | 2,000 | 0.0372 | 0.0645 |
| names | 4,000 | 0.0209 | 0.0437 |
| inventory | 4,000 | 0.0705 | 0.1123 |
| get | 16,777,216 | 0.1410 | 0.1410 |
| inventory | 16,777,216 | 0.0155 | 0.1090 |
| inventory | 4,294,967,297 | 4.7727 | 33.9344 |

[observed] The wide sparse file ended with a single X byte. Its
inventory count and digest agreed with stock. In a separate run before
the interrupted-read correction, GNU time reported 3,072 KiB peak
RSS for K and 1,536 KiB for Rust. The response was

~~~
{"value":{"data":{"bytes":4294967297,"sha256":"e6ab574adf6fe3c4b9c3c95e47b31765f1794a69f3599ce15306cbc2b9316989"}}}
~~~

[observed] I separately ran the optimized CLI pair at 176524931
on one random file per size. Each process wrote to a pipe. I compared
the SHA-256 digest of the complete output stream, including the final
newline. Wall seconds and peak RSS in KiB came from GNU time. The
original audit measured 35.32 seconds and 1.57 GB for a 256 MiB K
read on the older implementation. The samples were taken at different
times and machine loads.

| Input MiB | Rust s | K s | Rust KiB | K KiB |
|---|---:|---:|---:|---:|
| 16 | 0.23 | 0.16 | 44,252 | 33,024 |
| 64 | 0.59 | 0.48 | 174,940 | 89,088 |
| 256 | 2.35 | 2.24 | 698,424 | 393,984 |

[inferred] Each completed directory costs O(n log n) comparisons. A
request can still replay its initial path, arguments and lock checks.
Explicit path lists and copy publication can replay earlier work.
Out-of-order JSON insertions can still cost quadratic time. Inventory
retains a log row per kernel call and one result per file. Frames and
directory names remain allocated until request completion. A single
Rust Vec and a fully materialized request or result may exceed the
u32 slice limit. The directory and CLI rows remain partial.

### Update 6 checks

[observed] A local sparse clone of f3f06defe contained the filesystem
crate and the published base. The check was launched from outside
the checkout. A separate empty-cache build used only K sources,
the source order and the joiner, with RUST_TREE and EXACT3_BASE unset.
The joined code matched byte for byte and the compiler emitted the
same verification hash. The current compiler accepts public nested
record imports and edit loans. The join still selects private helpers
and fixed-array digest operations from the unmodified snapshot.

[observed] The first Wasm link on Clang 18.1.3 failed with
`undefined symbol: memmove` for repeated checkpoint copies. I
stopped that run after the process comparison. The compiler wrapper
requests bulk memory so that overlapping moves lower to memory.copy.
The independently rerun Wasm module had no imports. The native
and Wasm counts below include private probes.

* Compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039, rustc 1.100.1 (20ddd0171 2026-11-25).
* Native hash `22643a9023441ad2c55c817b8479964a6498e1af3f7920a31e87d5dc1e3bd552`.
* Native Lean approved 1,710 of 2,335 sites. The 625 residual checks stay enabled.
* Wasm Lean approved 1,724 of 2,381 sites. Node passed 46 private tests and 178 receipts.

[observed] The native differential passed 224 tests on optimized, forced-check
sanitizer and Pilot builds. K matched 846 process executions and
21 scale cases. Each generated decoder entry matched on
1,000,000 inputs including errors. The refusals numbered
615,549 for JSON, 689,280 for indexes and 448,258 for Base64.
The check covered 5 distinct racing inputs on stable fixtures.

All 30 named mutations failed the targeted tests. Of
480 kmutate edits across 13 implementation files, 469 were refused
and 11 were equivalent with zero timeouts. Four previously
sampled equivalences were rerun separately. The live adapter passed
19 tests, including 18 unmodified tests. All 18 public trace observations
matched. The gate observed 22 K entries and rejected 23 bypasses,
including the exact Rust visitor substitution.

The contract package passed 2,274 tests with K and 2,275 with
stock Rust. K failed 117 and ignored 4. Stock failed 116 and ignored
4. The runs shared 116 failing test names.
In the full pair, only the adapter failed `forma_rows_check::a_worst_case_write_is_checked_within_the_budget`.
The full check returned 1. Both dependent invocations exited 101.
The failing names, commands, compiler identity and counts are recorded
in evidence.json. Rung 3 remains blocked.

[observed] The sole difference in the full pair was the 10 ms Forma CPU budget
at contract/cli/tests/it/forma_rows_check.rs line 478. The adapter
run reported 11.914777 ms. I reran just that test with stock first,
then restored the adapter through the integration script. Both
isolated invocations exited 101. Stock took 11.466694 ms and the
adapter took 12.108316 ms. The integration control observed 22 K
entries. The isolated adapter test recorded zero completed calls
through those entries. Its timed body parses a design and checks
102 in-memory rows. The timing failure reproduces on stock and
remains in the recorded full comparison.

```bash
cargo test --offline --locked -p contract --test it \
  forma_rows_check::a_worst_case_write_is_checked_within_the_budget \
  -- --exact --test-threads=1
```

## Bounded Directory walks for contract/cli

[observed] The consumer at merge 549c1a092f already has a K policy
walk. Its host retains a stack of Directory and Vec<String> pairs
between requests. [The shared module](EXPORTS.md) gives that caller
a K-owned descriptor stack, pending ticket, bound, error, selection
and release protocol. The consumer must still adopt it. No change to
contract/cli or its coverage is claimed here.

The batch is the table that fs_api operation 6 already writes. Each
child borrows the suffix after its parent's table. The walk reads
names by offset, so no additional name list is needed. The test
driver splits a Rust byte vector to fit the existing host interface.
The walk itself stores six u32 fields per frame. A stale completion
cannot publish a handle. A failed close still consumes its frame.
Admission reserves one ticket per eventual close.

[observed] Directly borrowing a local fixed row array as editable
failed with LSR0107. Forwarding an editable row borrow as a read
view failed with LSR0105. The public functions now forward one
exclusive loan. Pure K tests exercise individual record transitions.
A separate sibling import uses the generated row ABI on zero to
three frames. The native example compares 39 bounded batches with
the stock library, including retained handles after a path swap.

The first sample found missing cases for a short row loan and empty
buffers. The extra tests cover those and the final close ticket.
The pilot sample also found two equivalent comparisons. Their
explanations are in mutation-survivors.tsv. Untouched files keep
the sweep at a13882479 with its pin and input hashes. A full rebuild
still runs the named faults and all live comparisons.

### Process diagnostics

[observed] The host used to select the EOF category, format line
and column twice and construct the fallback error string.
The K terminal function now supplies the category plus both Debug
and Display strings. The Rust error implementation forwards those
strings and converts category tags to io::ErrorKind. The guard on
label allocation is a fast exit. Removing it still propagates the
same sticky allocation error. This was the sole survivor among
29 seeded changes in this file. The adapter still transports lines
and cannot pass one input or output wider than the u32 loan.

### Directory completions

[observed] The old shim saturated the entry limit in Rust, appended
six words to the history and recognized which results should run
the stream continuation. K now checks the history cursor and row
length before an edit. It appends the completion and returns the
next request. Rust supplies initialized physical storage, raw syscall
results, opaque streams, owned File conversions and open-ended caller
closures. The shared bound helper handles the u64 entry limit. The
first completion sweep rejected all 14 edits. The NT implementation
and its test suite still require a Windows host. PORTING.md leaves
these platform files untouched.

### Check on cd28128f64

Compiler 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039 with rustc 1.100.1 (20ddd0171 2026-11-25)
and Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. All eight base files match snapshot 007.
Native Lean approved 1,859 of 2,534 sites with 675 checks remaining.
Wasm approved 1,873 of 2,580. The separate two-module import
test approved 13 of 43 sites. The [evidence](evidence.json) records the
generated interface hash and commands.

The reference passed 18 tests. The harvest passed 22 tests.
All 112 guard decisions matched. Each of the optimized, sanitizer
and Pilot runs passed 231 tests. Wasm passed 53 private tests and
178 replay traces under Node. The 173 snapshots and five fatal
requests matched. Five distinct racing inputs had stable fixtures.
Four imported walk tests and 39 live bounded batches passed. The
three decoder entries matched on one million generated inputs each.
K matched 846 process executions and 21 scaling cases.

All 36 named mutations were rejected. The new sweeps rejected 40 of
40 Directory edits, 14 of 14 completion edits and 28 of 29 diagnostic
edits with no timeouts. The sole equivalent change preserved the
sticky error. The two unsampled equivalent Directory changes were
rechecked. The earlier 13 files retain 480 seeded edits with 469
rejected and 11 equivalent on the same pin. Four earlier equivalents
were checked separately in that run. See mutation-survivors.tsv.
The adapter passed 19 tests with 18 public observations matching.
The generated entry wrappers observed 26 entries. All 27 bypasses
were detected, including the equivalent host substitutions.

The full check returned 1. Only the two contract commands failed,
both with exit 101. K passed 2,274, failed 117 and ignored 4.
Stock Rust passed 2,274, failed 117 and ignored 4.
The same 117 tests failed on both backends and in the pre-change baseline.
Rung 3 remains blocked. Shipping Rust remains in place.

### Matched workloads on cd28128f64

[observed] The three pairs from `./check.sh bench` each read the same
4,096-byte file 256 times through the resident reader. The driver
checked every reply. Times include process startup. Peak RSS is from
GNU time on Linux. No speed threshold was applied.

~~~csv
pair,first,rust_ns,k_ns,rust_peak_kib,k_peak_kib
1,rust-filesystem,21443821,42644626,2304,2304
2,filesystem,44414624,44895475,2304,2304
3,rust-filesystem,33353148,58250212,2304,2304
~~~

In the scale check the 4,000-entry names request took 0.0339 s
with K and 0.0229 s with Rust. Inventory of the 4,294,967,297-byte
sparse file matched in both count and digest. K took 43.3735 s
and Rust took 5.4616 s. These are individual samples on a shared
host. The streaming window bounds payload storage for inventory.
Unbounded single loans and aggregate outputs remain unresolved.

## Ordered directory completions for contract/cli

[observed] At 03cc742837 the consumer exposes a nine-word surface
scan. Its host retains the current path, selected path and iterators.
The [new module](shared/fs_pins.lsrk) owns the ordered history, path
joins, request bytes, read results and the open and selected row ids.
It returns the nine words for the existing scan. The caller still
chooses operations, supplies timestamps, performs I/O and holds live
OS objects. Both interfaces are listed in [EXPORTS.md](EXPORTS.md).
The bounded Directory layout is unchanged. No consumer file changed.

An entry costs a row and one copy of the complete path including its
leaf. Later probes can reuse that span. A read or write retains its
body once, including a partial read on error. The caller must grow
the history with the pending row intact and retain the prefix until
the generation ends. This trades retained storage for stable byte
ranges and retries without repeated writes. File sizes are u64. The
individual loans still have u32 lengths. No coverage row advanced.

[observed] The first nested example failed on all three engines. A
close kept the just-closed row active. The parent of the open row
restores the correct iterator and the child path remains available.
Review also found that cancellation on the final close ticket could
strand an open frame. The final ticket now stays pending until the
close is performed. A cancelled close with space left records the
cancellation and leaves room for cleanup.

[observed] Update 7 accepts a local fixed array of imported rows
containing a second record. Passing its mutable slice directly works.
Chaining take_mut on the temporary record loan produced LSR0107.
The test for growth now copies the pending prefix into a second,
shorter array and lends it directly. The driver validates the v2
test report, path, completion status and actual passes for the new
import and the joined replay. Existing invocations used one path each.

[observed] The [live differential](oracle/pins.rs) checks 514 ordered
completions across 96 files, two directories and a missing path.
It overwrites the original write and read buffers, then checks all
retained spans after removing the tree. A separate local experiment
connected the unmodified scan and its path and timestamp predicates
from contract/cli to the new module. Eight operations selected
`logic/a.rs` and drained the directory on all three engines. This
scratch experiment is outside the automated gate. Adoption and full
Forma and surface comparisons belong to the consumer.

[observed] After the cancellation change the first sample let through
three edits. One accepted a close without space for the pending row.
Another rejected a valid last row in an exact-sized loan. Both now
fail focused tests. The third writes a slash at the first byte of a
nonempty name and overwrites it immediately. See the equivalence in
[mutation-survivors.tsv](mutation-survivors.tsv). Unchanged source
files retain the earlier sweep, including the three additions at
da104568c7. The earlier hashes and compiler pin remain in the evidence.

## Second independent audit

[observed] The Darwin reviewer confirmed the visitor row and found
five undetected mutations. The receipt corpus is CLI traffic. It
never calls the public visitor with a caller-provided function. A
plain count of completed K calls also missed a substitution that ran
K with an empty callback, ignored the result and used Rust's visitor.

The [five added tests](visit_tests.lsrk) exercise callbacks, special
Finder entries, both stat flag values, inventory count storage and
saturating page subtraction. The first run of the joined local tests
passed 63 of 63 on each arm. The individual fault runs rejected all
five audit edits. In the exact-limit mutant Pilot reported an overflow
at -1 and both native arms trapped. No production K change was needed
for these findings. The inventory test uses a synthetic EOF cursor to
isolate the stored length, so it makes no claim about the hash of the
skipped input. The live sparse-file test covers that digest.

[observed] The new [visitor challenge](oracle/challenge.rs) exercises
a real directory separately from the baseline trace. The test linker
changes a byte in the returned callback path and makes a successful
terminal result carry EIO. The public callback and caller must each
observe that change. In the substitution run all 26 ordinary entries
were present and the trace still equaled Rust's. The gate rejected
the unmodified path and success returned by the fallback.

On Darwin the execute-only ancestor probe may return permission
denied. The API harness now compares that outcome with stock, including
the OS error text. A synthetic name-folding test accepted differing
volume outcomes and rejected a changed request. The independent audit
ran the previous Darwin executable. The revised check ran locally on
Linux. No Darwin integration pass is claimed.

The visitor still owns traversal decisions and all callback failures.
A function parameter in K can select a known implementation. It cannot
capture a caller's closure, its borrowed descriptor or its arbitrary
Rust error. The host lends the parent and transports the callback
result. K issues the next request or unwinds. The two partial sources
still use a u32-addressed workspace. The single-loan and arena probes
still reject u64 extents. Local nested numeric arrays improve the
shared walk but cannot extend a loan or provide an NT host. The six
coverage rows retain their audited status.

## Current run

[observed] The check on e81dce2573 used compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1 (20ddd0171 2026-11-25). Exact3 remained at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The eight vendor files match snapshot 007. Native Lean certified
2,100 of 2,829 sites with 729 checks remaining. Wasm certified 2,114
of 2,875 with 761 remaining. The two import builds certified 119 of
169 for the ordered walk and 13 of 43 for the bounded Directory.

The Rust reference passed 18 tests and the harvest passed 22.
The guard matched 112 decisions. The 173 stable snapshots and five
fatal requests matched. Five racing inputs had stable fixtures.
Optimized native, ASan/UBSan and Pilot each passed 241 tests. Node
ran 63 Wasm tests and 178 receipts. The import clients passed five
ordered walk tests and four bounded walk cases. The live comparisons
matched 514 ordered completions and 39 bounded batches. Three decoder
entries matched one million inputs each. All 846 process checks and
21 scale comparisons matched.

All 46 named mutations were rejected. The new kmutate sweep refused
118 of 120 across directory, inventory and visit with two equivalent
edits and zero timeouts. One earlier equivalent edit was checked
separately. The 13 files retained at 335a4d4504ee account for 443
seeded, 433 refused and ten equivalents, with five additional edits
rechecked separately on that pin. The ordered walk retains its
3214567e49a7 run at 6c405ff2b5 with 39 of 40 rejected and one
equivalent overwrite. The adapter passed 19 tests and
matched 18 direct observations. The witness observed 26 entries,
verified the two visitor outputs and rejected all 28 bypasses.

The full check exited 1. Only the two contract commands failed,
each with exit 101. The adapter passed 2,274, failed 117 and ignored 4.
Stock passed 2,274, failed 117 and ignored 4.
The same 117 test names failed with each backend.
Rung 3 remains blocked. Shipping Rust remains in place.

### Matched workloads on e81dce2573

[observed] Each pair ran 256 reads of a 4,096-byte file with
`--serve-reads`. The driver compared every response. Times include
process startup. GNU time measured peak resident memory on Linux.

~~~csv
pair,first,rust_ns,k_ns,rust_peak_kib,k_peak_kib
1,rust-filesystem,36741631,49125294,2304,2304
2,filesystem,94571323,98279830,1536,2304
3,rust-filesystem,38836266,80104723,1536,2304
~~~

Listing 4,000 names took 0.0647 s in K and 0.0289 s in Rust.
The count and SHA-256 digest of a 4,294,967,297-byte sparse file
matched. K took 74.4107 s and Rust took 10.9019 s. These individual
samples came from a shared machine. Streaming inventory bounds the
payload window, while a single large request or retained aggregate
still needs to fit one u32 extent.

## Toolchain held Directory on Update 7

[observed] The two earlier contract/cli exports already cover both
requests. The toolchain caller needs an NT directory lease and a
six-word response for xtc_win_step. The 272 waiting lines belong
to toolchain. The K job uses explicit slot, generation and ticket
fields. A native HANDLE never occupies the Unix Directory fd field.
K retains the root identity separately from each queried child. Two
temporary slots suffice because a child is inspected before the prior
owned parent can be dropped.

[observed] Directory::child takes a single name. Only open_confined
accepts a path and normalizes both separators. A missing component
must never conceal an invalid later name. The first implementation
allowed a multi-component child. The single-name tests now check
both separators. For this host boundary the loan carries the raw
little-endian Windows code units. The job rejects unpaired surrogates
and limits components in UTF-16 units. The borrower guarantees the
same backing bytes across callbacks. The completion checks length and
request identity. It cannot detect substitution of an equal-length
loan. The host must also keep the leased root bound and live.
Unlike the Rust try_clone path, borrowing has no duplicate-handle
failure. Times and the identity query use the same file handle, in a
different order from Rust. These are limits on equivalence.

[observed] Running `./check.sh nt` on Linux x86-64 refreshed the NT
entry in evidence.json. The other entries retain the earlier run and
its dependent failures. Native Lean certified 43 of 62 sites and kept
19 runtime checks. Nine import tests passed on optimized native,
ASan/UBSan and Pilot. The first mutation sample missed eight edits.
New device, surrogate and reply vectors reduced this to two equivalent
edits. After the leaf correction the new sample exposed the COM9 and
forbidden-character gaps. The final run rejected 39 of 40 with zero
timeouts. Clearing a zero result on a pending or failed job is
equivalent. See mutation-survivors.tsv. Six targeted edits each failed
their designated tests.

[observed] The transport passed 12 scripted jobs. The optimized K
validator matched 1,000,734 path classifications from the pinned
Rust name function applied component by component. Only the test
harness extracts name and refuse. The standalone K build requires
neither Rust nor the toolchain crate. A separate
`bash oracle/nt_consumer.sh` probe ran the actual XtcFileLease
and xtc_win_step functions from this checkout on all three engines.
It checked success, optional absence, OS failure and a reparse point.
No other crate's production code was copied into the port.

[observed] Clang and LLD produced an x86-64 PE DLL with six imports
and eight exports. The driver has no Rust dependency. The host has no
Windows kernel. The Windows junction and replacement smoke test and
the original Windows suite remain unrun. The portable subset of
directory_windows.rs is partial at rung 1. This gives no evidence of
live NT parity or NT performance. The previous timing and RSS samples
apply only to the Unix workload.
