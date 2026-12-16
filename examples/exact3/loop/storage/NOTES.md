## For the lead

Retire the five storage rows in the parent ledger on integration. Keep the
frozen types.lsrk layout. Stage process.lsrk for lo_process_tail and text.lsrk
for validated UTF-8. The record writer and subset stem belong to their
existing modules.

Please bind LoPruned.left and LoPruned.partial to the invocation's raw
path span lists and LoPruned.work to the corresponding counters. Keep
those lists alive after descriptor cleanup. For LoLogCapture, use spool
as the shared file slot and bytes as the ID of the saved range or error
row. A cloned command needs the same identity with release on the final
drop. Bind the process capture callback, subset record_stem and write_json
in the combined adapter. This group supplies no second shared declaration.

In oracle/joined.py, group_source routes base_ symbols to base.lsrk.
Please also redirect BaseJsonStep from fields.lsrk. For example, replace
the all(...) condition in that routing rule with
`all(x.startswith('base_') or x == 'BaseJsonStep' for x in symbols)`.
The joined process module otherwise imports fields beside base. Checking
units alone in that graph reproduces the shared base_Decimal conflict.
With the import redirected in scratch, laser check combined.lsrk passed
with storage, process, schedule and units in 11 modules. This was a
diagnostic run. The actual parent driver still fails inventory.

## Build and ownership

Join the fragments in order. The standalone check stages process/policy.lsrk
without its unused import, under the sibling name process.lsrk. In the full
graph import lo_process_tail from the landed process group. Import base_digits
from number.lsrk and base_validate and base_compare from text.lsrk. The lead
already redirects these to the combined base module. Base snapshot 007 is
copied without edits. No extra archive is required.

The integration driver installs the two module replacements and the generated
binding in a disposable copy. It replaces the hourly floor reference with a
runtime call to lo_storage_minimum. Keep the original process capture and
write_json calls at the inter-group boundary until the combined adapter can
supply them. The OS handles, the actual shared Capture references and the
record schema still live on the Rust side.

## Protocol

Use lo_storage_step as specified by PLAN. Give each job a fresh array of
at least 64 zeroed u64 words, the same immutable input on every call and
a mutable byte loan. Never mix jobs or reuse a completed array. Open handles
use consecutive one-based slots. A successful open appends one, close
removes the requested slot and shifts later slots down. The host echoes
sequence, slot, and generation for each completion. Generation is the
acquisition request sequence for this individual effect. The sequence
belongs to the job. An ignored reply returns zero while the original
request stays outstanding. Action 2 latches cancellation until its reply
arrives. The job drains acquired slots in reverse order and keeps the first
error and any prior committed publication. Errors from a host close that
only drops an OS handle are outside this model.

LoProgress occupies words 11 through 15. Publication is the transferred
handle count on successful lock, open or spool creation, the extent length
on capture append, and the record commit count on publish. Word 13 counts
issued requests. Word 14 records writable byte credit at issue. Words 16,
17 and 19 hold operation, pending cancellation and live slot count. Use
word 4 for the operation stage. Status 3 requests initialized growth,
including the prefix. A host returning a variable-size list, capture result
or path can retain the answer and reply with error tag 8 and its length in
word 5. Fulfil the resulting op 1 once, growing state to at least word 5
words and bytes to at least word 6 bytes and placing that same answer at
word 9. Never reissue the OS effect. Every listing contains NUL-separated Unix
names with a final NUL for every entry. In operation 6 only, a final empty entry reports a failed read_dir item after the preceding entries. Stat returns
directory 1, symlink 2 or other 0, device in transferred and inode in
the requested eight bytes. Error tags 1 through 7 mean missing, not a
directory, link loop, cross-device, busy, other and would block. Tag 9
means already exists. Operations 32 through 35 mean absolute path, seek,
create marker and bounded copy.

