# Verification replay study

[observed] One positional test covers a single dash, host names,
an option and a decoded NUL. The [196 comparisons](verify-comparison.json)
also exercise negative zero, underflow, exponent overflow, a surrogate
pair, trailing whitespace, several apparent string suffixes and
rollback after a successful first command. All three K arms agreed.
Both exported result paths were checked against Rust. The Wasm run
also checks short loans and guards at output capacity. The 32 directed
faults all failed. A separate seeded generator matched 1,000,000
commands, 359,447 accepted, and 32,259 multi-claim documents.

[observed] The private packet cursor makes rollback a single assignment.
The typed Rust result already has strings and arrays. The K adapter
currently serializes it and scans the document more than once.
The base JSON cursor supports 127 nested containers. The provider
produces shallow, compact data. Arbitrary deeper Value inputs and
outputs beyond the u32 packet range remain outside the comparison.
Session verification and waiting are foreign calls. The adapter still
allocates the two temporary spans, final packet and Rust result rows.

## Paired cost

[observed] Each [18-triple run](oracle/verify-timing.json) rotates all
six orders of the original optimized helper, its second invocation and
the K adapter, three times. The Rust path uses the shipping functions
with the session calls outside the clock for both arms. Samples include
allocations and decoding. The paired median change and percentile 95%
interval use 10,000 bootstrap resamples. Time is the median per batch
in ms. RSS is the highest process peak in bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 11,648 input commands | 1.601 | 1.899 | +23.48% [+6.29, +35.29] | 7,159,808 | 7,159,808 |
| 1,680 result documents | 0.876 | 4.560 | +323.29% [+174.92, +434.18] | 7,274,496 | 7,520,256 |

[observed] The second Rust run varied by +4.47% [−14.51, +20.36]
and +21.71% [−32.89, +71.78]. Keep Rust. These helper comparisons do
not establish the complete process cost or adoption parity.

[proposed] Profile conversion, the repeated key scans and string
allocation separately after integrating session results. Try a typed
loan from the session producer with argument slices and a cursor into
one bounded output. Keep the full-claim publication test. No language
change is needed for that trial. The lane disallows reviewers. The
three design seats remain open.

## Update decisions

[observed] The [provider comparison](update-comparison.json) includes
64 flag and environment combinations followed by 40 prescribed
completions. A trace assertion fails if the host gets a second request.
A long error forces the adapter to grow its result packet. The K tests
replay 156 requests and completions. The same assertions refused 32
directed changes to the selection, diagnostic and publication paths.

[observed] The separate live comparison parses all four inputs from
update_releases.rs. It calls the original handler through the public
operation table and the adapter with the same Request. The fourth
command uses an empty local origin with airgapped operation enabled.
After each pair the harness checks the returned values, exact messages,
diagnostics, next commands, artifacts and directory contents. A seeded
generator added one million offline requests with different flags and
trust-root paths. This varies argument combinations and paths. There
are only a few distinct refusal paths. It does not exercise online
catalog transport, installation or success with a real signed catalog.

[observed] Both arms of the [timing comparison](oracle/update-timing.json)
include host dispatch to the same instrumented providers. Environment
setup is outside the clock. Runs use the same rotating triples and
bootstrap method as verification. Times are median ms per batch and
RSS is peak bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 4,096 invalid flags or offline | 2.164 | 4.507 | +87.38% [+46.59, +305.39] | 7,176,192 | 7,061,504 |
| 9,216 requests with origin | 11.160 | 26.276 | +87.65% [+40.39, +126.88] | 7,438,336 | 7,372,800 |

[observed] The Rust repeat differed by +49.23% [−12.98, +491.72]
and +23.21% [−43.77, +110.10]. Process noise is large. The observed
RSS differences do not establish a memory advantage. Keep Rust.

[proposed] Profile the second lookup of a known id by the Rust
constructor and the two environment reads on invalid requests. The
effect tags make retries explicit. A direct K producer for the success
record would avoid the remaining Rust serialization. Recheck the
client and catalog ports when those land. No new syntax is needed.

## Revision selection and build explanations

[observed] The [comparison](why-comparison.json) checks 152 Rust
examples and 162 three-arm calls. Executable read requests and replies
are separate steps. The first differential trapped on an empty subject
because eq_at requires its entire operand to fit. The route now guards
lengths 1, 2 and 3 and replays the empty case along with the shortest
absolute, local and parent paths. The replay generator initially
placed a byte slice after two boolean arguments. The compiler refused
the swapped labels with LSR0109. Reordering the helper fixed that
harness error. All 24 directed changes were caught. The Wasm suite
through this group passed 2,886 calls.

[observed] Of one million generated Unix paths, Rust and K accepted
508,593 installed pins and routed 165,817 subjects to the build
provider under the generated flags. They checked UTF-8 only on the
last ordinary component. A trailing parent is different from a dot
or repeated separator. The 12 direct calls to the shipping entry
point and the adapter also agreed with and without app.contract,
a resolvable output directory and a valid toolchain pin. They cover
failure paths. Successful records in the helper comparison are typed
provider completions. The live receipt lookup remains in Rust.

[observed] The [timing run](oracle/why-timing.json) uses the same
18 rotating triples and 95% intervals. Revision samples use the same
in-memory executable loan, including padding boundaries. Routing
includes creation of the path and filename pair. Both display arms
start with the same typed build or failure. The adapter serializes
the record, calls the session and web K code and returns owned Rust
values. These figures omit I/O. Times are median ms per batch with
peak RSS in bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 4,352 revision queries | 0.603 | 1.457 | +110.94% [+60.49, +275.05] | 7,159,808 | 7,159,808 |
| 10,752 subject choices | 0.068 | 0.368 | +493.96% [+416.21, +584.37] | 7,012,352 | 7,077,888 |
| 4,352 building or refusal results | 28.134 | 105.867 | +314.79% [+143.70, +715.44] | 7,487,488 | 8,011,776 |

[observed] Rust repeat changes were −0.25% [−9.90, +35.83],
+0.90% [−3.61, +22.33] and +0.98% [−39.56, +87.73].
Keep Rust. In particular the original path branch can reuse its
borrowed subject. The comparison charges both implementations for
returning owned strings, which favors the experimental adapter.

