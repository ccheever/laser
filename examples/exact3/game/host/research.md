# Game host port study

## Round 3 on 3214567e

[observed] The audit reproduced all counts from the previous Linux run
on Darwin arm64 once the profile array expansion was fixed. Bash 3.2
treated the empty debug array as unset. My local Bash is 5.2. The
optional expansion now supplies zero debug arguments and one release
argument. The integrated generator independently enumerates the stock
constants. Keeping the stock audio declarations fails before compilation.
Audio stays partial at rung 2 because integrated callers consume constants.

[observed] A skip guard alone missed the case where Rust called the
binding and ignored the answer. Perturbing one output at a time detected
a discarded write plan. The first attempt to perturb gh_peek revealed
that the stopped-run probe never checked the first batch. An assertion
on the post and stamp now detects that change. For each binding the
test also injects a Rust substitute for a single known answer and checks
that it breaks the dependency test. Sixteen public probes run against
both crates. The dependency controls include all 37 normal runtime
entries. The five fixture-only and two internal operations and the
audio comparison accessor are outside that count.

[observed] A bounded queue still takes unbounded input slices. The
generated binding converts lengths to u32 before invoking K. For a
post, envelope or write, sending at most one byte over the Rust limit
allows K to make the original decision, including error precedence.
This preserves the post pool and latch on failure. Long publication
names are already valid UTF-8. K formats a first span and the suffix.
The adapter splices any remaining publication bytes at the boundary.
Anchor projection and lookup use ordered batches of 4,096 rows. Pixel
readback checks the last, possibly partial span before any complete one.

K parses long origin marks in successive character-aligned spans.
Recognized words are only four bytes. A prefix, word and terminator fit
in 13 bytes. A mark that is still open after a full first span can only
be unknown. The next K call can return device on a delimiter, request
another span, or restore the original unmarked string at end of input.
There is no combined u32 offset. The adapter borrows the suffix from the
current span's starting point. The repeated K calls allocate no storage.

[observed] In a supplementary Linux x86-64 experiment I linked the same
Rust client once per crate against the release artifacts. A private
anonymous mapping of 2^32 + 17 bytes held an origin prefix, zero fill,
then a terminator and the four bytes of “tail”. Both readers returned
Device and offset 4,294,967,309. Both rejected admission and restore,
accepted the large publication name with a short write, refused the
oversized write, and left the prefix intact on partial BGRA refusal.
Both accepted the aligned RGBA prefix. Outputs matched byte for byte.
This scratch experiment uses Linux mappings. The portable check crosses
the same splits with smaller allocations and also covers duplicate IDs,
a multibyte character straddling a split and the full long error string.

[observed] Lean approved 754/1195 sites on each suite target, 187/407
on the API, 254/554 on the comparison and 197/420 on the default-stack
test. The remaining runtime checks number 441, 220, 300 and 223.
The Rust answer digest and replay count are unchanged. K-only tests now
cover the finiteness mask, NUL delimiter and split-input protocol.

The mutation fast stage compares native K with the committed Rust answers.
A first implementation looked for a ledger mutation in the implementation
join and failed at “s[slot-1]=time”. The ledger is part of replay. That
fault now uses the full replay join. Isolated direct faults still require
a failure at the named test. Cached K faults include the compiler and
all shared inputs in their key. Historical sweeps retain separate input
manifests. See AUDIT-RESPONSE.md for the two new samples.

[observed] The four capability probes in repro/ still fail on this pin.
Shared concrete records and private function parameters do not encode
stored runtime-selected constructors, external mixer operations, generic
objects with arbitrary equality and destruction, or a JNI session's
installed shaper. These are the remaining limits of the four source rows.

## Compiler updates 6 and 7 at 3214567e

[observed] After merging 03cc742837 I first ran the unchanged check.
The 87 distinct tests, stock and integrated suites, nine integrated
mutations and 56 K mutations passed. Lean approvals rose on every build.

| Build | Before update | Same source on 3214567e | Revised source on 3214567e | Revised residual |
| --- | ---: | ---: | ---: | ---: |
| Native and Wasm suite, each | 688/1123 | 695/1123 | 724/1164 | 440 |
| Native API | 171/381 | 174/381 | 183/402 | 219 |
| Native comparison | 239/528 | 241/528 | 250/549 | 299 |
| Wasm stack probe | 181/394 | 184/394 | 193/415 | 222 |

