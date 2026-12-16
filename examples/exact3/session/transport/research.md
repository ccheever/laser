# Transport observations

The first 32 comparisons use the unchanged directories module and its
digest from the pinned lib.rs. They exercise canonical root names and
missing-path socket bytes including invalid UTF-8. Both exact space and
one byte short are tested. The socket directory in the portable replay
varies independently of the OS temporary directory. A short loan has no
published prefix. Snapshot 007 supplies FNV-1a and radix padding.
The Cargo examples match on both stock and linked builds.

The shared SesClient descriptor and request types cross the generated
interface without duplicating declarations. The first version recorded byte ranges over
host loans. The persistent owner below replaces those loans. The
private state checks cover repeated completions, clone cleanup, buffer
shortage and retirement. Session API send and receive are calls into the
existing API boundary. This group does not replace the foreign serde
implementations. The capability projection uses the frozen SesCapability.

An initial directory sweep exposed a missing assertion on retries for
errors other than NotFound and a loosened entry precondition. The tests
now cover these and reject invalid operation numbers as values. A seeded
serial increment initially survived because the check tested freshness
alone. The new trace also checks the exact serial.

## Directory checks

The reference library includes the unchanged directories.rs with the
digest function copied from lib.rs in scratch. The Cargo-linked example
separately compares the public paths with the frozen outputs. A native
stress test compares one million seeded pairs per operation against
Unix Path::starts_with, component suffix application and spelling of the
default directory. It includes control characters, empty paths, repeated
separators, dots and invalid UTF-8. Synthetic component tests start from
an already resolved prefix. The real filesystem check adds symlinks,
missing components, a symlink loop, a non-directory, embedded NUL,
exclusive creation, an existing ignore file and errors.

The initial implementation bounded total refusal bytes by one u32
slice. The shared page directory described below removes that bound.
The initial adapter supplied absolute and canonical names and made
the short-circuit transition after a lexical miss. The directory
revision below moves normalization and that transition to K.

## Reference boundaries

The shared descriptors are imported directly. The common text, radix
and checksum providers are byte copies of base snapshot 007. The
directory and layout graph examples illustrate private owners and
checked slots. Neither data structure represents a Unix path. No code
from them was needed. Session API and Engine types sit on the other
side of the public interface, as assigned by PLAN.md. The adapter
calls their existing typed operations. This is a limit on the combined
port. No claim is made for their Rust implementations.

The benchmark includes canonicalization failure on absent paths,
temporary-directory discovery, construction, return and comparison of
each owned path. Short Rust and K runs alternate order in one process
with an extra Rust control. The separate RSS runs include process
startup and allocator overhead. The workload covers only the socket
path. It cannot establish integrated performance or peak per-client
allocation.

The script checks generated binding signatures against every K call in
both adapter files. The first run rejected 22 early returns, including
the poisoned empty line. The earlier client sweep survivor changed
an impossible zero midpoint in diagnostic formatting.

## Observed calls

An extra Cargo integration target imports the unchanged test files and
client.rs. The API observer forwards to the stock session API, retaining
only request and reply fields needed by the transport. A Cargo example
could not see the support module's CARGO_TARGET_TMPDIR. A test target
receives it and passes the original 35 enabled cases. The observation
run stored in oracle/calls.jsonl has 443 calls, including a failed send.
Each line gives the case or anonymous worker, sent sequence, operation
ordinal and receive or failure status. Received rows also give the reply
sequence, checkpoint, answer ordinal and refusal code. Cases on separate
threads have no global ordering. The harness regenerates a fresh sample
for each full check and replays each publication decision independently.
Counts can vary when a descriptor check needs another poll. The dynamic
replay checks sequence and publication. The 51 linked scripted exchanges
also compare refusal history, diagnostic text and Engine return values.
Full payloads and cross-call state are exercised by the unmodified
integration tests.

## Baseline and mutations

In the first benchmark, nine runs of 8,192 checked absent-path lookups gave
medians of 78.63 ms in Rust, 74.54 ms with K and 54.76 ms in the extra
Rust control. The median of the paired differences was +10.58% for K
with quartiles of -34.89% and +34.99%. Both process peaks were
1,572,864 bytes. The noisy results and control preclude a speed claim.

The first 30 targeted mutations failed. The first kmutate samples rejected
39 of 40 changes to client.lsrk and 38 of 40 changes to directories.lsrk.
The three survivors change strict checks on a length that cannot be
zero. The original sweep tables are in commit fe4fb68ab8.
Each sample is a subset of possible edits. The initial directory sweep
also tested an extra iteration at the terminal prefix. That iteration
always found a zero-length component and broke without reading a byte.

## Package comparison

