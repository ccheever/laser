# Android shell audit response

The shell remains a partial port. The [coverage table](coverage.csv)
separates implementation ownership from the highest evidence rung.
The [gate record](evidence.json) identifies the compiler, Rust toolchain,
host, replay results and runtime calls. The coordinator assigns any
independent review credit.

## Independent audit on 3214567e49

The clean archive of 67c16e5ead passed K-only, the full check and
the benchmark. The 242 shell tests and 80 dependent tests matched
by name between stock and mixed builds. The extra Darwin fixture
passed the 30 original thermal tests. The [research notes](research.md)
give the current counts and timings. Subsequent sections about older
audits describe the checks as they existed at those revisions.

### R3-1. A10 and the equivalent extent substitution

Both adapters could execute K and return the Rust computation. Both
edits passed the old public check. The new check changes the two validity
flags in both directions. A separate successful derive changes all nine
destination words. The caller must observe the changed flag and exact
words. Replacing just the flag or just the first pixel word separately
failed the corresponding assertion. A10 now fails with `derive discarded the changed K flag` and
the extent substitution fails with `valid_extent discarded the changed K
result`. Each entry also has a million comparisons against the pin.

The public probe builds thirteen stock-answer substitutions separately,
including A3, A10, extent, clock reads with deterministic host replies
and registration. Every control must compile and reach its intended
assertion. The JNI probe likewise checks changed, insets and report_to
individually. The integration command refused A11 at the changed
entry's ash_view_reason check and A13 at the status entry's ash_target
check. In both cases the perturbation no longer affected the substituted
answer. The view_reports row now names the retained insets_entry!
argument packing. N1 remains covered by the signed Debug comparison.

### R3-2. An installed Metal launcher can lack its compiler

The check now compiles a temporary kernel and links the resulting
library before starting the dependent build. Both tools must exit
successfully and produce nonempty outputs. A test launcher that
satisfied --find failed this preflight with the missing-toolchain
diagnostic. The real tools compiled and linked the same probe.
F5 remains unverified on Linux. Darwin host fixtures exercise the
clock and thermal protocols but cannot establish ALSA or fd behavior.

### R3-3. Old compiler and missing sweep inputs

Renewed all 35 implementation samples with the current compiler and
replay driver, including all 21 previously reused from 335a4d45.
The gate checks the compiler pin and SHA-256 of all vendored files,
schema, scripts used to run the replay, individual sources, selected
transitive programs and the complete ledger. In isolated copies, an
old pin and single-file changes to vendor, schema, each driver or the
ledger invalidated all modules. Edits to a clock vector, a clock test
and clock.lsrk each invalidated just clock. The normal check reads
the ledger. Explicit renewal runs only the invalidated modules with
two jobs and a 40-fault ceiling. The fast stage checks actual vector
results in WebAssembly before native replay of possible survivors.

### R12. Overflow settings outside the pinned workspace

The reference checks overflow in both workspace profiles. With checks
explicitly disabled, the old adapter still panicked at (18446744073,
709551616) where the reference returned zero. Releasing a held gamepad
button with usize::MAX spare likewise panicked where Rust returned false.
Both mismatches reproduced in the new profile fixture before the fix.

K now writes an optional second timestamp word with the wrapped answer
and retains the checked word on failure. The gamepad overflow reply
leaves state unchanged and refuses the event after a wrapping addition.
The adapter invokes the host overflow operation selected by K to honor
the caller's compilation settings. `oracle/profiles.rs` compares values,
panic payloads, device lists, count and subsequent operations in all
four combinations of overflow checks and debug assertions.

### Additional checks and coverage

I repeated K1 through K9 from the audit against this revision. Each
failed a vector in the fast stage. The affected groups were targets
(K1, K9), host_calls (K2, K3, K5), activity (K4, K6), rectangles (K7)
and clock (K8). The four base files match snapshot 007 byte for byte.
No stale copy was listed for this crate.

The input port now keeps directory occupancy, ordered scans, backing
sizes and branch release in K. Rust keeps the Arc children alive and
performs allocation. This row remains partial. The clock and input
changes each invalidated only their own sample. Both new 40-fault
samples were fully refused. The final ledger has 1,239 entries, 1,223
refused, 16 equivalent and zero timeouts, all under the current pin.
The older input equivalences remain documented for earlier samples.

## Earlier work on Update 7

Five sources are complete. Twelve have partial K implementations and
the Rust module facade remains untouched. Rung 3 covers each path
actually driven through the ABI. The historical sections below describe
the ownership and test results at each earlier review.

* **R9** The stream probe changes completed packet, anchor, excursion and
  distance calls. The JNI probe independently changes the refusal text in
  changed and insets, field selection, target acquisition and notification.
  A stock answer for either view entry used to be hidden by the other
  entry failing first. Each perturbation now requires the intended caller
  to disagree with Rust. A stock-only replacement fails that control.
* **R10** K defines the seven shared record layouts and manages motion
  acceptance, surface state, post transfer cursors, focus, inbox state
  and paired release order. The adapter retains object pins and platform
  operations described in [coverage.csv](coverage.csv).
