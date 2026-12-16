# Session group

CpSession is the native session writer. It delegates timer storage
to a private CpTimerStore when a mounted session first requests it. The K helper receives the
same stores synchronously in the test build. Drop the generated session
to release all of its arenas. Use `./check.sh` here for this group's
differential checks. The unmodified linked Rust plan, core, linker
and contract compiler produce fresh answers each time. See coverage.csv
for which bodies the group has reached.

The owner sends ten u64 message words, UTF-8 bytes and a payload of u64
words. All fields are borrowed only during send. Word 0 on launch is
raw f64 clock bits. The remaining inputs are the presence of a host
column, the admission decision needs_session and the product selection.
After launch, op 1 reads the clock, op 2 advances by the delta in
word 0, and ops 3, 4 and 5 attach, look up and remove a sub-arena.
A slot identity includes generation in the top half. Results use
explicit presence to support any child u32. Status 1 rejects launch
time, 2 rejects a missing column, 3 rejects nonfinite delta and 4
rejects overflow. Status 6 signals capacity and 8 malformed input.

Ops 6 and 7 open and close a UTF-8 modal id. Closing returns whether
the id was present. Opening moves an existing id to the end. Op 9
appends a UTF-8 journal line even in a stateless session. Op 11 restores
one command at the front. Pass its name and one opaque word per argument.
The oracle uses raw number bits. Op 12 drains all commands (mode 0),
the supplied name (1), or name and arity (2). Word 0 supplies mode and
word 1 arity. The count comes back in word 0. A failed drain preserves
both sequences. Op 15 tests whether frame, measure or an active hook
requires geometry. Word 2 reports hook presence for this call.

Ops 8, 10, 13 and 14 read modals, journal, commands and the last drain.
Pass a row index and word offset in words 0 and 1. K returns the row
count, the requested row's width (zero if absent) and up to eight words
from that offset. The row starts with the UTF-8 length in the high
half and argument count in the low half. Packed little-endian bytes,
zero padded to eight, precede the argument words. Drop the owner to
release all sequences. Copy drained data before another successful drain.

A sampled turn begins with op 16. Supply presence and the sampled f64
bits. K returns a tentative time without changing the public clock.
End it with op 17 and an acceptance flag in word 1. Word 0 receives
the resulting public time. Nested samples and concurrent advances are
invalid. The integrated adapter keeps the Rust graph's clock copies
in step with the result of each K call.

## Root numbers and bounds

For op 18 pass the modal group, router presence, bounds presence, width
and height as f32 bits, outcome credit and the previous packed extent.
Zero represents an absent extent. The high and low halves hold width
and height in 1/64 points. The result is a change flag and, on change,
the proposed pair. The style writer keeps the current pair and handles
projection and publication. Status 5 refuses invalid dimensions. Status
7 means the operation would consume unavailable outcome credit.

Ops 20–24 require a mounted graph. This slice handles a dense numeric
root table. It does not support row locals, string or compound values.

| Op | Input | Result |
|---|---|---|
| 20 | Initial finite f64 bit patterns in args | Create the root table once |
| 21 | Alternating slot ids and f64 bits in args | Direct writes become visible immediately and survive a refusal |
| 22 | Same pairs and outcome credit in msg[0] | Fold pending then explicit writes and commit together. Return count and up to nine changed ids in ascending order |
| 23 | Slot id | Current bits and last action write site. All ones means absent |
| 24 | Raw action code in key. Action id, action count, expected and actual arity in msg. Number arguments followed by declared write ids in args | Evaluate against one snapshot and publish at Return. The write site packs action id and byte offset |

A charge is possible when credit is positive. The caller owns the core
turn and supplies the credit available before attempting it. A larger
write report returns 6 without publishing. Other errors are 9 for
unknown action, 10 for a nonfinite input, 11 for wrong arity, 12 for
unsupported code and 13 for an undeclared write. Use validated
Format 7 plan data. The caller supplies the matching action metadata.
The action slice supports numeric literals, root slots and parameters,
arithmetic, boolean expressions, comparisons, forward branches, locals
and numeric stores. It uses the core-eval provider for lowering and
expression execution. A program over 256 instructions returns 6.
Each instruction can allocate at most one nine-byte value. The six
initial heap bytes and the instruction limit bound temporary storage
at 2,310 bytes. Every executed instruction advances the cursor.

For integration with an external graph, cp_session_intents takes
code, a dense initial number snapshot, the same arguments, four input
message words and a mutable output word slice. Each store writes three
words in program order, slot id, raw number and packed action id and
byte offset. On success msg[0] is the count. Ignore the output on
refusal. The graph validates and settles all intents together, including
nonfinite results. The independent owner keeps that responsibility in
K. A failed settlement preserves the previous values and records the
sites reached by the attempted action.

Run `./check.sh bench` here for paired open and close measurements.

## Shared storage

The session packs geometry, journal lines, open modals and queued
commands into one word arena, in that order. Three exclusive ends live in
CpSessionMeta. Insertion reserves all words before moving a suffix.
Only inserts before a later partition move that partition. A modal
close changes only the third boundary. Drain compacts the command
suffix and the caller can still read the previous result on refusal.
A second word arena holds the drain result, then parent and child
pairs, then the document walk stack and the binding agenda. A new
delivery reserves all its words at the end before rotating them to
the front. Acknowledgment removes that prefix. Both operations move
the suspended walk and adjust the agenda offset. Attachment edits
preserve the walk and the delivery. Parent comparisons include the
generation. The root slot arena remains separate.

## A numeric derive in the same turn

Op 25 uses the same action metadata and payload as op 24. Append a
single admitted numeric derive's bytecode to the action in the key
slice. Word 4 holds the action's byte count and word 5 the derive id.
The action reads the previous snapshot. The derive reads the proposed
root values. On success K publishes and returns the derived number's
bits in word 0. A nonfinite derive returns status 14 and the id in
word 0. A rejected turn preserves the slots. A derive cannot store or
read action parameters. No graph dependency discovery or node text
publication is included. See the division trace in oracle/turns.rs.

## Committed journal lines

Op 26 takes the concatenated UTF-8 bytes of one turn's journal in
key, one exclusive byte end per line in args and outcome credit
in word 0. A mounted session with credit publishes the first copy
of each distinct line in input order. Word 0 receives the number
added. No credit returns 7 and leaves the zero count unchanged.
A malformed span or a split scalar returns 8. Op 9 is a direct log
append, so duplicates survive it.

The mounted graph can call cp_session_once directly before reserving
publication space. It takes the same bytes and ends and a mutable
slice of u32 source indices. A zero high word means success, with
the output count in the low word. A short loan returns 6 in the
high word. Rejected calls do not modify the loan. K owns the set
for one call and drops it before the caller releases the input.

The adapter passes the selected line lengths to op 49 in args. K
reserves room for the headers and all packed bytes, returns the total
word count and leaves the published sequence untouched. A capacity
failure returns 6. Serialize other row changes with the interval from
reservation through installation. A successful install calls op 9
for each surviving line. A refused turn never publishes the batch.

Op 50 reads the journal starting at the word offset supplied in word
0. The output loan must have at least one word. On success word 0
holds the total number of journal words. The remaining space receives
as many consecutive words as fit. The offset may equal the total.
An offset beyond the end returns 8. Each line starts with its UTF-8
byte length in the high 32 bits of a header and zero in the low bits.
Data words are little endian with zero padding in the last word.
For a complete read, use a one-word sizing call, then a loan of the
reported size plus one, with offset zero. The Rust adapter caches
the decoded strings for the lifetime of the borrowed slice.

## Host geometry

Op 27 replaces the complete geometry table. The key slice is the
concatenation of strictly increasing UTF-8 element ids. Each entry
in args has five words, the exclusive byte end and four raw f64
coordinates in x, y, width, height order. Empty ids are valid. An
empty table clears all frames. A stateless session ignores the update.
Status 8 rejects malformed input. Status 6 leaves the old table and
all other queues in place on capacity refusal.

Op 28 reads the frame for the id in key. Input words 0 and 1 are the
operation (0 for frame, 1 for measure) and a flag indicating that
the first argument is text. On success the six words contain the
four coordinates, a zero provisional flag and an unavailable flag.
Missing ids have positive zero coordinates. Status 15 reports a
type mismatch and 16 a missing capability. The adapter supplies the
original instruction offset to the trap.

The geometry table precedes the journal in the shared arena. A prefix
of offsets supports binary search. The owner validates every key and
reserves any growth before moving the queue suffix. A lookup borrows
the table for the duration of a call. No view of packed storage escapes.

## Host command predicates

Pass one boolean decision word for each pending command to op 29,
in queue order. The caller evaluates its predicate exactly once per
name and arity. K builds two sequences of row indices, reserves the
new drain result, then compacts the retained rows in place. Op 29
returns the number removed in word 0. Read either sequence with ops
13 and 14. A missing, extra or non-boolean answer returns 8. A failed
allocation returns 6. Neither refusal changes the previous result.

For a detached sequence of command loans, call
cp_session_command_order with the same decision words and an output
loan of u32 ids. On success the low result word gives the number
selected and the high word is zero. Copy the selected prefix and then
the retained suffix from the original command table. Both preserve
source order. Ignore the output when the high word reports an error.

## Pending values on mounted graphs

The root arena accepts either a dense numeric table or sparse pending
facts from a mounted graph. Ops 30–32 use the latter form. Mixing the
two forms while either table is present returns 8.

* On op 30 pass a u32 slot in word 0 and a u64 host value token in
  word 1. The result in word 0 is the position in the host loan table.
  A repeated id replaces the token at its original position.
* Op 31 accepts the slot and an optional fallback token. Word 0 reports
  presence. For a hit words 1 and 2 give the token or scalar bits and
  the stable position. Word 3 is the same kind as op 117. Pooled
  values return zero in word 1. Read their bytes through op 119.
  A miss preserves word 1. Unmounted sessions ignore writes and miss
  reads.
* No action is needed on refusal. On accepted graph publication send
  op 32 and release the loans. The next batch starts at position zero.

A full arena refuses a new slot with 6. Replacing an existing one
requires no new root row. Only exceptional values occupy the host
view on submission. Ordinary values are reconstructed from K at
the first borrowed read. Replacement invalidates that one view.
Settlement reads the current prefix directly from K.

## Root declarations

Op 33 looks up a root slot or derive in a borrowed declaration table.
Pass the query followed by all names in declaration order as the key.
Word 0 holds the query byte length. Each argument contains an exclusive
byte end in the low 32 bits and the component ownership flag in the
high 32 bits. Use 0 for root and 1 for component scope.

On success word 0 gives the first matching root index or 0xffffffff
on a miss. Unmounted sessions always miss. K validates every UTF-8
span, flag and end before returning a result. The host can then use
the index to borrow a graph value. Replacing the plan requires no
name-cache invalidation. The current native adapter marshals the
whole table per lookup.

