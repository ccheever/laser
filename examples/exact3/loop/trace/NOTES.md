## For the lead

Keep the published shapes. Please expose the selected unit indices or
the ran set, subset flag and tier from dispatch so its caller can
replace the captured include closure in hourly.rs. A shared handle for
completed observation payloads would let Command retain an index in
place of the host's pair of backing vectors. The trace owner is built
separately from order with `--owner TraceStore`. The combined host
must link both libraries. See repro/capture.lsrk and repro/row.lsrk.

The reservation fixture uses the lead's admission module and unchanged
schedule installer. Please publish the artifacts Guard entry that removes
EXACT_TEST_BOOTED_SIMULATOR from child environments, checks simulator
reservation before create and boot, and passes permitted invocations
to the process owner. See repro/guard.lsrk for a proposed environment
query. The name is provisional.

Remove the four assigned placeholders
from loop/coverage.csv on merge. The combined inventory currently rejects
the duplicate rows.

The proposed staging change is executable in trace/oracle/join.py.
Run `python3 -B oracle/join.py` from trace to test the four landed groups
without modifying any shared files. It uses the lead's group_source and
probe, and changes only these imports in scratch.

1. Copy trace/vendor/base/digest.lsrk unchanged beside trace.lsrk. Joining
   its two-space indentation to the tab-indented group fails.
2. Redirect trace imports of json, pull, radix and ignore to process.lsrk.
   The process order already joins identical copies of all four modules.
   The standalone driver uses the trace copies and units/catalog.lsrk.
3. Redirect the process import of BaseJsonStep from fields.lsrk to
   base.lsrk. The lead now handles this rewrite. The local probe also
   supports the earlier staging rule.

This probe checks record transport in the joined native and Wasm graph.
The full inventory, other groups' comparisons and the combined overlay
remain with the lead.

## Projection

Each parse row starts with the eight LoObservation words in declaration
order. The ninth word gives the stride. IDs are relative to the start of
the row. A text payload is a packed span in the shared decoded text.
The list payload is a packed span over consecutive text spans. A slots
payload is a u64. Missing options use 0xffffffff. Parse returns a row
count, -1 for exhausted storage or -2 minus the diagnostic length.

Audit input concatenates command, current and previous identities. Each
has three packed spans (id, command and preparation) and a flags word
with provisional and valid recording bits. Absent preparation uses the
catalog's absent span. Results are finding count, rename visits and the
sorted spans of diagnostic bytes. The fixture scan is selected explicitly.

## Step protocol

Word 4 is the phase, 16 requests cancellation, 17 and 18 retain the lock
and temporary file slots, and 19 identifies the operation. Phase 1 asks
for canonicalization (private op 32), 2 for the lock, 3 for initial bytes,
4 through 8 for unit loading, timings, selection, dispatch and applying
the outcome. A nonzero phase 8 result counts command failures. Phase 9
checks a fresh read, 10 creates the temporary file, 11 writes it, 12
persists it, 13 discards it and 14 releases the lock. Completion 12
carries committed bytes. Phases 16 and 17 begin capture, 18 and 19
finish it and 20 reads coverage. The host lends a fresh job per operation.
All callbacks are synchronous. Reply slots and generations must match.
Operation 1 is the pure lo_trace_parse entry. Refresh input contains the
platform and argument count as little-endian u64 words.

## Nested reads and directory enumeration

The caller sends changed path spans to lo_trace_audit_read with event
zero. Decisions zero through four mean finish empty, read current,
read base, report the current error and compare rows. The first word
retains the change class. Apply the other two words as file and row
increments after each completion. A missing input carries no charge.
An unsuccessful parse charges the attempted file only.

lo_trace_directory stores a LIFO list of opaque host handles in words
2 onward. It returns the next handle in word 1. The host supplies
enumeration order, path components and metadata. K selects before stat
and requests growth before accepting a directory when the stack is full.
The fixture host drops all live handles on an OS error. Each snapshot
lends four words per file for name span, timestamp seconds, nanoseconds
and byte length. The before and after image share a name arena.


## Publication

The owner receives paged bytes and records spans at begin and observe.
Boundary freezes the before count. Finish publishes three header spans
and that count, then the host reads complete four-word stat rows and
names by page. The same checked row format accepts the parsed file and
the captures. LoTraceRow pairs each LoObservation with the starting
word and byte base of its original document.

Dispatch supplies ten words per command in publish.lsrk. The first three
result words give failure count, file span and token count. A failure
leaves the file span empty. Report tokens distinguish null, booleans,
unsigned words, floating bits, source and generated strings, object and
array starts, end and the elapsed clock sample. The host constructs
Value objects in order. It writes the returned file slice once after
the stale check and before the atomic rename.
