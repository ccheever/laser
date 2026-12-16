## For the lead

Please publish typed reader and writer entry points for the consumers
of lib.rs. Gate needs Qualification and Receipt, checks needs CheckReport
(including file_cache::read_loose) and the declared-input map from
String to Vec<(String, usize, String)>. Lease needs Holder. Process has
a Holder reader. Dispatch needs hourly Record and queue needs the
landing object from queue.rs. Operation 6 can dispatch each supplied
visitor today. For Work callers please expose counter updates as slot
and amount and provide the Counts JSON projection for owning reports.
No change to the frozen declarations is requested.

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
word 15 is 1 for message, 2 for invalid UTF-8 (see below),
3 for storage, 4 for bad operation or zero repetitions, 5 for cancelled.

Please stage inventory/vendor/base/digest.lsrk as digest.lsrk in the
main graph (snapshot 007, identical to the SHA module used by process).
It supplies base_sha256. Functions for file content use packed byte spans
and caller-owned scratch. Work listings retain pairs of tree and listing
spans in one append-only byte loan. A lookup returns the listing span,
all ones on miss, or all ones minus one on invalid input.

## Holder result

After the process visitor, call lo_inventory_cache with status 0 for
decoded, 1 for not found, 2 for IO, 3 for corrupt. Pass path, raw source,
the visitor's message without the recovery suffix, and its byte cursor.
The six result words are LoSpan(path start, count), LoSpan(message start,
count), line and column. The spans address the returned text loan.
Status 4 rejects invalid inputs or capacity. Success and absence clear all
six words. lo_process_read_holder supplies the error cursor in word 3.
The process visitor currently formats the recovery suffix itself. It
needs a call before appending that suffix to use the projection directly.

For operation 6 input starts with two LE u64s (0 raw read, 1 raw write, 2 typed write or 3 typed read,
path byte count), then path and any serialized payload. Read (3)
returns raw bytes, with completion error 2 reserved for not found.
Open (2) creates a temporary beside the final path, returning the slot
in result. Write (4) means write_all, sync (10) means flush, rename
(8) consumes the temporary on success, and close (5) consumes and removes
it otherwise. Echo request sequence, handle and generation. Bytes at
s[9] hold any failure message. The first failure survives cleanup.
Word 25 is 1 on missing read, 2 on committed rename. A cancellation
arriving with a successful rename leaves it committed.

Operation 5 takes no input. Directory listing (7) supplies a sequence
of entries, each a one-byte is_dir flag followed by the path relative to
the crate root and a NUL. The check adapter uses the relative path that
read_dir returns. K owns the pending directory stack and the file list.
Read (3) returns file bytes and grow (1) preserves the previous contents.
The final byte range is the three Cargo directives including final LF.

## Inventory and snapshots

All operations except the direct graph calls use 40 state words and
six completion words. Start with zeroed state. Retain the entire byte
loan for every result that refers to it, including earlier payloads.

Operation 1 takes the root path as raw bytes. The Work owner binds the
tree and deadline. Callback 20 returns the cached or captured Git listing.
Readlink 19 and canonicalize 32 take repository-relative paths. Grow 1
retains the old prefix. On success s[9] is the head of the ordered input
chain. Each 108-byte node starts with eleven little-endian u32 values
for next offset (zero ends the chain), name start and size, object ID
start and size, executable, link flag, link bytes start and size,
resolved relative path start and size. The last 64 bytes are the hex
fingerprint. The links and spans are absolute offsets into the loan.

Operation 2 handles one path bound by the caller. Supply four LE u64s
for phase (0 root, 1 clean, 2 materialize), existing kind (0 file,
1 directory, 2 link), desired kind (0 absent, 1 regular, 2 link)
and executable flag. Stage 22 callback 20 walks children. Other callbacks
return input bytes or the target of a link. List 7 reports nonempty in
the result word. Unlink 9 at stages 21, 24 and 32 removes a subtree,
file or empty directory respectively. Stat 6 does not follow links.
Mkdir 18 creates the root at stage 20 or the parent at stage 27. Symlink
33 takes the requested bytes as link target. Chmod 34 uses mode s[5].

For typed cache writes pass mode 2, the path and no payload. K requests
callback 20 on the open temporary at stage 63. Stream the visitor into
that handle. A visitor failure closes and removes the temporary as for
a failed byte write. lo_inventory_format_error returns the required
capacity or zero for an invalid loan. Tags 0..3 select path validation,
TOML schema, IO and JSON corruption. Supply the visitor's raw message
and its rendered text separately for TOML.

## Batch reads