## Timer inspection

Op 34 previews the initial deadlines of unkeyed timers at launch.
Each argument packs interval_ms in the high word. The low bits are
frame, once, change and gated in clocks order, with the supplied gate
answer in bit 8. The caller must supply the actual gate answer. Op 38 extends this format to
numeric keys. The standalone build reads the
clocks provider from ../clocks/timers.lsrk and the combined graph
supplies that provider once.

Op 35 inspects an immutable snapshot. The arguments are alternating
armed flags and raw next_ms bits. On both operations word 0 gives the
number of eligible timers to skip on input and the total armed finite
count on output. Words 1–8 return up to four index and deadline pairs
in declaration order. Ignore unused words. An unmounted session has
no active timers. A malformed input returns 8.

The mounted graph can call cp_session_armed with the same snapshot
and an output buffer of one plus twice the timer count, skipping zero.
The result then fits in one call. Rust retains the live slots, borrowed
code and keys. The native overlay uses the clocks group's timer adapter with
the same CpSession change key. K performs initialization, gate and
key comparison, publication, due selection, stepping and completion.
Rust supplies evaluator answers and runs the selected actions.

Op 36 stores the optional change time on a mounted session. Word 0
is presence (0 or 1) and word 1 holds the raw f64 bits. Op 37 reads
the same pair. Ignore the second word if absent. The native adapter
uses this store during data delivery and timer turns, including when
restoring the previous key.

Op 38 alternates op 34 descriptors with numeric key bits. Bit 4 of
the descriptor marks a keyed timer. When an enabled zero-delay change
timer opens, it inherits the change time if present. Otherwise it uses
the session clock. The timer key and inherited time are distinct.
The key must be finite when evaluated. An infinite inherited time
makes the deadline ineligible for the armed view.

## Last action writes

Clear the previous action's write sites with op 41 when starting an
action after argument checks. Record each accepted store with op 39.
Words 0–2 are the slot id, action id and instruction byte offset. Each
must fit u32. Op 40 takes a slot in word 0. Presence and the packed
action and offset are returned in words 0 and 1. The action occupies
the high half. Later writes to the same slot replace the earlier site.
A settlement refusal leaves these sites available for inspection.

Ops 39 and 40 use the sparse mounted table. The pending value and
write site may occupy one row. Op 32 drops only the pending values.
Op 41 drops only the sites. Both compact unused rows while preserving
the positions of outstanding host loans. For dense numeric roots the
action evaluator records sites directly and op 23 reads them. Op 41
also clears that table's sites.

## Dialog validation and router resets

* Op 42 sets dialog validation on mounted sessions from word 0.
* Op 43 checks one command. Pass its UTF-8 name, arity in word 0 and
  target answer in word 1. Start with an unknown answer (0). A result
  of 1 in word 0 requests a lookup in the staged scene. Resubmit the
  same command with 1 for invalid or 2 for valid. A zero result with
  status 0 accepts the command. Status 17 refuses the turn as an
  invalid plan. A zero-argument close needs no lookup.
* Op 44 checks a proposed router after a reset action. Pass the old
  and proposed next counters in words 1 and 2, and all proposed visit
  ids across every retained tab as arguments. Word 0 reports whether
  the new counter grew and every visit reached the old counter.
* Op 45 publishes the final reset bit in word 0 on acceptance. This
  includes any later reset from route guards. Omit it on refusal.
  Op 46 returns the bit in word 0 and clears it.

The session never keeps the scene or router loans. The adapter still
decodes router values, runs route guards and answers scene lookups.

## Command batches and borrowed arguments

Op 47 prepends a restored batch when word 0 is zero or appends committed
commands when it is one. The key contains the concatenated UTF-8 names.
Each payload header has the byte length of one name in its high word and
the argument count in its low word. The argument tokens immediately
follow their header. Every name boundary must be valid. The owner
reserves space once for all rows, preserving order within each batch.

Op 48 accepts an output loan of at least one plus the current command
count. This is the exception to the usual ten-word message size. Word
0 selects all commands (0), an exact UTF-8 name (1) or the supplied
predicate answers (2). The result is a count in word 0 followed by the
original indices in selected order and then retained order. Both lists
are stable. Read the resulting rows through ops 14 and 13 respectively.
The host can use those indices to move arbitrary argument values. The
mounted adapter now uses the typed queue with the same stable drain
order. It calls op 120 at restore and commit and op 48 for each drain. The independent cp_session_command_order
helper is still available to callers without a session.

## Named resource views

Op 33 also takes the resource declaration table in plan order. Asked
parameters, value, snapshot and settled value all use the first match.
Op 51 takes the pending and failed bits and a comparison tag. It returns
0 to hide the value and 1 to expose it. With tag 0 it returns 2 if the
caller must supply the stand-in for a pending value. A failed request
always hides the value. For tag 1, words 3 and 4 carry f64 bits. For
tag 2, the text loan concatenates two UTF-8 strings and word 3 gives
the first byte length. Tag 4 takes two booleans. For any other Value
pair use the direct cp_session_other entry, trace op 92. Lend two
independent mutable canonical byte buffers. K converts the tags and
calls ce_equal with IEEE comparison. A malformed loan returns 8.
Tag 3 of op 51 is now invalid.
Only a pending value equal to its stand-in is hidden on this second
call. The Rust graph still holds the cells and the borrowed results.

## Pages, mutations and failure views

Op 33 also searches the mutation table and the page table. For a page
the caller supplies the name of the referenced resource. The result
indexes that table, even when its row order differs from resource order.

Op 52 takes five bits in words 0 through 4. They mark a failed head,
a build with paging enabled, a declared paginated resource, a failed
tail and a head-only snapshot. Word 0 returns 0 for no visible failure,
1 for the head and 2 for the tail. Head failure takes precedence. A
failed next page is visible to the failure list and read-target
queries only when paging is enabled for that resource. The host still
reads the graph cells and lends the selected message.

## Live completion

Op 53 takes ten input words. Word 0 selects ignored work (0), timer
(1) or poll (2). Word 1 is its index. Word 2 is the number of timers
or a bit indicating that the data book is present for polling.
For timers, pack the five clock flags and the interval in word 3,
interval in the upper half. Words 4 and 5 are armed and rearmed
bits. Word 6 is the previous deadline. The final three words carry
the nominal, done and cutoff timestamps. Use binary64 bits for times.

Result 0 leaves state alone. Result 1 publishes the timer deadline
from word 1. Result 2 forwards the completion to the mounted data
book, which owns the polling schedule. The operation reads the
currently committed timer slot after the action, including a change
of key. The clocks group supplies cp_reschedule_live and the exact
beat calculation.

## Mounted site and role views

Op 54 takes a mode and three optional node ids in words 0–3.
The inputs after the mode are occurrence, static site and compact
row declaration. Zero denotes absence. For present nodes send one
plus the u32 id. Mode 0 resolves node_site in that order. Mode 1
resolves site_of without the declaration. Mode 2 returns a boolean
live flag for the same two sources. Mode 3 selects the handler
target in occurrence, declaration, static order.

Op 55 takes a static role, repeated role and live-text flag.
Each role is absent (0), hidden (1) or shown (2). The returned
source is absent (0), static (1), repeated (2) or live text only (3).
Word 1 is visibility. Borrow the selected name only for 1 and 2.

Op 56 takes the mode 3 result, node count, first handler index and
event kind. Supply the handler span as raw event bytes in the key
argument. The unchanged cr_handler from core-regions selects the
first matching entry. Zero denotes a miss, including a layout wrapper
outside the plan table. Success gives one plus the handler index.
The adapter borrows that handler from the original plan. The native integration uses the regions K trie for static sites,
control ids and invocation. Rust still provides the backing vector,
occurrence contexts, repeated row data and expression evaluation.

## Event arguments

Op 57 selects how many of the host's additional arguments to append
after a handler's bound arguments. Pass the delivery mode, event tag,
bound count, declared count and offered count in words 0–4. The answer
in word 0 is a prefix length. Mode 0 passes the supplied batch, with
an empty prefix for pointer events whose action already has enough
arguments. Mode 1 supplies a control payload and optional input record.
Mode 2 always supplies item and before, with an optional reorder record.
Action arity and argument type validation still run after selection.

The session harness builds the reference twice. The portable configuration
covers press, change, input and reorderdrop. A separate workspace build
sets exact_host_appkit for pointerdown, pointerup and pointermove. This
uses AppKit admission on the Linux host and exercises event delivery
without a platform UI. The adapter runs both configurations in the
same order. The pointer harness does not change general admission.

## Canonical session bytes

Op 58 writes the EXC1 header, clock, state presence, settlement time,
slot count and the ordered slot records. Supply raw value bytes in the
key loan and cumulative byte ends in the argument loan, one per slot.
The message starts with a byte offset, settlement time bits, options
and one plus the router slot or zero for none. Bits 0–2 request the
opaque marker, omit slot zero and charge the quadratic rescan. Op 59
uses the resident modal frames and pairs of timer arm bits and raw
deadlines. It takes only the byte offset in the message.

Both operations return the full byte length, work increment and opaque
marker in words 0–2. The remaining words hold the requested page packed
little-endian, with zeros past the end. A native caller can request
the entire output in one loan. The adapter supplies the slot value
encoding from the plan and graph. The upstream data book still runs in Rust. The
scene traversal borrows rows from the core reader.

Op 60 serializes a validated router. Supply consecutive bytes for
the active tab, each tab name and each entry's URL and fragment.
The argument words hold the next epoch, active name length and tab
count, then each tab's name length and stack count, followed by
its triples of visit id and the two string lengths. Empty loans
represent the missing router. The message holds offset, raw epoch
flag and output mode. Mode 0 returns bytes. Mode 1 returns the raw
visit ids ordered by dense index, with the offset measured in ids.
Words 0 and 1 return byte length and distinct id count in both modes.
Rust projects the latter page into the public BTreeMap.

Ops 61 and 62 traverse scene roots in preorder. Op 61 installs
the ordered root ids in a separate K stack. Op 62 takes the selected
slot bits, node index plus one or zero, byte offset and a peek flag.
Lend the reader's text and ordered child ids. K emits the record and
replaces that slot with its children on the final page. A peek leaves
the stack unchanged. Bit 0 of word 0 means another slot is ready and
bit 1 charges the completed visit. Word 1 holds the selected slot
and word 2 holds the record length. Bytes start at word 3. Slot
generations survive the entire walk. Repeated roots are intentional.
Calling op 61 again discards any unfinished walk.