[proposed] For the integrated profile, try a scalar route choice
with a borrowed subject and one immutable filename. Pass a shared
typed receipt directly from the web reader to the host writer to
remove the JSON round trip. Test the original error order before
judging the result. The current syntax supports both experiments.

## Setup, host probes and signing

[observed] On 335a4d45, the setup display comparison injected all
16 combinations of four independent provider facts, with and without
check mode. It used the four known host triples and four rejected
tags, including a target-only tag and one with a trailing NUL. The
Rust reference is the original setup body with explicit host facts
in place of operating system calls. The two live commands also used
the unmodified handler. Signing used the public Rust diagnostic.
The results agreed across 256 renderings, eight signing diagnostics
and two live invocations. The 256 host traces check request order,
paths and final facts independently. They model the expected effect
sequence. The Rust system calls were not instrumented.

[observed] The [setup study](setup-comparison.json) passed 520 cases
per arm. Native and Wasm approved 4,707 checks and retained 2,886.
The release suite passed 7,270 Wasm calls, including retries with
state snapshots. The first directed run stopped on an ambiguous
mutation string matching both unavailable messages. The setup
probe now matches the literal at the start of a display fragment.
The rerun rejected all 32 directed changes.

[observed] In [18 rotating triples](oracle/setup-timing.json),
each process ran one implementation. Times are median ms per batch
and memory is peak process RSS in bytes. Intervals use paired median
changes with 10,000 resamples. The common executable links both
arms. These timings include typed output construction and exclude
SDK discovery. Signing measures the original diagnostic against
the adapter. Rendering measures the same explicit inputs as the
reference above.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 256 signing refusals | 0.132 | 0.173 | +30.93% [+12.27, +46.97] | 8,372,224 | 8,339,456 |
| 4,096 setup requests | 16.076 | 23.042 | +47.84% [+10.13, +58.50] | 8,683,520 | 8,404,992 |

[observed] Repeat Rust changes were −1.78% [−13.31, +13.75] and
+1.78% [−13.15, +45.04]. The probe samples the remote environment
once for the iOS choice. The original queries it per platform. Only
iOS uses that answer. Equivalence assumes stable environment variables
during the command. Rust still provides the Android SDK result and
the original operating system path services. The other build paths
still have their own Rust host detection. Retain shipping Rust.

[proposed] Profile passing a typed host and platform tag directly
between K modules. The current toolchain row requires converting
known tags to bytes and reading them again. A typed interface could
also avoid constructing and then parsing a refusal array. The new
shared records appear sufficient. Check binary size and live setup
cost before changing the provider interface.

## Local push admission

[observed] The original command validates a distribution profile
before checking for a missing path. With a pair it reads both files
before matching either error. The CLI now asks for both reads even
on a recovery failure. It emits the first error and makes no later
requests. On success it checks the typed pair before looking at
the check flag. This preserves refusal precedence. Both dispatches
use existing K providers. The temporary join selects the transitive
dependencies of del_evolution and ms_release_check. At this stage packing and
serde receipt decoding remained in Rust. The receipt study below
replaces the untagged enum and paired packet assembly. The 313-line typed loan
helper is vendored unchanged. The harness adjusts its crate import
when relocating it into the private adapter.

[observed] The first comparison failed at input 186. Serde included
PushReceipt in the diagnostic for an unrecognized document. Restoring
the original type name Receipt reproduced the message. The first
joined build also failed with mixed indentation. Delivery uses
two spaces per level and the CLI uses tabs. Normalizing only the
temporary join fixed it. The next build reported LSR0102 on
base_display and LSR0105 for mutable buffers. Added the provider
import and repeated edit for each mutable parameter.

[observed] All 194 initial requests agreed. The generated campaign
then failed on zero-based case 5. The API provider escaped U+3DC77
in the lowercased profile where rustc 1.100.1 printed the scalar
literally. Its private tc_escaped table has 1,809 transitions.
Rebuilding toolchain/api/oracle/escape.rs under the pinned Rust
toolchain produced exactly the module schema provider's 1,825
transitions. The CLI now joins tc_profile with a private tc_escaped
that calls ms_escape, omitting the outdated predicate. This is a
temporary local binding. Recheck both transition tables before
removing it when the API provider updates. The vendored files match
their upstream K sources byte for byte.

[observed] The [corrected comparison](push-comparison.json) matches
196 calls through the shipping handler, including explicit regression
cases on either side of U+3D000 and U+3FC40. All 1,000,000 generated
profile and flag cases agreed, including 666,666 invalid profiles
and 55,472 successful checks. The 456 replay and boundary tests
passed on three builds and rejected 33 directed mutations. The
expanded group passed 11,642 Wasm calls
including short buffers and malformed evolution extents. Native and
Wasm approved 5,171 sites and retained 3,139 checks. The published
fixture expects an older persisted-state message. K follows the
actual compatibility diagnostic. The fixture still blocks adoption.

[observed] In [18 rotating triples](oracle/push-timing.json), each
process used the same prepared files and typed inputs. The profile
batch covers validation, absent pairs and missing paths. The receipt
batch includes profile failures with paired arguments, two-file
checks for state and native releases, mixed types and read errors.
The shipping handler runs through the operation table. The adapter
runs directly, giving it a small dispatch advantage. The comparison
includes the same request path selection in both loops. Times are
median ms and peak RSS is in bytes. Intervals are 95% bootstrap
intervals for the paired change.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 1,472 profile requests | 1.114 | 6.320 | +181.53% [+26.16, +645.90] | 9,666,560 | 9,633,792 |
| 1,664 paired-path requests | 358.527 | 295.759 | −15.22% [−47.42, +14.14] | 10,469,376 | 9,961,472 |

[observed] Rust repeat changes were +2.97% [−48.40, +70.52] and
−21.90% [−37.25, +5.09]. The receipt result cannot establish parity
under this level of scheduling and I/O variation. Keep shipping Rust.

[proposed] Retain the canonical profile in private state through the
two reads to remove repeated parsing. Measure the same inputs with
the receipts already in memory to isolate the typed transfer and
the cost of constructing refusals. Repeat the integrated command
before deciding whether either change helps. A shared K tag and
a bounded byte loan suffice for that experiment.

## Offline symbolication

