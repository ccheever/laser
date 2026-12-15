# Core

Pacing, the tear unit and all five service cases are integrated.
K owns numbered fault selection and torn-prefix accounting
along with the native name classifier, work counters, seeded identity
words, failure latch and publication commands.

## Contracts for consumers

The byte loan is initialized. Keep the command, its path tokens, and the
start-of-operation Names record stable. Reissue fh_names_step with that
state and all prior six-word completions. A returned effect has index
equal to the number of completed effects. Perform that effect only. The
result word is the descriptor for create and byte count for write.
Pass errno zero on success. File error codes in terminal flags are 3
for space, 4 for other I/O, 5 for denied, 6 for a malformed history and
7 for cancellation. An error can leave a renamed file visible.

* Command 100 stages and publishes the bytes at a with length b. It owns
  the created descriptor until close. A missing stage answers stat with
  errno 2. A successful stat requests removal first.
* Commands 101 and 102 publish a borrowed descriptor or rename a file
  already synced. Neither closes a caller-owned descriptor.
* Command flag bit 0 cancels before the effect at request.index. Replay
  with that same index after the requested close. A crash discards the
  operation without cleanup.
* Op 0 returns the status with progress in a and remaining bytes in b.
  Op 1 requests a larger byte loan. For publication op 2 creates exclusively with mode
  0600. Op 3 closes. Op 5 reads metadata without following a link.
  Op 9 unlinks, 11 renames, 13 writes at the requested position, 17
  syncs the writer and 22 syncs the destination parent. The path pair
  stays bound to the operation frame.

fh_names_state accepts begin, arm, fail, latch, optional and check as
ops 0 through 5. Return bits 0 and 1 signal the first error and stop
payloads. Bit 2 refuses use of a stopped writer. File-error tags follow
files. The two path components for fh_name_class are raw Unix bytes.
fh_tally uses Op ordinals 0 through 5 from native/names.rs. The host
provides per-thread storage and atomic access to the draw sequence.

fh_fault_step uses Rust Call ordinals, kind 0 for no seed and 1 through
4 for Failed, Short, NoSpace and Tear. Its at field is the one-based
injection index. Return 6 rejects an inconsistent seed or invalid call.

Use fh_stage_path(path, edit dst) on raw Unix destination bytes. It
returns the required length. If dst is too short, retry with that many
initialized bytes. No prefix is written on shortage.

Use fh_parent_len(path) to obtain the raw prefix for the directory
sync after a successful rename. A single relative leaf has an empty
parent. An empty path or the root has no parent and returns u32::MAX.
Keep the original path loan until the sync has finished.

Use fh_control_step(request, completions) with command 2 for exclusive
create, 6 for mkdir, 108 for rmdir, 16 for resize to b bytes, 17 for
a file barrier or 22 for a directory barrier. A file supplied for
resize or sync remains borrowed. Flag bit 1 enables the observer,
bit 2 enables the test medium and bit 0 cancels at the given index.
The calling frame retains the original path and descriptor tokens.

* Op 2 with flags 384 creates exclusively. Apply the work tally and
  creation list only after success, before any observer. A terminal
  success transfers the new descriptor in a.
* Op 2 with flags zero opens the directory for reading. Op 3 drops
  the owned descriptor, including on error. Op 17 with flags 1 syncs
  the directory. With flags zero it syncs the borrowed writer.
* Op 6 creates a directory, op 9 with flags 512 removes a directory,
  and op 16 truncates the file to b. Op 19 requests the operation
  callback in a. Op 24 asks whether the test medium answered a sync
  and op 25 checks growth against its free space before resize.

Use fh_metadata_step(edit state, request, completions) with command
106 for a no-follow metadata lookup or 107 for an observed read.
Bit 1 of the flags enables the observer. Op 19 requests a callback for
the command in a. Bit 2 simulates ReadStops on a read callback error.
Use the same cancellation flag and completion index as publication.
A successful lookup returns a equal to one for present and zero for
absent. Only ENOENT from op 5 means absent. A callback error ends the
operation before that lookup. On an observed read failure, a contains
the payload flags from fh_names_state. Publish the first error and
stop messages indicated by those bits.