The two Rust bodies were replaced in a disposable copy. The five
unmodified targets passed the same 35 enabled tests and the explicit
browser lease on both builds. Descriptors contributed one, engine
client 21, isolation five, leases four and lifecycle five. The dependent
exact-session-host-engine passed 14 on each build. Both unfiltered
exact-session runs passed 432, failed 11 and ignored 73. Both exited
101. No failing name appeared on just one side. The nested host walk
has its own child process. The child summary is kept separate so the
same failure contributes once. See evidence.json for failure output
and BLOCKERS.md for the affected targets. Rung 3 remains blocked.

The three enabled lease tests exercise Registry directly. To reach K
for them, the harness also links the unchanged leases.rs against the
K host registry and its host adapter, copied unchanged from session/host
at 4871f2178e. Its base dependencies match snapshot 007. The scratch
module makes helpers private to share the executable with transport.
All four cases passed there, including reading a lease written by the
resident. This extra executable substitutes the test's registry only.
The CLI retains the original host provider.

I initially ran the stages separately to overlap Cargo builds and
portable checks on the shared machine. The pre-change rerun used the entire default entry point. The selected browser summary has three filtered
cases and is counted as a parent when invoked explicitly. I recomputed
the counts from both Cargo logs after correcting this distinction.
The old runner returned 1 even on a matching set of failures. The new
comparison is described in AUDIT-RESPONSE.md.

## Persistent client on compiler update 7

The pre-change check ran end to end on 3214567e. Both Lean targets
reported 77 approved and 50 residual sites. Both package runs failed
the same eleven tests. The stock and linked controls each passed all
36 assigned cases, including the browser lease. All four also passed
with the K registry. That baseline is preserved in commit 2e42f2e7bb.

SesTransportLine replaces three Rust vectors, the Rust growth loop
and the host copies of the request and line descriptors. The owner
initializes and clears all three arenas. Its methods construct the
completion for the single synchronous request, return only the next
operation or result and keep the typed error spans private. This
eliminates the Rust triple indexing and the allocation of a scratch
copy as large as the entire diagnostic log on every read. The new
binding takes the exact length for each output message. The only
Send assertion applies to the generated native binding. The slot
remains exclusively borrowed.

A seeded stock and linked comparison ran 15,625 independent socket
pairs with 64 Engine calls each. It compared all 43,256,377 bytes of
the transcripts, including every saved checkpoint and the ordered
refusal codes and messages for each client. The generator covers
empty and shorter replacements, multibyte and control characters,
large strings, mismatched successes, mismatched refusals, malformed
answers and sequence values up to u64::MAX. No floating point crosses
the transport interface. The protocol is the existing typed API.

## Directory ownership on update 7

The original short circuit moved into the K component scanner. Each path
has its own position and component phase, so a dot split from the next
byte remains undecided until that byte arrives. The pair of cursors
crosses the ABI as one nested numeric record. A failed canonical lookup
is a terminal miss. Leading double slash, empty input, trailing slash,
cwd, embedded NUL, parent components and dot removal are exercised
against std::path::absolute. A fresh lexical match needs no filesystem
access.

The initial generator ran one million seeded pairs for each of ten entries.
It compares the normalized spellings as raw Unix bytes, including
invalid UTF-8. Fragmented scans use different window sizes on the two
sides. There were 335,122 component prefix matches. The 29 filesystem
fixtures include sizes on both sides of 64 KiB and 128 KiB. A K test
starts both cursors one byte below the 32-bit boundary. No multi-GiB
filesystem allocation was attempted. The zero-prefix lookup on an
overlong Unix name depends on the platform's pathname limit. Host
calls retain the original io::Error.

The current bench.json contains nine checked pairs of 8,192 absent
socket names. Median elapsed times were 38.67 ms in Rust, 36.38 ms in K
and 40.02 ms for the Rust control. The median of paired differences was
-4.81% with quartiles of -5.18% and -1.50%. Both process maxima were
1,572,864 bytes. Shared-machine load varied between runs. The measurement
covers socket naming only.

## Faults and boundaries in the new code

The first owner sweep let an empty append at capacity and a partial
write pass after mutation. The revised writer enforces byte credit
during append. A test exhausts the loan after a prefix, checks that
the old row and length survive, then appends at exact capacity.
A second case appends an empty message at the byte limit. The directory
sweep exposed a missing assertion for adding a leaf to the filesystem
root. The absolute-path sweep exposed a missing multi-byte component
crossing two pages. All three have regression cases. A targeted
change from a leading root token to a component-end token initially
survived. The test now compares the complete token sequence.

Before adoption, default sweeps rejected 38 client, 39 directory and 39
absolute path mutations out of 40 each. kmutate returned 1 for each
file. Four equivalent changes remain. See mutation-survivors.tsv for
each reason and oracle/sweeps.json for the compiler pin and source
hashes. The raw sample for each implementation is under oracle.
A sweep samples faults and cannot establish exhaustive coverage.

