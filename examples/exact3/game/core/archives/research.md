# Archive port study

## State and data

[observed] The lead supplies the common records, SipHash, byte reader,
shape codec, and compact-section LZ implementation through base/join and
base/data.join. Saves currently exports a header reader. The archive join
consumes that reader and implements a local walk of the remaining wire
format in frozen.lsrk and format.lsrk. No external Rust dependency is part
of the algorithms. The Store is an object supplied by the caller. A host
adapter must perform those specific effects, including injected refusals.

The Rust BTreeMap and BTreeSet uses became a sorted key and byte-total
table, a binary search into the response ranges, and two pinned root
slots. K computes the offsets and lengths and controls visibility. A
failed read can still reserve an attempt from a valid root header and
body. Corruption invalidates one candidate, whereas a Store error aborts
the whole operation. Only a successful root put advances the baseline.
The next capture uses the committed revision even if the world advanced
while the previous delta was detached. Reclamation keeps both generations.

K splices page records in a contiguous byte range. It preserves untouched
spans, drops overlapping spans, inserts replacements in order and rewrites
live references when compacting. The scratch size grows on a capacity
response. Linear insertion can be quadratic for large page sets. Repeated
validation is also visible at the ABI, where the adapter asks K to check
a staged root and reindex it. The largest reference world exercised here
had 64,000 entities. The u32 slice ABI limits a single contiguous loan,
including a concatenated batch of blobs. Larger stores and allocation
failure at the host are unverified.

Queue links, active slot, reusable slots, shutdown, tick and both error
registers occupy a K-managed array. Only a keep for the same key can
replace the queue tail. The host pins each typed payload by slot and
removes it before releasing the mutex and invoking an effect. K consumes
the completion, frees the slot and records the first unacknowledged
error. The replay fixes the interleaving to exercise both error registers,
coalescence, capacity, an in-flight operation and shutdown. It does not
exhaust thread schedules.

## Boundaries

[observed] format and assembly have K bodies for the wire records, digest,
span validation, batch selection, fallback and serialization. The storage
loan and Store call are native effects. The inline overflow test uses an
adapter for its private BTreeMap and Vec arguments. The public path uses
the K index. Private decode failures become an invalid candidate where
the public Rust caller also discards that candidate. Compaction reports
the public offset or reason. K builds the archive error text using the
supplied store or data error detail.

[observed] The callback workaround in WORKAROUNDS 15–17 removes the
earlier need to pass a Rust function through the ABI. capture.lsrk keeps
the current row, page index, page limit, next free word, full flag and
section index. The host resolves a typed provider at that index. K
distinguishes an omitted page on a full capture from an explicit deletion
on an incremental capture. It also distinguishes a digest, absence, new
bytes and an unchanged resource. The backing vectors hold K tables and
opaque encoded bytes. The column schema and saved dirty page lists
belong to the external Sim and Store providers. K computes the capture
layout and the order of effects, including the delta and root puts.

effects.lsrk controls enumeration of attached content, adoption of an
explicit bundle list, saving, construction of Content and typed loading.
It holds no Rust pointer. For a transform the worker dispatches get,
calls the pinned user function on a successful read and requests put or
drop on success. A failed operation supplies its refusal to K immediately.
The worker releases its mutex before invoking an effect. Rust supplies
the native synchronization objects, the caller's game, the arbitrary
builder and transform, Store calls and the save and load routines
belonging to other files. The archive production build has no Rust input.

[observed] The comparison audit found four dynamic eq_at sites. Name,
capability and queue comparisons check lengths first. Adoption checks
the remaining bytes before comparing a complete id and shape. Tests
distinguish equal-length keys and shapes that differ in one byte and
shorter buffers. The archive group uses no f32 arithmetic, Slice[i64]
or arenas. The largest production scratch array in the joined providers
is the 16 KiB LZ table. Both targets build with the default stack.

## Evidence and limits

[observed] The stock crate and integrated copy use the same test inputs.
In a recording copy of the fixtures the harness intercepts assembly,
commit and freeze. It includes a supplied-content baseline, a one-put
follow-up, an invalidated delta, and a small v3 save. It compares all
830 recordings byte by byte, including 34 assemblies, 90 commit traces
and 706 compactions. Names, accesses, serialized blobs, returned errors,
statistics and history flags contribute to the ordered traces. The small
fallback case, writer reconstruction, compaction, 692 refusals and 177
prefixes run through the three-build replay. The large recordings and the
generated million-case streams use the native ABI. Wasm32 coverage includes
the prefixes, root validation, digest rejection and two compact outputs.

