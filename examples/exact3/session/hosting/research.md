# Session hosts

## Candidate creation

The eight reference traces in oracle/candidate.tsv come from compiling
the original replay.rs against a deterministic carrier and temporary
directory double. The trace ends before a successful directory moves
to the verifier. The full error from a failed mkdir is OS-specific, so
the vector records its origin. The driver forwards that error unchanged.
The first run passed ten cases on native, forced checks, Pilot and wasm.
A deleted cleanup and a wrong epoch comparison each failed the replay.

The candidate has one outstanding request. It retains the original error
stage during close. Directory creation and removal and carrier callbacks
remain platform operations. A cancelled acquisition still owns the
returned resource until close. No source from directory.lsrk or
layout_graph.lsrk was needed for this sequence.

## Baseline protocol

Measure checkpoint digest updates over the same rotating journal inputs
in optimized Rust and K. Alternate order, compare final checksums and
report raw elapsed nanoseconds. Both borrow the input bytes and update
one u64 without heap growth. Include process peak memory and an
identical Rust control. This measures a single kernel.

## Journal and host storage

Use base snapshot 007 for text, digits and the host writer closure.
The direct dependencies are exact-session-host lib and writer, its
engine model, and exact-session-api checkpoint. The host and session
API files have private helpers so joined/ points to the original vendor
bytes. Shared numeric rows hold points, wake registrations and chains.
The scoped index resolves all four key fields even in a one-bucket
table. Lookup of an actual reply additionally checks kind. The K row
loans grow outside a call, and the Rust-facing projection still owns
the original typed payloads and callback storage.

## What moved

The alias map is a sorted K slice of SesHostAlias. Lookup uses at most
32 halvings. Later matching replacements win for a repeated ticket.
A header length precedes each of its two fields. This preserves duplicate
names, empty strings and ordering. The host library compares the request
bytes without cacheability or capability identity. Scoped releases use
one-based bucket chains and unscoped releases retain first-seen order.
Doubling saturates at u32::MAX and every position in the slice is usable.
The largest cases test arithmetic without allocating a multi-gigabyte table.

Publication lends the event, point and cursor slices together. A rejected
append leaves the next cursor alone. K owns the first secure position and
the observation index. A rewind preserves the current cleared barrier,
even when an older point once had a barrier. The Rust callback keeps the
observed URL and typed work values. The paired K edit descriptors retain
the serial, checkpoint and saved splice slot. Host edits supplies the K
lookup. Its Rust owner still tests the private argument flag for that slot.

The journal writes the names of all 22 verdicts, dispositions, indices and
error punctuation in K. A supplemental Rust case compares each pair of
verdicts through the original and linked methods. Unexpected successful
answers still supply their Debug payload in Rust. Candidate path joining
uses raw Unix bytes. An absolute child replaces its parent. Empty names,
trailing separators and non-UTF-8 paths are covered.

## Remaining ownership

The registered Launch and HostWake closures, typed host objects, channels,
filesystem operations, random seed, staged edit and physical TempDir stay
in the driver. Payloads retained by Rust include Record, Completion, Place,
Identity and Answered, with serde_json and nested Debug. Undo still keeps
the inverse metadata and private source data. The journal tags and slot
references in K do not transfer the fields behind those references.

Each ABI loan is limited to u32::MAX elements. The request comparison,
candidate text and digest input rendering accept multiple pages.
The ordered name buffer, complete observation, serialized identity,
checkpoint digest update and journal audit still assume a single loan.
Larger-than-ABI histories and full-size strings remain unverified. This
is a partial port. No adapter entry processes floats. Hash arithmetic
wraps explicitly. Checked counters retained in Rust use the workspace
profile. No debug-assertion setting selects arithmetic in K.

## Faults and probes

The build checks every vendored base file against the latest published
snapshot. The mutation manifest binds the pin, source, direct K cases,
vectors, vendored files, shared types and result bytes. The edit table
also names the host_edits lookup as an input. The isolated release sweep
uses only the release section of oracle/hosts.lsrk. The name and diagnostic
samples remain from unchanged inputs on this pin.

