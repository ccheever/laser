# Model study

## Original implementation before independent review

The first slice checks Verdict::delivered against all 22 variants, including
the difference between AppRefused and ReplyRefused. One three-arm test
rejected swapping CommitRefused for AppRefused. Lean approved 5/5 sites
including test code. This is scalar work without allocation. There is no
useful standalone timing claim.

The workspace offline run stopped at "can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode (--offline)".
Isolated model first reported "locked to 1.0.230" with only earlier serde
versions cached. One cargo fetch in the isolated copy obtained serde, core
and derive. oracle/model.lock is the pruned pin. The reference then passed
58 tests. On this machine ld64.lld reported "unknown architecture
arm64e.x1-macos" for the default SDK. Selecting the installed 26.5 SDK
worked. Static archive generation reported "ar: illegal option -- D".
The harness compiles the emitted C directly with contraction disabled.


The version 2 slice matched 6,684 native cases, including each truncation
and each single-byte x replacement in the goldens. The first run differed
on an empty ticket list ("0 0 unknown" vs "0  0 unknown"). Preserving the
empty join fixed it. Lean approved 592/1039 sites, leaving 447 checks.
Nested table matching initially failed the Lean cutpoint for model_tag.
A single scan with a running equality flag passed. K owns linked rows
and byte spans within one loan to keep Wasm freestanding. This spends
eight bytes for each intermediate byte and uses linear list lookup.

The reference explorer ran against a K subject through generated bindings.
It matched 7,589 states and 45,652 transitions at bound three, and repeated
ten 80-input xorshift walks from 0x1234. Every step checks its entire
response against a parallel Rust subject and compares the full trace.
A test decoder initially removed the final LF of an empty request header
("called Option::unwrap() on a None value"). Parsing the header separately
fixed that harness issue. The first explorer run initialized the pre-step
observation from Rust. Mode 11 now supplies it directly from K.

The private linked storage avoids borrowed pointers across calls. A replay
materializes a fresh region from the input prefix. This makes retry cheap
to specify but expensive to run interactively. Model identity compares
canonical keys, including the last durable image and counters. The bytes
use the K observation envelope instead of Rust Debug formatting. The
explorer checks deduplication counts on the actual workload. A count match
does not establish all possible equivalence classes. The test-only explorer
is Exact3 explore/src/search.rs, compiled unmodified into the harness.

After the coordinator's rule change, a test-only copy logs input histories
without supplying any answers. The separate vectors binary runs them
through the unmodified crate. It collected 1,950 prefixes including the
test fault witnesses. The model tests and exact-explore tests passed
58 and 2 respectively after replacing the engine. All 48 test faults
were detected in the generated test-only K variant. At this stage the
Rust protocol and codecs still participated in the integration.

A further 308 vectors from serde_json and the original InstanceKey methods
passed all three arms with 64 codec vectors. The local schema reader
supports the named record and enum shapes used here. Generic Rust
Serializer implementations and arbitrary unknown extension fields are
outside this concrete interface. The 0042 merge brought no numbered
base snapshot for the word-region representation. The local integer,
UTF-8, path, string and hex helpers operate on regions in that store.

The original integrated workspace replaced the original engine, fixtures,
InstanceKey algorithms and both Rust codec implementations. An ABI
marshaller only packs typed fields into rows or unpacks K output.
The 58 tests passed again with all 48 mutant witnesses. Both tests in
the unchanged dependent exact-explore passed against the clean build.
The test-only K build exposes a mutation selector. The regular build
has no selector. The first attempt to add the JSON transport dependency
failed with "cannot update the lock file ... because --locked was passed".
That adapter carried its own offline lock with the pinned versions.

## Replay and compiler cost

The updated compiler dc92ac9b accepts shared public flat integer records.
The model has one private variable-length row store with checked constructors
and no duplicated public record declarations. The new import feature removes
no join here. The fixed source order keeps private helpers together. The
local store in storage.lsrk supplies allocation, ordered lists and sparse
maps. text.lsrk supplies UTF-8 validation, tokenization, checked decimal
parsing and hex. serde.lsrk handles JSON escaping and schema traversal.
These use u64 cells, including for intermediate text. There is no production
workspace dependency. The Rust explorer is used only to test the port.