The generator compares Debug and public Display text for public errors,
complete successful bytes, and observed reads for assembly and open.
Open compares the exposed uncertainty and reclaim flags. Its hidden
baseline and next-attempt values are covered separately through commits
and the private K replay. The four streams have 1,000,000 cases each.
The 49 skip controls use the same client with one entry bypassed. One
control initially reset the state instead of preserving it. That change
itself invalidated history, so a no-op became the distinguishing fault.
Flush between sequential control submissions isolates each bypass.

The additional providers.py client uses the supplied-content game in the
original frozen fixture. It compares pinned bundles, reopened hash,
span and row counts, statistics and assembly bytes on two captures.
Bypassing pin, page, resource_reply, count_span, resource, header, expand
or ack individually breaks that equality or aborts the client. The
first compilation lacked CARGO_PKG_NAME for the components macro.
Setting the package name as in the main recorder fixed the invocation.

The 28 K tests require equality on optimized native, sanitizer and Pilot.
Twenty-five targeted changes require a named failed test. The additional
kmutate check samples six faults on each of eleven files. Of the 66,
64 are refused. Two equivalent changes remain in the receipt. One
returns the same maximum u32 on the equality boundary. The other
defers a sticky decode failure to the next guard. The exact locations
and reasoning are in mutation-survivors.tsv. The independent audit
compares the result at each site and rejects timeouts.

Earlier survivors prompted cases for both root names, malformed
suffixes, repeated-length capability names, content arguments, resource
order and duplicates, short output, adoption, row counts, empty
capabilities, premature fallback, exact queue capacity, malformed run
sizes, past-end offsets, wrong blob keys and store and decode error
messages. The broader sweep adds twelve tests for private state and boundary
conditions. All 40 pass on three backends. It runs the default 40
kmutate changes for each of the eleven files. Each native run joins
the modified source from the copy with the shared providers, extracts
the relevant replay functions with their transitive callees, and
requires a zero result. This rejects 432 of 440 changes. Eight preserve
the result, including the two in the smaller sample. See
mutation-survivors.tsv for each argument. The two samples overlap.
The sweep leaves other mutation sites untested.

The sweep exposed missing tests for an empty queue's tail, resource
id truncation, nonzero offsets in concatenated blobs, an invalid UTF-8
capability name, non-text argument bytes and output capacity taking
precedence over a missing later payload. Capture reserves two allocator
rows and eight words per row, with six fixed offsets plus two per
capability. It now checks those bounds before multiplication and tests
each boundary without allocating a multi-gigabyte buffer. The host
uses checked narrowing at count and offset boundaries. K reports
missing saved-column metadata before using the page count. The adapter
restores the original panic for that invalid provider.

## Clean checkout

[observed] The ordinary check and standalone K builds ran on Linux
x86-64 from a Git archive of 9f8c94ebc extracted under a path containing
a space. Both used fresh cache directories under scratch. The separate
build with RUST_TREE unset used the committed K source. Generated
evidence now stays in the output directory until a successful run is
reviewed. The file manifests before and after the checks matched
for all 30,222 extracted files, including content and permissions.
The standalone and ordinary builds produced identical K source,
Rust bindings and WebAssembly. The adapter uses Cargo artifact paths and encoded rustflags.
The script handles Bash 3 empty arrays and the macOS byte unit for
ru_maxrss. An Apple Silicon host was unavailable.

The snapshot adapter previously used the shared compactor directly.
It now calls the exported snapshot serialization entry, with a separate
bypass control for the direct compactor. The ordinary check also runs
the eight typed provider controls. Supplemental mutation tests and their
receipt were added after extraction. The production K, main replay,
integration adapters and main check inputs agree with the archive.

## Authoring

[observed] The compiler requires exclusive loans to end before patching
a preceding field. gc_archives_expand_one holds the suffix loan, and the
truncation trial scopes the shared input before restoring a changed byte.
The early compiler rejected cross-file record calls with explicit targets.
The lead's ordered join remains the build contract. The emitted Rust
binding takes small records by value and larger records by reference.
A mismatched borrow produced E0308 in the first integrated build with
archive error text. The adapter step was rerun on the same K library
after correcting the argument. SnapshotOp is also passed by value.
The focused compile exposed the same E0308 on three new calls before
the clean check. An early manual -L dependency=debug/deps
failed with E0463. Reading cargo --message-format=json fixed it.

A truncated capability initially gave "a count whose entries fit in the
remaining bytes" at 657 instead of End at 662. Save parsing now uses the
ordinary count there and the root keeps its stronger eight-byte check.
The small fixture includes every proper prefix and selected byte changes.
The verification reports 706 approved and 603 residual checks on each
target. Residual sites retain runtime checks.

## Timing and memory