[observed] The [335a4d45 comparison](symbols-comparison.json)
matched 72 shipping handler calls including missing arguments,
nonexistent files, decode problems, both mismatches, repeated and
missing frame ordinals, empty bytecode stacks, absent and empty
symbol names, maximum integers and all three rollback reasons.
The resolver also matched 1,000,000 generated records including
415,403 successes and 584,597 refusals. Its Rust reference calls
Delivery and uses the shipping serialization and diagnostic code.
This does not test the file decoder on a million files.

[observed] The 213 request and result cases passed per arm. All
36 directed changes were refused. The release suite reached 12,924
Wasm calls, including short results, truncated tables, invalid
presence words, damaged lengths and unexpected replies. Native
and Wasm approved 5,311 sites with 3,185 residual checks. Site
extraction uses the original Delivery adapter. The Rust host still
decodes the input with serde. The CLI owns the read order and no
archive rows are lent until K asks. No control flow in K reopens
a file when scratch grows.

[observed] The [18 rotating triples](oracle/symbols-timing.json)
use identical records in the same executable, with preparation
outside the timer. The file loop uses the unmodified operation
table for Rust and direct calls for K. The resolver loop includes
the typed loan, adapter copies, result and diagnostic construction.
Times are median ms with 95% paired bootstrap intervals. RSS is
the largest process high water mark in bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 2,880 typed records | 4.213 | 7.355 | +165.46% [+68.03, +418.19] | 9,093,120 | 9,109,504 |
| 576 file requests | 89.689 | 105.976 | +0.92% [−34.79, +32.75] | 9,682,944 | 9,355,264 |

[observed] Rust repeat changes were +61.65% [−35.00, +166.21] and
+16.11% [−60.69, +57.22]. The machine was busy and the file results
cannot establish parity. The resolver regressed. Keep shipping Rust.

[proposed] Measure large archives with repeated offsets. The current
provider linearly scans the keys once per frame. Compare a sorted
index in Delivery including construction, storage, invalidation and
the cost of a single lookup. Before considering syntax changes, try
loaning the already validated location spans to avoid the clones in
the provider packet. The small archive runs give no evidence of a
language limit.

## Migration checklist and inventory

[observed] The [335a4d45 comparison](migration-comparison.json)
matched 48 direct calls to the shipping handler. All four flag
pairs ran on twelve targets. The cases include a default path,
empty workspaces, malformed manifests, unchanged and rewritten
Contract, a syntax error, mixed files, a late UTF-8 failure, a
130-level directory and missing or non-directory roots. A late
read failure suppresses all earlier checklist entries. Inventory
wins over the migration flag, including on a missing root.
The toolchain K module provides the policy and inventory. The
checklist literals are CLI data. No corresponding callable K
workspace walk or migration session was present in contract/cli.
Rust retains those services. This is partial source coverage.

[observed] The first build reported LSR0002 on the reserved name
project, then LSR0105 on the second mutating slice. Renamed the
binding and supplied separate edit markers. Native and Wasm approved
5,424 sites and retained 3,205 checks. All 50 cases passed per arm,
including direct private list failure and malformed issue probes.
The directed suite rejected 33 changes. The release suite passed
13,349 Wasm calls. Retry probes check both the progress words and
the committed prefix. A successful prefix is never replayed into a
second workspace operation.

[observed] All [18 rotating triples](oracle/migration-timing.json)
use the same setup and request list. Initial file creation is outside
the timer. Walks include all actual Contract operations. The other
batch includes the seven-item checklist and inventory precedence
with and without the second flag. Rust calls the operation table,
the adapter directly calls the replacement. Median times are ms,
intervals are 95% paired bootstrap intervals and RSS is the process
peak in bytes.

| Work per batch | Rust | K adapter | Paired change | Rust RSS | K RSS |
|---|---:|---:|---:|---:|---:|
| 2,304 without a walk | 10.915 | 38.189 | +259.38% [+164.40, +398.36] | 8,962,048 | 8,830,976 |
| 48 walk requests | 402.497 | 346.276 | +22.91% [−42.04, +81.47] | 14,221,312 | 14,139,392 |

[observed] Rust repeat changes were −2.65% [−59.71, +10.98] and
−36.61% [−52.98, +9.05]. Median process times and the median of
paired ratios can disagree under load. The walk result cannot
show parity. Retain shipping Rust.

[proposed] Profile the JSON round trip and second scan for inventory
count before changing K syntax. Ask the toolchain provider for its
table count alongside emission if the scan matters. Compare a
single cursor for both checklist forms with the current framed row
buffer. Keep ordered errors and retry behavior in both trials.

## Typed receipt storage

[observed] The [focused comparison](receipt-comparison.json) on 335a4d45
matched all 196 shipping push results and their traces, 25 document
cases, and 1,000,000 generated requests. Skipping either the selection
or the packet call, or replacing either answer after the call with a
different valid typed sample, changed 48 public results apiece.
The receipt replay matched 29 distinct pairs on optimized native,
sanitized native and Pilot. The Wasm driver also retries short loans.
The new independent client checks both bounds on either side of a
full header and first payload. A first attempt passed a read-only
slice to edit and failed with LSR0105. Separate fixed buffers passed.
An early archive build lost two cache entries during assembly. The
unchanged retry succeeded. A missing import of the document operation
in the private test was added before the final run.

[correctness] Input 4, `[]!`, originally produced “trailing characters
at line 1 column 3” instead of “data did not match any variant of
untagged enum Receipt”. The shipping decoder tests the first value
before checking EOF. Passing these as two separate completions lets K
preserve both errors in the correct order. The Rust conversion still
uses serde and the foreign delivery and native release decoders.
The CLI receipt record, tag selection, refusal precedence and packet
assembly are K. Keep release.rs partial.

[ergonomics] A single flat imported record and explicit mutable
destination worked for native and Wasm. The two payloads need different
length prefixes. K checks both extents before the first write. Allocation
and decoding of provider loans still cost three traversals of the JSON.
Avoid assuming parity until an integrated profile measures this cost.

[performance] The [paired rerun](oracle/receipt-timing.json) used 18
balanced triples of 1,664 receipt-bearing push requests. Median batches
were 161.015 ms for shipping Rust and 163.702 ms through K. The median
paired difference was +2.36% with a bootstrap 95% interval from
−10.11% to +15.94%. The repeated Rust control was −6.64% with an
interval from −11.55% to +12.54%. Peak RSS was 10,403,840 bytes
for Rust and 9,977,856 for the adapter. The earlier +19.47% result
predates the document error fix. Both comparisons are unresolved.
Keep shipping Rust.

