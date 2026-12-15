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
dependencies of del_evolution and ms_release_check. Packing and
serde receipt decoding remain in Rust. The 313-line typed loan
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