[observed] The new shared record shapes cover the API's concrete data.
The port already keeps a single K definition of each shared type and
uses compiler-generated Rust bindings. The join also provides private
helpers and the per-test call graphs for mutation isolation. The new
audio limits and write plan each have one public record definition
beside their constructor. No duplicate K definitions were needed.

K now supplies all 18 public numeric constants for the private Rust
client. This includes the six portable declarations in audio.rs. The
adapter generator replaces only literal constant values at build time.
The two constant clients compare the entire public set. The native
comparison also calls gh_audio_limits and checks its fields against the
stock Rust names. The remaining audio surface consists of two open
platform interfaces.

[observed] gh_write_plan now selects identity and decides whether to
invoke the writer in one K call. The Rust client supplies only the result
of comparing the previous foreign object with the candidate. A writer
can capture arbitrary application state. Its invocation, the stored
value, equality and destructor remain in the Rust client. K owns staging,
growth, refusal, invalidation, the commit decision and sequence.

[observed] The four examples in repro/ fail on this compiler. A
Registered constructor and an OsTextBridge shaper cannot be stored
in a record. An exported audio operation parameter gets LSR0105. The
generic field record is rejected on its declaration. A closed callback
set cannot express operations supplied later by applications or JNI.
Numeric Copy rows would also lose the ownership and lifetime semantics
of an arbitrary S. No source file was newly classified complete.

[observed] Base 007 replaces the pre-snapshot text module. The only
local additions to the old file were two tests. Both moved to the host
suite. The 48 replay groups now run without the base tests duplicated.
The 41 direct tests include both base tests and the two new host tests.
The version 2 report must show every named test passed in a complete
entry with all three arms. All 89 distinct tests passed on Wasm too.
Regenerating the Rust answers left the committed corpus unchanged.

[observed] One million iterations with seed 0x871fed54 compared all
seven byte and text entry points. 548,812 restores succeeded. For the
rest we compared the refusal text. Malformed UTF-8 cannot be passed to
a Rust str, so 966,606 invalid inputs also checked the byte boundary
against Rust UTF-8 validation. A further 203 special float inputs cover
both signs of zero, both infinities, NaN and signed subnormals at each
parameter. NaNs compare by class and other values by bits. These are
native comparisons. The portable suite replays the separate committed
corpus from the unmodified crate.

[observed] The new mutation sweep covered only audio and record.
It rejected 12 of 12 and 38 of 40 changes respectively. The two
surviving record changes assign a capacity equal to the old value.
[mutation-survey.tsv](mutation-survey.tsv) records the compiler pin for
each file. Eight unchanged implementation files retain their previous
sample and the corresponding tests and replay inputs. The survey is
separate from the hand-seeded mutations rerun by check.sh.

[observed] The two clients agreed on all 18 constants. For the skip
check a separate build instruments the generated Rust binding at the
entry to each ordinary host operation. The instrumented entry returns
a distinctive error before it can call K. A probe must see that error.
The fault-only helpers, two internal record helpers and the standalone
audio constant accessor have no ordinary runtime adapter call. As a
control I restored the stock implementation of Origin::read in a
disposable copy. All eleven output probes still passed. The skip check
failed at gh_origin as required. The extra build never replaces the
bindings used in the ordinary Cargo and mutation checks.

## Final audit at 378c10b8

[observed] The reference marks the corners [1, 1, 1] and [−1, −1, 0]
visible with an identity projection. Changing the bottom-right matrix
element to 1.0000001e-5 and scaling the corners by the same value gives
the same depth, screen position and visibility. The replay now moves
one coordinate at a time across all six bounds for both matrices. The
first audit cases only protected the lower depth bound.

[observed] The Rust answering pass processed 13,358 fixture operations
and 965 supplemental operations. Coalescing left 11,965 operations in
2,226 scripts. All 48 groups, 37 direct tests and two base tests passed
optimized native, ASan/UBSan, Pilot and Wasm. The separate default-stack
compaction probe passed. Lean approved 688 of 1,123 suite sites on each
target, 171 of 381 API sites, 239 of 528 comparison sites and 181 of 394
stack probe sites. The remaining 435, 210, 289 and 213 checks respectively
stay in place at runtime.

