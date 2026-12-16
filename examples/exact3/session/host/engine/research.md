# Engine host study

The first 44 cases pair each verdict with both checkpoint outcomes.
They isolate the Rust host admission predicate. An actual session trace
is required for replay, typing and publication ordering. The K predicate
uses the unchanged engine API verdict table.

The scratch observer redirects send calls only in copies of the test
modules to log state on both sides of the original implementation.
The observer is removed before integration. 92 transitions from 14 cases
cover both field policies, a second client, a bad journal injection,
commit and reply refusals, cancellation, retry and reminting.
The C ABI borrows five words per host. K controls append, reset, presentation
and candidate validation. Rust executes requests and retains foreign
scene, descriptors, app snapshots and diagnostic payloads. Reply
objects are converted to and from K rows at the boundary.
The exact-session port has no client, edit or embed implementation here.
The adapter calls the foreign crates for these operations. The journal now calls the session host’s host_admits for delivery verdicts.
The checkpoint comparison stays in se_journal.

## State and transfer

The K journal stores text and verdicts in caller-provided arrays and
refers to typed K completion rows by number. An owner built with --owner
produces a host::Session whose NonNull pointer fails Rust's Send bound.
The slice version needs a separate allocation request, but it can cross
that boundary safely. Temporary slice loans used for comparisons needed
explicit lexical blocks before reusing a test buffer. The lane blockers
file has both reproducers. All persistent K state uses fixed-width words.
The journal imports SesCapability and SesSpan from the unchanged
session lead declarations in vendor/session/types.lsrk. Joined private
helpers reuse the engine API verdict table, host revision hash, diagnostic
SHA implementation and base 007 UTF-8 code unchanged. The hash used by
se_preimage is host_revision. Its source file also declares host_apply,
which needs the host build file for host_boundary. Both are joined to
avoid unresolved calls even outside the paths used by this port.

The file effects in effects.lsrk issue open, read-next, read-file and
pop requests. Tests include a high byte in a filename, an empty stack,
the .forma dotfile, ignored .exact directories and a nested directory
whose own name ends in .forma. The revision path uses host_design,
host_revision_request, host_read_failure and host_revision at run time.
The carrier performs the OS reads and holds open handles. All peer files match aa4e82d684. The joined stage code uses
host/identity and base/007/ignore. The diagnostic SHA helper comes
from the session host's own vendor tree.

The old carrier encoded missing clock readings with all bits set.
That was also a possible f64 payload. The presence span is now separate
from the bits. A private test replays the all-ones value and a missing
clock event consecutively, checking both the scalar and span length.

The 194 tests comprise 44 verdict checks, 16 seeded source hashes, 92
observations and 42 private checks. The public cases are committed as
oracle/vectors.lsrk and checked against fresh answers before each run.
Both integrated suites passed, with 14 and 36 cases. See evidence.json
for verification, replay commands and mutation failures. Each of the
74 directed mutations must fail at least one test. Wasm executes the same suite.
Lean approved 1,209 sites and retained 636 runtime checks.

The observer compares journal length, first secure index, applied and
presented watermarks after successful actions. It supplies outcome facts,
including disposition and the last revision, to the K reducer. Those
facts alone cannot demonstrate correct dispatch. Only the integrated
tests exercise the full transport and replay ordering. No independent
oracle covers every intermediate I/O error or all out-of-memory paths.

K selects the main requests and diagnostic text. Rust still converts
response variants and foreign errors, steps OS iterators, supplies storage
for the K capture table and executes session actions using exact-session.
K drives journal order, skips style records and requests pending work
entries by index. The host resolves the foreign kind and transfers the
selected object. A slice cannot keep a Client, Snapshot, FnOnce or OS
path alive. The adapter still has some
policy for those objects, including the conversion of host errors,
typed response matching and path resolution. This keeps lib.rs partial.

## Clean installation and generated comparisons

The ABI observation covers 36 engine host entry points. se_journal,
se_replay and se_collect are called from K inside other entries. The
runner compares a separate probe against Rust for replay_copy, an
invalid staged record, a stale source digest, a missing design file
and relaunch with a missing compiler input. The invalid record yields
a K refusal before the adapter reconstructs the original panic.
The probe catches and compares its text. The standalone revision test
uses the same host revision helper called during launch. The scratch
adapter exposes that helper for this comparison. The other calls use
the original traits. Negative runs suppress one binding at a time
and require a failing program or test. The tests themselves are
unchanged.

