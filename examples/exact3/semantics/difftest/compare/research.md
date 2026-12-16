# Comparison and shrink experiments

The original shrink.rs implementation runs unchanged with deterministic
external driver, predicate, compiler and check responses. The harness
copies its private implementation into scratch, exposing only two
additional test functions. Each trial compares original and adapted
output, attempt count, retained indices, seen lines, callback order,
submitted events, delivered steps and error propagation. The fixtures
are oracle inputs only. They are never linked into the crate adapter.

One million jobs completed with 2,182,197 candidate decisions on
successful jobs. The sixty committed traces start with the authored
clock and inserted landing from the original unit test and also cover
empty jobs, both deletion loops, failed delivery, failed compilation,
a check error and repeated normalization. A carry test takes the K
count through the 32-bit boundary. Each of five adapter bypasses was
detected. All eleven selected mutations failed a replay. One additional
seed that replaced ceiling division by division plus one stalled at
width two. I terminated the mutant and added a timeout to the harness.
The selected width fault instead forces width one immediately.

The real driver and compiler run in the full crate check. The original
test source, fixtures and recorded digest remain in place. The shrink
controller has no OS requests and never retains a borrowed slice between
calls. One output cell identifies each original event. This representation
supports the host ABI's u32 slice lengths. Attempt counts use both words.

## Comparison

The original lib.rs is read at test time. The oracle exposes its seed,
comparison, projection, omitted-step and chunk functions verbatim, making
private functions visible in the scratch harness. The fixture collector
invokes all seven original comparison tests and records both inputs and
the Rust verdict for each call. The same cases also run through the
unmodified crate tests in the root check.

Raw element boundaries and physical lines have different meanings.
The missing-reply position, step boundaries and moved-module note use
raw elements. The first difference, unsupported comment and bound reason
use str::lines per element. Empty elements, bare CR, CRLF and trailing
newlines distinguish these cases. The earlier trapped binding is only
a fallback when no adjacent bound applies. QueueFull and TimerFireLimit
remain limits in the lead census but confer no exemption in comparison.

## Mutation follow-up

The raw forty-site samples are in oracle/shrink-mutations.tsv and
oracle/compare-mutations.tsv. Of the original shrink sample, 37 faults
were refused, two timed out and one survived. Flipping the width-one
terminal test or the initial empty-group test failed to terminate.
The survivor disabled saturation of the cursor at the event count.
A new direct high-index test exercises the last u32 index without
allocating an enormous case. The comparison sample rejected 38 with
two survivors. The added short output and non-handler prefix tests
exercise those exact cases. The fixed sweeps now include all three survivors.
A separate selected boundary fault changed <= to < for a moved answer
at the exact missing-reply position. The added Rust vector places both
at the beginning of the first step.

The post-fix run rejected twelve shrink and fifteen comparison faults.
With the two new guards and the equality case, 62 shrink and 84
comparison tests passed per native arm and in Wasm. One million
generated jobs, one million observation pairs, one million seeds and
one million projection inputs matched. Six verdict-adapter bypasses
and five shrink-adapter bypasses failed the differential comparison.

## Property companions

The sidecar module directs stat and read requests, recognizes the exact
corpus component, computes the test filename, validates the bytes and
controls refusal matching, exploration fallback, script dispatch, failure
attribution and announcement order. The shim uses Rust to format the
selected messages, to adapt errors and to invoke the contract, property
and script APIs. contract/cli/src/properties.rs remains untouched in its
own port. Keep this row partial. No local parser substitutes for it.

The isolated test runs unmodified Rust implementations on real scratch
files, providing controlled results at the external APIs. It compares
all outputs including diagnostics, announcements and order. The Rust
path oracle revealed that corpus/..a becomes corpus/.. while the same
name with a trailing slash becomes corpus/..test.contract. Both are now
in the fixed replay. One million generated path, directive and workflow
pairs passed. The first fixed-vector pass contained a fixture collision.
The tenth successful script was using the same index as a deliberately
failed script, contaminating the read-refusal field. A distinct sentinel
keeps the original error test and separates those outcomes.

The forty-site mutation sample rejected 36 directly. Two new capacity
tests check exact-fit and short buffers, along with a leading newline
before a directive. Four selected mutations repeat all four survivors.

The separate crate-level fixture pass ran both implementations on the
16 program files in the real properties corpus with their contract
parser, compiler, observer and evaluator. Eight had successful companion
results. The harness compared 32 observation checks with and without
announcements, including empty traces. The other file outcomes were
also compared, including absent files and errors.

## Gate inputs