[observed] Compiler update 2 allowed gh_get to use table.count as the
loop end directly. gh_eq now checks length before calling eq_at with a
slice needle. The origin prefix, unequal lengths and different bytes at
equal length are covered. The separate kmutate survey found 47 survivors
in 319 samples. New vectors and direct tests refused 31 of those.
See mutation-survivors.tsv for the 16 equivalent changes and
AUDIT-RESPONSE.md for the procedure. The coverage table counts 4,953
newlines across all 18 Rust files. Earlier runs below are historical.

## Audit revision at dc92ac9b

[observed] These results supersede the experiments below. Five source
files are complete. All nine Rust test files are replayed. The adapter
still supplies PartialEq and storage for a foreign field object, so the
record row is partial. The lib row retains the Rust host boundary,
including registration, world dispatch, device reexports and actual frame
and timing types. The earlier placeholder frame records had no runtime
users and were removed. The two platform-only modules stay untouched.

The original collector missed four mutations on an empty origin word,
a 65th focus gain, zero depth and an infinite inset. The refreshed
corpus has 13,358 observed plus 752 additional operations. Sorting
and coalescing leaves 11,754 operations in 2,015 scripts. All 48 groups
agree with the unmodified crate on optimized native, sanitizer and Pilot.
Together with 28 direct tests and two shared base tests, 78 passed
on Wasm. All 51 K mutations were refused. Nine separate integrated
mutation checks relink the Rust client against changed archives,
covering the four misses and five further gaps in the original host
and mount suites. These runs overlap in behavior.

Both Rust builds use the version from the reference toolchain file
and the original dev and release profiles. Each passed 125 host and
123 mount tests in debug, 73 host and 102 mount in release. The hourly
ignores are unchanged. Each passed 10 additional API checks. The K API
archive loaded at runtime is the one built in the first stage. The
Rust mutation fixtures supply changed parameters to shared routines.
There is no second library with hidden K source. Lean approved 172 of
382 API sites, 240 of 529 supplemental comparison sites and 610 of
1,034 suite sites on each target. Residual counts are 210, 289 and
424 respectively. The stack probe has 182 approvals and 213 residuals.

[observed] Before the adapter repair a tick panic left one Rc reference
where the stock queue retained two. A drop guard now restores every
loan until K releases the completed prefix. A new probe verifies both
tick and stop panics followed by release and retry. The record adapter
now asks K for the identity decision and follows the K invalidation flag
to release generic storage immediately. The whole mutation fails even
with the ordinary equality operation left intact.

The compactor uses a 65-byte slot map. Insertion order is also physical
post order, so leftward copying in that order cannot overwrite a future
source. Only the delivery index needs remapping. The original Wasm suite
needed extra stack even for some library calls. The new isolated probe
compacts a maximum-size post pool on the default stack. Initially I passed
four scalar buffer arguments to Wasm and got "queue compaction status 1
result 0". The three-argument export takes pointers to two slice descriptors
and to the result byte. Supplying those descriptors fixed the probe.
The complete suite still requests 4 MiB for large fixture buffers.

Limits include fixed queue backing storage even when empty, a full
65,536-byte staging allocation for a changed record, and conversion
of Rust anchors into five-word rows even for lookup. The comparison
does not measure allocation failures, all destructor interactions,
arbitrary callback behavior or Rust const evaluation. The benchmark
below predates these fixes. No new timing campaign was run.

## Original experiments

[observed] Placement guarded by the last valid numerator needs no u128.
The early exits also handle maximum elapsed time and future input. The first
two tests agreed on three native arms and Wasm, Lean approved 7 of 14 sites
including tests. Returning offset one on future input failed both.

The historical pre-steer trial used a shared release binary
and a seeded two-million-call loop including input generation, folding and
the generated ABI on the K path. Rust uses the unmodified optimized crate.
The third run per round repeated Rust. RSS is process high water from GNU
time. Neither kernel allocates. The original slice returned 5048506876636301777
on every run. Paired median K time was 15.12% slower, ordered changes
3 through 9 span −2.77% to +21.63%. Rust control median −3.77%.
These shared-host samples cannot establish parity.

