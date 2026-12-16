# Android window study

This is the window group's experimental record for
[LLP 0042](../../../../../llp/0042-parallel-exact3-port.research.md).
The comparison covers the section and one call through a live engine.
Keep the shipping Rust implementation. Refused boot has a positive median cost on the
shared host, and neither the device cost nor full application parity
has been established.

## Registration and ownership

The former window flags described the first call without owning its
continuation. The shared app slot now sequences decode and construction.
The boot controller orders registration, hook installation, carrier,
insets, route open, optional restore, transfer and the first loader pump.
It checks all four completion identifiers before advancing. A bad saved
image preserves the fresh route. A refused open never issues restore.
Once an engine exists, cancellation issues release. A second failure
during release leaves the first failure intact.

The eight u64 words take 64 bytes. The owner lends them for one job.
A second start on a pending job fails. The synchronous Rust side keeps
the engine and carrier in take-once slots and the closures in their
original ownership domain. The registration test counts live windows
and Arc references after four primary and rooted combinations, carrier
refusal and failed open. K tests inject stale and duplicate replies,
cancellation at each reachable effect, malformed input and short output.
The pinned API cannot deliver a delayed callback to this local job.
Cancellation was exercised only in the K protocol tests.

[LLP 0041](../../../../../llp/0041-before-parallel-ports.research.md#parallel-handoff)
explains the handoff. Importing AhRequest, AhCompletion and AhProgress
from types.lsrk avoided local declarations or a second layout. A flat
slice still works best for a caller-owned buffer crossing the generated
ABI. Internally, record field names make the identity check reviewable.
The archive joins group bodies in the lead's order. Byte counts and
tickets use u64, indices use u32 as in
[LLP 0041.004](../../../../../llp/0041.004-target-sized-integers.rfc.md).

The standalone replacement includes the lead's K app directory and
route provider, the text, navigation and session groups and the Plan
owner's image codec and diagnostic writer. All 162 copied Plan files
matched the owner at integration. Refreshing Plan topology changed
neither generated program. Neither uses pagination.
The nine nested Base files matched snapshot 007. There is no private
dependency substitute. Rust still stores the live engine, Session, VM
handles and provider objects. It translates Plan values, supplies host
callbacks and executes loader and engine effects. Returning through
a K provider proves that call ran. It cannot establish ownership of the
remaining Rust path.

## Update 7 ownership pass

A fresh baseline with compiler 3214567e reproduced the prior receipt
byte for byte before edits. The new lifetime module handles two steps
that the driver used to decide. It checks all four inset payloads,
chooses the root path and passes lengths without narrowing them.
It also owns the drop order. A local array of five AhWnLease records
names the carrier, engine, transferred session, installer and bytecode
payload. A helper borrows the rows, requires capacity and writes the
active prefix in order. This removes the Rust cleanup sequence and
its separate saved error slot. One call to the driver still performs
each requested Rust effect.

The new record is private to its sole consumer. Imported AhRequest,
AhCompletion and AhProgress still supply the shared declarations.
The shared hook module uses named predicates for closed choices. A
generic AndroidMeasure, a captured FnOnce installer and an Arc-held
wake used from other threads have open lifetimes and implementations.
The current K function parameters cannot escape their synchronous
call. The engine adapter also retains Rust vectors of wake references
and external targets. Those are in the mandatory upstream provider.
The JNI scope guard belongs to the JNI group. These boundaries keep
the window file partial. No compiler modification is proposed here.

## Shared callback pass

The text adapter now installs the K paragraph cache on the window
constructor path. Each active call carries 24 bytes of continuation
state. A miss releases table access before the platform call. On
return the current byte end includes anything inserted by a nested
request. The reentry test publishes both a second key and the same
key before the outer answer. The engine still retains the trait object
and Rust supplies the growable table and byte storage.

The application registers a real wake closure in the host test.
Broadcast from its own session produces no call. A sibling broadcast
invokes it. Dropping the session releases the last retained reference,
and a later broadcast has no effect. The shared environment guard
selects a borrowed environment, transient attachment or failed
attachment on both invocation and release. Only the second case
requests detach. The same case injects a pending exception and checks
its clearance before detach. A recording VM substitutes for Java.
The window constructor accepts arbitrary closures, including ones
without a VM. Applying JNI attachment to every closure would change
the contract. JNI lookup remains on the JNI side of that boundary.

The shared registration, pre-open hook and diagnostic writers run
in the window job. Plan decode failures now use the Plan owner's K
diagnostic writer with a lossless projection of Rust error fields.
The ordinary Rust formatter supplies the independent expected string.
The shared API comparators each run one million cases against the
joined archive. These cover app registration, hooks, paragraph calls,
diagnostics, VM scopes and wake acquisition. The last two compare
protocol decisions on the host. They provide no device observations.

## Correctness and friction

Both URL tests share ten refused URLs. Three Rust negative controls
check that an unredacted URL, a path without its query and an unbounded
scheme fail. The native differential checked 1,000,000 seeded strings
whole and split, including cuts inside UTF-8. It found 190,271 short
schemes, 122,270 overlong schemes and 687,459 other inputs. The 4 MiB
case uses a counted block with an exact suffix. K scans every block.

A fresh Arm trace disagreed with the existing x86 trace for a bottom
inset of positive zero and a keyboard height of negative zero. Rust
max chose positive zero on Arm and the second operand on x86. The
resize adapter now passes a target bit. The oracle requires the two
local mixed-sign cases and includes the archived opposite target cases.
Both targets' bits run in replay. Only Arm was run here. This comparison
does not generalize to untested architectures or arbitrary NaN payloads.

A recording engine receives the original resize and fold bodies
verbatim from the pinned window source. One million resize calls
gave 637,465 rejected samples, 93,719 ordinary and 268,816 placed
resizes. One million folds covered the continuous, book and tabletop
branches. One million input selections checked all edges against
Rust equality and verified lengths and route choice. Each float input
sees both zero signs, both infinities, positive and negative subnormals,
NaNs, extrema and seeded bit patterns. Comparisons accept different
NaN encodings only when both values are NaNs. An optimized Rust
probe checked min and max across four zero pairs on this Arm host.

The additional window_images binary drives AndroidApp::from_bytes
on both sides with seed 0x69f4cca7. Three original Plan images cover
plain text, multibyte text and nested history routes. The generator
mixes intact images, header changes, truncation, byte replacements,
trailing data and random suffixes. The first mismatch identifies the
case and bytes. The reference writes one status and a length-prefixed
answer per image in scratch. The replacement checks the initial epoch
and empty registration directory on success and compares the entire
encoded Plan. Refusals compare the precise message bytes. This binary
uses its own answer stream so repeated constructors do not inflate
the compact replay trace. All 9,984 successes and 990,016 refusals
matched the original answers.

The first long dispatch failed Lean's loop cutpoint check on Wasm.
Moving the boot loop alone was insufficient. Separating the placement
walk as well let the gate pass with all bounds checks retained. A
capacity probe and an exact-sized write made a one-byte error in the
expected JNI message visible. These were local changes. No language
change or sub-RFC is proposed.

The [group check](evidence.json) recorded 235 observations, 99 distinct
local vectors and two archived x86 cases. All 101 replayed on native
release, ASan/UBSan, Pilot and Wasm. The 16 K tests agreed across
the three native and interpreter arms. Lean approved 232 sites and
retained 86 checks on each release target. The 33 Rust test binaries
passed 178 stock cases and six added probes with 12 ignored in both
configurations. Two native differential controls bring the reference
to 186. The reentry and VM cases bring the adapter to 186. All 29
directed edits and 26 early returns failed their checks as required.
The Plan display check runs alongside the 25 generated switches.
A focused rerun of ten window tests
observed K Plan decode and 36 distinct provider returns.

Test-only controls discover all twelve direct ABI names from the
scratch window and diagnostic adapters. Four individual action tags
add four checks. Every control must observe the selected K return on
a positive run. Switching the selected method to the pinned Rust body
must still pass its ordinary assertions and fail that return check.
The two diagnostic controls use the stock string assignment and length
in the explicit restore test. Five selectors share one window
constructor, so those controls return through the original constructor.
The separate wrong-value bypasses test that consuming code depends on
each K result. Five more selectors replace the measurement cache with
the pinned cache, four run the pinned scoped environment and wake
helpers and one restores the Rust Plan message. These ten cases bring
the substitution count to 26. The first paragraph check also saw a
different constructor in the keyboard test. A single window boundary
case now isolates both the successful return and the substitution.
Provider tools remain independently owned.

The [Tier-2 feature run](oracle/tier2.json) passed five tests on each
side. Forcing ah_window_resume to return zero failed the multi-window
shaper test as intended. These runs overlap the package selection
and should be counted separately.

The first mechanical sample missed the short resume buffer and two
signed-zero policy boundaries. A one-word buffer, an empty job and the
four keyboard policies now detect those edits. The original five sweeps
rejected 169 of 174 mutations. The lifetime sweep initially missed two
ways to remove the wide cause guard. A value of 2^32 + 5 would be
truncated to the hook stage without it. The new case rejects both.
The fast stage then rejected 40 of 40 new faults. In total 209 of
214 edits were refused, with zero timeouts. Two survivors replace
a repeated-word skip with equivalent scalar work. Three change spare
space or an internal offset in the temporary reason buffer.
[Reasons](mutation-survivors.tsv) give the individual bounds. The
sample is capped at 40 edits per file. Directed faults and runtime
bypasses complement that sample.

[The lifetime receipt](oracle/sweeps-pre-seams.json) records the graph
at the time of that sweep. [The current manifest](oracle/sweeps.json)
checks the same six kernel hashes, reports, compiler and vector bytes.
The shared callback additions changed the join list and the sweep
copy list. Parent scripts also gained unrelated visit tests. The
earlier counts describe the original samples. No unchanged kernel
was swept again for these imports.

The original hostless history helper and an additional session run
check cold start, push, replace, Back and unsolicited navigation. The
extra test originally chose the wrong retained pressable node. Using
the witness's exact test IDs fixed it. Both the reference and adapter
accept a direct Back call at root. The supplemental assertion now
checks that acceptance together with route, depth one and disabled
Predictive Back. Only an Android test can observe Activity exit and
the actual accessibility tree. The seeded and ordinary APKs remain
untested. The pinned workspace has 203 packages and no direct dependent
of exact-android. Consequently the highest supported rung is 2.

## Timing and memory

Compare within each round against the Rust call using the same four
URLs and require matching return values, checksums and no leaked
windows. Use the median paired percent change and the inclusive first
and third quartiles. Negative means less elapsed time. Discard the
warmup and rotate order across 12 measured rounds. Each arm runs
200,000 names or 400 refused opens per round. Name returns an owned
string for the comparable K arm. The loan arm shows the separate cost
of a different ownership contract. See [raw pairs](oracle/bench.tsv).

| Workload and arm | Median ns/call | Paired change | Middle half | Allocations / requested bytes per four calls |
|---|---:|---:|---:|---:|
| Name, Rust | 44.86 | baseline | | 7 / 97 |
| Name, Rust repeat | 45.27 | +0.81% | −3.30% to +11.73% | 7 / 97 |
| Name, K owned | 30.67 | −29.35% | −36.90% to −10.88% | 4 / 58 |
| Name, K loan | 8.49 | −81.02% | −81.31% to −79.49% | 0 / 0 |
| Refused boot, Rust | 20,355.21 | baseline | | 227 / 19,614 |
| Refused boot, Rust repeat | 23,551.41 | +6.78% | −17.19% to +45.74% | 227 / 19,614 |
| Refused boot, K owned | 22,534.48 | +8.32% | −2.21% to +13.04% | 220 / 19,169 |

The [earlier pairs](oracle/bench-first.tsv) gave −25.93% for naming
and +5.49% for boot. The repeated Rust control in the current run
has a wider middle half than the observed boot difference. The data
cannot attribute any timing change to the new code.

The Rust arm uses the pinned methods at package optimization level 3
in the test profile. K uses release code. Dependencies share the Rust
test profile. Both arms use the same prebuilt app and Rust engine to
isolate this group's cost. The timings exclude Plan construction, live
JNI and the independent replacement of other providers. Full shipping
release and integrated APK timings are unknown. The repeat spread is
large on the shared machine. Quartiles describe observations and give
no guarantee of parity.

The thread-local allocation meter counts requested bytes separately
from timing. Its disabled branch is present for every arm. Reallocation
uses the allocator trait default. Counts exclude other threads, peak
memory and stack costs. K also needs a 65-byte name buffer and 128
bytes for the reason table in addition to the boot job. The input
descriptor uses 40 bytes. The five lease rows total 60 bytes and their
output holds 20 bytes, before compiler optimization. Before adoption,
profile a whole release with the coordinator. Measure the cost of each
ABI transition and compare sizing and writing the error in one reserved
buffer against today's two calls. Preserve failure ordering, no partial
publication and redaction in either experiment.

## Review boundary

The lane prohibits independent reviewers and remote commands. Astra
6.3, Fable and Neon seats remain open. No independent review or
rung 4 credit is claimed. Shipping Rust stays in place for the unresolved
comparisons.