The native generator starts at 0xcafe5eed. Each of one million cases
compares manifest extraction with the pinned serde_json Value field
lookup, directory action with the Rust Path rule and revision bytes
with exact_session_host::revision_of. It combines nesting at and beyond
the parser boundary, escaped and duplicate keys, invalid UTF-8, control
bytes, every tag byte, short input, high exponents and arbitrary
filename bytes. 489,393 cases supplied a design name and 142,858
selected a file. This checks the decoding and classification decisions.
The filesystem and session calls still run in Rust. Clock payloads
are stored as opaque bits, including the all-ones case. No floating
point operation synthesizes a NaN in this path.

## Timing and memory

The declared admission workload cycles through the 22 verdicts and a
deterministic checkpoint predicate one million times per arm. The two
arms include the Rust host predicate and the generated K boundary
respectively. The relevant Rust crates and the caller use opt-level 3.
Each pair checks the admitted count (90,907). Nine pairs alternate order.
On compiler 3214567e the median took
5.911 ms in Rust and 10.853 ms in K. The median paired change was
+94.0%, ranging from -34.3% to +278.5%.
Peak RSS was 2,304 KiB in Rust and 1,536 KiB in K. Each call
uses scalar storage. This measures a very small predicate across an ABI
and says little about full replay cost. No end-to-end speed or heap parity
claim follows. See oracle/bench.csv for the raw samples.

## Linking both libraries

Both units include the same base snapshot. The additional pair run
gives each native archive its own symbol prefix and installs both in
the same copy. Separate source trees sharing a Cargo target initially
reused the wrong build script output when switching back to a standalone
check. The unified build script tracks both K_ABI and SESSION_PAIR_ABI.
The source hashes in oracle/paired.json identify the exact pair tested.

The paired run passed 1 API test, 14 engine tests and 36 conformance
tests. A further exact-session --lib run with both adapters reproduced
the baseline 265 passes, eight failures and 17 ignores. The lane blockers
file records the failed tests and their output.

## Independent fault seeding tool

The first kmutate run rejected 50 changes across the original six local
implementation files. The first journal sample accepted a narrowed
clock tag range and a weakened state-length guard. The private checks
now exercise tags 8 and 9, a short loan, a bad disposition and an
out-of-range tag. Repeating all ten journal seeds rejected both edits.
The final rows in oracle/kmutate.tsv use seed 1 and one job. Each copy
runs python3 -B oracle/replay.py against the committed vectors. Use
--max 10 for journal.lsrk and --max 8 for every other local source.
These are samples. They do not prove that every possible fault is caught.

## Additional audit samples

Seed 97 with one job and --max 3 supplied another 18 changes across
the six modules. Four survived initially. An invalid state length
must take precedence over a candidate cleanup request. An oversized
byte sum must refuse journal growth. Diagnostic codes 10 and 76 must
produce the exact stale digest and invalid scroll messages. The new
private tests exercise all four. The byte-sum fault is now a directed
mutation as well.

Adding storage guards and a staged-record check changed which faults
the same seed selected for storage and actions. Six further trials
included a repeated storage comparison and exposed two more gaps.
A match beyond the pending count must fail before transfer. A replay
copy must skip restoration if there is no original and proceed to
start after restoring a saved design. The two new faults failed on
rerun and in the directed suite. The initial runs, follow-up trials
and exact reruns are in oracle/audit97.tsv, oracle/additional97.tsv
and oracle/replay97.tsv respectively. All six surviving fault cases
have regression tests. No seed 97 trial timed out.

## First audit follow-up

AUDIT-RESPONSE.md describes the regressions, remaining partial scope
and replay commands. oracle/review237.tsv records the first audit sample for
each implementation file. oracle/initial237.tsv preserves superseded
samples, including the faults that led to new checks. A refusal in a
kmutate sample can include a compile error. Each directed mutation in
oracle/mutations.tsv must produce a positive failed-test count.

## Compiler update 4

On the same joined source, 9d7587d8 retains two more runtime arithmetic
checks than 2f0700f0. Both are in base_exact at the two significant bit
counts. I compared the residuals by function, span and kind. The shared
number converter remains identical to snapshot 006.

## Second audit