[measured] oracle/baseline.txt is the first prefix trial. Rust formatted
names and accessed an empty FaultStore, while K received an empty mask.
It cannot support a speed comparison. The replacement workload compacts
an uncompressed 2,184-byte Drift snapshot into 1,914 bytes with the same
inputs and output on both paths. See README.md for the pairing protocol.
On this shared Linux host the first nine-pair run in oracle/drift.txt
had medians of 12.67 ms for Rust and 6.00 ms for K per 1,000 compactions.
A repeat on the final library in oracle/drift-final.txt measured 12.35 ms
and 5.85 ms respectively. Combined peak RSS was 10,752 KiB on both runs.
These measurements exclude capture, durable I/O and queue scheduling.
Variation between runs and the combined process prevent a general speed
or memory claim.

[observed] The test registration program refused the host's default Bun
1.3.14. The runner now reads packageManager in the reference tree and
selects the installed matching Bun. The registration test passed with
1.4.5. Both Cargo packages were restarted using the same integrated tree
and verified static library. No test source, assertion or filter changed.

## Integrated result

The final unfiltered Cargo runs passed 887 tests in exact-game-core with
19 ignored by the crate, and 11 in exact-game-foresight with none ignored.
All six autosave and three frozen tests, plus the inline overflow test,
ran on the adapter. The dependent's parallel rollout uses freeze and
open. The integrated recording harness passed all ten cases, with zero
differences from the stock trace directory. The lead join checked 172
sources with zero diagnostics. The receipt is for the archive group.

The first aggregate ledger attempt stopped on the Delivery receipt at
an earlier compiler pin. After the integration merge the group ledger
accepted the individual receipts. Direct validation checks the six
archive rows against GROUPS.tsv, source lines, paths, pins, evidence
and digests. The lane report records the earlier failure.

## Round 3: audit response (2026-12-15)

[observed] This round changed no implementation K; every change is in
the oracle, the check and the coverage table. AUDIT-RESPONSE.md maps each
finding to its change and covering check. The counts in the sections
above (28 replay tests, 706 Lean approvals, the 66- and 440-change
samples) are earlier rounds' and are superseded by evidence.json.

Mutation. kmutate ran once per implementation file with a sweep command
that builds every three-arm test, the whole Rust-labelled corpus and the
recorded writes natively into one executable (oracle/kmutate.sh). It
seeded 2,777 faults and refused 2,474. Rechecks after each round of
vectors brought the 303 survivors to 120. Six of those change only which
store reads the provider makes, whether a root opens, or whether a short
loan is reported. The sweep cannot see that, so oracle/regmut.py links
each into its own K-backed crate and requires oracle/regressions.rs to
change. mutation-survivors.tsv gives the reason for each of the other
114 changes. Two claims in the earlier survivor table were wrong in
mechanism. A reader error is not "sticky": gd_error overwrites and no
read checks r.code first. Repeated reads still give the same answer,
because a later read can only succeed (leaving the code) or fail with
the identical truncation error. The table now says that.

What the faults found. The live corpus drivers treated "short loan at
the largest size" as a refusal, though the host would grow its buffers
without end; they now count it as a mismatch, which refused the
FULL-on-any-shape-error mutants. Saves were truncated only at sampled
positions; every position is now cut. The span entry minimum and the
duplicate-capability scan past the second name had no input at their
edge. A resource with stored bytes of length zero was never last. A
compressible resource (1 KiB, past the 512-byte compression floor) was
never assembled. An unchanged resource never sat past the column count
in a recorded write. Each now has a Rust-labelled vector.

Inferred limits. Equivalence arguments that rely on the host contract
(index loans of at least 256 words, pairs lent whole, tapes produced by
expanding the same root) hold for adapter/reader.rs and the corpus
drivers, not for an arbitrary caller of the exported entries.

Timing. oracle/regressions.rs now fails if opening a root with 64,000
distinct attempts takes more than 400 times as long as with 2,000 (best
of five). Stock Rust measured about 32 and the K-backed build 61 to 75
alone, and 121 with three copies running beside it. K grows faster than
Rust over this range although both are n log n (a heap sort here, a
BTreeMap in Rust); the difference is not explained and cache effects are
not separated [inferred]. A first
bound of 60 over 2,000 to 20,000 attempts failed in the clean check at
70.7 while the cargo suites ran in parallel. Wall time on a shared
machine needs a wide range or a step count; K exposes no step counter
to a native caller.

Compiler update 6 (335a4d45). [observed] After `origin/port/exact3` was
merged, the clean check was run again from a `git archive` of HEAD. It
produced an `evidence.json` byte-identical to the one from the
pre-merge run on the same compiler: Lean 745 approved, 658 residual on
both targets, and every count the same. Update 6's shared records,
function parameters and borrowed arenas would not change any row here.
Archives has no duplicated record and no exploded parameter list that
costs anything, so no workaround was removed. The kmutate sweep was not
repeated. It ran under 91ed8193 on K files that are unchanged since,
which update 6 allows.
