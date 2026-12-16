## For the lead

Keep types.lsrk unchanged. Please stage trace/vendor/base/digest.lsrk as
digest.lsrk next to trace.lsrk in the main graph. It uses spaces so
concatenating it with tab-indented K fails. Stage radix, pull, json and
ignore there too, rewriting their imports of fields, number and text to
base.lsrk (including BaseJsonStep). Alternately include those four in the
joined base module. Our order lists trace fragments only. The standalone
driver stages units/catalog.lsrk as units.lsrk for the three pure exports.

Remove the four trace rows from the top-level ledger when taking this
group. The lead check rejects duplicate reservations. To avoid duplicate
base_* symbols, map the trace imports of json, pull, radix and ignore
to process.lsrk in the combined graph. The process order already joins
byte-identical versions of these four modules. This route needs only
digest.lsrk staged separately. The standalone build uses the vendored
files directly and does not require the process group.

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