## Host selection and provider effects

[observed] On 335a4d45 the original Rust selection functions and the
K consumer agreed on 128 cases with 600 steps covering all 18 tags.
The adapter only receives one request at a time. It preserves the
opaque metadata, core, install result and pin. Both bypassing K
and substituting another response changed every public answer
and every effect trace. See [the comparison](host-comparison.json).
These tests use mocked providers. They do not time a download.

[correctness] Explicit metadata skips the root probe. A stamp with
an explicit directory can still depend on the root commit. Failure
of a requested load propagates instead of choosing a default. The
initial sweep missed two false initial values. Testing the entire
start record caught all 40 changes. The wrapper refused 36 of 40.
The four surviving checks guard fixed positive lengths from Apple
stamp. The import failure on the earlier receipt test was corrected
before checking the combined shared clients.

[ergonomics] A single editable record lets the caller inspect a
terminal selection without passing a list of boolean results. The
FFI driver still reconstructs the short prefix on each call.
Compare retaining a typed row across requests during profiling.

[performance] The [host run](oracle/host-timing.json) used 18
balanced triples of 4,096 selections. Median Rust and adapter times
were 6.935 and 4.741 ms. The median paired change was −10.30%,
with a 95% bootstrap interval from −49.98% to +25.27%. The second
Rust arm varied by −3.95% (−61.66% to +67.80%). Peak RSS was
3,309,568 and 3,293,184 bytes. The measurements predate the unrelated
receipt correction. They do not establish parity. Keep shipping Rust.

## Build options and publication

[correctness] The [comparison](build-comparison.json) on 335a4d45
matched 266 inputs against the original build controller with
deterministic platform completions. It also called the real shipping
handler on the safe subset and on 1,000,000 generated web or Windows
plans. Of these 242,710 had no findings. The two original Rust
test bodies ran on the same SDK directory and web scenarios with
both implementations. The focused replay passed 379 per arm.
Counting lines with Python splitlines initially counted embedded
Unicode separators as records. Counting newline bytes gives 266.
The shared sweep refused all 40 changes. The client refused 38.
Escaping is immaterial for every fixed name used by these two calls.

[ownership] CLI K checks flag combinations, trims the identity,
decides platform and profile routing, requests the web publication,
handles completion phases and chooses measurement and SDK probes.
Rust continues to supply native packaging, toolchain and publication
services and typed envelopes. This advances the 30-line test file.
The 1,156-line implementation stays partial.

[ergonomics] A requires clause reading flags[9] gave LSR0107
because a contract cannot discard a checked read. Keep the length
precondition on the shared constructor. Validate the phase on the
public boundary and use the typed record for subsequent dispatch.

[performance] The [build run](oracle/build-timing.json) alternated
18 balanced triples. For 448 web plans, median batches took 0.332 ms
in Rust and 0.746 ms through K. Median paired overhead was +126.42%
with a 95% bootstrap interval of +104.32% to +163.54%. Peak RSS
was 8,814,592 and 9,011,200 bytes. For the 3,808 other requests,
medians were 2.676 and 8.450 ms, up 203.18% (+122.61% to +360.42%).
Peak RSS was 9,158,656 and 9,256,960 bytes. Repeated Rust controls
changed −6.09% and −13.97%. The deterministic services omit real
packaging time. Profile the scratch allocations and repeated profile
parsing on the integrated path. Keep shipping Rust.

## Step output

[ownership] K selects each field, quotes strings, writes an unsigned
duration, terminates the line and orders write and flush. The private
selector takes a named predicate. The caller lends a writable buffer
and the Apple stamp event fields. Retrying capacity issues no host
call. The adapter locks stderr, writes the requested line and flushes
even when the write fails.

[observed] The [comparison](step-comparison.json) matched all 51
events on normal and failing writers, including arbitrary optional
field combinations, control bytes, Unicode, long strings and the
largest unsigned duration. Skipping or replacing the K line changed
51 outputs each. The [combined check](../k-only.json) added three
boundary tests. The first scratch archive lost a cache blob and
passed unchanged on retry. The generated calls first failed with
LSR0108 for unnamed arguments. A manually written test for exact
capacity omitted the final newline. Splitting its probes isolated
the expected length error. The corrected tests passed.

[mutation] Of 38 shared changes, 30 were rejected by the tests.
After 134 seconds I stopped the isolated driver and executable for
the change from i+=1 to i+=0 on line 27. The predicate rejects
field 4 without a status. With a zero increment that loop repeats
forever. The tool classified the termination as a refusal. Count it
as a manual timeout. See scratch/events/m19-timeout.log. For the
seven surviving changes and the one live change out of 40 in the
consumer see ../mutation-survivors.tsv.

[performance] The [writer comparison](oracle/step-timing.json)
on 3214567e used 18 balanced triples of 13,056 writes to memory.
It excludes terminal latency. Median Rust and adapter batches took
3.681 and 54.733 ms. Median paired overhead was +1,418.40% with a
95% bootstrap interval from +345.36% to +4,036.32%. The Rust control
changed +0.16% (−66.24% to +304.01%). Maximum RSS was 2,703,360
and 2,752,512 bytes. The machine was heavily loaded. Recheck buffer
reuse, serialization and the three transitions across the ABI in the
integrated profile. Keep shipping Rust.

## Sign bundle

[observed] On 3214567e, [32 comparisons](sign-comparison.json)
of the original closure and K agreed on the command, ordered path
arguments and reply. These include non-UTF-8 path components, spaces,
arguments starting with a dash, signals, failed exits and launch
errors. The recorder only constructs a Command. Skipping or replacing
the request changed all 32 traces. Skipping or replacing the reply
changed 28 errors each. The four original successes stayed successful.
The shared sweep rejected 40 of 40 changes.

[correctness] The first client sweep missed the packet length guard,
its equality and an early update to a length field in private storage.
A scalar check now covers both sides of the maximum. A short buffer
check compares the unfilled length field. One early version read that
field in a destination one byte too short to contain it. The unchanged
copy failed. Guarding the test read fixed that case. The second sweep
caught 39 of 40. The remaining change disabled the length check at
the actual call. A native probe now supplies valid read-only anonymous
loans of lengths 4,294,967,199, 4,294,967,200, 4,294,967,201 and
4,294,967,295. Request zero does not read the loan. The four results
distinguish the boundary without copying four GiB.