The first new binding run stopped with
`AssertionError: ses_absolute_start`. A single absolute name made a
skipped start indistinguishable from normal startup. The expanded
probe compares empty, relative, double-root, repeated-slash and
parent-component inputs with stock Rust before exercising the client.
All 29 binding and owner method omissions were then detected.
The main runner retains the original assertion on every generated
entry point. A silent bypass fails the probe even when the adapter
would otherwise return the expected value.

## Shared refusal directory

The published SesClientLog and SesClientPage types are used unchanged.
The first prototype varied the byte credit with message size. The
published contract requires identical credits on every page, so all
pages now have a fixed u32 byte limit and 48 triple words. This also
lets the native arenas grow on demand. A test supplies a full page
descriptor with 4,294,967,295 bytes and verifies the next ordinal on
another page. This simulates the boundary without a multi-GiB allocation.
Other cases use real K writes, rejected codes, stale publications and
reads from a captured prefix. Rust retains the allocation of directory
loans and opaque page handles. K owns their logical contents.

The compiler rejects executable dependencies in a native owner build.
The normal graph imports the lead's functions. A second archive exposes
just the stream and page methods. Both archives are identified by their
contents in the scratch Cargo build. A fresh directory legitimately
contains zeros, so the bypass probes use an incorrect nonzero count.
The generated-call controls separately omit each binding and substitute
its answer after executing the real call.

Two early seeds were compile errors. Replacing the constructor made
its import unused. Reading the live count during an edit violated the
borrow rule. Both revised seeds compile and fail the replay, one by
altering the initial count and one by changing the expected ordinal.
The first shared-log sweep exposed two missing boundary checks. The
storage test now checks empty and nonempty copies at exact capacity,
a prefix shorter than its physical store and a missing physical row.

## Shared canonical root

The first join exposed a call in origin/policy.lsrk expecting the original
two-argument ses_under_root. Both that entry and the paged transport call
now use ses_transport_compare. On a completed comparison K calls the
published ses_root_begin or ses_root_finish. The serial starts at one
in each synchronous context. An outstanding request survives a refill.
A stale ticket cannot change either cursor. A failed operation consumes
the ticket before any comparison of the supplied path.

The generated comparison now includes both the single-slice and paged
entry points. Each lexical miss is also completed on independent copies
with a matching canonical path, a nonmatching path and a failed lookup
carrying matching input. The live adapter probe follows a symlink and
compares both acceptance and rejection. An initial sweep exposed a
missing interior-dot case for the suffix of canonical_destination.
The added case resolves /a in /a/./b/. to /x and checks /x/b.

The shared-log and root-choice sweeps covered the two edited implementations. Each rejected 38
of 40 sampled changes, with no timeouts. Both returned 1 for the two
equivalent survivors per file. The previous absolute.lsrk sample stays
unchanged. That binding probe included the single-loan function
used in origin. All 35 skipped calls and 35 substituted answers were
detected. The live example also checks canonical success through a symlink.


## Independent audit and client follow-up

AUDIT-RESPONSE.md describes the five checks added after review. The
first E4 trial confirmed that the previous generated stage accepted a
socket implementation with fallback only on NotFound. A NUL in the
generated path now forces InvalidInput. The controlled ancestor walk
checks the entire resolved suffix, including interior dots, repeated
separators and non-UTF-8 bytes, against the original Rust loop with an
injected lookup. Every boolean result for a root lookup is checked
separately from the request and its cleanup.

The refusal log keeps history because Rust's refusals() clones its
vector without clearing it. Truncating at a fixed log size would change
the next result. K now carries the length used for page selection in
the reservation all the way through commit. The tests publish an empty
row after an older snapshot, then re-read both prefixes. A seed that
publishes a zero size for a nonempty message is refused.

For client calls, host_receive from session/host now drives the read
loop. It is the same entry used by session/api's sa_fill. An initial
empty output loan asks K how many bytes it needs. The next call copies
exactly that count. The adapter advances BufRead only after success.
The probe compares the committed bytes, unread buffer, remaining input,
number of reads, error kind and message to exact_session_host::read_reply.
Ten short streams include interrupted fills, a hard error after a prefix,
an unterminated record and an extra record. Three more cases append a
newline below, at and above the 16 MiB total. The setup includes the
prefix already present in the caller's Vec. The million-call client
comparison also runs through this reader.

The upstream API still uses Rust to materialize typed, nested Answer
values. Its K wire visitor works on serialized data. The client's
mismatch message requires Debug on the actual variant and its nested
payloads. Using the wire representation as the diagnostic would change
the message. The adapter retains the Rust formatting step. No source
credit is taken for the host or API dependencies.