```
round,Rust ns,K ns,control ns,Rust KiB,K KiB,control KiB
0,16149091,19771136,15539819,1920,1920,1920
1,20085040,18132164,15684322,1920,1920,1920
2,15228520,18522964,17656825,2048,2048,2048
3,15103162,18267340,15502288,2048,1920,2048
4,18467690,17955430,15402960,1920,2048,2048
5,15263195,18905107,15613248,1920,1920,1920
6,16930881,17879126,15068447,2048,2048,2048
7,15678070,18138356,15681116,1920,2048,2048
8,16029615,18306945,15338607,2048,1920,1920
9,15462653,17800667,15361622,2048,2048,2048
10,19138800,17783415,15616324,1920,2048,1920
```

## Rendering

[observed] The first differential run failed at seed 456, case 0.
Screen x returned bits 1063217661 instead of 1063217662. The emitted
C multiplied the normalized coordinate by a double literal. Binding
half, bias and thresholds to f32 fixed the mismatch. The same 10000
cases passed. Lean initially reported "function 15 failed Lean cutpoint
check, function 19 failed Lean cutpoint check" for gh_get and its caller.
Binding the table count before the loop fixed it. The 10-test build
approved 116/164 sites and retained 48 checks. The K table uses five
words per row in fixed storage. An undersized destination refuses
before writing. The open plan preserves the two attempts without
requiring a callable value. Platform opening remains external.

## Queue

[observed] The fixed_queue example shows a loan over caller storage.
A queue needs mutable reordering across calls. The initial K test allocated 66916
bytes per queue and sorted 65 indices instead of moving payloads. A
partial drain rebuilt the suffix in a second buffer. Its worst case
reserves much more stack than the Rust Vec. Live stamp accounting and
byte release matched 1011 traces (oracle/queue.rs), including stop and
retry, stable ties, reserved loss ahead of ordinary rows, restored work
and terminal failure. A released event uses a different full status.
The expanded tests passed 20/20 native three-arm checks and rejected
21 individual source changes. The test binary uses the interim device's
inline event representation. Other applications can supply an opaque
word and must manage external resources referred to by that word.

The first Wasm link with a live queue failed with "undefined symbol:
__multi3". The clamp guard proves age times rate fits so the multiplication
now uses explicit wrapping. The first large test then failed with
"RuntimeError: memory access out of bounds". The linker ignored the
equals form of --wasm-ld-arg. Supplying separate arguments allocates
a 4 MiB test stack and the same tests pass. See BLOCKERS.md in the lane
for the freestanding Arena failure. No Rust allocator was substituted.

## Collector after the rules change

[observed] The initial merge kept the starting compiler pin. The base snapshot at
ede7efbc supplies UTF-8 validation. vendor/base/text.lsrk is unchanged,
identified by the upstream commit because the snapshot has no numeric
release file. It replaces the local decoder. The compiler's portable
record limitation still requires a join. All shared host records now
live in types.lsrk. Under the host-file rule the platform traits in
audio.rs and text.rs stay untouched. Earlier protocol sketches were
removed. The test-only GPU device stays part of the Rust fixture.

The collector logs requests in scratch, separately from the answering
process. Inputs span all 125 test names including the seeded tests.
A second process links the unmodified host and includes the unmodified
presentation ledger to answer the calls. Equal scripts are coalesced
after answering. The device payload and publication field parameters
are opaque to host logic. Distinct event tokens preserve identity.
The caller supplies physical classification, field equality and writer
calls. The Rust host tests still enforce the actual types and payloads.

## Replay

[observed] All 125 test names supplied requests. The second pass
answered 13358 operations plus 644 additional operations. Deduplicating
identical streams gave 11648 operations in 1977 scripts. The initial
49 replay groups plus two base checks passed all three arms. Packing
repeated sequences of one to four bytes reduced the size of K literals.
K expands each group and checks the length before execution. The
stamp fixture's order is checked by matching output pairs from Rust,
including duplicate replies. No presentation or GPU work moves out
of the fixture. The device payload and publication key are represented
by identity. The comparison covers caller-visible behavior, not allocator
failure or the representation of arbitrary Rust destructors.