[ergonomics] The caller keeps two path loans in native representation.
Only their indices cross the boundary. The private status predicates
dispatch typed completions. Inspect the two buffer conversions during
the integrated performance pass.

[performance] The [rerun](oracle/sign-timing.json) covers 18 balanced
triples of 4,096 recorded callbacks each. Median Rust and adapter
batches took 6.994 and 4.159 ms. The median of paired differences
was +29.10% (95% bootstrap interval −54.02% to +56.73%). These
statistics can have different signs on a loaded machine. The Rust
control moved −2.60% (−59.51% to +47.84%). Peak RSS was 2,916,352
and 3,014,656 bytes. This excludes process and signing time.
The result cannot establish parity. Keep Rust.

With the native boundary probe in the check, the final client sweep
rejected 40 of 40 mutations. The shared sweep also rejected 40 of 40.
The first joined check preceded the new length helper. The retained
run covers the revised implementation and the Update 7 entry checks.

## Android staging

[observed] On 3214567e, [192 cases](android-comparison.json) matched
the original build_android result, text, artifacts, errors and host
effect order through 1,064 packets. They cover all 20 tags. Skipping
the initial K decision or replacing it with another well-formed
profile state changed 168 answers and 120 effect traces each.
The oracle substitutes recorders at the filesystem, environment and
process operations on both sides. It never builds an actual package.

[correctness] The first draft used out as a parameter. The compiler
reported LSR0002 and then LSR0013 at out.len. The parameter is now
destination. A borrowed state at the Rust call gave E0308. The ABI
copies that record. The first harness omitted optional SDK slots and
panicked. All request slots now follow the CLI schema. The 312
distinct requests replay on all three test arms and Wasm.

The first client sweep missed five changes. Additional Wasm checks
inspect both state bits before publication, the exact 64-byte digest
region and the other permission value. They run in the focused sweep
and release check. Each final sweep rejected 39 of 40. Relaxing the
precondition to admit calls after termination or before step 1
cannot affect a legal call. See ../mutation-survivors.tsv. The
combined run used the first Wasm driver. The subsequent release run
includes all thirteen additional Wasm calls with the same K library.

[ergonomics] Passing a small state by value for rendering leaves the
mutating completion separate. Two fields represent the private stage
and the completed rename. Neither status can be inferred solely from
the existence of a temporary path.

[performance] The [18 rotating triples](oracle/android-timing.json)
measure batches of 3,072 recorded builds. Median Rust and adapter
times were 9.112 and 9.427 ms with maximum RSS of 7,634,944 and
7,536,640 bytes. The median paired change was +32.24% (95% bootstrap
interval −19.16% to +61.90%). The second Rust run moved −21.02%
(−45.17% to +18.72%). Real process and filesystem costs are outside
this comparison. Parity remains unresolved. Retain shipping Rust.

## Builder diagnostics

[observed] All [130 recorded examples](stderr-comparison.json) and
one million seeded comparisons agreed on 3214567e. Of the generated
streams 977,368 contained invalid UTF-8. The recorded set includes
empty messages, CR without LF, doubled CR, mixed separators, a NUL,
incomplete scalars, long suffixes and 1,800 consecutive invalid
bytes. Skipping K changed 127 answers. Three expected empty strings.
Replacing the completed result changed all 130. All 192 Android
comparisons still agreed, including the eight child failures.

[correctness] A line feed cannot be part of a multibyte scalar or a
continuation in a malformed sequence. Splitting there before decoding
therefore preserves replacement behavior even for a short last line.
A trailing bare CR remains data. K can borrow one contiguous suffix
instead of retaining a collection of per-line strings.

[performance] The [18 rotating triples](oracle/stderr-timing.json)
used batches of 2,080 tails. Median Rust and adapter times were 1.437
and 1.589 ms. Peak RSS reached 3,129,344 and 3,260,416 bytes. The
median paired change was +14.64% (95% bootstrap interval −48.80%
to +69.26%). Rust against itself moved −25.45% (−57.38% to +0.01%).
The adapter grows two buffers on long messages. Revisit their reuse
in the integrated pass. Parity is unresolved. Keep shipping Rust.

The shared sweep rejected all 40 sampled changes. The client
sweep rejected all seven possible changes with the release Wasm
driver, including calls with no scratch space.

## Migration file storage

[observed] On 3214567e all [48 command comparisons](files-comparison.json)
matched the shipping handler, including the mixed walk and the file
that could not be decoded. Six commands exercised indexed selection.
Skipping it or substituting another path changed all six results.
All 37 possible changes in the shared store were refused. The first
client sweep caught one of three. The other two excluded full stores
from the precondition. Tests now include zero remaining space in each
store independently and together. The rerun rejected all three.

[ergonomics] Binding a short mutable store slice to a local kept its
exclusive loan to the end of the block. LSR1003 rejected reuse for
the retry and prefix check. Passing the window in the call shortened
the loan. The real adapter retains the returned offsets across host
calls. A contiguous byte region limits aggregate path capacity to
the u32 ABI. Check this bound before shipment on large workspaces.

[performance] The [18 balanced triples](oracle/files-timing.json)
include stock CLI handler dispatch. The walk (48 calls) took 171.391
and 162.449 ms at the median, with max RSS of 14,106,624 and 14,073,856
bytes for Rust and the adapter. The median paired change was −10.15%
(95% bootstrap interval −29.75% to +1.94%). Rust against itself moved
−14.24% (−24.87% to +6.71%). The other 2,304 inventory and general
requests took 6.401 and 27.100 ms, with RSS of 8,994,816 and 8,863,744
bytes. Their paired change was +319.75% (+230.39% to +402.59%).
Rust against itself moved −8.74% (−22.69% to +0.25%). These latter
commands never walk a project. Measure packet construction separately
when optimizing the full CLI. Keep Rust.

## Release lane baseline

[observed] The inherited check failed to certify base_toml_position
when base_validate was imported. The release-only scratch join now
uses the CLI diagnostic assembler on position and diagnostic together.
No assertions were dropped. The joined K replay passed 2,799 tests on
three arms, with 6,449 approved and 3,726 residual sites. Wasm made
20,525 calls. The root join needs the same staging change.

For the baseline use the existing optimized argv and claims workloads.
Compare paired elapsed times and maximum process RSS, rotating a second
Rust run as a noise control. Include conversion and publication costs.
The inherited script also measures other commands. These observations
do not establish replacement parity.

