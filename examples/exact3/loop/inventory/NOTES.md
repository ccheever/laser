## For the lead

Remove the ten inventory rows in the top-level ledger when merging
inventory/coverage.csv. No shared type change requested.

Stage the 16-word TOML reader, fields, number and text from snapshot
007 as the joined base module. The lead's vendor/toml/reader.lsrk
already uses that stride. No new type needed. Operation 3 has two
synchronous calls. lo_inventory_graph takes lock text, TOML scratch
(events and text), key bytes and u32 rows. -1 rejects a lock and -2
asks for more storage. On success retain keys and rows and the returned
node count. Each four-word row contains key start, key length, first
edge word and edge count. Targets are node indices. lo_inventory_project
takes that count, rows and keys, then name bytes and packed spans,
one scratch byte per node and a destination. Retry with the returned
byte count if short. A negative result rejects an invalid loan.

Operation 4 takes repetitions as one LE u64. Supply 40 zeroed words.
The host lends initialized bytes and extends the requested output range
on demand up to word 10. Host completions echo sequence, handle and
generation. Grow (1) preserves the prefix through s[19] and requests
s[6] bytes. Stat (6) returns is_file. Read (3) returns file bytes.
Spawn (12) executes the NUL-separated argv at the repo root, waits
and returns status (zero on success) and stdout at stage 41, stderr
at stage 46. Canonicalize (32) returns the displayed root. IO errors
carry the OS message and a nonzero error word. Every effect is synchronous
and retires its handles before completion. Cancellation takes the pending
completion. The result at s[9] is a chain of little-endian u32 rows
(next byte offset or zero, four start/count spans for lock, reason, check
and fix). A nonempty check marks failure. Counts 33..35 give failures,
locks and attempts. Keep the whole byte loan until release. On error
word 15 is 1 for message, 2 for invalid UTF-8 (base_validate in 36),
3 for storage, 4 for bad operation or zero repetitions, 5 for cancelled.

Please stage inventory/vendor/base/digest.lsrk as digest.lsrk in the
main graph (snapshot 007, identical to the SHA module used by process).
It supplies base_sha256. Functions for file content use packed byte spans
and caller-owned scratch. Work listings retain pairs of tree and listing
spans in one append-only byte loan. A lookup returns the listing span,
all ones on miss, or all ones minus one on invalid input.