A test-only build enumerates the installed adapter's direct K calls and
requires exactly one projection for each. It records real calls on test
threads and repeats the wait case on its resident. For each binding a
one-shot refusal must fail a passing test. On a second invocation a
wrong successful value must also break a test. A third invocation calls
K and hides that wrong value with an independently computed Rust result
for the selected arguments. The witness must recover, demonstrating that
the wrong-result check rejects this substitution. Missing witnesses,
unchanged poisoned values and disagreements with Rust fail the check.
These probes establish dependence for exercised inputs only.

The first table sweep missed a search beyond the last row and a failed
commit with a short loan. An alias mutation also accepted an old generation with the correct ticket.
A later release sweep missed a change in kind
with the same ticket and generation. Additional vectors exercise these
cases. The two remaining equivalent mutations are explained in
mutation-survivors.tsv. Earlier release and host samples remain in
oracle/*-first.tsv.

## Measured results

The check used Laser 3214567e, Exact3 fa6a2bcc
and base snapshot 007. Lean approved 308 sites with
116 residual on each standalone target. The 10-group
build approved 4,400 with 2,809 residual per target.
Optimized native, ASan with UBSan, Pilot and Wasm each passed all
293 hosting cases in both builds. Only hosting cases ran in the
combined replay. The suite includes 8 candidate traces,
230 journal vectors, 31 distinct decisions from
179 observed test and call pairs and 24 private cases.

The suite rejected all 16 permanent faults and
120 of 122 sampled mutations. The two redundant guards are explained in
mutation-survivors.tsv. Each of the 53 directly called bindings
rejected a skip and a Rust substitution. The candidate probe separately
caught 4 omissions. The overlay audit reproduced the three
implementation replacements byte for byte and confirmed all
217 other Rust sources under session were unchanged.

The deterministic native generator ran 1,000,000 iterations, including
1,000,000 registry steps. It accepted 202,042 names,
362,719 checkpoint prefixes and 218,890
publication subjects. There were 461,538 equal request pairs
and 562,654 matching audit samples. It also checked digest,
checkpoint output, alias translation, release positions, splice lookup,
rewind, diagnostic bytes and Unix path joining. The checkpoint, digest,
request, alias, release, splice lookup and truncation controls compile
the original Rust bodies against the required data fields.

The digest benchmark used 12 paired samples of 100,000 rotating
updates. Median times in milliseconds for Rust, K and the Rust control
were 1.721, 2.051 and 1.729, respectively. The combined process peaked at
1,654,784 bytes. Per-language memory cannot be inferred
from that process total. These measurements cover a single kernel.

## Full packages

| Package | Build | Passed | Failed | Ignored | Exit |
|---|---|---:|---:|---:|---:|
| exact-session | stock | 427 | 16 | 76 | 101 |
| exact-session | linked | 427 | 16 | 76 | 101 |
| exact-session-host-engine | stock | 14 | 0 | 0 | 0 |
| exact-session-host-engine | linked | 14 | 0 | 0 | 0 |

Unfiltered parent summaries determine the table. Nested test processes
are recorded separately. Stock and linked inventories matched. The linked
suite added no failures. Both builds reported the same status for every
one of the 59 tests under hosts::. The 14 top-level cases passed and
each reached a K call, including the wait case on its resident thread.
Secure journal passed 12 of 14 and reader sequences passed 2 of 5.
The candidate directory test passed. The board-only reader case uses
Studio directly. Five owned cases failed at web startup without Bun.

The regression gate passed. The integrated flag remains false because
the unfiltered session suite exited with failures. The complete name
lists and failure output are in evidence.json under stock and rung3.

## Integration and reproduction

The first merged build failed because six names also appeared in host_edits.
Hosting now uses the ses_hosting_ prefix for those helpers. The joined
check reads the lead assembler, stages ten groups and keeps the default
Wasm linker. The shared lookup is copied from host_edits/lookup.lsrk
for standalone use. The integration test uses the same source from that
group directly.

The initial full run on this compiler returned a failure despite equal
stock and linked failure sets. The gate now compares names and test
inventories and retains both exit codes. It also rejects a control with
the same failure count and one different name. Both runs separately
reported one passing and one failing filtered child. These are excluded
from the parent counts. The 11 shared failures outside hosting remain
with their respective owners.
