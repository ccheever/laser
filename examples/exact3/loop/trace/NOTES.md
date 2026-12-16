## For the lead

The frozen types need no changes. Remove the four assigned placeholders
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
   base.lsrk. The existing rewrite only recognizes lower-case base_
   exports. Importing both triggers a duplicate base_Decimal declaration.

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
