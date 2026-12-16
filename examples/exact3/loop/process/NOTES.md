# Process group

The interface is in README.md. Shared definitions stay in types.lsrk.

## For the lead

At 549c1a092f group_source drops imports when a local fragment
shares a basename with a base module. In units, diagnostic.lsrk and
projection.lsrk hide base_toml_write, base_toml_diagnostic,
base_toml_context and base_toml_project from decode.lsrk. Check the
base module names before dropping local imports. Our joined probe
stages byte-identical unit fragments under distinct names in scratch.
The process services now stage the 007 reader with 16-word events,
position and the published TOML diagnostic formatter. The group
imports LoInterrupts, LoSpan and LoBlockingEnvironment directly from
types.lsrk. Both group and nested builds need that unchanged sibling.

Keep types.lsrk unchanged. The lead now stages fields, number and text
from base 006 once beside the shared graph. These three files are
byte-identical in the process group’s 007 snapshot.
The production step requests two nested K operations. Flag 83 needs
lo_process_includes and flag 89 needs base_sha256. Toolchain lookup
also needs lo_process_channel. For a standalone process library,
oracle/check.py joins order plus services and builds digest separately.
For the combined host, stage the same auxiliary library with a distinct
symbol prefix to avoid collisions with the main graph, or share the
reader with its text dependency in the same module. The lead's services probe
executes the reader callbacks and checks the channel projections. See joined_probe() in oracle/check.py for
a working combined link using --symbol-prefix nested_ and re-exporting
the include and configuration error entry points alongside the joined process driver.

### Process Output seam (adopted at 824fae693f)

The group imports `lo_output_finish` and `lo_output_put` in run.lsrk
and `lo_output_budget`, `lo_output_stopped` and `lo_output_put` in
policy.lsrk from `../shared/process_output.lsrk`, unchanged; check.py
stages it beside types.lsrk. Nothing in it is copied or redeclared.
The run writes the row into state words 36 to 41 (the host already
lends the 48 words); word 33 is gone. `lo_process_command_output`
writes the budget-stop row into six words. The adapter has one
converter, `lo_output_row`, used by the run and by command_output.

Three things the step list did not anticipate:

1. Step 5 expects the unmodified process cases to fail under a fixed
   success row. None of the seven tests in process_tests.rs reads an
   Output field, so all seven pass under it (evidence.json, bypass.original).
   Four unmodified tests in loop/src/tests/budgets.rs do read success,
   timed_out and code through the adapter and all four fail under it;
   the check uses those and the group's witness. budgets.rs is not a
   process file; if another group owns it, its tests are only borrowed
   here as a control.
2. The log field is always span 0: the process host holds one log per
   Output. A caller that folds several runs (hourly) needs its own span
   table; nothing in process needs more.
3. `lo_output_finish` takes the code as u32 with 0xffffffff for none.
   Rust's `ExitStatus::code()` is `Option<i32>`; on Unix an exit code is
   0 to 255 and a signal gives None, so the u32 form loses nothing here.
   The adapter's `unwrap_or(-1)` becomes 0xffffffff, which is none.

process.rs and process_tests.rs stay partial: the guard (Group, Watch)
and Interrupts seams are open and Rust still holds those objects.

The inventory group owns read_json and write_json. Please expose the
read path, error text, line and column as text spans and u32 positions,
or supply a typed decoder when available. The local Holder decoder
distinguishes corrupt data, missing records and successful reads. It
does not reproduce every serde message.

## Protocol

The driver retains a zeroed 48-word state, a private handle table per job
and initialized bytes. Never edit state between calls. Keep input stable.
Completion slots and generations echo the request. Zero with status 4
leaves the current request pending, including a stale completion. Action 2
queues cancellation until the outstanding reply arrives. Reusing a driver
requires a fresh private table. Access to a retired table is forbidden.

Operation 4 receives lifetime seconds, fractional nanos and the writer PID
as little-endian words followed by raw path bytes. Supply input length plus
4096 initialized bytes. Words 20–28 hold lifetime, PID, expiry, file, lock,
temporary file, holder, holder path size and serialized size. The holder path
starts at byte 192. The output prefix carries either JSON for the atomic write
or the busy diagnostic. Flags 40–47 create the parent, open without truncation,
try lock, read the clock, create a temp, write all, flush and persist.
54 reads the busy holder. On overflow, retain that read and complete
op 1 flag 55 with word 6 bytes of initialized storage and the original
data at the offset in word 9. Preserve the prefix. Corrupt records leave visitor
code, cursor, document length and numeric payload in words 29–32.
Call lo_process_holder_error before retiring the slab. Flag 49 with op zero is a live lease. Action 1
there requests check 48 and action 2 releases. Flags 50–53 remove the holder,
unlock, close and discard an unpublished temp. Errors use word 15. Values
40, 42, 48, 54 and 55 identify invalid parent, busy, expired, corrupt and
storage or read failure. Call lo_process_failure_text for 40 and 48 and
for command errors 106, 107, 117 and 131. The result is the required
length. A short buffer stays untouched. Other codes return zero. Host errors use IDs from 100. Missing file is 2.