An early combined Pilot run was stopped after eleven minutes with no
result. Large slices were costly across calls. I batched copies and number
output and used direct cell reads in the hot paths. This cost proof
coverage. The earlier native build approved 1,186 of 2,195 sites. The
pre-audit native and Wasm builds approved 1,024 of 2,221 with 1,197 runtime
checks remaining. Lean certification succeeds under entry assumptions.
It does not prove termination, native toolchain correctness or the app laws.

The test generator partitions cases across three workers. Long schedules
compare each waited and final observation in order, rewind the transient
snapshot, and compare the entire trace at the end. The Wasm run checks
the contiguous public output for these same schedules. Two harness
failures mattered. Generated helper renaming initially produced
"redefinition of 'laser_model_expect_8192'". Names are now assigned
after sizing and checked for uniqueness. One group then reported
`"passed":197,"failed":1`. Calling each generated native export isolated
turns_77, a checkpoint after two restores. The measured region used
4,591 words against a 4,096-word loan. The generated checkpoint minimum
is now 8,192 words. The expected output stayed identical.

## Pre-audit gate

The full check ran on dc92ac9b. Residual checks comprise 737 bounds,
459 arithmetic overflow and one division check. All 596 differential
vectors matched under native O3, ASan with UBSan, Pilot and freestanding
Wasm. These include 219 stateful cases, 308 identity and JSON cases and
69 targeted codec cases. The verdict slice and two private boundary tests
bring the three-arm total to 599. The 6,689 native codec comparisons
include the larger corruption sweep. Native loan tests refused 35,994
short regions without publishing any bytes, then matched 16 retries
at exact capacity. The independent edits killed by the Wasm comparisons
numbered 18, plus one three-arm verdict edit and the 48 integrated K
faults. The final adapter passed 28, 17 and 13 tests from the three Rust
model test files and both exact-explore tests.

The exhaustive search and shrinking loops run natively. The input probe
omits those loops and takes the 48 minimized schedules from the Rust log.
The unmodified Rust reference provides the expected responses, including
waited drains and order. The integrated gate independently runs the whole
search and mutation suite over K. This is finite evidence over the ten
fixture apps. The generic app boundary becomes a compile-time K choice.
The retained Rust ABI only serves tests. The host keeps input histories,
returns slices and owns copies of published values. Replaying a long
prefix for every interactive step costs repeated work and memory.

## Pre-audit mutation schedule baseline

One run of `bash check.sh bench` on macOS 27.0.1 arm64 measured five
alternating optimized pairs. Each arm warmed up once and parsed the same
golden schedule, constructed a fresh model, executed all commands, emitted
and checked the exact trace and dropped the result 2,000 times. Times
are elapsed nanoseconds per batch. RSS is peak resident bytes for the
whole process from `/usr/bin/time -l`, including runtime and warmup.
The K wrapper allocates 4,096 words plus 2,048 output bytes per replay.
Rust step materializes intermediate responses and drops them. K mode 0
only materializes the requested trace. The samples compare that end
product on a shared machine. They do not establish interactive latency,
a memory bound or a replacement decision.

```csv
pair,order,rust_ns,k_ns,rust_peak_rss_bytes,k_peak_rss_bytes
1,rust-k,13988458,4320708,3014656,2260992
2,k-rust,13581042,4462750,2965504,2260992
3,rust-k,13930708,4314583,2932736,2277376
4,k-rust,13032167,4310166,2965504,2277376
5,rust-k,13459084,4372416,2949120,2277376
```

## Changes after independent review

The audit refuted the ownership claim for the original adapter. The
new session code stages one operation at a time in a transaction buffer.
K stores all linked state, counters, committed history and durable data
in an opaque loan between calls. A short output buffer is detected
before committing any words. K never needs a history prefix to evaluate
the next input. It still copies the live region for staging. The earlier
timing samples measure the batch interface before these changes. I did
not repeat the timing run.

