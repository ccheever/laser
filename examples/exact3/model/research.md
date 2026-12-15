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