* **R11 and R12** The new generated traces include all sixteen field and
  conversion failures, a lost weak target, allocation and attachment
  errors, non-ASCII strings with an embedded NUL, exception text and
  bit-preserving payload comparisons. Queue operations also compare
  admission results, lengths and drained order. The mutation driver
  rejects a missing edit and checks the v2 report for the selected
  entry and every expected test.

## Round 3

### G1. A completed call could be discarded

I reproduced A4 and A5 in scratch. Both passed the earlier public probe.
The [changed bindings](oracle/public.rs) now alter the low word and
sign independently, change wall time, change the timestamp output and
swap the two overflow codes. They also complement registration replies.
The test uses the actual adapters and checks the effects on their
outputs. The original unaltered comparisons still run.

With the seeded adapters, `./check.sh integrate` now fails on A5 with
“wall_at discarded the changed K result” and on A4 with “start discarded
the changed K offset”. Returning Rust's own timestamp or registration
code after calling K also fails. The probe is required in public,
integrate and full checks. The registration probe exercises the step
function. Live JVM registration is checked separately by Cargo.

### G2. A panic compared equal to any other panic

B4 passed the earlier public check. The probe now compares the caught
panic payload with pinned Rust text and tests exact fits, adjacent
overflow, extreme operands and multiply-before-add precedence.
Reversing the two panic messages fails integration at one second plus
u64::MAX nanoseconds. The expected message says “attempt to add with
overflow” and the faulty adapter says “attempt to multiply with overflow”.

### H1. Metal compiler selection

The gate checks for the Metal compiler before the Darwin integration
build. It respects DEVELOPER_DIR. When the default tools lack Metal,
it tries installed Xcode developer directories locally and checks the
result with xcrun. A missing tool still fails the check. No global
developer selection changes.

## Round 2

### N1. LaunchClock exposed its internal representation

I added the two audit inputs to [the public probe](oracle/public.rs)
before changing the adapter. The first run compared the following values.

| Launch sample | Stock Rust | Earlier adapter |
| --- | --- | --- |
| (0, 5) | `LaunchClock(-5)` | `LaunchClock(18446744073709551611, true)` |
| (7, 2) | `LaunchClock(5)` | `LaunchClock(5, false)` |

K returns the offset's low word and sign. The [Debug implementation](oracle/adapter/clock.rs)
recovers the signed i128 by subtracting 2⁶⁴ when that sign is negative
and passes one field to Rust's tuple formatter. A cast through i64
would lose valid offsets outside its range. The adapter never needs
the original clock readings to display the value.

`./check.sh public` compares ordinary, pretty, lower-hex and upper-hex
Debug output on 12 inputs. They cover both audit cases, zero, offsets
with identical low words and opposite signs, the signed 64-bit boundary
and both extreme differences of u64 readings. It also checks pairwise
equality and wall times against Rust and requires calls to `ash_clock`,
`ash_negative` and `ash_wall`. This probe runs during integration and
the full gate. The clock row returns to complete at rung 3. Linux and
Android system clock reads remain unverified on this macOS host.

### N2. An adapter could discard a completed union call

I reproduced A3 in a scratch adapter. The original public check
accepted Rust maxima after a redundant K call. A second instance of
the same view adapter now uses a test binding that complements each
word returned by the real K call. The probe requires that change in
every public result. The ordinary instance still compares unaltered
answers with Rust.

A3 now fails with “union discarded the changed K result”. A1 and A2
fail with missing `ash_union` and `ash_wall` respectively. The changed
result test covers the union method specifically. A completed call
trace on its own cannot establish how another adapter uses a result.

### N3. Sanitizer startup on the audit host

The hang did not recur here. With the lane's current compiler,
`./check.sh k` in a Git archive without RUST_TREE passed 54 groups
on native O3, ASan with UBSan, Pilot and Node WebAssembly. The gate
still requires all arms. The Linux ALSA run under F5 remains outstanding.

## Round 1

### F1. Oversized return dropped the release wake

I reproduced the failure before changing K. With a fresh queue, a wake
counter and 129 returned items, the release reference produced one wake,
129 occupied slots, Full on the next push and still one wake. The adapter
produced zero wakes on both observations. The K replay failed in
`test_ash_post_growth` on all three arms.

`ash_post` now prepares the wake before returning the over-capacity
status. The adapter installs the returned payloads and checks the debug
assertion before it unlocks and calls the wake. A debug panic leaves
the tail in the queue and calls no wake. Release execution honors rearm.

`./check.sh generated` runs [the contract comparison](oracle/post-contract.rs)
with debug assertions enabled and disabled. It compares 0, 1, 127, 128,
129 and 186 returned items with both rearm settings, including panics,
occupancy, push status and wake counts. The replay checks both oversized
examples. A directed fault suppresses the wake above capacity.

### F2. A public union could bypass K

`./check.sh public`, `./check.sh integrate` and the full gate run
[the public probe](oracle/public.rs) against the actual adapter and the
stock library. The trace must show a completed `ash_union` call from that
executable. A separate stock-only invocation returns the correct answer
and must fail the same call requirement. The two Cargo suites retain
their own binding requirements. The probe cannot supply missing calls
for either suite.