## Pre-audit evidence at dc92ac9b

[observed] The compiler update lets native files import flat public integer
records. It removes no join here. GhView and GhWorldAnchor use floats,
GhRun crosses function boundaries, and forcing the queue's private state
into public fields would expose its invariants. A one-field import gave
"public record fields require a fixed-width integer". The reproducer and
the Wasm arena diagnostics are in the lane's BLOCKERS.md. One source join
keeps a single declaration of each type and the same K on both targets.

The collector and integrated adapter use separate scratch copies. The
collector needs the original live callbacks to obtain physical predicates,
success, stop, refusal and publication chunks. A first attempt passed the
promoted-pixel test's local type to a logger and failed with "expected
view::ViewFacts, found promoted_pixel::view::ViewFacts". Rebuilding the
seven scalar facts fixed it. The answering process uses the original
library with no probes. Sorting the answered scripts by their bytes removes
process ID ordering. The same 1977 unique scripts now pack into 47 groups.
Each script is a sequence of typed operations with three u64 arguments,
lengths and the input and answer bytes. The replay compares counts, order,
terminal behavior, progress, remaining capacity and committed output.

Three-arm replay passed 49/49 and the direct tests passed 28/28. Two
unchanged base tests occur in both. The union of 75 tests also ran under
Node on Wasm. The linker initially reported "symbol exported via --export
not found: test_gh_clock_ends". The generated ABI prefixes each name
with laser_. A native library command used on Wasm also reported
"wasm32 builds produce a Wasm module, not native artifacts". The runner
now builds a Wasm module and checks each return status and result byte.
All 35 isolated source faults and eight vector faults produced a failed
K test. A compilation error alone cannot satisfy the mutation runner.

Lean approved 599/999 suite sites on each target, leaving 400 checked
at runtime. API, native comparison and adapter builds respectively
approved 173/360, 241/507 and 182/374 with 187, 266 and 192 residual.
Passing tests give evidence for the observed traces only. Float comparison
canonicalizes NaNs and makes no promise about their payloads. Queue
capacity and record growth use fixed backing storage. Rust allocator
failures, arbitrary caller panics, destructor order and large-thread
stack requirements are outside the replay.

The adapter retains the Rust type declarations, inline test modules,
unmodified host tests, mount crate and platform interfaces. Its binding
crate isolates generated unsafe calls. The original mutation fixtures
include three source modules with deliberately altered surroundings.
Their adapter includes use alternate K writer and pixel functions and
the fixture's faulty elapsed-period callback. Production placement always
calls gh_place. The queue's original debug hooks can perturb the K slot
order or repeat the visitor. Both profiles matched every stock test by
name and outcome. Host passed 125 debug and 73 release. Mount passed
123 debug and 102 release. Two debug and one release mount tests were
ignored by the hourly-test annotations. The run exercises runtime use,
including real callbacks. Rust const evaluation of factor, from_thermal
and WorldHaptic::new is lost in this adapter.

The K helpers gh_put, gh_copy and gh_eq replace little-endian writes,
slice copy and byte comparison. gh_sort and gh_keep implement stable
ordering and prefix release. gh_changed compares exact identities. K
handles the used device subset locally in gh_rgba_readback (format codes
0 and 2) and the two-step mask negotiation. The actual GPU reexports
and resources remain at the host. The projection buffer uses one row per
input and reports insufficient capacity before any write. The integrated
adapter also allocates temporary rows for lookup. Performance of that
conversion and the full host has not been measured.

## Single placement pair

[observed] The current check.sh bench runs oracle/measure.py once for
each implementation on the same seeded sequence, including input
generation and digest folding. K uses the generated native ABI. GNU time
measures peak process RSS in KiB. This supersedes the earlier trial.

| Implementation | Calls | Digest | Elapsed ns | Peak KiB |
| --- | ---: | ---: | ---: | ---: |
| Rust | 2000000 | 5048506876636301777 | 15785229 | 2176 |
| K | 2000000 | 5048506876636301777 | 19297443 | 2048 |

K took longer in this single sample. The shared machine and the short
runtime preclude a performance conclusion.