The check links the exact Rust sha2 0.10.9 dependency built by Cargo
offline with the host-dev profile. The filenames come from Cargo's JSON
output. Its abort panic strategy must match the standalone rustc crate.
The original selection table, argument match, hashing, input scan,
checksum, recorded-file and publication functions supply the oracle.
Both sides also read the actual pinned project. Only a disposable record
under the temporary build directory is written during these checks.

The K gate uses digest and codec unchanged from base snapshot 007.
It orders variable-length UTF-8 filenames with an indexed heap, breaking
ties by original position. A missing file and a present empty one have
different frames. The initial K digest needed one contiguous u32-sized
byte loan for the ordered frames. The incremental implementation
below removes that requirement. The remaining Rust JSON processing,
diagnostics and
execution of case preparation and Lean keep gate.rs partial. No shipping
gate or recorded answer is changed.

One million hashes, input frames and sort orders matched Rust on the
native binding. The fixture digest matched over the original tree and
eleven independent early returns failed. The 40-site gate mutation
sample rejected 39. The exact-fit name test targets its remaining
boundary. A separate selected fault shifted length bytes by seven
bits. A new vector encodes a 257-byte payload to exercise the carry.

All four default Rust gate unit tests, the recorded gate integration
test and the explicit fresh-Lean refusal test passed with the K
adapter. The latter confirms the file remained unmodified. Keep the
pinned source tree intact. Only the sibling dt_impl in the scratch
workspace contains the substituted functions.

The earlier isolated gate run passed 98 replay tests on each of four
targets and rejected all 16 selected faults including both boundary
cases. The combined command now includes the streaming checks below.

## Preparation and batches

The unmodified Rust compile, prepare and check functions run in the
standalone harness with deterministic replies to compiler, observer,
property and Lean calls. The comparison covers 96 mixed jobs. It compares
the ordered result or error and each submitted Lean batch with its tag,
including empty preparations. It ignores order across concurrent host
workers. K chooses the worker count and ticket assignment. The adapter
still supplies OS threads, synchronization and typed carrier storage.

One million job-variable and plan comparisons plus two million label
comparisons passed. Early returns at all seven tested entries failed.
The fixed replay passed 34 cases on each arm and refused 15 selected
faults. The forty-site sample rejected 38. The missing fallback for
unavailable core counts now has a test and mutation. In the remaining
survivor, changing the last range condition from < to <= writes
first+width when width equals count-first. That value is count, which
was already stored there, and the sum cannot overflow at equality.

## Corpus

The extracted implementations of expectations_on, collect, explore,
stored_variants and prerendered_variants ran on one million programs
with deterministic compile, observer, settle and predicate replies.
Both implementations also walked the same temporary directories.
The harness checks the full event order, stored seeds, names, flags,
expectation failures and diagnostics. It detects all eight adapter
bypasses. A separate integrated test reached the adapted expectations
with live Lean, the runner and a real state-path plan.

The initial 40-site sample missed three changes. A minimal view,
a short destination and a quoted non-view line expose them. The
repeat refused 40 of 40. The first fixed suite passed 65 tests on
all four targets and rejected all 18 selected mutations, including
the original three survivors.

The complete file loop now uses dt_corpus and component ordering. File
sorting compares normalized path components on Unix. A flat lexical sort
would order a/sub.contract after a1.contract. The K encoding reserves a
low terminator for each normal name and smaller tags for root, leading
dot and parent. It reuses the gate's index heap. Separating the inner
scan and copy loops made the Lean cutpoint pass. Rust still supplies
canonicalization, conversion to the project-relative name, directory
handles, physical buffers and calls into external providers.

One million additional path lists matched PathBuf::sort. Six scratch
workloads include duplicate arguments, nested directories, missing
paths, invalid UTF-8 reads, property errors, empty property results
and missing or failed scripts. The new mutation sample initially
missed the bare .contract boundary and a change to an unreachable
equality. The added test and selected mutation cover the boundary.
The repeat refused 39 of 40. [The remaining equality and the batch
equality](mutation-survivors.tsv) have no observable effect.

The resulting suite passes 67 cases per arm and in Wasm and rejects
23 selected faults and ten bypasses. The full harness also compared
the original and adapted corpus functions on the real properties
and routes directories and counter.contract. Both returned the same
54 scripts in order with zero errors. All 108 paired expectations
matched on the actual runner and empty traces.

## Directory traversal

