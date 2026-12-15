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
  Op 1 requests a larger byte loan. Op 2 creates exclusively with mode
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

## For the lead

No changes to shared declarations are required.
