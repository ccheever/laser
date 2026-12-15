# Queue findings

The first slice checked eight detach and reattach cycles with a busy
candidate against a harness linked to stock core. The first generation
and the failed cross-recording restore are observable. The high water
mark also has a private check. The initial result left root movement,
prefix release and capsule admission open. See evidence.json for Lean
and replay counts. The ABI uses a flat value for a move request. Shared
declarations and both explicit build targets still require the ordered
join (LLP 0041, Parallel handoff).

## Admission and packed log

The observer in oracle/harvest.rs surrounds the pinned input method in
a scratch tree. On the first run the 25 selected cases yielded 190
admissions and 51 distinct before and after frames. The check compares
these with the committed bytes. The unmodified crate also supplies the
guard and seeded trace streams. The Rust test games decide which opaque
argument value decodes and whether it requests pause. K orders argument
handles separately from events. The trace stores a serial and length
alongside the enqueue tick and event, so the byte usage exposed by the
API excludes 12 physical bytes per row. Prefix release depends on
monotone enqueue ticks within one history. Checkpoint restore installs
the previous prefix before recording resumes.

An initial attempt to include every Content function in a standalone
queue build failed with LSR0101 unknown type GcResourceSlot and LSR0102
unknown K function gc_world_new. The group build projects the actual
declarations it calls from the shared providers. The aggregate uses the
lead join without projections. No vendor copy or replacement definition
is needed here.

## Timing and memory

[The paired samples](oracle/paired.csv) measure 256 fresh batches of
32 pressed events, reading back every row, checking the cursor, dropping
the guard and checking empty. Simulation setup is outside the timer.
Both release programs use the same Rust harness and counting allocator.
After one warmup, nine alternating pairs gave median times of
7,442,415 ns stock and 22,894,910 ns with the adapter. The median paired
ratio was 4.32. A second stock invocation had median ratio 1.33, with
substantial scheduling noise. Both returned 8192. The Rust allocator saw
52,736 calls requesting 4,581,376 bytes stock and 146,432 requesting
23,649,280 bytes through the adapter. These are cumulative requests.
They exclude stack space and distinguish neither live memory nor peak
RSS. Encoding the pending press list and materializing tick and tag
arrays on each insertion are extra costs of this boundary. There is
no evidence of performance parity. The previous contiguous log and
host-side insertions requested 12,734,976 bytes through the adapter.
Constructing two handle tables, materializing the selected order and
allocating pages separately increased allocator traffic. Paired times
on this shared host are too noisy to isolate the cost of each change.

## Misses

A one-tick mutation of the insertion position survived the initial
rank check because both ticks landed in the same gap. The added
adjacent-tick case rejects it. A first Wasm replay failed the Lean
cutpoint check in the argument reader. The split pause reader and all
production paths now pass the gate. The first adapter run reported
`error: Bun 1.3.14 is older than the pinned Bun 1.4.5` and
`test result: FAILED. 558 passed; 1 failed; 17 ignored` for suite.
The only failure was every_test_file_is_registered. The runner now
selects the installed workspace Bun before running Cargo.

The log mutation at line 96 changed the minimum header check from
`<20` to `<=20`. A torn payload could already be detected, but the
suite also has to accept a complete 20-byte row when the private
writer receives an empty payload. The new boundary test and an exact
copy of the mutation are part of the 32 targeted changes in check.sh.
A receipt check run during that edit expected 32 while the previous
suite had 31. The subsequent full replay refused 32 with 75 unchanged
tests passing. Compiler 2f0700f0 produced identical native archive
and binding hashes to 378c10b8. Its Wasm output changed and was rebuilt
and executed separately. The original verification approved 136 sites per target
with 75 residual. After pagination the figures are 151 and 83.

## First implementation and its limits

The implementation writes the packed rows into a mutable byte loan.
A row may use the last byte in a loan. The writer reserves space and
the serial increment before any store. The cursor is a 64-bit high
water mark shared across leases, including detach and restore. The
backing loan can hold at most 4,294,967,295 bytes. A native Rust log
can grow beyond this. Only the arithmetic at this limit was tested.
The initial cursor lookup scanned the packed rows, including for the last cursor.

The recording guard has K state and a K transition for every move.
The physical history pins remain Rust Rc values in the integrated
test. The adapter is responsible for a move or a drop only on K's
instruction. The inline test observes both the retained pointer and
the reference counts through eight detach cycles. The pending vector
and game values were the larger gap. The open Rust registration can
decode arguments into Rc<dyn Any> and call an arbitrary content editor.
The second pass below makes the values opaque and leaves each game
responsible for its own callbacks. See the lane's
BLOCKERS.md. The test game codec in replay.lsrk checks the two-field
normalization rule only. The reader's observed pause values are loans
from that provider. Poison, game tick, checkpoint, conversion and
restore outside the queue are exercised by the Rust integration.