The later directory.lsrk controller replaces recursion in both gate
and corpus. The Rust host maintains only ReadDir handles, the latest
path, the sink and errors. The search order differs by caller. Gate
takes every non-directory. Corpus checks the directory flag before
checking selected children for regular files. K decides whether the
host should perform either stat. The controller explicitly unwinds
after a failed open, failed read, publication error or cancellation.
During cleanup the first error wins. The official Rust entry points
are synchronous and have no external cancellation operation. The
cancellation trace is a controller test only.

After factoring out traversal the corpus suite detects ten early returns,
including the shared walk adapter. The additional seven K tests include a bare
.test.contract boundary, the one survivor of the first forty-site
sample. The rerun rejected 40 of 40. Corpus now passes 74 replays
per arm and rejects all 29 selected faults. The gate digest over the
real project is unchanged.

## Recording bytes

The initial fresh derivation called dt_record with one packed string column
and lengths of each case's observation list. K checks the shape before
writing, orders the object fields, borrows base_quote from snapshot 006,
uses the exact compact JSON punctuation and appends the newline. Array
order is preserved. Invalid UTF-8, malformed inputs and both kinds of
short backing have distinct results. There is no publication until a
whole record fits. This is a writer for version 2 gate data. Reading
the record and validating the decoded schema still use Rust.

The oracle extracts the original gate serialization expression and
supplies recorded module hashes to both sides. A direct workspace
build of serde_json selected preserve_order, putting version first and
differing from the committed file. Cargo's artifact list for the
actual contract-difftest library shows default, std and raw_value
on the target dependency. The harness resolves this set and checks
it explicitly through exact-grants, a small dependency in the same
locked workspace. This avoids compiling the runner again against a
second copy of the source tree. No adapter sorts the Rust answer.

Both writers reproduced all 60,909 bytes of the 24-case pinned record.
Another million generated records cover varying counts, empty fields,
quotes, backslashes, controls, multibyte scalars and arrays. The fixed
replay checks 32 of these. The native harness detected an early return
from dt_encode. The positive gate check uses --record, which compares
without rewriting the recording. The refusal test uses its own copy.

Two offset checks survived the initial sample because the final
offset also differed from the byte count. A new test preserves the
last offset while reversing adjacent ends inside the table. The
repeat rejected 33 of 40 faults. The seven remaining cases are in
[the original equivalence table](oracle/record-retest-survivors.tsv). Two skip early exits
but subsequent helpers preserve the failure without touching storage.
The original writer suite ran 35 tests on each target and rejected all
19 selected changes, including the two changes to the offset check.

The live adapter logged dt_record, dt_gate_same and dt_gate_checksum
during a successful fresh derivation. The unmodified CLI printed

    difftest gate: 17 programs, 24 cases agree with fresh Lean observations

The recorded gate passed independently. The integration ran no
refresh command. The only default failure remains the stock Caltrain
suggestion in the properties group.

## Joined providers after the solo claims

The library now stages every received implementation in GROUPS order.
Runtime evidence checks the K generator and scanner, driver printing
and source key, script comparison and clock, property step and frame
eligibility, and the Lean digest. The state path fixture must also call
dt_lean_split after a real Lake run. These are provider calls, so their
source files stay in the respective group ledgers. The comparison group
keeps its existing five paths.

The gate reads an unmodified record through serde_json::Value. The
staleness, case object and line-type checks following that decode remain
Rust work. A standalone K recording and checksum do not justify promoting
the reader. Likewise, property companions still need the real frontend
and the rest of the property evaluator.

### Substituting results

The [control](oracle/stock.py) runs after the skip and altered-result
checks for every one of the 50 entries. The third run selects the
same entry, alters the binding reply again and returns the Rust
answer. A completed binding, a replacement witness and the original
comparison passing are all required. The earlier poisoned comparison
must still fail. These are separate processes. The controls only
modify the scratch copy.

The boundary matters when K has split one operation into several
requests. The flat text helper is observed in the Rust verdict. A
batch worker is observed in the batch result and its trace. A walk is
observed in the collected paths. The shrink control starts a fresh
copy of its world for each driver. For internal values without a
separate Rust function, such as a frame, a label or an ordering of
indices, the probe uses the corresponding Rust expressions. These
checks do not establish that the remaining Rust operations are ported.

The first replacement of worker tickets also altered the following
range request. The collector failed at `assertion failed: ok`. Ending
the ticket scope before executing the Rust fallback fixes the control.
The worker still has to see the changed claim and the original
comparison still has to reject it.


## Streaming the fresh gate