Op 63 serializes the data graph. Supply a byte offset and the
omit-cached flag. Empty input denotes an absent book. Otherwise
pass the resource and mutation counts, followed by five words per
resource and two per mutation. Each resource has a page flag and
four cumulative ends in the value byte loan for its value, pending,
failed and current cells. Each mutation has ends for pending and
failure. K suppresses the cached value for a page, checks boolean
and optional value tags and returns the byte length and work count
in the first two words. Byte output begins at word 3. Rust appends
the data book's own encoding and forwards its returned ticket map.

## Component contexts

Op 64 accepts an occurrence address and a declaration loan. The
first word is the number of component uses. It is followed by their
definition ids and then the definitions of the component slots.
The K reader uses cr_next from core-regions to skip position spans
and read identities. A use enters its context. A slot pops through
the nearest use of its own definition. Pass an offset in word 0.
The answer begins with the number of uses still active, followed
by their ids in outermost to innermost order starting at the offset.

## Failure reads

Op 65 folds an evaluation event into a failure observer. Supply
the target kind (1 head, 2 later page, 3 mutation), target index,
event code, read index and previous hit bit. K returns the updated
bit in word 0. Events 0 through 8 are the pinned ResourcePart
discriminants. Event 9 is a resource failure record. Events 10,
11 and 12 are the mutation pending bit, failed bit and failure
record. The observer retains a match across later reads. Rust
passes through the evaluator's values and traps.

Op 66 resolves a component prop in the active use chain. Word 0
holds a derive id. For each caller, from outermost to innermost,
lend four words giving the first prop, prop count, first argument
and argument count. K searches from inside out, skipping missing
arguments. Zero returns control to the enclosing scope. Otherwise
word 0 holds the use position plus one in the high half and the
argument id in the low half. Evaluate the argument in the prefix
before that use.

Op 67 enters a derive or component argument evaluation. Supply
depth, remaining steps and declaration presence. Replies 1, 2 and
3 mean call depth, malformed reference and iteration limit, in
that order of precedence. Otherwise the high half gives the nested
depth and the low half gives the remaining steps. Restore only
the depth on return. A derive charges its step before lowering.
A component argument charges its step on successful lowering.

Op 68 advances the visible-read cursor. The first six words are
the kind of row supplied, its id, the active caller count, remaining
binding count, parent plus one and arm plus one. Start with kind 0
and the node's binding range. For a binding (1), give its kind and
id, then the constants Prop and TestId in the last four words. For
an ancestor node (2) or a component use (4), lend its parent and
arm. For an arm (3), lend the region links and the component flag
in word 6. The answer gives the next kind and id, new caller count,
remaining bindings, links and an evaluate flag. Evaluate the current
row before following the next request. Kind 0 in the reply ends
the walk. A component selects an index into the enclosing use chain.

## Canvas and design traversal

To traverse without serializing, start with op 61 and use op 69
for each returned slot. Supply its generation and id packed in
word 0 and lend its children in document order. Word 0 indicates
another visit, word 1 holds the next slot and word 2 holds the
depth of the slot just visited. The current slot must match the
stack top. Empty and repeated roots are valid. Canvas evaluation
and design replacement consume the resulting order. Rust retains
the surface expressions, geometry and style patch publication.

## Action arguments

Trace op 70 calls the typed cp_session_param ABI after the id and
arity checks. Lend the parameter name, type id, type rows, field
pairs and counted UTF-8 field names. A type row contains the
evaluator tag, element id, first field, field count and list maximum.
A field pair gives its type and the byte offset of its name.

The value argument is a private mutable copy of Value::to_bytes().
K translates the four differing tags in place, then passes the
whole value and an explicit stack to core-eval's ce_check_value.
The stack needs three u32 words per open level. On CE_WORDS, retry
with a larger stack and a fresh copy. The final statuses are 0 for
success, 1 for a type error, 2 for a nonfinite number and 3 for a
string above the public limit. A leading @ selects capture semantics.
Only a typed value loan enters the production check. This entry does
not implement the plan file reader.

## Canvas selection

Op 71 receives the surface name followed by the drawer names and
their exclusive byte ends. The first seven words give the surface
name length, node type, surface presence, argument count, state
presence, evaluation reply and current argument index. Start with
reply and index zero. K skips an ineligible node with 0, requests
a literal with 1 or a stateful argument with 2, and publishes with
3. The next index is word 1. Reply 1 advances and reply 2 discards
the incomplete surface. Both take empty name and drawer loans.

Trace op 72 calls the bytecode group's cp_literal on an argument
body. Successful answers include the instruction count, tag and
payload. The adapter calls the same ABI for a stateless surface.
Stateful expression lowering and arbitrary evaluation still use Rust.

## Refreshes

Op 73 receives previous and proposed page bits and the first row
to inspect. The host lends its subscription list in book order.
Each row appends a source name and a core-data field table. The
offset word packs the end of the source name above the end of the
table. K uses cd_host_reads_window and returns the resume position
or zero, a count and that many matching positions. Unrelated changes
never replace the current page. Rust still owns the book, the
settlement turn and rollback of its page on refusal.

Op 74 receives a resource source followed by an optional list of
source names and their exclusive ends. Words 0 and 1 supply the
length of the source and whether data is linked. Word 0 returns
membership in the refresh set. An empty list selects all eligible
sources. The runner exclusion comes from plan_runner_owned_source.

## Settlement values

The adapter projects the schema at most once per turn. For number
lists it loans up to 256 raw words at a time to cp_session_number_page.
The three cursor words hold the count consumed, first refusal and
number of reply visits. K checks the declared length against the
whole list. An incompatible outer type refuses before the first
item. For other values, including a nonnumber found partway through
a list, the adapter supplies a fresh canonical loan. Trace op 75 enters the same
cp_session_candidate ABI directly. Use 1 for an authored write, 2
for a derive and 3 for a delivered value. A write distinguishes a
type mismatch, a nonfinite number and excessive text. A derive
distinguishes the first two. A reply collapses these to the door's
wrong-class verdict. A short stack returns CE_WORDS. The adapter
retries with a larger stack and a fresh copy of the value bytes.

On a delivered list the first stack word returns the number of row
checks, including a rejected item. A length refusal inspects no rows.
A valid list returns its length in constant time after the evaluator
has checked its contents. A failed list walks only as far as the
first refused child to recover the original diagnostic counter.

## Last write per slot

The adapter validates every submitted value in order, even a value
overwritten later in the batch. It then lends the slot ids to
cp_session_fold. K orders indices by slot id and submission position
with base_sort32, keeps the final position per slot and returns those
indices in ascending slot order. No value moves until this succeeds.
The router input is zero for absent or the slot id plus one. The
result's high word gives its one-based position among survivors or
zero for no router write. Its low word is the number of survivors.
The all-ones result indicates a short buffer or bad router input.

Replay op 76 uses a small message for inspection. The mounted ABI
takes two slices sized by the original batch. The adapter passes the
selected value directly to router admission and reset detection.
A redirect already supplies the single candidate router value.

## Ticket outcomes and guard staging

Op 77 calls cp_session_spend with answer failure, decoder landing
and core verdict. A successful turn spends the ticket as success
or reports the supplied message. A landed body counts as success
even when the decoder uses a failure placeholder for staging. A
refused turn spends the ticket and drops the answer's message.
Other core errors leave the ticket live. The data book still owns
the ticket and its cause.

Op 78 selects derives that can run before the route guard decision.
Each read index is compared with the router and hold slots. The
absent sentinel is 2^32. Op 79 consumes a refusal, hold, allow or
redirect from the guard provider and the result of router admission.
K chooses refusal or staged writes. Router replacement precedes
any write to the hold slot. A reset redirect also clears the
settled resources. The adapter passes the selected writes to
the candidate graph. Guard evaluation belongs to the data group.

## Action callbacks and mixed scalar stores

Op 80 checks the evaluator's store, send, command and demand calls.
The host supplies the state of the data link, book and owner scope,
plus the slots in the action's write range. A missing declaration
takes precedence over bad scope. Op 81 sorts the recorded demand
rows by resource and uses the evaluator's ce_merge to combine each
run. The Rust graph still expects a BTreeMap. It receives one row
per resource from K.

Op 82 executes actions against typed scalar loans. The byte tags
are 0 for number, 1 for Boolean and 2 for an unsupported value.
The root tags precede the parameter tags. An unused non-scalar
slot can remain in the snapshot. If execution reaches an unsupported
operation or runs out of space the host discards every provisional
write and evaluates the body in Rust. On success each triple contains
a slot id with the tag in the high word, a value and a write position.
The mounted adapter has room for 256 roots, 512 parameters and
declarations combined, and 256 stores. The graph settles the batch.

## Evaluator read sources

Op 83 checks where an evaluator slot read should land. A component
slot needs its owning context. Other slots must be readable from the
graph even if there is a direct write. A pending direct value takes
precedence only in the absence of a staged change. The three success
values refer to the owner, graph and pending loan respectively.
The host supplies the borrowed values and records the graph read.

Op 84 returns a two-bit request for an existing derive. Bit 0 waits
on the reserved forward source for an alias to a later derive. Bit 1
requests a projection from linked data. If the projection is missing,
the callback reads the original slot. An absent derive returns 8.

## Time context

Op 85 stages a presentation turn for a live time when the context
changes or a tick is due. It compares the epoch and offset as f64 and
the locale and zone as separate UTF-8 loans. The adapter supplies the
clocks group's K formatter and live-time logic through the same ABI.
The host still commits the core turn and publishes the name table.

## Persistent settings

Op 86 compacts a mutable slice of slot declarations in place. The
low word holds the slot index, bit 32 marks a persistent slot and
bit 33 marks component ownership. With a store attached, K selects
persistent roots in declaration order for boot and in commit order
for saves. The host calls RootSettings. The candidate checker applies
the declared type before the next initializer can see the value.

Ops 123 through 125 use the shared settings cursor. Bind the store
with op 123 (zero detaches). Op 124 takes the phase and commit bit.
Op 125 takes the store, slot and reply status (0 absent, 1 invalid,
2 checked). Each step borrows the original ordered rows and returns
the next operation, slot and previous decision. A malformed message
or mismatched reply returns 8 and leaves the cursor intact. See
`../EXPORTS.md` for the shared layout and result codes.

## Viewport projection and resize

Op 87 projects six signed layout units, an optional point pair and
an optional layout environment. The first 34 result words use
core-data's viewport layout. The last two preserve the separate
viewport used for font calculations. A full environment supplies
the data sample even when the host supplies explicit dimensions.
The router receives the nonnegative whole-pixel width.

Op 88 takes either two point words or a complete sample. On change
it returns 1, fills the rollback loan and replaces the current sample.
A return of zero preserves both loans. Status 8 rejects an incorrect
length. Rust applies the sample to layout and restores the old value
when the surrounding settlement fails.

## Source graph and initialization