The per-case observer surrounds the original Rust method, so it
cannot independently detect a bad observation of private fields.
Unmodified Rust linked to the trace and guard programs supplies
an independent public view. The normalization probe includes the
eight unmodified input_current tests and an additional case covering
all four pairs of field values. It includes calls that bypass input.
The default integrated tests use the stock game registrations, with
a second held run enabling the opt-in contact tag.

The shared data provider supplies the writer, spans and text checks.
Events supplies wire reading, press limits, reserved topics, supersession
and stable insertion. Content supplies the registration check. No local
substitute for another crate was needed. The ordered join remains part
of the lead's build contract on 2f0700f0. Record imports would not
eliminate the aggregate join or any duplicate definition here.

The separate automatic sweep on inputs.lsrk first reported
`40 seeded, 29 refused, 0 timed out, 11 SURVIVED`. In particular,
the original observer had two-contact samples without a matching
held row at that exact tick. The anchors replay now pairs a release
with both possible held rows from the observed game, and checks torn
loans on each side. Four new targeted changes cover the sample readers,
invalid kind and held slot. The five equivalent changes are listed in
[mutation-survivors.tsv](mutation-survivors.tsv). The supplied-content
path skips both flags in that file. Changing the other true flags
would produce a missing-source, missing-start, missing-row or
missing-content error instead of success.

## First automatic mutation results

The sweep used kmutate's default seed, one job, up to 40 faults per
file and a Wasm replay built with Lean. The lease policy rejected 40
of 40 and its state owner 24 of 24. These two runs predate the final
test additions. The first log sweep rejected 39 of 40. Repeating the
affected files with all 76 tests rejected 40 of 40 log mutations and
35 of 40 input mutations. There were no timeouts. The inputs sweep
exited nonzero with `40 seeded, 35 refused, 0 timed out, 5 SURVIVED`.
All five matched the documented equivalent changes. Each implementation
file was checked against its observed source lines. This sample leaves
other possible mutations untested.

The repository gate passed 22 tests, issue format, and reference checks.
The separate combined source check passed. The aggregate receipt script
failed on the Delivery compiler pin before reaching queue, as recorded
in NOTES.md. The queue evidence script validates the assigned paths,
line counts, local source links and rung independently.

## First integrated results

On the scratch overlay the unmodified core tests passed 887 with 19
ignored. This includes 24 assigned cases, including the inline guard
case. The extra configuration passed all seven held cases and adds
the one case absent by default. The real replay dependent passed 142
unit and five integration cases, including long confirmed-log retention
and rollback. The overlay bypasses both assigned Rust implementations.
The earlier registration failure occurred in both invocations that had
already started with Bun 1.3.14. A fresh full invocation on Bun 1.4.5
passed the registration check and every other enabled case.

That first receipt combined separately run check.sh stages. The Rust
tests used a cached Cargo target with the identical native archive,
generated bindings and adapter source verified by byte comparison.
The replay, stock comparison and observer were rerun, including the
Wasm execution. A fresh invocation of check.sh creates a new scratch
directory and runs all stages in sequence. The benchmark and automatic
mutation sweep are separate commands.

## Compiler audit on 2f0700f0

The production projection checked with zero diagnostics. The duplicate
scan was empty. There are no f32 expressions, signed 64-bit slices,
arena budgets or oversized local frames. The largest production array
is the Events press index with 256 u32 values. The test suite uses
variable byte needles. The new comparison helper checks the bounds
before calling eq_at and a private case checks equal, unequal, short
and out-of-range windows. Calling tail directly on a byte-string literal
reported LSR0107 unsupported call target in K. Binding the literal first
worked. The 77 cases passed on all three test arms and Wasm.

## Second pass on sim/inputs.rs

The earlier sections record the first implementation and its misses.
The current K publication constructs two complete index permutations.
A provider returns a decoded game value or a refusal. K consumes the
completion, orders the arguments independently of the event rank, and
decides whether to refresh pause and record. The adapter moves opaque
objects in that order. Bypassing argument decode in the debug case
still publishes both handles but suppresses pause refresh and trace.
The queue does not implement a game's codec or editor. Their definitions
remain with their respective providers. Workarounds 15 through 17
allow open dispatch without a closed list of Rust game types.