The second independent review reproduced the engine evidence and
identified unguarded branches. New tests preserve the first secure
index across two secure inputs, distinguish an absent recorded verdict,
check both sides of the foreign-slot and row limits and exercise
invalid dispatch and replay inputs. Seed 491 added checks for initial
presentation and staged versus direct editing. See AUDIT-RESPONSE.md
and oracle/review491.tsv for the individual outcomes.

## Third audit and compiler update 5

The launch and replay example now prints the disposition returned by
send_journaled, the token result, the diagnostic ID and whether the copy
was made in the bad manifest case. A separate observer in the scratch
adapter counts presence of the effect of se_checkpoint, se_directory
and se_token. A flipped decision can affect the requests even when
the reply is identical. No observation runs in the paired build.
The standalone run detected all 34 modified returns and all 34 early
exits. It matched one million generated inputs. All 53 directed
changes produced a test failure on compiler 91ed8193. The same engine
implementation gained one approval relative to compiler 9d7587d8.

## Fourth audit and compiler update 7

The host now lends the scroll target and motion tag to se_append.
The scalar preserves all bits of By and Offset. The typed path stores
no foreign Scroll object. se_row returns the spans and scalar.
The empty-tag form of the low-level ABI still supports the old slot
contract. A K test checks the spans and a separate installed probe
uses all four variants, a non-ASCII target, negative zero and a NaN
payload. The observer changes se_append and se_row independently.

The invocation boundary still matters. A borrowed arena permits edits
inside one call. The journal and launch capture must persist across
arbitrary calls on a Send host. The generated owner still cannot meet
that bound. The named private callback feature cannot retain and later
invoke a foreign FnOnce with captured resources. The client, scene,
I/O, capability payloads and closures stay in Rust.

Seed 701 sampled three changes per file in storage and journal on
3214567e49a7c269f30b969994aa3e2fde1541a2. All six were refused
with no timeouts. See oracle/review701.tsv. The unedited actions,
capture, diagnostic and effects files retain the seed 593 sample
from 91ed8193ec878057442a32463ff2c33e4a7b57be. The Rust vectors
did not change. The two new private tests target storage and journal.

## Ownership pass on compiler update 7

K stores completions as SeStored rows with SeCompletion metadata,
binary spans and a range of SeHeader rows. The adapter translates
the six Reply outcomes into ABI arguments and supplies capacity.
se_payload and se_header compute the required space before writing.
The journal publishes a slot only after the last header succeeds.
Empty and repeated headers retain their order and arbitrary bytes.
se_remint selects the first matching live capability, ignoring the
generation. se_changed compares the checkpoints from the client.

The installed probe converts all six completion cases for each of
four capability kinds. The generator also checks one million journal
cases, including raw clock and scroll bits for both zeros, infinities,
NaNs and subnormals. The host still executes I/O and owns live
resources, captured commit callbacks and typed replies in transit.
Persistent backing storage crosses Host's Send boundary.

Seed 827 sampled six edits in replies.lsrk on compiler
3214567e49a7c269f30b969994aa3e2fde1541a2. Changing the header
width comparison from > to >= survived the initial sample. A new
test reaches the last representable offset independently for each
header span. The replay refused all six edits without a timeout.
See oracle/review827.tsv. Journal and storage retain seed 701 on
that compiler. The four remaining files retain seed 593 on
91ed8193ec878057442a32463ff2c33e4a7b57be.

On Clang 18 the first Wasm link requested memmove for a single
72-byte SeCompletion copy inside se_payload. This is the row copy
problem described in workaround 59. K now reads the named fields into
a fresh value before publication. This preserves the ABI and lets
the ordinary freestanding flags link without extra libraries. The
repeat of seed 827 on this source refused all six edits. The direct
Node replay of the rebuilt module passed 193 tests.

## Fifth audit

A successful se_digest call can still supply an unused output. The
installed observer now changes all 16 mutable bindings after a successful
call and checks the value at its use site. Two additional controls target
the se_slice span and se_copy action. The reviewer's exact revision
substitution failed the new digest comparison. The unmodified adapter
passed all 18 changes, 36 skip tests and 36 scalar changes. The test
module observes only finite comparisons or raw floating point words.
The scroll check transports a NaN payload without arithmetic.

The clean run used compiler 3214567e and base 007. Seed 971 sampled
the changed storage tests. All six changes were refused. The 74
directed changes stopped at a failed test, including the physical row
limit and the reply header boundary. See oracle/directed.json for the
first failure and oracle/sweep.json for the sample inputs. Older
samples retain the pins reported above. They are historical records.