Op 89 takes the slot, derive, resource, page, failure reader,
mutation and each counts, followed by the data switch, executable
selection and member/schedule link bits. It returns the page count,
first mutation cell, total graph size and the join and schedule
decisions. Use u64 for the combined sizes. The mounted adapter
allocates Rust Bindings for that exact count.

Op 90 selects an initializer. The first pass yields an owned
placeholder, a late source, the router or the regular setting and
evaluator path. The second pass visits late rows after guard
enforcement. The mounted checker rejects invalid types and nonfinite
values before installing initializers, carries or computed derives.

Op 91 partitions the topological order at boot. Supply the code pool,
derive spans, sorted guard resource ids, optional router and hold ids
and the ordered vertices. Scratch needs one word per derive and one
per vertex. K returns the number of vertices to evaluate before guard
enforcement. The returned order preserves both subsequences. An
invalid span, resource namespace or scratch size returns u64::MAX
without changing the order.


Op 93 probes a windowed parent. First pass the selection and
u32::MAX in place of a node type. Only status 2 permits reading the
node. An unselected window returns 0 even for a missing parent.
On the second call pass the node type, pool and pairs of binding
keys and code spans. A span packs the offset above the length.
K uses the bytecode group's literal decoder and the lists group's
local binding predicate. It returns 1 for a virtualized list.

Op 94 enumerates snapshot overrides. Start at cursor zero and pass
the number of graph slots and a strict flag. The result holds the
next cursor or u64::MAX, the number of records and up to eight
pairs of slot id and loan position packed high and low. Pending
values live in the host until settlement. The marked hook skips
out-of-range slots. The scalar projection refuses the same input.

Op 95 calls cp_session_forward with the plan's def frames, use
frames and action bindings in consecutive wire spans. The first
two words bound the spans. The remaining words carry the action,
depth, one-based use and definition. Zero requests a context and
u64::MAX denotes an absent context. K returns 0 for a concrete
action, 1 for a caller request, 2 to walk out another level and
3 for a binding with a target and range of curried arguments.
An error status of 3 denotes the depth limit and 9 an unknown
action. The caller evaluates the range in the enclosing scope.

Op 96 replays journal selection. cp_session_authored stops the
ordered walk at the first private graph cell. cp_session_written
takes two list lengths or u64::MAX for non-lists. Unequal lengths
or shapes count as changed. A request for cell comparison uses
cp_session_delta for one to 256 number pairs and cp_session_other
for each remaining pair. Zero signs compare equal in this view.

Op 97 selects routed openWindow commands before settlement and
filters commands on guarded resets after the guard verdict. Zero
keeps the command, one requests canonicalization, two refuses the
argument and three drops the command. Op 98 takes the core-route
table image and a UTF-8 argument. K returns the canonical string
handle, zero on refusal or u32::MAX to retry with more space.

Op 99 calls cp_session_answers with pending targets followed by
an optional live target. The high word identifies mutation (0),
resource (1) or member (2). The low word holds the resource or
family id. Pass the page table and a request buffer at least as
long as the target array. K schedules all resource callbacks before
member callbacks. The high word selects ordinary failure (1),
live delivery (2), page (3) or member (4). The low word gives the
position of the loan. The return value is the number of requests
or u32::MAX on a malformed loan or insufficient space.

Ops 100 to 102 select the tasks for a pending settlement. Before
the callback, cp_session_prepare returns bit zero for timers and
bit one for the data book. After dialog validation, cp_session_styles
returns 2 when the caller must inspect the turn for an overwritten
pane. Repeat the query with 1 for an unchanged pane or 2 for an
overwrite. Result 1 requests column styles, subject to geometry.
Result 0 skips the update. cp_session_effects selects whether to
save the commands, timer updates and live clock in Prepared.

Ops 103 to 108 operate on a single settlement's pending bindings.
Open with op 103 and the binding count in word zero. Offer a batch
of indices through the argument slice on op 104. Op 105 returns
the lowest active index in word zero, or u64::MAX when empty. The
same index can be offered again after removal. Op 106 offers indices
for the second pass only. Op 107 switches passes after the first
drains. Unguarded plans run a single pass. Closing with op 108
discards pending entries even on refusal. While the set is live the
caller cannot mutate attachments or advance a document traversal.

The adapter drains each graph callback's Rust set into loans of
up to 64 ids. The graph supplies reader subscriptions. K owns the
heap, membership flags, deferrals and choice of next binding.

Op 109 merges the clock source into the sorted candidate keys
through cp_session_changes. Provide a spare word after the keys.
The returned count excludes any spare. u32::MAX reports an invalid
loan. cp_session_probe takes this prefix, a cursor and an ascending
page of reader ids starting at or above the current key. A match
returns u32::MAX. Otherwise continue at the returned cursor until
it reaches the end. An empty page ends the search.

Op 110 chooses whether to prepare region work. Zero skips the
region. An active request sets bit zero and may set bits one and two
for page append and member questions. Op 111 runs after the window
hook. Zero skips the outer region, one tries retained rows, and two
requests a whole render. Row-specific tests and rendering use the
original callbacks.

Op 112 calls cp_session_values for actions whose executed path
needs more than numbers and Booleans. Supply the selected id,
number of actions, arity, argument count, slot count and declared
write count in six words. Begin the rows with the declared slots.
On status 15, word zero names the next read. Its high word gives
the opcode for string literal (2), root slot (6), argument (9)
record constructor (13) or command (35). Its low word gives the index. Word one
gives the instruction PC. For a constructor, append the key and
the named type's field count to the rows. A command requests the
string table length to check its name index. Neither request uses
any payload bytes. For other reads append
the canonical Value to the loan and the key and cumulative byte
offset to the rows. Restore the header and retry on the same
snapshot.

Call instructions use the core-eval roster and the current value
stack. K handles length and isEmpty for strings and lists, includes,
startsWith, endsWith and indexOf for strings and floor, ceil and
round for finite numbers. String positions count UTF-16 code units.
The result is a computed value with no borrowed input identity.
A wrong tag, a missing operand or an unsupported call returns 12.

Only publish on status 0. Read the effect count and byte count from
the first two words. Each effect has a destination, cumulative
canonical end and packed action/PC. A store targets a slot. A command
sets bit 63 and carries its name index above the low 16 bits of
arity. The payload is a canonical list of its arguments in order. The adapter limits retries to 32 reads
and input bytes to 2,304 before returning to the generic evaluator.
It decodes all effects before exposing the first one. A scratch
capacity refusal or unsupported instruction leaves earlier output
provisional. The full graph still validates and settles the batch.

Ops 113 to 115 track action execution. Op 113 takes the action id
in word zero. It drops prior write positions and preserves pending
values. Op 114 takes a slot and a PC. It returns zero outside an
action or one and the packed site inside an action. Op 115 ends
attribution while keeping the observed sites. A rejected preflight
never begins an action. A trap after evaluation started still ends
attribution. Generic, scalar and value evaluators use the same
two-word store call.

Ops 116 and 117 store and read the ordered prefix for settlement.
Op 116 takes slot, raw bits and kind. It returns the stable view
index. Kinds zero through four are an arbitrary value loan, number,
Boolean, unit and empty option. Only numbers and booleans accept
nonzero bits. Op 117 writes the count and two words per slot,
first the kind above the slot id and then the raw value. A short
destination fails with status 8 before any word is written.
Op 32 clears the prefix on publication. Op 41 clears sites only.

Ops 118 and 119 retain variable-width direct values. Op 118
takes the slot in word zero and the canonical plan bytes in key.
The result is the stable view index. A decoder refusal returns
12 and leaves the previous value live. Op 117 reports kind five
and zero instead of a private pool handle. Op 119 takes the slot
and returns byte length followed by little-endian words. A short
loan returns just the length. Replacing a pending slot and clearing
the prefix release the corresponding references.

Op 118 applies the persistence rules. For a live direct slot use
op 228 below. The host still needs a borrowed public view for slot().

Callers of cp_session_values can extend the six-word header by one
word per effect. On success each extra word gives zero for a
computed result or the one-based request position of a stored
input. Positions include record and command requests. The adapter can
reuse the original root or parameter, preserving shared rows.

## Typed command arguments

Op 120 takes a batch of name and argument list pairs. Put the UTF-8
name length above the arity, then the list byte length in the next
word. The byte stream interleaves each name with its plan list bytes.
Start word zero at zero for prepend or one for append. Supply one
more word per row for the result. K returns the last issued loan
number and one id per command. Zero means K owns the entire list.
Otherwise retain that argument vector under its loan number. Op 120
accepts loans for over-budget values and nonfinite children.
When omitting the list for an exceptional loan, pass zero as its
byte length. If the first argument is text, put its byte length
plus one in the high 32 bits and include the UTF-8 bytes after the
name. That also distinguishes an empty string from no text.

Appending a committed batch applies showModal and close in order.
Only a first string argument can change modal membership. A new
show moves an existing id to the top. A restored batch never replays
these changes. The owner constructs the next modal order privately
and reserves all space before changing either visible partition.

Op 121 reads either the pending queue (zero), the drain result (one)
or just the pending names and arities for a predicate (two).
Supply at least two words. Read required word count and command count
first. Retry with enough room before reading any command. Each row
holds the name length above the argument count, followed by packed
little-endian UTF-8 words. Full reads add a loan id, byte count and
the canonical argument list in packed words.

Op 48 selects the delivered frames. Op 122 acknowledges delivery
and releases their pooled references. No further drain can overwrite
an outstanding delivery. Token-only operations 11–14, 29 and 47
cannot access the pooled queue.

## Admission and launch

The boot adapter stores five opaque u32 words beside the provider
loans. `cp_session_boot_enter` checks the optional linked launch
before conversion. `cp_session_admit` drives the three requests in
`../shared/admission.lsrk`. An error clears the pairing. The Rust
shim returns the provider's original error or copies K's launch
diagnostic. It resolves only the handle that `cp_session_admitted`
selects. `cp_session_boot` packs the option mask in the low word
and the default width in the high word. A supplied split remains a
whole loan, including its hinge. The immutable admission supports
repeated launch without another conversion or inspection.

Replay op 126 keeps one admission for all the repeated launches.
The reference compiles the pinned boot module unchanged, observes
IntoPlan transfers and captures the arguments passed to mount. The
live probe runs all four methods and the three linked entry points
against the package. The check compares both selected option bits
and the effective split width. Tests also seed faults at the
admission, launch and root settings boundaries.

## Image subscriptions

The candidate loan has parallel ordered keys and borrowed values.
`cp_session_image_candidate` returns the position of an exact match
or the length on a miss. `cp_session_image` accepts a u64 key, source
flags, prefix size and a writable u64 key slice. The low five flag
bits in order indicate local, owned, readable, staged and pending.
The result holds the new size above the source selector described in
`../EXPORTS.md`. Flag 32 alone subscribes directly and returns 5.
An invalid size or flag returns 0xffffffff without editing the loan.