Each retained event now has a separate packed page. The cursor lookup
carries the unresolved serial across pages. Last-cursor access takes
one page. Charges accumulate in u64, including a test crossing 2^32.
The storage provider still lends a u32-length slice per page and per
pending input loan. The adapter retains the exact history pins and
maps K status values to Rust refusal values and panic strings.

### Generated comparison and observed failures

The first generated mismatch was case 197 with seed 0x770a7e5d672a6611.
An otherwise valid message on exact.dev/ had a trailing byte.
The provider stopped as soon as it saw the reserved topic. Queue
reported 761 while Rust's byte decoder refused the loan (4294967295
in the K interface). The capsule check now also requires an exact end
after the last row. The regression case includes that byte string,
its complete prefix and a missing second event.

The native comparison subsequently accepted one million generated
comparisons per byte entry. Stock decoded 651,266 input frames and
rejected 348,734. The generator compares malformed framing against
the stock Data reader. On a valid event it invokes stock Sim::input
and compares admission, refusal and publication. On every iteration it
also compares topic and argument framing, capsule checking, pointer
matching, table order, page layout, cursor and release boundaries.
Private page corruption has no public Rust API. Those cases use the
canonical event bytes and a separately assembled Rust header.

A first parallel run read admissions.txt before the observer completed
and exited with FileNotFoundError. The obsolete build jobs were stopped
after the capsule fix. The replay now reads committed vectors while
the observer generates a separate harvested.txt and checks equality.

### Additional negative controls

The first sweep of the revised input_recording.lsrk gave 39 refused
and one survivor. Removing contact support in the second validation
pass went undetected. A mixed queue of a reserved message followed by
an observed contact now exercises that path. The revised log.lsrk
sweep gave 37 refused and three survivors. The new page bounds case
checks a complete zero-payload row, an invalid pair of rows in one
page and inclusive release just before the event tick. The 83 replay
cases and 51 targeted changes include those four exact mutations.

A separate probe uses the same public caller against both stock and
adapter builds. Normal observations match. All 19 debug early returns
change the result. The eight public diagnostic lines compare panic
messages for a wrong argument type, premature release, second owner
and busy reattachment, plus stale cursor, bad arguments, past input
and the press limit. The bypass probe demands a successful process
that actually executed the selected omission. A compile failure or an
unrelated panic cannot count as a caught bypass.

The root aggregate ledger failed on Delivery's compiler pin before the
merge of aa1a78cb3. After the merge the ledger passed and the 170-source
join checked with zero diagnostics. The queue's production projection
was byte-identical across this merge.

Two more input mutations passed the Wasm replay by changing binary bytes
to text at the writer. New framing cases use 0xff in a valid arguments
body and a valid message payload. Neither is UTF-8. Both writes must
succeed and preserve the byte. The final targeted replay passed all
84 unmodified cases and rejected 53 changes. The first automatic sweeps
reported one recording, three log and three input survivors. Rerunning
the changed test sets rejected all 40 recording and all 40 log changes.
The owner rejected all 24 available changes.

## Final integration

The full command ran in a new scratch directory on compiler 2f0700f0
with the 1.100.1 Rust toolchain. Core passed 887 cases with 19 ignored.
Replay passed 142 unit and five integration cases, including the
confirmed-log law at 1,000 and 16,000 ticks. All seven opt-in held
cases passed. While the Rust tests ran, the three-arm, targeted mutation
and Wasm stages were repeated in that directory with the additional
regression vectors. The receipt reads these latest results. The
production K, native archive and Rust test sources remained unchanged.

Both implementation rows count the queue logic only. The session lends
memory and holds history roots, and the game owns its value codec. A
typed decode, pause lookup or content edit in the scratch adapter calls
the existing provider on request. The provider cannot select an insertion
position or change the packed log. K owns the indices, capacity checks,
cursor state, recording transitions, publication and retirement. The
earlier need to pass a function pointer into K is resolved by returning
requests and accepting completions. No other group's logic is claimed.

The revised inputs.lsrk sweep then rejected 39 of 40 changes. Its only
survivor was the equivalent 13-byte length boundary at line 65. At that
size the kind tag has no payload. Neither a primary pointer nor a contact
can be read, so an early return has exactly the same result. Across the
four final file runs, 143 of 144 changes were refused with no timeouts.
The separate automatic search returns failure on the equivalent change
and leaves the diagnostic visible. The previous sweep sampled both
13-byte comparisons, two unused Content flags and an already performed
UTF-8 check. Only the current survivor is in mutation-survivors.tsv.