A separate K app now supplies initial state, durable keys, proposal and
laws at join time. The Echo oracle and provider exercise key 7, a source
at file 9 and independent ordering domains. The Rust ABI remains a test
adapter for fixtures. Generic serde remains a protocol gap. The test
adapter has no serde dependency. K accepts positional JSON, extension
fields and alternate unit tags. Skipping nested extension values uses an
explicit stack, keeping the parser nonrecursive.

The original Wasm run against the new vectors reported
`AssertionError [ERR_ASSERTION]: status 225` with `49 !== 0`. Continuing
that comparison reproduced two status 44 failures, the twelve status
48 failures and one new nested-extension failure. In the first carrier
comparison the reference returned UnknownCapability and the adapter
returned Accepted. A first streaming observation decode failed with
"Truncated record" because the last blank line was treated as a request.
Trimming the envelope before parsing the request body fixed it.
A generator failure on a form feed ("Invalid control character") was
fixed by encoding Unicode escapes as JSON before decoding. A first
session test hit LSR0010 for mixed operator precedence. The test now
parenthesizes the status shift. A first test-only fault injection hit
`AssertionError: ('session', ...)` because the function locator counted
two public bodies. The fault module now makes the library functions
private and exports only its distinct session entry.

A lookup of macosx26.5 via xcrun failed with "SDK ... cannot be located".
The harness honors SDKROOT and can also locate that SDK using the
package receipt. The first git archive command ran below the repository
root and produced an empty directory. Exporting the crate tree from
the repository root worked. The standalone builds used an exported
crate with the Rust tree and lane variables unset. The full check used
the same export from another working directory, separate empty target
and cache directories, and an explicit reference root.

The post-audit build approved 1,126 of 2,438 sites, leaving 827 bounds,
484 overflow and one division check at runtime. The verifier lists 23
of 140 functions as fully verified. It reports a successful Lean
certificate for the approved checks. Plain restore now reads the saved
world directly. It eliminates intermediate decode space. The all-shorter
loan sweep consequently covers 33,598 refusals for the same sixteen
cases. External checkpoint validation is unchanged. The audit response
lists the new witnesses and the limitations of the integrated evidence.

## Second and final audit

### Reproduction

The round-two baseline was d45a2a5d3. With the new ignored-string
cases from d22b3978b the old Wasm reader reported
`AssertionError [ERR_ASSERTION]: status 308` with 48 instead of 0.
Continuing the comparison showed all twenty differing. The report gave
only four whole inputs and one partial input. I expanded that fifth case
using the expected owner hash and reconstructed the other fifteen. The
expected results all come from the pinned Rust library and serde_json.
The change in 58d7e5a8f keeps the checked escape decoder for materialized
strings. For discarded text the parser accepts each four-digit code
unit independently. This also avoids allocating decoded escape bytes.

Under Cargo 1.100.1 the first native probe stopped with
`error[E0463]: can't find crate for serde which exact_model depends on`.
The reference and integrated manifests now come from separate Cargo
builds with JSON output. Each rustc invocation uses the artifacts from
the corresponding build. Neither the old target layout nor the old
compiler pin file is needed. On this host the compiler identified by
the environment has a different binary digest from the reviewer's.
The clean run saved its actual hash and both Rust tool versions.

The maximum-namespace probe reproduced
`Checkpoint identity range is exhausted; start a new session namespace.`
at the adapter unwrap. The initial probe itself also failed at
`Option::unwrap()` when it split a hex image before decoding it. The
corrected probe decodes before adjusting the header and re-encodes it
before calling the real parser. Its first standalone compile lacked a
local hex helper (E0425). The probe now uses Rust's byte formatting.
Before the map change, two new Overlap observations differed even
though both sides returned success. The final probe compares all 40
counter combinations, the maximum namespace and eleven carrier cases
with the same source on both sides.

### Changes and limits