## iOS command

[observed] Classification must precede the release refusal. A release
plan skips metadata but still reports a malformed override. The
classification used after stamping is the stamp service's own result.
The K controller reads those two loans separately. The harness exercised
48 calls and 234 transfers, including all the provider failure stages,
both signing environments, missing host metadata, multiple reasons,
quoted identifiers, a missing host and Unicode paths. After duplicate
transfers were removed, 221 exact-size and one-byte-short comparisons
passed across all three arms. The SDK parser, typed Apple classification,
product projection and stamping remain foreign. No signer runs in the
controlled oracle. This group does not replace Apple packaging.

[observed] The stock Cargo run had four CLI failures and two verifier
failures. The CLI fixture checks a different compatibility message and
the three macOS tests reach host-unavailable before source admission.
Verifier expected eight held and two unknown but got nine held and one
unknown, and the seeded notes case unwrapped None. Preserve those tests
and compare names and results in the overlay.

[observed] The first kmutate pass on ios.lsrk rejected 36 of 40.
Four changes survived on valid provider rows. Private tests now exercise
a missing member, nested arrays in an extra reason field, capacity
failure while decoding detail and a stamped completion carrying a
conflicting flavor. These check private failure and publication rules.

[observed] The 18 rotating triples in oracle/verify-timing.json gave
median Rust and K times of 1.181 and 1.429 ms for 11,648 argv inputs,
with peak RSS of 5,079,040 and 5,111,808 bytes. The paired change
interval spanned zero. For 1,680 claims the medians were 0.674 and
2.883 ms with peak RSS 5,242,880 and 5,406,720 bytes. The K claims
path includes JSON conversion and multiple scans. This is a regression
at the observed boundary. These samples predate the iOS adapter.

## macOS command

[observed] The host mode planner in vendor/toolchain also serves macOS.
K preserves the original flag precedence before probing the platform
and the distinction between an unavailable plan and an unavailable
build. The original handler and runtime adapter agreed on 64 scenarios,
113 steps, including an unsigned bundle, export, notary whitespace,
a maximum u64 disk image size and all three packaging error categories.
The 68 distinct packet cases passed the three-arm test. This comparison
uses a recording service for the build_artifacts call. Real signing and
notarization were not measured. The presentation case checks routing
to a borrowed mapper. It does not validate the mapper itself.

[observed] The macOS sweep initially left three changes. Adding a
development product brought the count to 65 calls and 116 steps.
An invalid phase exercises the input guard. The mode planner always
writes a nonempty success or a bounded refusal for the four host tags.
See mutation-survivors.tsv for the independent guard on this invariant.

[observed] Both stock and adapted runs of the original CLI and
exact-session-verify CLI tests had the same 200 named outcomes in the
first release-only comparison. All four original iOS tests passed.
The verifier exercised a real command via EXACT_VERIFY_TEST_BINARY.
Seven of its cases were ignored by Rust. None is counted as passed.

## Update success

[observed] The added K client uses the shared XcliProviderSuccess
record and the unchanged toolchain/client/update.lsrk. The caller
loans the three UTF-8 fields and scalar values. The K writer quotes
the strings with the base JSON codec and formats full-width unsigned
numbers. It returns the JSON plus the toolchain display string after
reserving space for both. Rust still reconstructs serde_json::Value
for the caller. The independent Rust oracle serialized Update and
called its text method for three statuses and seven clock combinations
including u64::MAX. All 21 vectors and the private invalid-field test
passed. This comparison does not exercise live signed updates.

[observed] An intermediate Cargo run consumed an adapter edited
after its K bindings had already been built. It stopped at E0433
(cannot find XcliProviderSuccess in k) and E0425 (cannot find function
xcli_update_success in module k). Regenerate bindings in the same run
as the adapter. Do not use that run as evidence.

## Current group comparison

[observed] The release join with manual, parse, catalog and fix passed
3,115 cases on all three arms. Both targets had 6,799 approvals and
3,777 residuals. The Wasm replay made 22,009 calls. The initial
measurements in the preceding sections are historical, including
the inherited comparison files. See evidence.json for the current
build. The original failures and reproduction steps are in REPORT.md.

[observed] Four controlled builds after changing the K reply showed
15 changed iOS displays, 20 macOS displays, six update displays and
24 changed provider selections. Four builds returning stock answers
after the same call removed all four effects. In the first draft the
macOS expectation used nonempty text, which selected three additional
presentation errors. Their text came from the borrowed admission
mapper. The current test compares the complete set of affected cases
using the recorded terminal operation. It also checks all other rows.
These controls cover the Apple handlers and both update adapter calls.
They do not show that every inherited adapter consumes every field.

[observed] The first macOS mutation command stopped before seeding
because XcliSignBundle was missing in the reduced join. After adding
that type the first 40 mutations left three survivors. The final
sweeps refused 40 iOS, 39 macOS and 38 update publication changes.
The initial update publication run reported two survivors. Both
changes leave the caller's result private on an insufficient output
loan. The three remaining equivalences are in mutation-survivors.tsv.

[observed] A separate join of 194 source paths using all landed
groups failed on the same imported position contract with the
unmodified lead driver. Reusing the failed directory triggered
the dg_reader.lsrk byte comparison because it had already been
assembled. Starting in an empty directory and applying the release
diagnostic staging in scratch gave 9,419 approvals and 5,014 residuals
on native and Wasm. This experiment leaves the lead driver unchanged.

[ownership] Dependency gaps are listed per file in REPORT.md. The
new toolchain writer is an unchanged copy of the client module.
The new Apple functions are local release controllers. The adapters
lend typed classification or product data to K and retain all process,
session and filesystem handles. Their synchronous call discipline
does not implement general transcript reentry or cancellation. A
private exact-size retry cannot demonstrate correctness after a
process dies during signing, packaging or rename. The inherited
adapters also have unchecked growth at large slice lengths. Wider
claims require testing chunking, platform behavior and those lifetimes.

## Update 7 follow-up

[observed] A clean pre-edit rerun on 3214567e reproduced 3,115 tests,
22,009 Wasm calls and 238 seeded refusals. Native and Wasm each
had 6,799 approvals and 3,777 residuals. The named stock failure
comparison held. Unchanged controller fault batches run on their
original joined dependency prefix. The new consumers have separate
file sweeps with hashes over their staged sources and vectors.