Use fh_stream_step(cmd, last, value, errno, cancel) to read through
the native adapter without retaining a completion history. Start
with last.op equal to cmd (104 or 105) and the other fields zero.
Perform exactly the returned effect. Supply it unchanged as last
with one result and errno. On an open the result is the descriptor
token. On a read it is the number of bytes received. The u64 offset
in a is the position in host storage. Expose only the next b bytes
to the pending read. The index is a wrapping sequence number.
Pass cancel to stop before issuing another effect. Even a cancelled
read can require op 3 to release an owned descriptor. The flags in
op 3 preserve the result through the close. Op 0 is terminal and a
is the total length. Discard the prefix on a nonzero terminal status.

Use fh_read_step(request, completions, bytes) for command 104 to read a
whole file and 105 to read a 16-byte identity from the kernel source.
The path belongs to the caller. Use the same completion and cancellation
rules as publication. Op 2 with flags zero opens for reading. Op 12
requests a sequential read of at most b bytes into the loan at a.
A retry after op 1 retains the entire prefix and all completions. Op 3
closes the descriptor even on refusal or cancellation. Return a single
read result per completion including interruptions, short transfers and
EOF. When op is zero and flags is zero the first a bytes are complete.
Status 1 means missing, 2 premature EOF on an identity and 8 no room
for another EOF probe at the u32 limit. Keep the prefix private on a
nonzero status. The reader is intended for the small metadata files
opened by name.

Use fh_write_step(request, completions, bytes) for a single positioned
write on a borrowed descriptor. Op 13 carries the source offset in a,
the remaining length in b and the file offset in at. Use the same flag,
index and immutable six-word history as fh_names_step. Return only the
result of one write per completion. Interrupted writes retry at the same
offset. A successful partial write advances both offsets. The descriptor
stays borrowed on refusal, cancellation and completion.

The Names owner applies fh_made only after a successful file creation,
unlink or rename. Supply n existing paths followed by the operands of op
2, 9 or 11 respectively. Concatenate raw path bytes and give the starting
offset of each path plus one end offset. Provide at least n output words
plus one spare for a creation. A true result publishes state.made and
the new list of path indices. Keep the spelling of the selected operands.
A false result changes neither the state nor the index loan.

Use fh_name_account for counts of attempted work before issuing each
effect. Op 13 takes the write length in amount. Op 103 accounts for just
the additional fill bytes before the normal op 13. Op 23 takes the start
and end offsets of a run allocation. Ops 9, 11, 17 and 22 count unlink,
rename, file sync and directory sync. Count one logical write across all
the partial results in fh_write_step.

Use fh_fault_model(calls, data, edit reply) for the numbered file model.
Each call uses six u64 words in order. They hold the operation, file
number, position, length, start in the data loan and a reserved zero.
Use the position for the new length on truncate. Use it for the one-based
call index on a scheduled refusal, with the refusal code in length.
Only ops 1 through 5 advance the index.

| Op | Action |
|---|---|
| 1 | Read length as u64 |
| 2 | Read bytes |
| 3 | Write bytes from data |
| 4 | Truncate |
| 5 | Flush |
| 6 | Create |
| 7 | Remove |
| 8 | Schedule a refusal |
| 9 | Load an initial image from data |
| 10 | List the u32 file count and sorted u32 numbers |

Keep the history including failed operations. A no-space write can
change a prefix of the file. K rebuilds the private file and operation
arenas on each invocation. The reply starts with one status byte for
the final call followed by its payload in little-endian order. Status
0 denotes success, 1 a missing file, 2 a short read, 3 no space, 4 a
duplicate file and 5 the scheduled host refusal. The return value is
the required reply size. A short loan remains untouched. A bad command
shape, invalid input window or exhausted provider capacity returns
u32::MAX. The faults provider limits writes and truncations to 16 MiB.

## For the lead

No changes to shared declarations are required.