Replay op 127 compares the source, count and every ordered key with
the original Image::slot and Bindings::read over scalar identities.
The earlier op 83 still combines staged and committed values under
the original graph tag. K handles insertion, uniqueness and lookup.
Rust provides capacity and materializes an ordered set for the public
Scope::reads loan and at graph handoff. The external evaluator may
replace the loan, so the next K edit imports the current keys.

## Evaluator requests

`cp_session_run` accepts a provider handle and mode. Modes 0 through
4 resolve an evaluator loan for the site defined in EXPORTS.md.
Modes 5 through 7 start an expression, an unmarked action and a
marked action respectively. The high word identifies the loan. Feed
the full result to `cp_session_run_reply` with the request in its low
word and the reply. A rejected reply returns zero. Keep the original
token for retry. A trap terminates evaluation without publishing any
extra writes from a hook.

Replay op 128 compares selected handles, invocation counts and
outcomes. The reference compiles the original eval function with
a callback that reads a scope and can trap at pc 41. Missing links
trap at pc 0 without calling it. Three further calls use the live
marked-action fixture. The mounted check validates every initial
target and fallback against the nested reply order.

## Timer table

Ops 129 through 136 use the timer store. CpSession checks the
mounted state and returns request 137 to the adapter. This is a
dispatch response and cannot appear as a timer status. The adapter
passes the same borrowed slices to the timer owner and returns its
status. Both owners are dropped with the final session loan. A plan
without timers never allocates the store. On wasm32 the same two
entry points borrow local state for the lifetime of a replay.
 Word 0 gives the
count for reset (129), slot for in-place adjustment (130), committed
read (131) or staging (133), and edit count for publish (135).
Adjustment and staging borrow seven clock words in args. Staging
takes the UTF-8 key in key. Read returns those seven words, a byte
count and the packed key. Supply at least eight words. Retry status
6 with enough room for the key. Op 132 begins a batch, 134 seals it
and returns its count, and 136 discards it. See ../EXPORTS.md for
the owner contract.

The differential harness compiles the original timer keys, slots,
updates and apply body. It visits all 32 subsets of five timers.
It checks each committed row before and after each publication or
discard. In the live adapter the clock provider still validates
keys and computes each edit. Rust lends lowered code and projects
armed and next_ms for existing readers. The K table owns all
committed and staged words and key bytes.

## Computed style callbacks

The style session entry points take the original binding id, link
mask, provider availability, field kind and code. K calls the
bytecode group's literal scan through a named function, chooses
the binder and accepts one result. Preserve the resulting 64-bit
token with the prepared declaration. Its high word identifies
the binding. The low bytes retain the provider and request.
K validates the token at mount and on each subsequent application.
The design-edit path uses cp_style_replay. The host supplies the
typed style and paint providers, parse function and turn.

Trace opcode 137 exercises all 64 selection and provider combinations
on literal and computed expressions, with missing and refusing
callbacks. This trace number is independent of the internal timer
reply 137, which is a return status from a different operation.

## Mounted region handles

Opcode 138 registers the per-session links, live instances, position,
reader set, renderer and optional row provider after placement. For
139 pass a member and selection. The result uses the member order in
EXPORTS.md. For 140 pass the kind of outer change and the presence
of the candidate row provider. The session accepts a patch only
while rows are present. For 141 offer a nested instance set. The
session returns the selected live or nested handle. Registration
and selection require a mounted session.

Op 138 also stores the packed parent id in word three, with the
generation in the high half, and the full insertion cut in word four.
A three-word registration defaults both to zero. A four-word one is
incomplete and returns 8. Op 217 phase zero reads presence, parent
and cut. Phase one requests the fixed identifiers, phase two requests
keyed identifiers if mounted, and phase three finishes. Region
replacement and row patches leave parent and cut intact.

The adapter holds erased renderer and row loans from the provider.
The callback table for kept rows comes from the region links.
The unmodified row tests also remove a loan to simulate a missing
provider. A missing loan cannot be dereferenced even with a valid
handle. Only a whole change replaces a row loan.

## Committed live-time images

The adapter loads an optional CpLiveStore for each LiveTimes
version. Op 0 seals the compact provider output. Op 1 returns the
three lengths. Op 2 lends the prior rows, text, key and context
for one stage. Op 3 reads the earliest due time and op 4 looks up
the text flag for a slot and generation. Status 3 on these reads
means absent. Op 0 can succeed only once. The adapter retains the
original public TimeContext to support host updates and rollback.

Session replay operation 142 drives the same owner logic in a
local loan. Its reference runs the original due and has_text
methods. A separate public countdown goes through set_time_context
and due. The fault probes skip a deadline query and replace its
result. They run in the session harness, separate from the
unmodified package tests.

## Local settlement writers

Operation 143 replays the producer tag and line count with a slice
of keys. Tag 0 is empty, 1 supplies one queue index, 2 takes resource
indices and 3 takes slot ids. The first output word is a pair count.
For refreshes the pairs are unique full-width resources in ascending
order and their demand tags. For slots they are the submitted slots
and one-based value loans, followed by one pair per journal loan.
The caller validates every submitted value before the last-write
fold. The writer handles repeated keys and preserves journal order.

The original constructors come from state.rs, state/hooks.rs,
state/scheduled.rs and state/turns.rs in the pinned workspace.
The disposable adapter uses the K producers for explicit writes,
router replacement and host refreshes. Rust still retains the
typed values and performs the outer turn callback. The evaluator
request and response are tested separately in shared/writes_tests.

## Action hooks

`cp_session_hook_mode` selects plain or marked dispatch from the
provider loan and marker presence. Start with answer 0. Request 1
borrows markers and needs answer 1 for None or 2 for Some. Request
6 selects plain execution. Request 7 carries the public slot count
in the high word. A provider with an empty marker
list still selects marked dispatch. `cp_session_hook_commit` consumes
one settlement outcome. Its high word identifies the provider. The
low word is 1 on acceptance and 2 on refusal. Zero skips the call.
Operation 145 replays that pair from the pinned provider's notifications
after a failed marked evaluation and two successful turns. The native
bridge invokes the borrowed provider and keeps its typed values alive.

## Demand publication

Operation 146 tests the full-width demand interface with resource and
tag pairs. The first result word counts the sorted output pairs.
The native action path calls `cp_demand_map` with the original
resource ids. The host converts its output back to the data provider's
map. The compact op 81 remains available for u32 inputs.

The op 50 and 121 read loans use the queue cursor in
[EXPORTS.md](../EXPORTS.md). K decodes row boundaries and extracts
the bytes. The Rust adapter retains a typed projection while a
caller can still borrow a slice. A successful edit invalidates the
projection. The compatibility op 120 preserves any exceptional loan
id through delivery.

## Before settlement

Operation 147 replays the pinned pre-settlement call and validation
loop. The fixture varies the number of dialog commands, the first
missing target and the callback result. It checks callback and target
lookup counts as well as which refusal reaches the caller. In the
overlay the cursor lives only for that core turn. A failed callback
returns the original CoreFault and skips every command.

## Installing a prepared turn

The native bridge lends accepted typed products to K. It supplies
nine stack slots to `cp_session_install_order` and applies only the
returned prefix. The K cursor selects each request once. In
particular, timers depend on selection, resource work depends on
DATA and the provider sees settled failures even without new work.
Deferred effects remain behind a single optional pointer in Rust.
The shared K preparation path keeps an empty effects arena for a
turn without commands, timers or live values.

## Marked action results

Operation 152 compares the number of marker calls, dispatch and
snapshot width with stock Rust. Operation 151 accepts separate
scope and hook loans. Its first five input words count ordinary
writes, journal entries, demand words and commands and carry the
reset flag. Words 5 and 6 count extra writes and lines. The payload
holds ordinary slot ids, extra slot ids, demand pairs and send ids.

K appends hook loans to the same arena before sealing the batch.
Returned tags 6 and 7 index the hook's values and strings. They
follow all ordinary writes and ordinary journal entries respectively.
A failed callback publishes neither list.

## Completion preflight

Call `cp_session_door` with the selection, DATA flag, offer tag
and a private four-word cursor. Keep the typed answer until the
destination or error arrives. Reply with `cp_session_door_reply`
only for the current request. Operation 153 replays destinations,
account notification and the provider call sequence from the pin.

| Request | Provider answer |
|---|---|
| 1 | Mounted state absent or present |
| 2 | No data book, unknown identity, mutation, resource or member (0 through 4) |
| 3 | Resolve the target's type, reply 0 |
| 4 | Type check status 0 or 4 |
| 5 | Reserve failure storage, 0 on success |
| 6 | Resource source bytes |

Statuses 10 through 13 report missing router, invalid identity,
wrong class and exhausted capacity. Status 14 drops the offer.
Statuses 15 through 17 route the accepted answer to mutations,
resources or members. Word 3 enables account publication after a
successful turn. A failed answer obtains its type and skips value
checking. It still needs a reservation.

## Concluding the turn

Pass the core verdict and the presence of the typed products to
`cp_session_conclude` with nine words of stack storage. The reply
is a sequence with exactly one terminal instruction. Operation 154
replays every combination of the eleven flags with the root font
selection on and off.

| Request | Action |
|---|---|
| 1 | Restore prior pane styles |
| 2, 3 | Notify the action hook of success or refusal |
| 4, 5 | Return the specific refusal or the core verdict |
| 6 | Install the staged root font size |
| 7, 8 | Clear pending writes and publish the account answer |
| 9, 10 | Clear or set the last reset bit |
| 11, 12 | Publish guard resources and install the prepared turn |
| 13 | Save changed persistent roots |
| 14 | Rest and return the changed slots |

## Scope loans

Operation 155 reads back the packed last-write site after a hook
returns. Its pc is a full target-sized integer. On a 64-bit target
a provider can pass high bits that overlap the action id. K uses
the bitwise union from Image.store. The explicit two-part input
for operation 39 still accepts only two u32 words.

Operation 156 compares a router refusal line byte for byte, including
NULs, line breaks and Unicode. The first call supplies one byte too
little and leaves the buffer intact. Operation 157 returns the
one-based argument loan, or zero to return BadParam with the
original index and pc.

## Data access from Image

Image supplies callbacks for mutation, mutation_failure,
resource_failure and resource through the K cursor in image.lsrk.
See EXPORTS.md in the crate root for request and result tags.
The mutation flag is true only for a present Option payload.
Ordinary graph reads use full-width cell ids. Resource parts go
through a u32 SlotsId, with the original pc carried into a refusal.
The aggregate loan follows the slot read so a projected value keeps
its subscription. The adapter lends typed values and question maps.
Oracle op 158 checks both the answer and ordered provider calls.

## Long live keys

