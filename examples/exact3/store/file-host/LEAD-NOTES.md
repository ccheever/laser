# File-host integration notes

Use the names and file assignments in [GROUPS.tsv](GROUPS.tsv). All
groups can start against the frozen interfaces in [PLAN.md](PLAN.md).
The lead owns core, including names and faults. The first nine paths have integrated evidence,
including two partial source rows. No shared type requests have arrived.

See [core/NOTES.md](core/NOTES.md) for the implemented publication,
name, fault and accounting interfaces. Use fh_names_state for the first
error latch. The adapter retains the OS error text indicated by its
return flags. Use fh_name_class for raw leaf and parent byte slices.
The native import check exercises every shared record. Keep a single
types.lsrk. The mutable and arena calls still need a join. The root
check reads your join.txt and invokes your check.sh in scratch.

## Imports on compiler 2f0700f0

The 36 shared records now work as read-only parameters and returns
of contract-free sibling functions, including on wasm32. No record
layout or name changed. For edit parameters on records or arenas,
join the provider and its caller. A named mutable variable must
receive an edit. Copy a field to a variable and write it back after
the call. Keep listing every production source in join.txt.

## Core path and work operations

Use fh_made with the ordered path loan in core/NOTES.md to publish a
successful create, unlink or rename. Preserve all entries until the
operation succeeds. A rename can leave two occurrences of the same
path in the list. A successful unlink removes every matching entry.
Use fh_name_account for attempted work, including failures. Make one
charge per logical write regardless of the number of write_at calls.
Use fh_write_step for short writes and interruptions. These functions
use the initial FhNames, FhCounters and FhIo layouts.

The directory sync after rename uses fh_parent_len. Use the returned
prefix of the original Unix path. Zero is a valid empty relative
parent. A result of u32::MAX indicates no parent. See core/NOTES.md
for the numbered file history and the two faults provider modules.

## Reads and observed lookups

For sequential host reads, use fh_stream_step. The frame retains
just the last effect. A u64 cursor can cross 4 GiB while the next
byte loan stays small. See core/NOTES.md for the protocol.
Commands 104 and 105 of fh_read_step read small metadata files and
16-byte kernel identities. Op 2 with zero flags opens for reading.
Each op 12 requests a single sequential read. The descriptor remains
owned until op 3. Preserve the byte loan across resumes.

Command 106 of fh_metadata_step distinguishes absent entries from
observer failures, including a callback that reports NotFound. Command
107 records a read and updates the error latch. See core/NOTES.md for
the flag bits and payloads. Only a negative platform lookup permits
publication to continue with no old staging file.

## File and directory operations

Use fh_control_step for create, resize, mkdir, rmdir and file or
directory sync. Preserve the request across completions. Resize and
file sync borrow a descriptor. A directory sync always releases its
own descriptor. An exclusive create transfers ownership to its caller
only after the observer succeeds. The observer and instrumented medium
are independent flags. See core/NOTES.md for the op and flag values.
The new function takes the original FhIo and six-word completions.
All shared layouts are unchanged.

## Shared providers at 57ddbe47c

API merged its public types and implementations in vendor/api/store.lsrk.
Use that file once and remove the five former modules from your join.
The latest upstream rename uses Sapi for records, SAPI_ for constants
and sapi_ for functions. Using the previous SA_ constants now produces
LSR0102 in the integrated build. The five constants consumed by core
have unchanged types and values.
The files provider now prefixes records with Sfl and functions with
sfl_. List vendor/files/types.lsrk, vendor/files/utf8.lsrk and
vendor/files/files.lsrk in order. Keep file-host records in the shared
types.lsrk. No layout changed in this crate.

## Provider additions at aa1a78cb3

The new web D and E files are available under vendor/web. The
SQLite open, query and transaction modules are also available.
Exclude the SQLite repro directory from production lists. Delivery
now documents directory parent and child frames. Keep each handle
bound to its outstanding frame through close. The 18-source core
join was unchanged and all 80 vendored files match their providers.

## identity

## disk

## handles

## log

## segments

## recovery

## fill

## volume

## native

## store

## probes
