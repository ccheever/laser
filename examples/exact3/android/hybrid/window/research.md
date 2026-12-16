# Android window study

This is the window group's experimental record for
[LLP 0042](../../../../../llp/0042-parallel-exact3-port.research.md).
The comparison covers the section and one call through a live engine.
Keep the shipping Rust implementation. Refused boot regressed on the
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
route provider, the navigation and session groups and the Plan owner's
image codec. All 161 copied Plan files matched the owner at integration.
The nine nested Base files matched snapshot 007. There is no private
dependency substitute. Rust still stores the live engine, Session, VM
handles and provider objects. It translates Plan values, supplies host
callbacks and executes loader and engine effects. Returning through
a K provider proves that call ran. It cannot establish ownership of the
remaining Rust path.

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

The first long dispatch failed Lean's loop cutpoint check on Wasm.
Moving the boot loop alone was insufficient. Separating the placement
walk as well let the gate pass with all bounds checks retained. A
capacity probe and an exact-sized write made a one-byte error in the
expected JNI message visible. These were local changes. No language
change or sub-RFC is proposed.

The [group check](evidence.json) recorded 235 observations, 99 distinct
local vectors and two archived x86 cases. All 101 replayed on native
release, ASan/UBSan, Pilot and Wasm. The 14 K tests agreed across
the three native and interpreter arms. Lean approved 185 sites and
retained 83 checks on each release target. The 32 Rust test binaries
passed 178 stock cases and five added probes with 12 ignored in both
configurations. Two extra native controls bring the reference to 185
and the adapter to 183. All 26 directed edits and 14 bypasses failed
their checks as required. A focused rerun of nine window tests
observed K Plan decode and 36 distinct provider returns.

The [Tier-2 feature run](oracle/tier2.json) passed five tests on each
side. Forcing ah_window_resume to return zero failed the multi-window
shaper test as intended. These runs overlap the package selection
and should be counted separately.

The first mechanical sample missed the short resume buffer and two
signed-zero policy boundaries. A one-word buffer, an empty job and the
four keyboard policies now detect those edits. The fresh sample
rejected 169 of 174 mutations without a timeout. Two survivors replace
a repeated-word skip with equivalent scalar work. Three change spare
space or an internal offset in the temporary reason buffer.
[Reasons](mutation-survivors.tsv) give the individual bounds. The
sample is capped at 40 edits per file. Directed faults and runtime
bypasses complement that sample.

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
| Name, Rust | 44.17 | baseline | | 7 / 97 |
| Name, Rust repeat | 44.22 | +0.20% | −1.33% to +1.16% | 7 / 97 |
| Name, K owned | 32.28 | −25.93% | −29.08% to −24.92% | 4 / 58 |
| Name, K loan | 8.45 | −80.72% | −80.99% to −79.45% | 0 / 0 |
| Refused boot, Rust | 20,981.15 | baseline | | 227 / 19,614 |
| Refused boot, Rust repeat | 20,527.40 | +0.46% | −3.87% to +11.72% | 227 / 19,614 |
| Refused boot, K owned | 22,142.76 | +5.49% | +3.54% to +13.40% | 220 / 19,169 |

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
bytes for the reason table in addition to the boot job. Before adoption,
profile a whole release with the coordinator. Measure the cost of each
ABI transition and compare sizing and writing the error in one reserved
buffer against today's two calls. Preserve failure ordering, no partial
publication and redaction in either experiment.

## Review boundary

The lane prohibits independent reviewers and remote commands. Astra
6.3, Fable and Neon seats remain open. No independent review or
rung 4 credit is claimed. Shipping Rust stays in place for the unresolved
comparisons.