| Operation | Input, resources and result |
|---|---|
| 1 | Root bytes. Stage 10 invokes process capture for the two Git paths, then 11 opens the lock. 12 and 13 alternate try-lock and sleep. Transfer a locked file or close it. |
| 2 | Three LE words with mode, pruning tag and live count. Follow with live names then protected paths, each NUL terminated. Mode 0 opens, 1 prunes before a run, 2 consumes an hourly handle and 3 scans it. In mode 1 use lo_storage_destinations for the ordered labels and path suffixes. |
| 3 | One LE minimum byte count. Stages 30 through 33 select target, root or hourly and stat the chosen volume. Result bytes are in word 21. |
| 4 | A mode word, then UTF-8 bytes for modes 1 and 2 or two LE offsets for mode 3. Mode 0 acquires the anonymous file, 1 appends under the lock, 2 writes fallback and 3 copies a captured range. Provide 64 bytes for notice scratch. |
| 5 | Subset flag word followed by NUL-terminated command statuses. Word 22 names the current command, one-based. Stage 108 invokes a nested capture job, 110 transfers the relative name, 111 resets captures and 112 invokes the record writer. 113 and 114 invoke separate retention jobs. |
| 6 | Mode 0 plus NUL-terminated kept names, or mode 1 and the current JSON filename. Words after 63 hold the sorted records. 130 calls mode 0 on an old revision. |

In operation 2, words 24 through 29 are free bytes before and after,
directories removed, listings, visits and successful unlinks. Each candidate
after word 63 takes five words for name offset, length, directory bit,
device and inode. The next free word in 30 starts four-word descent
frames with name offset, length, listing cursor and end. Stage 46 or 55
transfers a left name. Stage 56 transfers the frame names followed by the
blocking child. Word 38 selects the protected label on refusal. The
stage 59 callback requests the summary before a possible prune-only refusal.

## Saved output

Each command owns three zeroed words. Pass them to lo_storage_capture_row
with a spool presence bit. Action 0 returns the append mode or skips a
missing spool. Commit the resulting start and end with action 1 or record
an error with action 2. Action 3 returns fallback mode 2, copy mode 3 or
error 4. The host retains the text of the error and the Arc reference
when cloning a command. The word state travels with the clone. Reset on
stage 111. A cancellation that arrives with the reply to stage 109 drops
the consumed temporary slot. A successful stage 112 still counts as
published on cancellation.

## Planning cases in hourly_prune

The disposable integration workspace now uses the lead's unit_load
module via units/load.lsrk and the lead's unchanged load installer.
The two planning-only tests consume K's table entries, file selection
and checked unit names. Disabling lo_units_load_unit breaks both.
The six storage jobs still use the storage archive. Dispatch itself
is outside this group. The conditional alias case has an additional
stock and adapter fixture that supplies a symlink when the host lacks
a case alias. The original test and its volume guard stay intact.

## Routing and prune reports

Import LoSpan once from the shared types file. Hoist imports when staging
the fragments. The native checker expects them before declarations.
lo_storage_route returns Git arguments at 0, the lock name at 1 and
label plus destination at 2 and above. The u64 result gives the required
capacity. Zero ends the rows. K parses the destination table into an
array of three LoSpan values. lo_storage_report appends the stage tag,
raw path and NUL on 46, 47, 55 and 56. It commits the directory count
and adds work on completion. The caller retains five words for byte
length, directory count, listings, visits and unlinks. Debug mode 0
renders Path bytes, 1 renders CStr bytes and 2 renders a list from the
tagged stream. oracle/debug.rs regenerates the pinned Unicode escape
ranges only to check the committed data.

## Log iterator and capture windows

Operation 6 accepts two more modes. Mode 2 supplies the kept names for
removal. Mode 3 supplies the current record for pruning. Both use the
same payload as their batched counterparts. At 122 or 127 read one
entry from the open iterator and return its NUL-terminated name.
Zero length means EOF. Keep only that entry for the following file type
and modification time calls. Convert the duration relative to the Unix
epoch with lo_storage_time, passing the sign separately. On 131 grow the
word loan to word 5 words without repeating a read. The extra four words
store a record's span and timestamp. Nested removal at 130 uses mode 2.

For spool writes, pass the full byte count as u64 to lo_storage_segments.
A result of 0 selects all the input. A result of 1 gives two offset and
length pairs for the second call. A result of 2 gives prefix length,
notice length and suffix offset. Supply those three byte spans in order
to operation 4 under the same lock. Memory for the staged payload is
bounded by 16 MiB plus the mode word. An invalid window returns 100.
lo_storage_log_name yields the marker, lock, record basename and short
read message for selectors 0 through 3.
