# Reading a door trace

Start in [vectors.rs](vectors.rs). The example imports the test fixture
from the pinned tests, links the ordinary Rust crate, executes public
methods and writes [vectors.txt](vectors.txt). The check driver rebuilds
those inputs each time. It then builds the same example against the K
implementation and compares the entire output, including error text.

A line beginning with `case` starts a new empty K store. The three
columns on a step line are the command, expected result and a JSON array
of arguments. Missing trailing words are zero. [run.py](run.py) encodes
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
| 10–15 | Allocate, retain, validate, release, destroy session handles, read release order |
| 20–24 | Create latest stream, push, tick clock, tick display, end |
| 30–37 | Create ring, push, offer count, offer record, commit outcome, end, query gap, inspect item |
| 40–46 | Intern incarnation, commit, acknowledge, retire, reload, replay, count pending |
| 47–49 | Stage, freeze, read |
| 50–57 | Register policy, query policy, test availability, acquire, release, destroy, count, clear transferred rows |
| 60–63 | Start proposal, add resource, add allowed operation, submit |
| 64–70 | Release, suspend, cancel, destroy, compare epoch, query active lease, query cancellation |
| 71–79 | Supply type, field, value, buffer, validate value, supply enum, shape, member, validate arguments |
| 80–86 | Initialize session, add package, operation, support, proposed link, bind atomically, query availability |
| 87–91 | Supply capability, requirement, slice, option predicate, admit call |
| 94–95 | Supply resource edge or permitted callback operation in a projected fixture |
| 97–100 | Activate, register root, query start, finish prewarm |
| 101–104 | Begin busy work, end it, query it, settle or look up durable result |
| 105–111 | Cancel, retire stale call, advance generation, destroy, issue authority, deliver callback, check lease |
| 112–113 | Register predicate, resolve or resume a reply |
| 115, 117–119 | Add allowed option, check grant, publish event, admit typed buffers |
| 120–122 | Add path prefix, add origin, register the result of a K scope check |

The action number and a stored row's tag can differ. For example, 91
creates a pending row tagged 92 and a context tagged 93. Admission
returns 1 for an acquired lease, 2 for an inherited lease and 3 for a
queued waiter. The identity is in column 0 of row zero. Results 4 through
8 describe lease refusals. Results 10 through 19 identify a session,
support, grant, activation or foreground failure. Results above 100
identify a typed input failure. [messages.lsrk](../messages.lsrk)
formats the diagnostic from the failure and its arguments.

A reply returns 0 on success, 1 on duplicate resolution, 2 on
cancellation, 3 while awaiting a lease and 4 on predicate refusal.
Result 5 requests schema evaluation. The adapter loans the stored
predicate, arguments and response to K, then resubmits the same command
with a cursor and the Boolean result. A typed validation failure
preserves the pending row. A completed or predicate-refused call changes
its tag to 114. Wake rows tagged 59 are read in publication order.

To add a mutation, choose one named case and one uniquely occurring K
expression. Append three tab-separated fields to [mutations](mutations)
with the case, original expression and replacement. The runner requires
a failed test in compiled code. To diagnose a negative-control link error,
check that each static archive is paired with its own generated binding.