For a compact key the owner sends and lends one complete buffer.
For a key larger than 65,536 bytes the session requests a bank of
CpLiveStore owners. K checks the separator on the containing page
and validates the total, index and width of later loans. Only the
head holds the compact presentation table. A clone shares the
sealed bank. Speculative failure drops the whole candidate. See
EXPORTS.md for ops 5 through 7.

## Curried component arguments

After cp_session_forward supplies a target and range, lend a
zeroed 21-word buffer to cp_session_curry. Keep the buffer for
the entire invocation. Start each range with request zero, the
first argument id and the width. Status 1 requests lowering.
Status 2 requests evaluation in the caller's context. Respond
with that status, the id in word 1 and one on success or zero
on failure. Status 3 reports malformed lowering, 4 propagates
the evaluator trap and 8 rejects an invalid transition. Status
zero finishes a range. Append successful loans in evaluation
order, then append the initial event payload. For each output
position use cp_session_curry_loan with the original payload
size. Results are one-based. Zero refuses an invalid selection.
Oracle op 159 checks the failure, output order and provider calls.

## Guard bank lifetime

The sorted settled-resource set belongs to CpSession. Boot uses
op 160. Immediately before staging the mutations, begin a turn
with op 161. Add both owed and delivered resource ids through
op 162. GuardView resolves live or candidate membership using
op 163. A redirect reset clears the candidate through op 165.
Conclusion request 11 publishes via op 164. The Rust turn loan
also sends op 164 on abandonment, including failures between
the last guard evaluation and installation. See EXPORTS.md.

## Derive table

Ops 166 through 169 initialize, install, read and visit aliases
as described in EXPORTS.md. K selects the alias class once the
graph has returned a cell. It retains a separate row for every
plan derive. Root declarations can install in dependency order.
The alias traversal still follows declaration order. The unit
test adapter projects successful rows for state_work_tests.rs
and state/data_work_tests.rs, which inspect the private field.

## Binding results

Use cp_session_binding_scope before lending the body. The resource
request is 2^32. Otherwise the result is the deriving id, with
u32::MAX for absent. Give cp_session_binding the target, field
tag, string property, outer trap number and theme presence.
The evaluator supplies a value or a trap. K selects the property,
unset, theme, style, derive or error operation. The adapter exposes
the journal and reads on acceptance and supplies the typed payload
to the requested provider. On publication error, pass the Links
property mask during boot or the product mask during settlement to
cp_session_property_error. True propagates the error.

## Mounted action declarations

Ops 173 through 176 hold the write ranges in one arena per session.
A load names both counts and accepts consecutive pages of the two
plan tables. An action can share a range with another action. Its
scope keeps an action id instead of a copy of the slot ids. K checks
the whole image before exposing a page or authorizing a store,
send, command or demand. The scalar and value interpreters read
their declaration prefixes from that same image. The provider
retains the plan, typed parameters and general evaluator callbacks.

## Combined tables and evaluator calls

The session packs the two guard sets, derive rows and write
declarations into the arena that also stores delivered commands,
attachments, document walks and the settlement agenda. K reserves
space before transferring a page or inserting a key. On release
it moves the suffix in place. The active agenda offset accounts
for each change. The length of each table belongs to CpSessionMeta.
The guard evaluator can still inspect live membership while a
candidate is open. An accepted candidate replaces the live range
in place and an abandoned candidate releases only its own words.

The bounded action evaluator uses the core-eval text and list
helpers for fresh results. These include trimming, case mapping,
escaping, encoding, slicing, replacement, splitting, decimal input,
list membership and index, numeric sums and joins. The host can
still receive unsupported operations, exhausted scratch space
and calls that must preserve shared child identities. The call
generator checks values, failure, program counters and store
counts with seed 0xda7a55c01507.

## Mounted bodies

Operations 177 through 180 store two immutable tables in the
traversal arena. Kind zero holds unsettled derives in increasing
id order. Kind one holds every action in plan order. Complete
the first table before starting the second. The first message
word is always the kind. Supply ten message words.

* Op 177 takes a row count in word one and reserves the directory.
* Op 178 takes the id and instruction count in words one and two.
  It reserves room for the entire body before installing the row.
* Op 179 takes the next instruction offset within this table in
  word one. Args carry consecutive pc and operand pairs. An empty
  body needs no page. The last received pair seals a complete table.
* Op 180 takes the id and instruction offset within that body.
  A zero first result means absent. Otherwise subtract one for
  the instruction count. Word one gives the first callback ordinal
  in this page, followed by up to four full pc and operand pairs.

Unfinished rows and partial tables are unreadable. The mount
passes each linked lowerer result once and retains a flat list of
typed function pointers. The evaluator borrows a reconstruction
of the selected action. The scope returns its own reference-counted
projection of an unsettled body so a nested call can outlive
another lookup. Dropping the owner releases the tables.

## Custom evaluator dispatch

`cp_session_action_mode` consumes the decision from the marker
lookup. Mode 7 stays marked. With no markers, bit zero reports
a custom lowerer and bit one a custom evaluator. Either bit
requests mode 5, which lends the installed body to the evaluator.
With neither bit set, mode 6 can try the bounded interpreters.
The adapter identifies the two standard function addresses.
Trace 181 covers all four products with a real scalar action.

## Resize transactions

A geometry uses the high bit for presence, bits 32 and 33 for
dual-screen and hinge presence and the low word for width. The
next word packs hinge x below hinge width. Pass old and offered
pairs to `cp_session_resize_geometry`. A full sample takes the
offered geometry unchanged. A point update revalidates the old
hinge against the new width with the route provider. The caller
saves the old pair only for a staged replacement.

`cp_session_resize_edit` requests each provider call by position.
Stop at the first refusal. The direct path of `cp_session_resize_path`
can require saved pane styles. The sampled path uses the settlement
writer and its style transaction. After the call, bits 4, 8 and
16 request restoring the geometry, saved styles and old viewport
respectively. The turn, style application and root font providers
still carry their original typed values.

## Host data changes

`cp_session_host_change` sequences the data book and live clock.
Kind zero is a terminal surface, one a complete host facts image,
two a window page, three a list of source names and four a read
of the current facts. Keep the data, book and live flags stable.
Enter with request zero and a false reply. The result names the
next request.

* 1 and 2 exchange a surface or facts image. Reply true for a
  previous image. Request 3 exchanges a page, including an
  absent previous value. Request 4 exchanges the clock context.
  Acknowledge both exchanges. Request 5 returns the result of a
  presentation-only clock update directly.
* 6 and 7 select window and source rows. Reply true for nonempty
  selections. Requests 8 through 10 settle the surface rows, host
  fact rows or selected rows respectively. Reply with acceptance.
* 11 through 14 restore the surface, facts, page or clock. Return
  true after each restoration. Requests 15 and 16 finish unchanged
  and changed. Request 17 propagates the saved settlement error.
  Request 18 lends the current host image. Zero rejects the request.

Trace 183 uses the five original methods and providers that can
refuse settlement. The public probes also call the real data book.

## Modal bounds

Op 184 tests the saved modal map across a style turn. The style
provider lends ascending group IDs and packed positive point units
with room for one more pair. K checks the loan, compares the rounded
pair and stages an insertion, replacement or removal using the shared
pane table. Absent routers, group zero, invalid dimensions, no mounted
state and unchanged pairs preserve their original precedence.
The provider applies the trial image and may also discard stale groups
or change saved styles. K consumes the acknowledgment once and directs
restoration of the complete style snapshot on failure. The persistent
map and the style callbacks still belong to the styles provider.

## Live-time publication

Op 185 compares both clock entry points in turns.rs. K skips missing
or unchanged live contexts, selects the caller or current context
and supplies the exact clock bits for the presentation turn.
The core stages a private Names copy and the clock provider produces
its replacement snapshot. K consumes the reply even on refusal.
Success publishes both images even when the provider changed no text.
A tick always returns the empty slot list. A caller changing the
context sees the provider's text change flag. The adapter retains
typed references to Names, TimeContext and the core turn.

## Router admission at settlement

Op 186 exercises the decision between folding writes and staging
the root font. K validates only a proposed router value. An absent
link or route table refuses a proposal. Given an admitted value,
K requests the old and new decodes only for an action reporting
a reset. A missing decode keeps the admission and suppresses the
reset. Request 4 uses the mounted owner's visit check, op 44,
across every retained tab. Guard redirects reuse the admission
check with reset detection off. The link callback, router values
and decode results are still typed loans.

## Focused turn checks

Run `./check.sh turns` from this directory. The command writes
`turns-evidence.json` with the compiler and Exact3 pins, the hashes
of the joined implementation and committed vector file, native and
wasm32 controls and one native run per selected mutation. It extracts
each independent entry point with its dependencies and the same binary
traces, decoder and comparison used in the full replay. The full
`./check.sh replay` also harvests Rust inputs and tests owner state.
The default command continues to test every seed in the full join.

## Mutation effects before the write fold

Op 187 compares the prefix from the book request through type
checking. K requests effects only with DATA and a mounted book.
It appends the optional value after ordinary writes, then assigns
Refresh to every supplied resource. The shared demand merge uses
full-width resource IDs and collapses duplicates before handing
the map back. A type fault retains the exact position and cause.
Only the successful terminal state permits the subsequent fold.
The book still owns the prepared mutations. The bridge lends the
typed values and projects the merged demands back to Rust.

## Deterministic action math

The value evaluator routes min, max, sin, cos and range to the
vendored core-eval ce_math. Its angle reduction and sine and cosine
kernels come from base snapshot 007. The range path charges the
evaluator and returns a fresh list. If the result cannot fit in
the bounded heap, the typed evaluator handles the original action.
Invalid counts leave no staged store. Op 112 includes public stored
bytes as well as loan order and write sites. The independent
generator compares the lowered evaluator with the native K ABI
on signed zero, finite random bits and arguments near quadrants.

## Action formatting

Op 112 now compares number and Boolean toString, toFixed and
formatDecimal. K uses the core-eval digit validator and decimal
writer. Integer minor units permit 0 through 20 places and fixed
numbers permit 0 through 100. Invalid precision requests preserve
the typed evaluator's trap path. A string conversion of existing
text keeps the input's identity. The private test checks the
source reference, length and embedded NUL.

## Borrowed plan value inputs

cp_session_pack_value encodes one borrowed node. Start with a
zeroed 35-word cursor and keep its destination across calls.
The first three words hold the byte count, depth and next child
index. Each of the next 31 holds a count and cursor for one
parent. Return 1 requests its next child. Return 0 completes
exactly one tree. Return 6 with a nonzero last word gives the
minimum capacity for retrying this node. With a zero last word
the walk cannot proceed at this depth. Return 8 rejects malformed
input. A rejected or unfinished tree cannot be published.