The original adapter concatenated every field and rejected a total
over u32::MAX. Record expansion could also exceed that limit even
when the input fit. The [incremental writer](record.lsrk) now drives
the adapter using five u64 words. It borrows one fragment, quotes it
with the same base implementation, and drops the leading or trailing
quote at internal fragment boundaries. Both entry points use the same
JSON tokens. The adapter retains the final String required by Rust and
one replay hash while serving its request. The input columns remain
with the caller. The following digest work also removes the single-slice limit
on hashing the replay module and comparing the record bytes.

The native check compared each of a million generated JSON values with
both entry points. The pinned encoder also checked all 27 combinations
of column lengths zero through two, the 60,909-byte recording and long
fields with a four-byte scalar spanning the initial 1,024-byte cut,
2,048 NULs and repeated escaped text. All 32 committed vectors pass
through the packed writer and the incremental writer one scalar at a
time. The 37 tests on each build include counters crossing 2^32,
invalid UTF-8, a short job, exact quoting space, every short final
destination and a retry. The high counter tests set reachable state
directly. They allocate no multi-gigabyte record.

All 36 selected faults were rejected. The adapter probe again broke
on skipping dt_encode and on changing the length returned by K.
Substituting the stock result after the altered call restored agreement.
The fresh derivation now requires a completed dt_record_next call.

The [new sample](oracle/record-stream.tsv) rejected 38 of 40 changes
at the Wasm stage with no timeouts. Both survivors also passed all
three Laser test builds. Both change a strict negative check to include
zero. A packed value starts after the header. The streaming writer can
emit zero only for an empty interior fragment. Its request, case,
index, count and continuation remain unchanged. The [survivor
table](mutation-survivors.tsv) records these two cases. The root
check verifies the [inputs and results](oracle/record-stream.json)
against the new table. The first verification caught the seven rows
from the older sample, now archived with that sample.

## Streaming the gate digest

Previously the adapter appended every ordered file frame to one
buffer and lent it to base_sha256 in a single call. That required
both an extra copy of the input tree and a total length fitting u32.
The [new state](digest_piece.lsrk) uses Base's private initialization,
compression and final length functions. The staged digest module
consists of the unmodified snapshot 007 file followed by the new
function. The combined source and isolated gate record the hash of
this staged module. The first attempt to join the two-space Base
source into the tab-indented gate failed with mixed indentation.
Using the sibling module also keeps the private routines out of
the rest of the gate. The vendored file stays byte-identical.

The adapter retains one file read, a reusable small frame buffer,
eight chaining words, one partial block and a u64 byte count. Large
files are fed as a K-generated header followed by body fragments.
The same K code hashes replay modules and published expectations.
Byte comparison checks every chunk, including a partial final one.
The packed path list and sort permutation still use u32 offsets.
Rust retains the JSON reader, host file operations and case execution.

The [probe](oracle/gate.rs) compares a million split hashes, a
million frames and separate headers, a million equalities and a
million orders. An independent Rust sha2 instance processed the
same 65,537 varying 64 KiB chunks as the K adapter. Both returned
e96e3b6ccf9157f3d9bd80b6b3a312aff3e73ef2b49f186f396121f7d8346722
after 4,295,032,832 bytes. The fixed replay exercises one-byte
loans, 55- and 64-byte splits, the 56-byte padding threshold, short
outputs, short state, carry beyond u32 and the u64 counter limit.
The gate controls cover 16 entries. The intermediate update returns
zero on success, so the altered reply control changes its completed
chaining word and pending byte. Restoring the original Rust digest
after the call must restore equality.

### Review of the new residual checks

Run laser verify --lean --explain --json on the gate and digest
files staged by [the group harness](oracle/stage.py). Together the
two new functions in stream.lsrk and the Base companion add 17
approved and 15 residual sites. Four guard output indexing and
arithmetic in the header and optional newline. The header has space
for the eight-byte length before the indexed writes, and newline
requires a 65-byte response. Of eleven checks on the companion,
two surround the guarded u64 length addition, five cover the block
and pending bytes, and four guard the final state-word indexing
and shift arithmetic. A partial length starts at total modulo 64
and returns to zero on compression. The final 32 bytes use words
zero through seven and shifts from zero to 24. The checks remain
enabled on both targets.

The gate replay passed 100 tests per target and rejected 26 fixed
changes. The [separate sample](oracle/digest-stream.tsv) rejected all
40 changes to digest_piece.lsrk with no timeouts. Its [input hashes](oracle/digest-stream.json)
cover both source inputs and their actual staged contents. Across all
seven comparison units, 469 tests per build passed, 149 fixed changes
failed and 50 skip, altered-reply and substitution controls ran.