The saved world in K scratch is the typed return value. Text validation
applies at external decode. Reading these rows removed a panic on valid
release-mode consumption. The adapter still routes restore-from inputs
through text. The range exercise starts from decodable checkpoints and
compares the resulting observations and consumed images. It does not
establish a typed round trip of an exhausted checkpoint. The caller must
still arrange unique namespaces. The maps now use unsigned key order,
including replacement when issuance reaches an existing key. The
outbox, releases and held queue have distinct ordering contracts.

The fresh export produced 239 schedule and state comparisons, 395 JSON
and identity comparisons and 77 codec comparisons. Three groups of
237 passed optimized native, ASan and UBSan, and Pilot. The Wasm module
matched the same corpus and the incremental path matched 223 sessions
over 2,492 steps. An independent provider added eight Echo vectors.
Search again reached 7,589 states over 45,652 transitions. These are
finite differential results. The Lean certificate covers 1,127 of
2,452 sites. The residuals are 832 bounds checks, 489 arithmetic checks,
three call preconditions and one divisor check. Verification marked
24 of 141 functions fully proved. The verifier's progress summary also
reports one counterexample with no entry diagnostic or certification
error. No whole-program proof is claimed.

For isolated mutation testing I exported the committed crate from the
repository root. The first archive command issued from the subdirectory
produced an empty tree and file-not-found errors. Those attempts seeded
nothing. The successful runs used three workers per file and the default
seed. The corpus for the JSON reader and fifteen other files had 690
vectors. The last three files used 698 including the wrap cases. The
new committed corpus has 711. The clean check regenerates the vector
bytes before accepting evidence. The mutation harness also executes
the private loan tests. Some edits that preserved public output still
read past a delimited field or changed staging after a failed allocation.
Tests with adjacent valid bytes and exact-size loans expose those edits.
The mutation list records every initial survivor, including repeated
operators on the verdict line. None of these sample counts are included
in the fixed mutation totals.

## Compiler updates 6 and 7

The unchanged gate passed on 3214567e after the merge at e8e8008207.
The Lean site count changed from 1,127 to 1,153 approvals out of 2,452.
Commit 3bb1a43553 records the regenerated baseline. No compiler,
dependency or oracle source changed.

### Ownership

The protocol adapter used to merge read sets with Rust BTreeMap and
route typed key operations through JSON. A read loan now lasts from
Reads::new to finish. K owns lookup, uniqueness, key order and capacity
checks across repeated gets and proposals. A failing app still contributes
its reads. The adapter imports the original State and exports the result
once. It packs borrowed paths and slot lists directly for K. The linked
rows have one definition in the joined K store. No new shared flat record
is needed. A caller still owns the public Rust argument and result types.

Using a private named predicate works for a closed set. The two-line
visitor in repro/visitor.lsrk fails with LSR0105, "function parameters
require a private function. Export a wrapper with a concrete target".
The unknown serializer, deserializer or Rust App is selected downstream.
The public ABI needs a borrowed callback context with a checked lifetime.
A host implementation of those generic visitors would retain the very
Rust bodies being measured. Six concrete JSON codecs stay at rung 2.
Protocol remains partial, covering 545 assigned lines as one file.

### Failures found while testing

Rust E0502 on the first read adapter was a simultaneous borrow in
resize. Computing the size before borrowing the vector fixed it.
The Wasm packed-row control caught three bytes of row storage escaping
as text on child construction. Mode 15 now returns its typed result
only. The first fault-skip experiment targeted mode 1 and never reached
the fault binding. The integrated test sets its selector after opening.
The check now requires an observed mode 2 skip and a failing test.

A maximum-namespace image could be consumed but the adapter then
panicked on "session mode 2 restore-from" with status 44. The original
Rust library returned a response. This supersedes the previous audit's
restore limitation. Typed adoption now copies the mutable work and
request lists in K, including each request's ticket and completion
lists. The input record stays immutable. The typed history query also
avoids decoding that exhausted image again. External text continues
to reject the same counters. The new comparison includes observations,
history and a subsequent drain for ten fixtures at zero, maximum minus
one and maximum. This exercises release arithmetic. It gives no authority
to reuse a namespace or pass untrusted links into a typed call.

### Evidence boundaries