Operations 1 and 2 receive two little-endian words for merged and lossy.
The driver lends a prepared command. Registrations, logs, watcher, candidate
and command occupy slots 1 through 6. Host effects 32–35 clone a stream,
sleep milliseconds, rewind and subscribe. Flags 106/110/118 query expiry,
107/111/117/128 pending signal, 108/112/116/129 stop, 109 watcher startup,
114 test marker, 130 raw observation. Wait returns the optional exit code
(0xffffffff absent) and consumed microseconds. K rounds CPU up to ms.
Words 20–25 hold merge, stop and ownership, 26–29 timeout, code, CPU and
elapsed ms, 30 raw length, 31 command ownership and 32 lossy flag. Words
36 to 41 hold the shared LoOutput row (success, timed_out, code or
0xffffffff, log span 0, elapsed_ms, cpu_ms) once the run ends.
The log is read in windows. Word 34 is the byte offset where the current
loan starts and word 30 the bytes held in it. Lend `bytes[word 34..]` on
every call and read to `word 34 + word 9`; grow to `word 34 + word 6`.
Once 8 KiB are held K validates the finished prefix (all but an
unfinished scalar of at most three bytes), moves word 34 past it and
sets word 35 when that prefix was not UTF-8. The total is word 34 plus
word 30, reported in words 8 and 12, so a log can exceed 4 GiB while no
loan does. The adapter converts lossy output after wait in 8 KiB loans
cut with lo_process_log_prefix and lo_process_lossy.

Operation 3 receives limit seconds and fractional nanos. The driver lists
the private group directory once at flag 60, with each name preceded by a
little-endian u32 length. Flag 61 reads one selected file. K snapshots all
metadata and requests start time at 62. Probe 63 uses signal zero. Operation
36 at flag 64 requests wide ps for the PGID in offset. Flags 65 and 68
return elapsed nanoseconds, 66 requests group termination, 67 unlinks and
69 sleeps. The adapter only runs with private test directories. A missing
leader retains the original's unknown-identity branch. Never supply an
untrusted directory. The deadline refusal starts at word 9's offset.
Growth flags 70 and 71 request word 6 bytes for the saved completion or
the timeout message. Retain the original bytes without repeating IO.

Operation 5 takes root length and home length followed by both byte strings.
The usual inputs are an absolute root and an optional home. K walks
the ancestors and processes include frames. The driver answers stat 80,
canonicalize 81 (op 37), read 82 and callbacks 83 and 89. At 83 lend
the document in words 7 and 8, path in 24 and 25 and a fresh frame
slice sized by word 10. Supply word 9 as its base. Copy the returned
frame prefix there and complete with its length or negate a negative
result into the error word. K emits children in reverse order. At 89
the adapter calls base_sha256 in an independent K library built unchanged
from vendor/base/digest.lsrk. Please stage this dependency separately
for the complete adapter. Its indentation differs from the group's source.
The 007 JSON files are in order, the TOML reader in services. K divides the byte slab
into four regions for frames, canonical paths, hash input and replies.
The adapter starts each at 64 KiB. Flag 88 grows before traversal.
Flag 86 grows during traversal. Preserve old bytes and extend to the size
in word 6. K relocates live entries. Flag 87 then needs the pending reply
from 81, 82 or 83 at the new destination. The host must retain the reply
even if it fit the old buffer. Each region is limited to 1,073,741,823
bytes by the u32 addressing model. The nested reader uses initialized
event words and document-sized text. Retry -86 with more event words.
Positive sizes larger than the frame slab require a larger output slab.
The reader reuses consumed event payloads for the reverse include list.

A nested watcher uses operation 2 and four input words (supervised, has
directory, PID and nonce sequence). Flags 150–153 lock spawn, open pipes
(op 38) and start the leader. 154 reads readiness and 155 checks for
early exit. Flags 156–158 publish the record. The live watch returns with
159. Cancel it with action 2 to close the writer, signal, wait and drain.
Flags 160–169 preserve the record when the final probe finds a survivor.
All slots start in generation one inside a fresh, single-use host table.

The fixture module under oracle/ is test-only. Its generated ABI is linked
only in the overlay. The adapter redirects test_environment in the copied
lib.rs and still uses the original support file for filesystem setup.

## Update 6 calls

The two rows in lo_process_subscription have three u32 words each.
Zero-initialize the six words. Action 0 requests the next registration,
1 acknowledges success and 2 releases each live token once, even on
partial registration. Handle 1 denotes SIGINT and 2 denotes SIGTERM.
The host maps each handle to a signal_hook token. A pending registration
uses generation zero with a nonzero handle. A stopped row blocks
new requests following rollback. lo_process_usage adds user and system time in
microseconds before the run machine rounds to milliseconds.

lo_process_pin_file selects the next read or parser. Result 1 requests
the legacy file, 2 skips the pin and 3 and 4 select TOML and plain text
respectively. Parsing a present file never falls back to the other file.
lo_process_tool returns file names for kinds 0 and 1, argv for 2 and 3,
a decorated failure for 4 and the trimmed stat span for 5. Split argv at
most four times. Preserve NUL in the final argument. lo_process_environment
projects the resolver's two spans into an ordered list of NUL-separated
bindings. Split each on the first equals sign. A bare name requests
removal. The returned length is negative for a resolver refusal.
lo_process_home returns zero for no home, otherwise the size plus one.

lo_process_config_error borrows the failed original tape and document.
Use 1 for tool TOML, 2 for the missing channel, 82 for an OS message,
83 for invalid UTF-8 or TOML, 84 for a malformed include and 85 for the
storage limit. Retry a short destination before releasing the inputs.

## Lease diagnostic storage

Word 33 retains the parent length for the temporary file request.
At flag 44, words 7 and 8 lend this directory from the original input.
The K decoder owns the traversal and diagnostics. A malformed ignored
field is rescanned with one container kind per level. No ignored
number or complete ignored string undergoes typed conversion on this
path. The Rust Debug transition table comes from oracle/debug.rs.
A zero return for a long quoted diagnostic asks for more scratch.
lo_process_lease_failure applies lossy display to opaque path bytes
and combines that path with the K refusal or the host IO message.
