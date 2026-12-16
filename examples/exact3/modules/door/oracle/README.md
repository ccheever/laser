# Reading a door trace

Start in [vectors.rs](vectors.rs). The example imports the test fixture
from the pinned tests, links the ordinary Rust crate, executes public
methods and prints the reference stream. The driver saves the stream
in the scratch directory and compares it with [vectors.txt](vectors.txt). It then builds the same example against the K
implementation and compares the entire output, including error text.

A line beginning with `case` starts a new empty K store. The three
columns on a step line are the command, expected result and a JSON array
of arguments. Missing trailing words are zero. [testdata.py](testdata.py) encodes
two one-byte fields for the command and argument count, followed by the
arguments and expected result as little-endian u64 words. This encoding
is private to [replay.lsrk](replay.lsrk). A nonzero test result names
the first mismatching step, counted from one in that case.

The `origin`, `path`, `url` and `message` records produce individual
scalar tests. An `observe` line compares a public Rust projection in the
native integration test. It has no synthesized scalar equivalent. For
example, `record18` checks the valid nested record at several limits in
the three replay builds. Its corresponding observations also compare
the Rust pending call, the invalid reply and the successful retry.

## Reading the private owner interface

The binding in [store.rs](adapter/store.rs) pads commands to twelve
words. Row fields a through h occupy columns 0 through 7. Column 8
returns the tag. Index zero is reserved for the last response. Read that
response before dispatching another action. Symbols belong to their
owner. Copy the spelling across owners before using it as a new key.

| Command | Operation |
|---|---|
| 0, 1, 2 | Read a column, count a tag, select its nth row |
| 3, 4, 5, 6 | Look up a pair, look up a key, read a tagged ordinal, intern a resource |
| 7 | Find the next tagged row after a cursor, optionally within one JSON root |
| 10–15 | Allocate, retain, validate, release, destroy session handles, read release order |
| 16–17 | Reserve a handle ID before conversion, install after successful conversion |
| 20–24 | Create latest stream, push, tick clock, tick display, end |
| 30–38 | Create ring, push, offer count, offer record, commit outcome, end, query gap, inspect item, read retired slot |
| 39 | Compare stream metadata and request cause equality for lossless commit errors |
| 40–46 | Intern incarnation, commit, acknowledge, retire, reload, replay, count pending |
| 47–49 | Stage, freeze, read |
| 50–57 | Register policy, query policy, test availability, acquire, release, destroy, count, clear transferred rows |
| 60–63 | Start proposal, add resource, add allowed operation, submit |
| 64–70 | Release, suspend, cancel, destroy, compare epoch, query active lease, query cancellation |
| 71–79 | Supply type, field, value, buffer, validate value, supply enum, shape, member, validate arguments |
| 80–86 | Initialize session, add package, operation, support, proposed link, bind atomically, query availability |
| 87–89, 91 | Supply capability, requirement, slice, admit call |
| 94–95 | Supply resource edge or permitted callback operation in a projected fixture |
| 97–100 | Activate, register root, query start, finish prewarm |
| 101–104 | Begin busy work, end it, query it, settle or look up durable result |
| 105–111 | Cancel, retire stale call, advance generation, destroy, issue authority, deliver callback, check lease |
| 112–113 | Register predicate, resolve or resume a reply |
| 116 | Clear the borrowed lease tables or copy one row and resolve its cross-owner references |
| 117–119 | Check grant, publish event, admit typed buffers |
| 120–122 | Add path prefix, add origin, register the result of a K scope check |
| 123–125 | Start a resume proposal, supply an epoch, validate and reacquire |
| 127–129 | Store the support table, insert a grant loan, import public session fields |
| 130–133 | Collect session loans, seal the schema prefix, count archived events, measure active storage |
| 134–136 | Reset a transferred table, repack binary data, collect snapshot payloads |
| 137–139 | Find a borrow ordinal, read a trace column, import a transferred row |

The upload method builds the admission index from schema field bytes.
The xfer method exports an ordered loan for command 139. Words 10 and
11 request spellings for reinterning. The yield_releases method fills
an output slice with the requested release suffix. Command 41 with
word 6 set checks acceptance before calling Into. Command 49 with a
nonzero package and word 2 set returns the matching snapshot row even
when only staged data is present.

The validation_path method reads the current failure and its parent
rows. Call it with an empty output for the required size, then with that
many bytes. The status distinguishes a nested field from an error in a
buffer or a top-level declaration. Collection invalidates these rows.

The owner applies maintenance commands after consumers read the result.
These commands and cursor 7 have direct [native ABI tests](native_checks.py).
The K replay also tests allocation failures in [storage](private/storage.lsrk).
The [scaling comparison](scaling.py) adds a temporary size accessor only
in the scratch integration copy and restores the original adapter before
checking public method visits.

The action number and a stored row's tag can differ. For example, 91
creates a pending row tagged 92 and a context tagged 93. Admission
returns 1 for an acquired lease, 2 for an inherited lease and 3 for a
queued waiter. The identity is in column 0 of row zero. Results 4 through
8 describe lease refusals. Result 9 refuses a depth increment past
u32::MAX after the cancellation, parent, edge and resource guards.
Results 10 through 19 identify a session,
support, grant, activation or foreground failure. Results above 100
identify a typed input failure. [messages.lsrk](../messages.lsrk)
formats the diagnostic from the failure and its arguments.

Command 107 takes the arithmetic mode in word 0. In checked mode a
zero reply is an overflow refusal and leaves the generation unchanged.
In release mode K wraps to zero and commits it. Retain uses word 3 for
the same selection. Result 2^32 refuses overflow. The next two results
encode successful counts of zero and one after a wrap. Command 49 with
a zero package returns the number of frozen snapshot keys.

A reply returns 0 on success, 1 on duplicate resolution, 2 on
cancellation, 3 while awaiting a lease and 4 on predicate refusal.
Result 5 requests schema evaluation. The adapter loans the stored
predicate, arguments and response to K, then resubmits the same command
with a cursor and the Boolean result. A typed validation failure
preserves the pending row. A completed or predicate-refused call changes
its tag to 114. Wake rows tagged 59 are read in publication order.

To add a mutation, choose one named case and one uniquely occurring K
expression. Append three tab-separated fields to [mutations](mutations)
with the case, original expression and replacement. The runner builds [independent copies](directed.py) of the changed
functions and their callers. Every copied test must pass with the original
source, then fail with its own single edit. One compilation per group
avoids recompiling the whole crate for every fault. To diagnose a negative-control link error,
check that each static archive is paired with its own generated binding.


The schema and grant inputs are indexed loans. Row 127 holds the binary
schema support table. A separate library evaluates support with the
caller’s options and validates response predicates. The Rust glue copies
the typed inputs and decodes the status. The native tests also compare
admission diagnostics against [trace.tsv](trace.tsv). Supplemental
[diagnostics](diagnostics.tsv) are explicit boundary cases. The Rust
harness does not generate these two small files.

[mutate.py](mutate.py) assembles only the dependencies used in each
focused replay. It reads vectors from the copy made by kmutate, builds
K with Lean enabled and links the emitted C for ABI calls. The owner
run exercises the production owner methods and the full dispatch.
A ten-second alarm on native calls detects nonadvancing mutated loops.
Compilation has its own longer timeout. The main check runs all three K
arms, the 38 directed mutations and the integrated Rust suites.