Each native generated mode receives one million seeded attempts.
The suite includes corrupt UTF-8, wrong types, integer boundaries,
short inputs, long paths and deep ignored JSON. It compares acceptance
and the public result, including the full model diagnostic on version
2 inputs. For serde_json the K rejection is a single protocol error.
Live command checks compare observations and trace on success. The
generator tests samples, with repeated inputs possible. The three-arm
and Wasm vectors are separate, smaller suites. There are no floating
point parameters. Skip experiments instrument a disposable copy of
the generated bindings. The control requires the expected calls and
identical bytes. Each skip must be reached and change the result or
fail the integrated test. Exact test names and complete entry reports
are required on all three arms.

### Mutations, retained samples and proof limits

The four edited implementations received 40 kmutate trials each with
the default seed, the 711 committed vectors and the private row checks.
The first export command for the last pair was issued from the model
subdirectory, produced no files and failed to find session.lsrk. I
re-exported from the repository root. The sweeps used at most three
workers and a 90 second timeout. Of 160 trials, 141 were initially
refused. The 19 survivors went through another Wasm build with the new
witnesses. Eighteen now fail assertions, including the short scratch
case that traps on an out-of-bounds copy. The first detach failure test
left a nonzero link in the mock header. A later allocation masked the
mutation by reinstating the original error. Separating the two inputs
made it observable. At recovery.lsrk line 67 the preceding equality
branch already breaks the loop. Changing greater than to greater than or
equal is equivalent. This is the sole waiver and is excluded from the
refusal count. The per-file table retains 168 earlier samples under
378c10b8 and separately marks 16 historical samples as superseded.
The fixed gate adds four typed Wasm mutants for read publication,
preflight, slot agreement and checkpoint adoption.

Lean certified 1,189 of 2,532 sites with the same build counts on both
targets. The remaining 1,343 checks consist of 861 bounds, 478 arithmetic,
three call preconditions and one divisor check. Verification reports
24 of 143 functions fully verified. The progress section reports 1,583
potential checks and one counterexample without a location. The entry
diagnostics and certification errors are empty. The green certificate
covers only the approved checks.

### Updated batch timings

The same paired batch on 3214567e and Rust 1.100.1 ran on the shared
machine alongside the mutation sweep. Each sample again checked the
golden trace for all 2,000 executions. Peak RSS includes the runtime.
These are raw measurements of the batch path only.

```csv
pair,order,rust_ns,k_ns,rust_peak_rss_bytes,k_peak_rss_bytes
1,rust-k,16369667,4541542,2981888,2277376
2,k-rust,15796792,5836708,3014656,2277376
3,rust-k,16382625,5633958,3014656,2277376
4,k-rust,16634000,4609959,3031040,2277376
5,rust-k,18022041,5672792,2981888,2310144
```

## Round 3 independent review

The review confirmed the file accounting. It identified a low
surrogate endpoint missing from the corpus and showed that the
operation skip test conflated lookup with fixture setup. The earlier
round's remaining fixed loan limit also needed a real reproduction.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) maps each finding to its checks.

### Reproduction and failure semantics

The review's lone escaped DFFF is a decoded row segment. It must fail
despite valid hex syntax. In an ignored extension the same escape is
permitted. The original reader already made this distinction. I kept
the old corpus byte for byte and added the 35 Rust answers separately.
The unmodified module agreed. Weakening the inclusive check now fails
in Wasm. The same holds for the upper bound on the second unit, hair
space and request operation ceiling. The generated mode 16 stream also
covers both sides of the surrogate ranges and a 2 MiB segment. Among
all 17,000,000 native attempts, 8,824,936 were accepted and 8,175,064
refused. The release comparison uses the pinned Rust profile's wrapping
counter behavior. The port makes no claim for a Rust build that enables
checked counter overflow.

For N5 the unmodified Rust Drain returned a response. Reserving the
unreachable tail of the K live region before the same step produced
the earlier panic at 8,388,608 words. The adapter now retries with
16,777,216 and compares the response byte for byte. The growth helper
also handles the final doubling to u32::MAX. It cannot make a single
slice larger than that or prevent system allocation failure. The padded
test avoids spending quadratic time reaching the old limit by growing
a long, otherwise irrelevant history.