The tags are 0 number bits, 1 Boolean, 2 UTF-8 bytes, 3 unit,
4 absent, 5 present, 6 list and 7 record. Pass byte length for
text, child count for lists and records, and zero for tags 3–5.
The caller lends child references and preserves the original
source of each top-level loan. The K evaluator tracks up to 256
requests, including widths and names. The command queue can
borrow a slice as a list without allocating a temporary Value.
The bounded action evaluator uses a separate workspace.
The live command queue uses op 230 for all argument lists.

## Host revision loans

The nine HostPublication words use the upstream engine/core
scene layout. cp_session_take_request returns 1 for a numbered
revision and lends the recovery marker and epoch to freeze_reader.
Use cp_session_taken with its result. On refusal the previous
flight, recovery, dirty and route flags all survive.

cp_session_settle_receipt returns 0 for an already acknowledged
nonzero revision, 34 for a stale base, 1 for an acknowledgement
and 2 for a whole republication. Only the latter two issue a
reader operation. Pass the original revision, request, provider
status and recovery epoch to cp_session_receipt_reply. A failed
operation keeps the previous flight. The separate core ABI in
oracle/host_provider.py compiles these same functions with the
upstream owner for the disposable Exact3 overlay. It keeps the
provider's accessor methods and the Rust core's reader loans.

## Candidate writes

cp_session_clock_changed selects clock readers by numeric time.
After the fold, start with three zero words. cp_session_stage_request
takes an id and the slot owner's presence. Its result chooses
Candidate::stage (1) or Context::stage (2). The provider lends
one value. cp_session_stage_reply advances the accepted count
only on success. A refusal seals the cursor at the first failed
write and returns 3. Repeated ids, out-of-order writes, a mismatched
reply or another call after refusal return 8.

## Precommit command order

Start cp_session_precommit with a zeroed three-word cursor and
failed set to false. Return 1 requests root font staging. Supply
the remaining command count, which can shrink, on its reply.
Return 2 validates the URL on the command at cursor word one.
Return 3 completes, 4 propagates a font fault and 5 reports router
refusal. The routing pass observes the command list after font
edits. The later guard verdict can still drop an accepted window.

## Route guard reads

cp_session_guard_view uses two cursor words. Pass 2^32 for
an absent router or hold index. Request 1 reads the candidate
slot and 2 reads the committed slot named by word one. Supply
reply 1 for a miss, 2 for a present value other than true or 3
for Boolean true. Keep the requested router loan until the
guard provider returns. Result 3 skips guard evaluation, 4
evaluates without a previous hold and 5 evaluates with a hold.

## Design replacement

cp_session_design_site accepts three one-based node ids. A repeated
occurrence wins over a fixed node, then a declaration. Only a
declaration discards the synthetic list viewport. Bit 33 asks the
host to keep the occurrence context. Zero means no site and all
bits set reports an invalid id.

cp_session_design_table selects the table visible during a turn.
Next values 0, 1 and 2 mean keep, remove and replace. A removal
still uses the old table while staging. cp_session_design_step
requests one style operand (1), one dynamic field (2), completion
(3) or refusal (4). After the core verdict cp_session_design_publish
returns a bit mask for the plan (1), table (2) and theme (4).
Zero leaves every handle in place.

## Terminal reload at mount

cp_session_carry_slot takes two zeroed cursor words for the pending
request and the previous slot index. Hold both plans, the initializer
and any reload seed across the exchange. Request 1 checks eligibility
with the data group's cp_session_data_snapshot. Return the Boolean
in reply. Request 2 records an absent initializer and finishes.
Request 3 records the initializer and obtains the new slot name.
For request 4 lend the old name at the cursor index. The first
matching name ends the search. Requests 5 and 6 take the structural
compatibility and conformance replies, in order. Result 7 installs
the old value and reports a carry, 8 reports a reset and 9 keeps
the initializer without reporting. An invalid cursor returns 10.

## Boot execution

Pass the ordered vertices and cut from cp_session_boot_order to
cp_session_boot_step. Without guards pass the original vertices
and u64::MAX. Start with four zero cursor words and reply zero.
The cursor stores the request, next position, current derive or
resource id, and whether the guard was issued. Return 1 requests
guard enforcement, 2 a derive and 3 a resource question. Returns
4 and 6 request a kept and a carried lookup. Returns 5 and 7
install the result, with 7 also recording the carry. Reply 1 on
success or a miss, 2 for Ask or a match and 3 on failure. Return
8 indicates misuse, 9 completes and 10 propagates the saved fault.

## Terminal source batches

cp_session_refresh_batch takes one UTF-8 pool with caller filters
first and resource names next. Give one exclusive end offset per
name. K validates the offsets before writing, leaves the filter
prefix intact and packs selected resource ids into the suffix.
It returns the id count or u64::MAX for invalid input.

## Persistent modal bounds

CpSession stores sorted group and bounds pairs after the action
bodies and before the guard sets. A trial follows the committed
range. The saved property operands stay with the style provider.

* Op 198 looks up the group in word zero. It returns the number of
  groups and packed width and height, or zero for a missing group.
* Op 199 takes group, router presence, bounds presence and the two
  point values as f32 bits. Result word zero says whether a layout
  turn was opened. Status 5 rejects invalid dimensions.
* Op 200 snapshots the current map before resize or settlement.
* Op 201 keeps only the projected zero-based groups in args. The
  stored key is the saturating one-based u32 representation.
* Op 202 accepts or discards the trial according to word zero.
  Both outcomes drop the obsolete range without allocating.

The only active view during layout is the trial. A second begin
or a second finish returns 8. The caller retains the old property
operands until the core verdict. A failed allocation returns 6
without moving the active guard set or the agenda.

## Root font state

The mounted session keeps the host size, preference tag and full
payload. The three tags are host (0), fixed f32 bits (1) and f64
share bits (2). Tag 3 means no provider registered. The typed root
slots stay with the layout callback.

* Op 203 registers the initial host once and selects the host size.
* Op 204 commits a tag and payload after successful settlement.
* Op 205 returns the current tag, payload and host.
* Op 206 takes the resize verdict and proposed host. Refusal preserves
  the previous host and preference.
* Op 207 resolves the current preference against an offered host.
  Words above the f32 range carry the invalid-plan and font-range
  errors from the styles provider.

Op 208 is an oracle trace for the styles command batch. It checks
the pending preference and applied points, journal and retained
counts, and every disposition against the pinned stage method.

## Split geometry transaction

A geometry uses two u64 words. The first carries width in bits
0 through 31, dual screen in bit 32, hinge presence in bit 33 and
geometry presence in bit 63. The second holds the hinge x position
and width in that order. Zero width with a present hinge is a crease.
A pair of zeros means no geometry.

* Op 210 registers the initial pair at mount.
* Op 211 reads the active pair. During a turn this is the trial.
* Op 212 offers a pair and route split presence. It returns one
  in word zero only if column styles need to be reapplied.
* Op 213 offers an optional pair, router presence, whole sample
  flag and the signed layout width as raw u32 bits. Point resizes
  revalidate the existing hinge. Whole samples use their supplied
  pair. A result of one opens a trial even for an equal replacement.
* Op 214 publishes the trial on one and discards it on zero.

A nested offer or repeated finish returns 8. The direct update opens
a modal bounds trial before column layout, as resize and settlement
do. The property provider retains the typed style snapshot.

The resize_session entry uses cp_session_points and
cp_session_resize_reply. A failure from the core returns its original
verdict. Other action failures return InvalidPlan. Op 209 replays
the API against the pinned Rust method with a recording sample loan.

## Layout edit batches

cp_session_layout_step owns the order and stopping point of
set_intrinsic_sizes and set_covered_headers. The single measurement
entry offers a singleton iterator. The cursor starts with two zeros.
Replies are start (0), item or success (1), exhausted (2) and fault
(3). A request of 1 pulls one measurement. Request 2 applies that
item, including an explicit clear. Requests 3 and 4 uncover and
cover the header at the ordinal in cursor word one. The ordinal is
relative to the corresponding slice. A return of 0 ends the turn
and 7 propagates the provider fault. An invalid reply returns 8.
A failed edit never requests the next measurement. Op 215 compares
the pull count, ordered slot and generation pairs, flags and faults.

## Event delivery

cp_session_event_step runs inside a sampled turn. Modes 0 through
2 append extras, control values and reorder data respectively.
Modes 3 and 4 lend the optional value to the event handler. Reply
one denotes success, two an argument trap and three another error.
Start with a zero cursor and reply zero. Request 1 resolves the
handler with no payload and request 2 supplies the optional value.
Request 3 invokes the action with the selected prefix of extras in
cursor word one. Result 4 returns the changed root slots, 5 returns
the error intact and 6 unwraps the argument trap for dispatch.
Invalid replies return 8. Op 216 compares all five public methods.

Placement and window feedback retain a typed RegionPosition supplied
by op 217 at registration. This immutable loan preserves the pinned
MountedRegion layout. A whole replacement leaves it unchanged.

## Pane properties

Session layout uses cp_styles_pane_apply, cp_styles_fit_content
and cp_styles_column_units from styles/splits.lsrk. The styles
adapter supplies typed operands and applies each requested edit
until the provider refuses. Op 218 observes the visited properties
and the surviving saved and live operands after each refusal.

## Committed snapshots

cp_session_snapshot_step takes kind 0 for a resource, 1 for a
mutation and 2 for a page tail. Cursor words hold the request,
pending/failed/current bits, address and page offset. Start with
reply zero, then reply 1 for absent, 2 for present and 3 for true.
Requests 1 to 3 select the name table. Requests 4 to 7 read pending,
current, resource value and head message. Requests 8 and 9 read
the mutation pair. Request 10 asks for the HasMore address and
11 copies one page cell. Results 0, 12 and 14 mean absent, present
and present with an empty failure value. Invalid continuations
return 13. Op 219 records the graph reads and returned values.

## Select failure messages and enumerate failed resources in K

cp_session_failure_step accepts mode 0 for one resource, 1 for
the snapshot and 2 for the list. Cursor words hold the request,
index, target and graph address. Reply 0 starts the scan. Use
1 for missing, 2 for present or head and 3 for tail. Requests
1 to 7 read the target, readers, graph message, book message,
tail detail, default and emit a row. Result 8 ends the scan
and 9 rejects an invalid reply. Op 220 checks all three modes.

## Drive resource and account queries through the K book cursor

cp_session_book_step accepts mode 0 for arguments, 1 for a raw
value, 2 for a settled value, 3 to read a seal and 4 to enable
accounts. Start with a two-word zero cursor and reply 0. Use
1 for missing, 2 for present and 3 for true. Requests 1 to 8
select the name, failed, pending, arguments, value, visibility,
seal and enable operations. Result 0 is absent, 9 returns the
loan and 10 rejects the reply. Op 221 checks the call order.

## Control visible failure reads and evaluator exits in K