## Clean archive audit

The archive at c014fb31d contains the new guard constructor, checked
frame loan and publication counts. A zero frame loan rejects a request
before allocation. The all-ones offset is reserved for a writer failure.
The insert helper returns success separately so a count equal to the
largest u32 cannot collide with that sentinel. The two words of the
Events rank are extracted separately. Compiler bindings use u32::try_from
for all slice lengths. The new tests cover the largest accepted frame,
the next size, the 255th and 256th distinct press names, a repeat at the
limit, insufficient table loans and competing refusals.

The harness now derives the Bun pin from the supplied workspace,
checks executed test names against the assigned sources, and writes the
receipt only to scratch. The observer must cover every name, including
the two-contact case. The ordinary suite must cover each default case.
A separate held run must include every held case. Counts in the receipt
come from logs. A debug early return from the guard constructor hands
back a detached guard and must change the stock observation.

The 170-source combined check passed without diagnostics. The group
ledger passed and a search of the other group tables found no duplicate
queue paths. The current inputs sweep chose a different set of changes
after the framing edits. Its one survivor flips arguments in a call to
gc_content_gate. That flag is read only when supplied is false, and
Queue always supplies the input. The table retains the earlier pointer
guard equivalent at its new line as well.

The archived bench ran ten rounds of the same 256 batches of 32 presses.
Excluding warmup, median nanoseconds were 4,189,581 stock, 14,963,879
integrated and 3,978,916 for the stock repeat. Median paired ratios
were 3.81 and 1.11. All checksums were 8,192. Stock made 52,736 allocation
requests for 4,581,376 bytes, integrated made 146,432 for 23,649,280.
The host was shared during the measurement.

The full Linux x86-64 check ran end to end on the archive. A separate
build with RUST_TREE unset succeeded for native64 and wasm32. The
automatic search rejected 40 of 40 recording, 40 of 40 log, 39 of 40
input and 27 of 27 owner changes. No change timed out. The command
returned 1 on the documented equivalent. The 87-case replay rejected
all 58 targeted mutations. The integrated probes rejected all 20 early
returns. Eight diagnostic lines matched. The core suite passed 887
with 19 ignored. Replay passed 147 and the additional held run passed
seven. Both targets had 151 Lean-approved sites and 84 residual checks.

I compared the archive before and after the checks by relative path,
file mode, modification time and SHA-256 for regular files and by target
for symlinks. All 30,223 entries matched. I checked the scratch receipt
against the running rustc version, compiler pin and Exact3 pin before
copying it to the group. The subsequent ledger edits describe the
constructor and frame check, leaving the seven statuses and counts
unchanged. No macOS host was available for the other architecture.

## Independent audit and compiler update 4

The old 4 GiB admission panicked before policy evaluation. The typed
implementation separates a provider's payload from the decision to
admit, trace or release it. See [the audit response](AUDIT-RESPONSE.md)
for the failing vector and both independent adapter controls. The
portable wire interface still takes u32 lengths. The typed search can
cross 2³² positions without narrowing an index. The test covers a
logical 4,294,967,297 rows with a single tail reply.

The first version rebound a borrowed byte view. The checker reported
LSR1013. The final function computes an offset and length before
binding the view once. Both release builds report 157 approved and 91
residual sites. Compared with 151 and 84 previously, the seven new
runtime checks are three arithmetic operations in gc_queue_reply, the
charge addition in gc_queue_pinned_charge, an event bound, a publication
call precondition and the slice comparison in gc_queue_name_part.
All seven remain checked on both targets. No stale base copy belongs
to this group. The shared lead data modules supply byte primitives.

The separate release run under 9d7587d8 made 32,256 cumulative requests
for 4,214,784 bytes on the 256 batches of 32 presses. Stock made 52,736
for 4,581,376. The integrated-to-stock median paired time ratio was
1.014 and the stock repeat ratio was 1.057. The nine timed rounds had
individual medians of 4,226,762 ns stock and 5,265,953 ns integrated.
Shared-host noise is substantial. The extra ascending message workload
in AUDIT-RESPONSE.md exposes the tail search separately. Its requested
bytes still exceed stock. The measurement counts cumulative allocations,
not peak memory. Release LTO was disabled for linking through rustc on
both platforms. The benchmark includes neither debug instrumentation
nor debug fault selection.

I repeated the six Rust-answer substitutions in a separate scratch
tree. The method return controls still detected the early return but
the debug binding controls independently failed on the missing K result
for every substitution. The new comparison also rejects a process that
panics while a result change is active.
