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

Each publication lends one relative event slot and two points and
cursors. Absolute turn counts, observation references, release counts
and secure cuts are u64. Digest continuation pages update the latest
point without reprocessing its metadata. A zero intermediate hash
remains zero until the next byte is folded. A rejected
append leaves the next cursor alone. K owns the first secure position and
the observation index. A rewind preserves the current cleared barrier,
even when an older point once had a barrier. The Rust callback keeps the
observed URL and typed work values. Each SesHostVisit retains the
checkpoint, presence and argument flag for the parallel Rust edit.
The undo owner exposes the private argument flag through a one-edit
lookup before replay. The K host_edits lookup finds the first match
across pages, including a shadow that prevents a later match.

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

The Rust project function classifies each Answered, including its
verdict and whether an open succeeded. Rust serializes both Identity
values with serde_json::to_vec for comparison. Debug omits enclosing
callers. The secure barrier runs before an in-place readiness poll.
Rust calls held.ready() if permitted and passes its error status to K.
K chooses the reopen route. Rust validates a replacement candidate and
passes result.is_ok() and slots 1 and 2 to ses_host_replace.

Each ABI loan is limited to u32::MAX elements. Request fields, candidate
text, journal digest input, checkpoint digest updates, edit searches
and text read indexes can cross pages. The ordered name buffer, complete
observations, serialized identities, release table and journal audit
remain bounded. The linked test build uses 17-byte input pages. Native
differentials cross the u32 turn boundary using synthetic prior points.
A physical four-billion-entry history and 4 GiB event were not allocated.
There are no floating-point adapter entries. Hash arithmetic wraps
explicitly. Checked counters retained in Rust use the workspace profile.

## Faults and probes

The check compares the six vendored base files against the latest
published snapshot and replays every permanent seed. Each seed needs a
named failing test. The per-file manifest checks the sample pin, result
bytes, implementation, direct cases, vectors, shared types and vendored
inputs. It also fingerprints the current assembly, including the sibling
host_edits lookup and the sweep harness. The unchanged names, paths,
journal and diagnostic results retain the old model hash for checking
their original inputs. The refreshed engine/api model dropped two
unused records from the earlier slice model.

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

The focused sweeps found uncovered reset handling, capability kind
checks and continuation window bounds. The retests use an ordinary
event after secure input, capabilities differing only in kind, and
independently shortened buffers. See AUDIT-RESPONSE.md for the exact
samples and mutation-survivors.tsv for the two historical equivalents.

## Measured results

The check used Laser 3214567e, Exact3 fa6a2bcc
and base snapshot 007. Lean approved 314 sites with
117 residual on each standalone target. The dependency
build included editing/lines.lsrk and had 2,349 approved sites and
1,392 residual per target.
Optimized native, ASan with UBSan, Pilot and Wasm each passed all
298 hosting cases in both builds. Only hosting cases ran in the
combined replay. The suite includes 8 candidate traces,
230 journal vectors, 31 distinct decisions from
179 observed test and call pairs and 29 private cases.

Tests caught all 17 permanent mutations. Five fresh samples rejected
128 of 128 changes. Four historical samples rejected 40 of 42.
Together they rejected 168 of 170 changes. The two redundant guards
are explained in mutation-survivors.tsv. Each of the 53 directly called bindings
rejected a skip and a Rust substitution. The candidate probe separately
caught 4 omissions. The overlay audit reproduced the three
implementation replacements byte for byte and confirmed all
217 other Rust sources under session were unchanged.

The deterministic native generator ran 1,000,000 iterations, including
1,000,000 registry steps. It accepted 202,042 names,
526,147 checkpoint prefixes and 218,890
publication subjects. There were 461,538 equal request pairs
and 562,654 matching audit samples. It also checked digest,
checkpoint output, alias translation, release positions, splice lookup,
rewind, diagnostic bytes and Unix path joining. The checkpoint, digest,
request, alias, release, splice lookup and truncation controls compile
the original Rust bodies against the required data fields.

The digest benchmark used 12 paired samples of 100,000 rotating
updates. Median times in milliseconds for Rust, K and the Rust control
were 1.192, 1.375, 1.190, respectively. The combined process peaked at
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

Run `./check.sh` from a clean clone as in README.md. The replay command
`python3 -B oracle/join.py --dependencies --replay` uses the lead
assembler with waits, carriers, jobs, editing/lines, host_edits and
hosting. Only the editing file required by host_edits/splice is staged.
The full join hit a stale contract test_steps vendor check in checks.
Using all of editing separately hit its forma packet vendor check.
NOTES.md lists the affected providers. Standalone builds use the live
host_edits/lookup, alongside the pinned waits and carrier files.

The regression gate compares individual failures, inventories, test
summaries and exit codes. A synthetic change that swaps one failed
name for another with unchanged totals must fail. A zero regression
count still leaves the integrated flag false when either package fails.
