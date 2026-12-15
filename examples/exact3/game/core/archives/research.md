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

Two files remain partial. The Rust host projects the typed world and
dirty-page iterator, invokes component, resource, args and capability
encoders and retains the detached ABI rows. Sim creation and reconstruction
still require the caller's game, Content and save/load implementation.
The frozen descriptor in K publishes the ranges, identity, tick and
opening mode. Rust holds the immutable bytes and supplied bundles.
The worker uses native threads, synchronization and a caller-provided
move-only transform. There is no generic K save/load provider in the joined
sources and a function argument fails at the parser. See NOTES.md. These
are runtime dependencies of the partial rows.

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
The 38 skip controls use the same client with one entry bypassed. One
control initially reset the state instead of preserving it. That change
itself invalidated history, so a no-op became the distinguishing fault.
Flush between sequential control submissions isolates each bypass.

The 19 K tests require equality on optimized native, sanitizer and Pilot.
Sixteen targeted changes require a named failed test. The additional
kmutate check samples two faults on each of nine files. All 18 are now
refused. Earlier survivors led to cases for both root names, malformed
suffixes, repeated-length capability names, content arguments, resource
order, short output, adoption, row counts, empty capability values and
premature fallback. This sample leaves untested mutation sites. The
auditor can run oracle/audit.sh with a larger MUTATIONS value and a
separate output directory.

## Authoring

[observed] The compiler requires exclusive loans to end before patching
a preceding field. gc_archives_expand_one holds the suffix loan, and the
truncation trial scopes the shared input before restoring a changed byte.
The early compiler rejected cross-file record calls with explicit targets.
The lead's ordered join remains the build contract. The emitted Rust
binding takes small records by value and larger records by reference.
A mismatched borrow produced E0308 in the first integrated build with
archive error text. The adapter step was rerun on the same K library
after correcting the argument. An early manual -L dependency=debug/deps
failed with E0463. Reading cargo --message-format=json fixed it.

A truncated capability initially gave "a count whose entries fit in the
remaining bytes" at 657 instead of End at 662. Save parsing now uses the
ordinary count there and the root keeps its stronger eight-byte check.
The small fixture includes every proper prefix and selected byte changes.
The verification reports 676 approved and 550 residual checks on each
target. Residual sites retain runtime checks.

## Timing and memory

[measured] oracle/baseline.txt is the first prefix trial. Rust formatted
names and accessed an empty FaultStore, while K received an empty mask.
It cannot support a speed comparison. The replacement workload compacts
an uncompressed 2,184-byte Drift snapshot into 1,914 bytes with the same
inputs and output on both paths. See README.md for the pairing protocol.
On this shared Linux host the first nine-pair run in oracle/drift.txt
had medians of 12.67 ms for Rust and 6.00 ms for K per 1,000 compactions.
A repeat on the final library in oracle/drift-final.txt measured 24.73 ms
and 13.12 ms respectively. Combined peak RSS was 10,752 KiB on both runs.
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
differences from the stock trace directory. The lead join checked 146
sources with zero diagnostics. The receipt is for the archive group.

The separate aggregate ledger command stopped on the Delivery receipt
at an earlier compiler pin. Direct validation of the six archive rows
against GROUPS.tsv, source lines, paths, pins, evidence and digests passed.
The aggregate failure and the failed intermediate runs are in the lane
report. The source join and the receipt aggregation are separate checks.