[observed] The Delivery adapter formerly collected a Vec of cloned
locations and another of copied IDs. It now borrows the IDs and
streams the selected provider table into K-owned columns. A numeric
table test originally passed an empty name, letting a change that
reserved name space on every table survive. A nonempty unused name
on numeric requests exposed the error. All 40 changes were then
refused in the fast stage. The 72 oracle transcripts were byte
identical. The focused run had 4,096 generated comparisons with
1,674 successes and 2,422 refusals. The full run had 1,000,000
comparisons with 415,403 successes and 584,597 refusals.

[observed] The release join passed 3,124 tests and 22,013 Wasm calls
with 6,816 approvals and 3,781 residuals on each target. The first
draft grouped two mutable slices after a single edit. LSR0105 and
LSR0107 required edit on both. The first cache reconstruction dropped
one trailing newline. A scratch check caught the hash mismatch and
the reconstruction now retains the original final newline.

## Verified catalog publication

[observed] Six unmodified Rust serializer and display pairs cover
empty, single and multiple releases, zero or several parts, a missing
version, withdrawal, u64 extremes and non-ASCII text. The two short
hashes must count Unicode scalars. A byte cut could split a scalar.
A 5,000-case focused run and 1,000,000 generated Rust comparisons
passed. The full join had 3,132 tests, 22,037 Wasm calls, 6,954
approvals and 3,787 residuals per target. All ten successful catalog
results changed when their K display was changed. The control that
returned the stock answer suppressed every such change.

[observed] The initial sweep refused 34 of 40. Six cursor and loan
changes survived on lines 25, 67 and 103. A header test now checks
exact and short JSON and display capacities independently. It also
retries a row at the committed cursor and checks that an invalid
cursor differs from a short append. The fast stage refused all 40.
The adapter borrows provider rows directly and the K writer retains
both publication cursors. The aggregate packet is still limited to
a single u32-sized transfer.

## Typed session traversal

[observed] The borrowed Value path avoids serializing every field in
the session outcome. This also removes the compact reader's nesting
limit for unrelated session fields. K chooses claims before properties,
requests each input, and rolls back the uncommitted command packet on
failure. The adapter constructs Next directly in the caller's list.
Both compact and typed paths remain tested. The focused run matched
196 fixtures, 5,000 generated input strings and 162 documents. The
full comparison matched 1,000,000 strings and 32,259 documents. The
group join ran 3,238 tests and 22,728 Wasm calls with 6,992 approvals
and 3,793 residuals on each target.

[observed] Two mutations forced the phase test on line 12 or 22 to
true, repeating the same step. I interrupted the stalled trial and
bounded the fixture transcript. The unchanged fixtures completed in
that budget. The next sweep refused 38 of 40 changes. Lines 31 and
41 still accepted a stricter length comparison. The focused capacity
regression now includes exact-fit explanation and command loans.

[observed] The exact-fit regression ran with the focused transfer
prefix. Its 107 tests passed and all 40 changes were refused. The
first whole comparison caught a mismatch. Stock exact-session-verify
had 23 passed, 3 failed and 7 ignored, while the adapter had 24 passed,
2 failed and 7 ignored. The additional stock failure was
a_handle_answers_at_once_and_wait_takes_the_receipt. At cli.rs:134:66
the program called Option::unwrap() on a None value. The harness
stopped at AssertionError on exact-session-verify. No result from the
failed comparison was substituted into evidence. A fresh stock run
passed that case. The underlying cause is unknown.

## Receipt lookup and BuildRecord

[ownership] The shared lookup record keeps the app, directory and
revision with one success or error handle. Rust supplies the OS
and web operations. It lends fields of the BuildRecord through the
session API type. The K writer now constructs the full record JSON
including ordered selections, input ranges, optional replacement
metadata and u64 values. This removes serde serialization of the
record from the adapter. The receiving exact-op ABI still requires a
Rust Value. The host converts the final K result into that type.

[observed] All 34 typed records passed including two additional
replacement-input cases. The 152 focused comparisons matched. A
5,000-record trial and 1,000,000 generated comparisons against the
Rust serializer matched. The build record sweep refused 40 of 40
in its first stage. The group join ran 3,274 tests on all three arms
and 23,064 Wasm calls. Lean approved 7,072 sites with 3,797 residuals
on each target. A scratch retry of the entire lead join required
the same diagnostic staging. All 198 source paths then built with
9,692 approvals and 5,034 residuals on native and Wasm.

[performance] In a second set of 18 rotating triples the typed replay
path had median 0.875 ms per 1,680 claims against 0.645 ms in Rust.
The paired overhead was 42.4 percent with a bootstrap interval from
33.7 to 54.3 percent. Peak RSS was 5,242,880 versus 5,226,496 bytes.
The earlier serialized path took 2.883 ms. Runs were separate under
different machine load. The unchanged argv conversion cost 1.472 ms
versus 1.199 ms in Rust, peak RSS 5,160,960 and 5,128,192 bytes. See
[the typed measurements](oracle/typed-verify-timing.json).

[limits] The release group has no floating-point parameters crossing
these new entry points. Clock inputs are strings. The existing verifier
suite includes negative zero, nonfinite spellings, exponent underflow,
overflow and generated bit patterns formatted by the Rust caller.
The compiler examples in repro/ show why the current host transfers
cannot carry an arbitrarily large native field directly. A segmented
protocol is still possible. No multi-gigabyte allocation was tested.

## Per-entry Rust substitutions

[method] The entry list is generated from every k::xcli_ call in
oracle/adapter. Repeated sites invoking the same binding count once.
A second link of each comparison driver selects a single entry per
process. Skip and wrong-return trials must reach that binding and
then fail the comparison or change the output. An invalid reply can
abort in the consumer, so the Rust substitution trials use a separate
change that lets the caller run to completion.

For iOS, macOS and three update entries, adapter_controls.py compiles
each changed and bypassed driver and compares the exact selected rows.
For the other 32, stock_controls.py generates a runtime switch in a
separate probe binary. The same change is active in both trials. The
first must change the public result or fail a comparison. In the
second, the driver consumes the K call, discards the public result and
returns the original Rust answer. That must suppress the difference.
The driver reports each substitution after the Rust call. A missing
hit or a surviving bypass fails the check.