I also substituted Rust per-side maxima in a scratch copy of
`oracle/adapter/view.rs`. The integration check failed with
`ValueError: ['ash_union']`. The previous synthetic trace-deletion count
has been removed. The default check now runs kmutate on every local
implementation and compares results with the committed sample, excluding
wall times. Only `./check.sh sample` checks the saved ledger alone.

### F3. Missing haptic sharpness went undetected

The Rust harvester now varies the sharpness bits by batch and cue,
including distinct NaN payloads. It overwrites the transfer buffer before
each drain. These words are transported unchanged, so the comparison
uses exact bits. Dropping word three from the copy loop now fails
`test_ash_haptic` under `./check.sh replay`. The full gate seeds m07.

### F4. Nanosecond overflow went undetected

`ash_nanos` returns distinct multiplication and addition refusals without
writing the destination. The adapter converts each refusal back to the
Rust panic. The public probe compares the pinned Rust arithmetic with
overflow checks enabled. The replay covers the last fitting timestamp,
one nanosecond past it, the first overflowing second and simultaneous
overflow. Replacing the guarded calculation with wrapping arithmetic
fails `test_ash_requests`. The full gate seeds this version of m15.

The audit’s m14 distance mutation is listed separately from the 11
sampled survivors from round 1 in [the equivalence table](mutation-survivors.tsv). At exactly 2147483647.5
the changed branch rounds to 2147483648, the same out-of-range marker
that the original branch returns. The signed holder vectors encode
negative values as hexadecimal words through `ash_signed_token`.
[The harvester](oracle/contacts.rs) includes −1, −257 and both i64 extrema.

### F5. Linux ALSA build dependency

[The Linux helper](oracle/audio.py) first uses system ALSA metadata.
When only the runtime is installed, it resolves the installed
`libasound.so.2`, reads its version and creates a linker symlink and
`alsa.pc` under the run's scratch directory. It verifies the result with
pkg-config before Cargo runs. Both the stock and mixed dependent suites
remain mandatory. A missing runtime or an unresolved link still fails.

On macOS I tested discovery with a simulated runtime, an isolated package
directory and the real pkg-config client. It returned the expected version,
library search directory and `-lasound`. The full Linux x86-64 build and
test run remains unverified here.

### F6. Quadratic device insertion

K splits each nonnegative i32 device ID into three directory indices
and an eight-bit leaf position. Each leaf holds at most 256 sorted
device/mask pairs. A descending insertion can move at most 255 pairs.
There is no single u32 loan spanning all devices. Rust lends sparse
copy-on-write pages and reclaims empty branches. K controls mask changes,
removal credit, growth requests and spare-count overflow.

The public probe compares descending admissions for 20,000, 40,000 and
80,000 devices, ordered enumeration, counts, removal and a retained
snapshot. It checks the largest backing page against 514 words. Separate
cases cross each radix boundary, reach i32::MAX, reject a negative device
and compare a release at usize::MAX spare with Rust's checked addition.
These are structural and differential checks. No timing threshold is used.

### F7. Overstated ownership

This part of the third review covered seven partial sources. Rung 3 applies to integrated K paths.
After the third review I moved the following work into K and kept the
host responsibilities explicit.

| File under src | K now controls | Rust retains |
| --- | --- | --- |
| post.rs | Text page size, byte copies and the haptic ring | Backing allocations, string reconstruction, mutexes and captured wakes |
| input.rs | Held contacts, last removal, both banks of move samples | Settled record pins, anchor coordinates and sparse page backing |
| crossing.rs | Post routing, density and invalidation decisions | Snapshot cloning, completion, atomic operations and pins |
| crossing/lifecycle.rs | Applied stamp rows and thermal revision, presence and payload | Variant marshaling, revision mirror and shared pins |
| crossing/publication.rs | Help flag requests | ArcSwap, captured updates and compare-and-swap loops |
| crossing/windows.rs | Pin selection for refresh and retirement | Owner pins, receipts, release lists and transfers |
| boundary/handlers.rs | Holder removal, role clearing and destruction order | Holder identity pins, last facts and callbacks |

The other eight files include the Rust facade. The standard overlay
asserts that lib.rs is unchanged. It has no implementation to port.
K combines Android registration replies, sets the haptic transfer limit,
checks post and event guards, controls event loans and orders diagnostic
worker requests. These paths have portable tests only. The JVM and
thermal suites exercise status delivery, inset field order, exact refusal
messages, failed frame teardown and unregister replies. See
[coverage](coverage.csv) for the native and callback boundaries.

The gate requires the fifteen new bindings observed in the standard
packages and ash_failed_frame in the thermal suite. Linux also requires
ash_sink. The portable replay exercises both outcomes of event acquisition,
including a second release request, and the failure exits of the worker.
The post comparison splits a returned UTF-8 scalar across a 65,536-byte
loan boundary and checks the reconstructed text with both assertion modes.

The coverage check verifies the Rust file set, physical newline counts
and test classifications. Unmodified Cargo tests and successful binding
traces establish integration. They cannot establish complete ownership.