The initial method inventory missed four InstanceKey methods because
the included block had no indentation. Indenting the block in the
generated workspace allowed the inventory to match all 36 bracketed
probes. A method skip changes just one dynamically numbered call.
Separate equal-output controls substitute a reference line for an
entire probe. AF1 and AF2 instead compile the auditor's substitutions
in the disposable adapter itself. Rebuilding the untouched body after
each fault keeps those substitutions independent.

### Costs and scope of the sweeps

The first attempt to reuse a Wasm binary failed the unchanged control
before seeding any faults. kmutate runs its two unchanged commands in
separate copies. The complete command now builds a missing binary and
reuses a fast-stage build in the same mutant copy. The new byte tests
first hit LSR0002 because out is reserved. Renaming that local resolved
it. Exact columns for repeated comparisons came from the seeded fault
order. Replaying the surviving edits gave 25 assertion failures and
no timeout. The loader verifies hashes of the joined K inputs, the
committed vector files, test scripts and per-file result tables. The
initial sample and the strengthened replay have separate hash records.
The previous samples remain attributed to their original runs.

The raw byte cases include adjacent continuation bytes outside the
declared span. Another case checks that a plus sign after an empty
numeric field cannot be consumed. Whitespace classification is checked
against char::is_whitespace for every scalar from the pinned toolchain.
The independent build ran without RUST_TREE. The Wasm file agreed byte
for byte with the full build. No vendored base copy or external Exact3
implementation is present.

## Shared model values for Apple

The engine API reexports three model types used across six Apple files.
Those files total 2,796 lines once, even though each type has a row in
[SEAMS.tsv](SEAMS.tsv). The Apple notice id is a separate counter. In
app_modules.rs the Start callback takes both that id and the session,
generation and owner from the engine's CapabilityInfo. In the same
file a local Ticket alias means the engine capability. A model Ticket
is only its u64 number. Keeping that distinction lets an importer copy
metadata without manufacturing a credential or replacing the original
capability in a pending call.

The private EaCapabilityInfo record in the engine API has the same six
fields as ModelCapabilityInfo. They are separate declarations. An
importer can copy fields with model_info_set and keep its original
engine capability. Both public records are defined once in
[model_protocol.lsrk](shared/model_protocol.lsrk). A separate scratch
consumer imported just that file with RUST_TREE unset. Its Notice
stored id 438 and ticket 1, preserved the engine fields and distinguished
CommitRefused from Accepted. It passed the three test builds. This
smoke test is outside the committed test count.

The [native comparison](oracle/shared.rs) opens all ten fixtures at
three session numbers and both press modes. For each setup step and
each command in the subsequent reload, suspension, end and restore
sequence, it compares five ticket lookups with Rust. The 3,480 views
included 468 hits across all four kind and recovery combinations.
Of those hits, 162 had an earlier session and 216 had an earlier
generation. These counts can overlap. Replacing the issuing fields
with the latest observation would silently change retained metadata.
The read functions require the matching private session layout. The
seal alone cannot validate untrusted bytes. No Apple adoption or
additional Rust coverage follows from this publication.

The first protocol sweep caught 40 of 40. The first session view sweep
caught 38 of 40. Skipping the minimum length check survived because the
63-word case could still read the seal. The new test uses a one-word
buffer and also accepts an exact 64-word header. The second survivor
changed a greater-than comparison with u32::MAX to greater-than-or-equal.
Both versions rejected that value in the subsequent tag check. The
reader now compares the wide word directly with the last verdict before
narrowing. Both final 40-fault samples were refused by the Wasm stage,
with no timeout. The [manifest](shared/sweeps.json) records the compiler,
inputs and raw result digests. The importing client with both modules
has 86 of 109 sites approved by Lean on native and Wasm. Its 23 remaining
checks run at runtime. This count includes the tests and is separate
from the joined model library.

The public visitor reproducer still fails with LSR0105 on 3214567e.
Publishing concrete observations leaves the open serializer, visitor
and provider problem unchanged.