Internal K helpers such as the archive encoder have no direct original
function. Their test returns the enclosing Rust operation's answer.
The controlled web receipt provider distinguishes the supplied app
root from a missing root. The setup probe uses the real host handler.
The web publication probe isolates the two destination directories.
The migration control gives both runs one byte for a possible prefix.
Comparisons cover the caller-visible answer and the effects asserted
by the driver. Intermediate K traces may differ. The ordinary generated
tests, measurements and Cargo runs always use uninstrumented bindings.

[observed] The final comparison discovered 37 distinct bindings.
For both skip and wrong-return trials, 34 comparison processes rejected
the change and three emitted different output. The 32 runtime controls
reported 2,701 public Rust returns in total. The five separately
compiled Apple and update controls suppressed changes on 75 selected
rows across their trials. The check detected all 37 bypasses.

## Shared admission and migration sessions

[ownership] The macOS presentation path now projects the original
typed plan and map through admission/context.lsrk. The same K owner
handles the compiled-source index, span ordering, site fallback and
callback matching. The consumer passes the provider's site triples
with listed true and missing false. It supplies the actual target host.
No release-specific clipboard predicate or authored index is needed.
The adapter still converts typed plan fields and range ordinals.

[observed] Five real plans from authored bindings, root drawings,
commands, locale and module fixtures produced 261 refusal inputs.
The harness combines the platform's actual refusals with key and
site variants. It runs the unmodified macos_build_refusal on both
implementations of the admission interface. All diagnostics and
lines matched, including 234 findings carrying a primary range.
Five imported calls and the new migration binding have independent
skip, replacement and public Rust-answer controls.

[ownership] XcliMigrationFiles feeds the count and truncation status
to xcli_migration_open. K calls cli_compile_session_new with the
Contract owner's schema and selects the policy slot. Rust moves the
original policy into the compiler and borrows it back. There is no
second policy or separate Rust list after publication. A missing
provider callback for migrate_path_source still prevents replacement
of the compiler itself. The 48 original migration calls agreed. All
25 available mutations of the new session function failed in the
fast stage. The Wasm driver covers empty, singleton and maximum counts
with both truncation values.

[method] The catalog owner combined the three TOML inputs. The check
verifies that concatenation and each component against base. The
earlier eight controller fault records retain their original hashes.
I reproduced all eight hashes in scratch using the original joined
program. I compared the declarations reachable from each controller
and its tests before and after the merge. They were identical. The
new manifest also pins the reached declarations, imports, all vendor
inputs, scripts, vectors and recorded results. A changed dependency
invalidates reuse. The macOS packaging sweep still selects its
original dependency subset independently of the new admission tests.

## Provider completion

[ownership] The adapter formerly retained a Rust Outcome through a
second K call and copied the head warning bit itself. The writers now
lend the completed packet and their XcliProviderSuccess to K.
xcli_provider_commit verifies the pending step, both lengths and the
warning domain. It sets both completion words and the three offsets
only on success. The original caller receives an Outcome once after
K selects a warning or an ordinary return. OS environment inputs are
presence bits, so length narrowing cannot turn a nonempty path into
an empty one.

[observed] The focused comparison matched 104 requests and 5,000
catalogs. Changing the committed text affected the six successful
updates and ten successful catalog requests. Returning the original
Rust outcome after K suppressed all 16. The fast sweep refused 38 of
40 variants. With exactly four bytes after the first offset the
second length cannot fit. With zero bytes the first cannot fit.
Those equalities explain both survivors in mutation-survivors.tsv.

## Draining committed counterexamples

[ownership] xcli_session_next consumes XcliSessionReplays directly.
It checks the explanation, command count, argv header, argument
extents and last-command boundary before advancing. An invalid span
leaves the publication cursor unchanged. The final command releases
the whole claim. The provider lends input fields and the adapter
copies each selected range into the caller's Next type. It no longer
iterates an independently decoded command count or clones a temporary
explanation. The destination still requires one owned string per Next.

[observed] The focused run matched 196 original cases, 15,500 commands
and 500 documents. The first sweep refused 31 of 40. Ten malformed
inputs caught six more variants. The three remaining equalities cannot
leave enough bytes for a nonempty argv. See mutation-survivors.tsv.
The Wasm harness concatenates the individually drained claims and
compares the result with the existing Rust packet.

[measurement] The same 18 alternating triples measured the clean
bindings. For claims the paired median change was +32.3% with a
bootstrap interval of +19.5% to +41.1%. The second Rust run was
5.0% faster than the first at the median. This noisy shared host
does not isolate the cost of a single call. The small samples
do not exercise the reduction in buffer size for large documents.

## Nested build receipt loans

[ownership] The successful XcliReceiptLookup feeds xcli_receipt_field.
K checks the required lookup slots before requesting the header.
It owns step, input and selection counts, optional plan replacement
and the final live revision tag. Rust lends the selected field and
advances the provider's sorted map iterator only on request 5.
A resize repeats the write without consuming a second field.

[observed] The focused driver matched all 152 operation examples.
It also compared 5,000 generated BuildRecords and 313 additional
records with independent step, input and selection sizes. The full
driver retains the original million records and exercises the varied
shape every sixteenth iteration. The expected bytes always come
from serde_json on the original BuildRecord. Wasm checks the event
sequence and publication tag before comparing the encoded document.
The new field selector refused all 40 fast mutations.

[measurement] In 18 rotating triples of 4,352 answers, the paired
median increase was 442.7% with a bootstrap interval of 417.5% to
472.9%. The Rust control interval included zero. This is a regression
for the full conversion path. The samples do not separate K traversal,
serialization, JSON decoding and the final display work.

## All-group export check

[observed] The dev runner and release packaging controller exported
different signatures under xcli_ios. The isolated release suite
could not expose this collision. With the release export renamed to
xcli_ios_build, the lead's unchanged oracle/join.py join compiled
both native and Wasm. The private copy kept joined-targets.json
outside the lead's directory. The controller logic and inputs were
unchanged. Its symbol changed in the K tests, adapter, Wasm driver
and substitution controls. The iOS mutation inputs therefore changed
and both the targeted and kmutate runs were repeated. The two
eight-case targeted batches rejected all 16 faults. The focused
sweep refused 40 of 40 changes with zero timeouts. The other
seven targeted batches still match their saved dependencies.