lo_inventory_pending takes a data loan and triples of fingerprint span,
object ID span and ready bit. Spans pack offset high and length low.
Supply more hash slots than rows and one index per row. K clears the
slots, resolves collisions and emits first-occurrence indices and a
newline-terminated object list. Return is count high and list size low,
or all ones on refusal. lo_inventory_batch_argv emits the NUL-separated
prefix. Append the two temporary paths. Keep input order and use
lo_inventory_blob on the remaining output for each selected index.

## Joined build probe

With aa4e82d684 the top ledger still lists all ten inventory rows.
In scratch the lead's group_source and base_module, plus a copy of
inventory/vendor/base/digest.lsrk beside the staged inventory module,
passed laser check inventory.lsrk with four modules and no diagnostics.
Keep the digest separate. Its indentation differs from the generated
LoSpan hook. The full graph also reported a base_Decimal conflict
between base.lsrk and fields.lsrk. A probe of schedule, process and
units alone reproduced it. The process import of BaseJsonStep still
references fields.lsrk in that graph.

## Retained input index and snapshot traversal

For lo_inventory_insert_input and lo_inventory_find_input lend the same
two word header (count and used bytes), packed LoSpan rows and UTF-8 byte
loan. Grow backing storage without changing the prefix. The rank occupies
bits 0..31, bit 32 means present, bit 33 requests growth and all ones
indicates a bad loan. Retain the K index with its value projection.

lo_inventory_directories schedules operation 2 calls with action and
LoCompletion as for step. Supply fresh 40-word state and the retained
index. Word 2 indexes the OS directory slot. Open 2, next 7 at stage 72,
close 5, empty check 7 at stage 75 and remove 9 refer to the current
directory. Next returns kind 1 regular, 2 directory, 3 link, zero end
and a UTF-8 relative name in the reply. Callback 20 requests cleaning
at stage 73 or materialization at 78, with value rank in word 26 (all
ones in the low word for absent) and existing kind in 27. K drains the
open slots in reverse order after failure or cancellation.

## Additional operation details on 3214567e

- For lock graphs, project returns -3 for a package key with no first
  word. The stock code unwraps None here. Invalid loans still return
  -1 or -2. An ambiguous dependency still rejects the entire graph.
- Operation 4 displays invalid listing UTF-8 directly in its returned
  message. A zero repetition count only fails when there is a lock with
  a neighboring manifest. On success call lo_inventory_report with the
  retained job, bytes, debug flag, five zeroed cursor words and twelve
  key bytes. Read the key length from cursor word 4. Tags 1 and 2 open
  objects and arrays, 3 gives text at offset and length in words 2 and
  3, 4 and 5 give an unsigned number and boolean in word 2, and 6 closes
  a container. Stop after closing the root object. Tag 0 denotes end and tag 7 reports an invalid loan.
- Operation 5 expects raw native entry names. Keep the same bytes for
  read_dir and read. K orders path components before inserting U+FFFD
  for malformed sequences in the hash input.
- For typed reads use operation 6 mode 3. At stage 67 callback 20 takes
  raw input at words 7 and 8. Retain the visitor value on success. On
  failure supply the error bytes and a nonzero completion error. Word
  25 distinguishes success (0), missing (1), IO (2) and visitor failure
  (3). Use tags 2 and 3 with lo_inventory_format_error.
- The independent lo_inventory_selection entry takes a fresh 24-word job,
  a field in LoSelectionCounts order and a u64 delta. Field 6 requests
  a snapshot. Op 35 loads the slot in word 2. Op 36
  compares against word 5 and exchanges for word 6. Use relaxed ordering.
  Return the loaded value in completion word 1. On a compare failure
  return the observed value there and set error word 2 to 1. Echo
  sequence, slot and generation on every response. Snapshot values
  occupy words 18 to 23 in read order. Never share job words between
  threads. Only the six platform cells are shared.

## Link resolution

Operation 1 and lo_inventory_resolve_link now compare Unix path components
against the absolute path from canonicalize. Keep the original root bytes.
K handles repeated slashes and internal or trailing dots. A parent
component stays literal. For the direct call, supply the root, name and
resolved path as byte slices. On canonicalize failure set failed and pass
the OS error text in place of the path. The result shifted right by one
is the required number of bytes. Retry if the destination is shorter.
The low bit marks an error. On success the destination is a UTF-8 path
relative to root. The operation 1 status codes remain unchanged.

The parent check at 31a620780c still reports the ten placeholders
described above. This includes loop/src/work/selection_tests.rs at
untouched,0 in the lead ledger and complete,2 here.