cp_session_read_step holds the outer request, slot ordinal and
mutation cell in a three-word cursor. A second cursor carries
the ten op 68 visit words. Requests 1 to 5 take the resource
target, mutation cell, node site, plan row and evaluated result.
Reply 0 starts the scan. Use 1 for absent or false, 2 for present
or true and 3 for evaluator error. Results 0, 6, 7 and 8 mean
miss, match, propagate the error and invalid continuation.
Op 222 checks the visited slots, addresses, expressions and exits.

## Restore nested failure contexts and track the evaluator budget in K

cp_session_observer_step takes mode 0 for the outer query, 1 for
a component prop and 2 for a derive. The cursor holds the request,
depth, remaining evaluations, active and original chain lengths
and entry verdict. Reply 0 starts the operation. Use 1 for an
error, 2 for success and 3 for a bound error at the outer level.
Requests 1 and 2 lower and run code. Request 3 delegates a read
and 4 asks for the settled value with the evaluated value as
fallback. Returns 7 and 8 select the evaluated or delegated result,
9 to 11 are entry traps, 12 to 14 select miss, hit or bound error,
and 15 rejects an invalid reply. Op 223 tests all three modes.

## Encode canonical sections and request only the required graph cells

cp_session_encode_step sequences header, routes, resource and
mutation facts, encoded data, the book, timers and scene. The
cursor holds phase, row index and mutation address. Reply 0 starts
the scan, 1 advances and 2 marks a paginated resource in phase 4.
Result 0 ends the scan and 15 rejects an invalid reply. A value
omitted by the cache option or pagination may supply an empty span
to op 63. Flag and mutation cells still need nonempty spans.
Op 224 compares graph access order, bytes, work and book calls.

## Retain action hook registration and release decisions in the session

Operation 225 takes 0 to inspect, 1 to install and 2 to clear.
The first three reply words report registration, release of the
previous callback and acceptance of the offered one. An unmounted
session never accepts a callback. K controls registration, action
dispatch, geometry queries and conclusion. Rust holds a typed Rc.
On a failed head op 221 now requests the op 51 decision with no
value or stand-in loan.

## Drive mounted design binding scans from K

Op 226 compares the pinned design loop with cp_session_design_scan.
The cursor advances through each site's consecutive binding range.
It tries the terminal table only after a normal miss. cp_style_replay
chooses literal translation or a dynamic read using the mounted state,
field, evaluator and style kind. A lowering or evaluation error ends
the scan before another lookup. The adapter lends plan cells, executes
the selected translator or evaluator, and keeps typed update buffers.
The plan rebuild and binding values still cross Rust.

## Pending value depth and byte capacity

cp_session_pack_value accepts a 35-word command cursor or 68-word
slot cursor. Its last word holds the required capacity on a short
output loan. Zero with status 6 means the cursor ran out of frames.
Op 227 compares the resulting bytes and persistence acceptance at
depths 0, 31, 32, 63, 64 and 65 and across the 64 KiB boundary.
The two large fixed arrays in the replay fixture require a larger
Wasm stack. The trace and turn runners request 256 KiB.

## Runtime slot values

Op 228 accepts the slot and bytes in the same positions as op 118.
A live slot can contain a nonfinite child or a tree deeper than
the persistence limit. K keeps these in the same plan pool and
releases each reference on replacement, clear or decode failure.
A malformed tree returns 12 without displacing the previous value.

cp_session_pack_live uses at least 69 cursor words. Status 7 asks
for a larger zero-extended parent stack. Retry the same node.
cp_session_runtime_view returns the word count needed to construct a
typed public view. Each pair is a tag plus one and its payload,
in postorder. Payloads are exact floating point bits, Boolean,
UTF-8 start and length in the high and low halves, zero for unit
or absence, and child count for containers. Zero words indicates
invalid input. Rust supplies constructors and the borrowed cache.
Lengths and buffer sizes must fit the current ABI.

## Direct write batches

Op 229 takes pairs of kind and slot packed into one word followed by
a scalar payload or the byte length for kind five. Concatenate live
trees in submission order. A stateless session accepts no rows.
A mounted session checks the header and total byte count before
changing slots. Word zero reports the accepted count. In each
following word the low half selects a view index and the high half
indicates append or replacement. K makes each write visible before
processing the next. A repeated id replaces the same view. The Rust
adapter provides the input tags, typed constructors and OnceCell
storage for borrowed reads. As elsewhere an ABI slice is u32-sized.

## Owned command arguments

Op 230 takes the same name lengths, arities and byte lengths as op
120. Every command must supply a complete list, including commands
with no arguments. K stages the entire batch with the live decoder,
accepts all float bit patterns and releases earlier lists if a later
row fails. No exceptional loan is issued. Op 121 returns those bytes
for the typed cache. Op 122 still releases the delivered references.
The native host now holds just its borrowed command view. A command
batch still needs to fit the ABI byte slice.

## Value transfers for the evaluator and graph

cp_session_restore checks one computed action result using the
vendored K plan reader and releases the temporary reference. A
refusal requests the general evaluator. For successful results,
cp_session_runtime_view drives the typed constructors. A direct loan
from an action parameter or graph slot keeps its original identity.
Arguments, staged candidates, aggregate comparisons, send validation
and canonical encoding now use cp_session_pack_live for value bytes.
Op 231 checks the encoding and the strict result on complete, short,
trailing and deep trees.

## Canonical graph prefix

cp_session_next_slot takes a count, zero-based scan start, one-based
router slot or zero, and op 58 flags. It returns the next one-based
slot or zero for end. Invalid bounds return u64::MAX. Reuse a match
as the next scan start. For an omitted slot, repeat the previous
byte end in the op 58 input. The prefix emitter uses the same slot
order. Work still includes omitted slots and the seeded rescan.

## Scalar projections

cp_session_projection admits a nonempty root snapshot if both the
tag vector and the combined argument and write vector fit ABI slices.
cp_session_projected selects the numeric or tagged interpreter after
applying pending writes. The fifth message word reports which one
ran. The old 256-slot and 512-word argument bounds are gone. The
256-instruction budget and linked evaluator fallback still apply.
Op 233 uses mounted numeric and Boolean actions on plans with 255,
256, 257 and 513 root slots.

## Installing initializers

cp_session_init_step consumes the root classification in both mount
passes. It orders placeholder creation, routing or setting restoration,
lowering and evaluation, journal merge, validation, carry and publication.
The bridge lends individual typed results and returns the selected failure.
Op 234 compares the two pinned mount loops with K across 8,192 combinations
of provider replies and slot configurations.

## Installing programs

cp_session_program_step counts unsettled derives, selects each body
by declaration index and visits route guards in order. After the late
initializers, K installs write declarations, requests every action
body and conditionally runs the timer provider. Each request consumes
the preceding result. Op 235 observes the lowering calls and surviving
state when a provider fails at any of the twelve source positions.

## Region selection during mount

cp_session_regboot_shape uses the links group's list scan and shape
selector for both the validation function and the lowering template.
cp_session_regboot_step requests the contextual fallback lazily and
selects a direct list, keyed rows or a window table. After the row
and window callbacks, cp_session_regboot_rows gates the index reader.
The provider lends a program, typed row links, windows and graph clock.
Op 236 compares callback order and the resulting choices with the
original mount and region selection bodies.

## Initial binding resolution

cp_session_fieldboot_step chooses the next rule table, switches
ControlType to the dynamic field provider, and suppresses literal
host paint before lowering. Pagination needs both data and the
paginated selection. The evaluator journal is merged before style
preparation. Op 237 observes lookup order, the first failure, journal
length and whether the binding reached the mounted table.

## Select publication and subscription targets in K

cp_session_publish_step issues style, theme or property requests in
the mounted site callback. The upper word of a style request carries
its view. K tests the property fault against the control mask and
requests a graph subscription only for accepted publications with
nonempty reads. Op 238 includes the last representable view.

## Capture region parents and select placement in K

cp_session_attach_step keeps the latest matching site across the
mount walk. It requests attachment at the one-based cut and selects
ordinary reconciliation or a pending window program on completion.
Op 239 records attachment before and after the parent, repeated
parents, missing links and provider refusal.

## Stage and install the final mount callbacks in K

cp_session_bootfinish_step orders the column journal, split styles,
live clock and data preparation inside the core turn. Only an accepted
turn enters the second pass for installation and delivered names.
The probe uses both original callback blocks and a controlled turn
outcome between them.

## Share K router admission between launch and later turns

cp_session_router_step selects launch, rooted launch or no router.
cp_links_route sequences the router and optional location checks
at boot and on subsequent proposals. Only an admitted route can
supply a launch warning. The bridge lends the typed route table and
initial value. Op 241 extracts both original Rust decisions.

## Select mount providers from admitted key and package names

cp_session_sourcegate_step consumes declaration counts, keys and
package names. It uses the admission helpers for book and root-font
selection. The failure reader bit is specific to FailureResource.
Op 242 compares exact names, prefixes, missing and zero counts and
local packages, including non-ASCII names.

## Order source, host and carry callbacks in K

cp_session_seed_step runs inside a private mount candidate. It
rejects missing links before lowering, chooses the initial clock
context and kept image, then requests host facts, carry, terminal
surface and accounts. Op 243 compares these decisions with the
original state initializer and setup blocks.

## Resolve carried dialog names in K

cp_session_modal_step requests literal properties and maps names to
the first equal carried ordinal. cp_session_restore_modals validates
the name boundaries and passes canonical ids to cp_data_modals.
A matched id survives unrelated literals on the same node. A dialog
whose id cannot be matched can retain the complete list. Op 244
compares the ordered result with the original terminal reload filter.

## Select root aliases and computed derives in K

Op 245 selects a direct slot before considering a page projection.
The computed path requests scoped lowering, evaluation, type checking,
journal append, graph insertion and subscription. An owned alias
fails before derivation. The adapter lends typed values and executes
the selected graph operations. The page recognizer still uses plan
bytecode and append lengths still use the rows provider.

## Select launch setup and static names in K

Op 246 requests borders, environment or raw insets, font math,
driver selection and baked style operands. The static path tests
the binding kinds of each node before publishing its name. Reuse
the admission group's selection bridge with the session ABI path
in the scratch overlay.

## Reuse the page decoder and length annotations

The paginated mount uses the rows writer's Plan projection and
cp_rows_projections for the requested root or for all lowered aliases.
cp_rows_lengths decides which step, slot and field to annotate. The
adapter borrows the writer's projection and Step setter. These calls
still materialize temporary row, code and type tables per request.
The root alias and field binding use one definition of each K helper.

## Match carried resources in K

Op 247 requests names, argument loans, type compatibility and value
validation in encounter order. The first equivalent key consumes the
lookup even if the corresponding type or value cannot be carried.
The existing evaluator compares numeric bits and nested value tags.
The adapter supplies the selected typed object to the mounted graph.
