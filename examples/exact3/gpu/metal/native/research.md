# Native operations

The first slice compiles the original write, read, read_bytes,
private_buffer and compute_set_bytes functions unchanged against a
scripted buffer. The storage is initialized to a nonconstant pattern
so that an off-by-one pitch or a read of padding is observable. Out of
range inputs record Rust assertion failures. A separate refusal is
recorded when a requested allocation returns nil. The harness includes
the full unsigned range for offsets and limits, exact inline thresholds,
zero pitch and empty transfers. A five-word K job determines output
capacity and emits one offset and row width per request. K holds no
pointer to a native object. The host retains the buffer during the copy.

With compiler 2f0700f0 this slice passed 24 tests on all three builds
against 271 observations with seven targeted faults rejected. The
host still handles map lifetime and pointer access. This fixture
establishes byte selection and admission, with no evidence about actual
GPU synchronization until the integrated run.

The joined library now drives the map of padded rows and choice of
private allocation in the disposable GPU workspace. The unmodified
Metal and painter suites passed 247 and 60 tests respectively. Two
negative controls return before the first read request or first scratch
request. They reproduced failures in
`texture_upload_spans_two_staging_runs_with_padding` and
`steady_indexed_indirect_frames_make_zero_allocations` respectively.

## Encoder recovery

The second oracle compiles the original EncoderScope, Encoding and
FailedEncoding around scripted retain and exception primitives. The 192
traces cover explicit end and implicit drop, zero through two recovery
calls and every five-attempt failure mask. Both owners must be retained
together through recovery or, after a failed final close, quarantined.
The K transition precedes each SDK close, so an exception on direct end
can transfer control to the right drop state. The adapter holds the
native objects. A release build with no check sites prints
`Lean CheckIr (no sites)`. The first collector raised
`AttributeError: 'NoneType' object has no attribute 'groups'` for this
case. The collector now recognizes that successful result as zero sites.

The full mutation runs refused 75 of 75 limits and 121 of 121 encoder
faults with no timeouts. In the first limits run one change survived
(`job[0]=0` became `job[1]=0`). The fresh test loan already contained
zero. Reusing a loan with an old nonzero offset made the fault visible.

## Retaining an archive after a write failure

The original recursive classifier is compiled verbatim with observable
Foundation keys, object downcasts, domains, codes and iterators. The
276 traces cover the six failure shapes from the archive suite, single
and list children in the same frame, malformed entries, the inclusive
512 through 767 range, signed extreme codes, omitted keys and depths
through ten. Replay checks each requested operation and depth before
supplying its result. K holds a bounded stack of resume operations and
decides when a missing payload is safe to discard. The host retains
Foundation objects and their enumerators until K releases the frame.

The archive bypass returns false before traversing the root. The
unmodified ambiguous-write test then fails on the final genuine refusal.
With K in place the Metal and painter suites passed 247 and 60 cases.

## Presentation

The 28 traces observe the registration target and error callback, invoke
the original fallback block against eight statuses and compare dictionary
reads and console flags for every session shape. A missing key and a
non-Boolean object both refuse. A missing session does no key lookup.
The first double for the callback was an Rc alias, which caused Rust
E0308, `expected &Rc<dyn Fn(...)>, found &Rc<{closure...}>`. The revised
double erases the closure type on construction as the SDK does. All 43
mutations of the K decisions were refused. Host time uses the same
binary64 conversion as receipt callbacks.

The full cause traversal sweep rejected 183 of 184 mutations. The
[remaining branch](mutation-survivors.tsv) is redundant for a valid
request. The explicit request tags distinguish presence observations
from ordinary child enumeration. There were no timeouts.

## Native diagnostics and identity

The harness observes the original classifier's domain check and whether
it read an error code. Other inputs cover three layer identities under
a monitored swap, absent descriptions, Unicode and embedded zeros,
exceptions, sysctl failures, missing terminators, empty strings and the
128-byte build buffer. The build fixture substitutes the OS response at
the start of the original status check. Only K requests an error code
after matching the Metal domain. A diagnostic uses a size query and an
exact output loan. The host converts the resulting UTF-8 to String.

A smoke build initially failed in ffi.rs with Rust E0282,
`cannot infer type of the type parameter T declared on the function
null_mut`. The host now casts the expected raw pointer to an integer
using Rust's native width before passing a u64 token. The same six
smoke tests then passed. The final host sweep rejected 54 of 55 faults.
A length-one sysctl string always returns the invalid zero sentinel,
even if the early length check is removed for that case.

## Draw and descriptor selection

The original functions receive recording descriptors, pipeline objects
and draw encoders. The 270 cases include 133 direct requests, four
indirect binding choices, all 128 combinations of layer, sample and
usage values, and success and failure at each of four pipeline stages.
K computes the offsets and counts, including the case where no instance
will fetch indices, and the host emits a single SDK selector. The first
replay harness used a keyword as an argument and reported
`[LSR0002] expected parameter name; found fail`. Renaming it to fault
resolved this. All 81 seeded changes were refused without timeouts.

## Verification at the joined boundary

On compiler 2f0700f0 the 1,120 observations passed 99 tests on optimized
native, ASan plus UBSan, and Pilot with 24 targeted mutations rejected.
The unchanged Metal tests passed 247 with 5 ignored and painter passed
60 with 7 ignored. The separate pacing binary skipped its opt-in display
check. The texture creation, draw and clamp bypasses ran separately so
an earlier failure could not mask a later one. The nine native bypasses
include one per original ffi_faults test. The remaining six controls
belong to reports. The protocols are exercised on macOS arm64 only.

| K module | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| limits | 75 | 75 | 0 |
| encoding | 121 | 121 | 0 |
| errors | 184 | 183 | 1 |
| present | 43 | 43 | 0 |
| host | 55 | 54 | 1 |
| draw | 81 | 81 | 0 |
| Total | 559 | 557 | 2 |

[Raw outcomes](oracle/mutations.tsv) include every seeded change.
These counts predate the current CPU limit. After a K or vector
change, run the focused native replay from the Metal root. Use the
environment setup in [the lead procedure](../research.md#reproducing-the-fault-sweeps).
Keep the resulting TSV and corresponding input hashes together.

```sh
export GM_NATIVE_FOCUS=present
kmutate "native/native_${GM_NATIVE_FOCUS}.lsrk" --root . --max 40 --jobs 2 \
  --fast "$GM_STAGE && ./native/check.sh replay" \
  --run "$GM_STAGE && ./native/check.sh replay && ./check.sh integrate" \
  --out "$CARGO_TARGET_DIR/native-faults.tsv"
```

The compiler's checked ABI takes only scalars and slices. Host memory
owns Objective-C references and the blocks, locks, main-thread markers
and native iterators needed to use them. The adapter still handles SDK
binding, object conversion, capabilities and thread handoff. The K
program does not issue SDK messages or compile a Metal kernel. A passing
check therefore supports a partial claim for each of the four production
files. It cannot qualify a device port in isolation.


## Delivery tickets on 3214567e

The native check now runs the unchanged functions and the production
overlay against a recording dispatcher, drawable, command buffer,
session dictionary and error objects. The ordinary run verifies the
first-picture flag, drawable ID and time, main-thread marker, queue
handoff, command status, absent selector and domain-gated code read.
A second invocation of the same presented block must leave one delivery.

I rebuilt the published callback module in scratch with alternate
actions, and separately changed the session sleep bit in its imported
presentation module. The comparison observes the alternate results
for all seven presentation functions and the command error classifier.
Each of eight builds then runs one adapter operation and substitutes
the stock Rust answer from a fresh receiver. Each failed its own
named assertion. With the previous ten, the standalone native check
refused 18 of 18 controls. Its 2,434 fixed observations, 210 tests on
each of three arms, one million OS-build inputs, 64 wasm32 descriptor
traces and ten short loans passed. It verified 30 recorded fault
refusals. No production K or fixed replay vector changed.

### Callback measurement rule

Use the SDK double to register, invoke and release 250,000 presenting
completion handlers. Alternate the completed and failed statuses.
Check each first-picture flag and the total delivered. Include allocation,
locking and release. Exclude warmup and process startup from the timer.
After the independent native check, take the part of callback_probe.rs
before `fn main() {`, append [the timer](oracle/bench_callbacks.rs),
and run `rustc --edition=2024 -Awarnings -O -L . -lstatic=ordinary`
on the result from the same scratch directory. Both paths link the same
ordinary archive. Use nine pairs, alternating which runs first, followed
by a Rust repeat for noise. Report median elapsed time, paired range,
median absolute change on the repeat and median process peak RSS from
`/usr/bin/time -l`. This microbenchmark excludes real Metal work and
cannot establish an integrated performance win.

[The nine pairs](oracle/delivery-baseline.csv) gave 9.40 ms for Rust
and 17.07 ms through K. The paired K cost ranged from 4.12 to 12.13 ms
with an 8.32 ms median. The Rust repeat moved by 1.21 ms in the median.
Peak process RSS was 2,031,616 bytes for Rust and 2,080,768 for the
overlay. The recording block and atomic flag each allocate once on
both paths. The K path additionally stores the ticket in a mutex and
makes two checked calls per handler. The measurement does not separate
those costs. All pairs favored Rust. Keep shipping Rust.

## Layer claim protocol

I used the existing shared gm_layer_claim operation under the SDK
monitor. The K row starts with a fresh association read. A release
can remove only its matching live token, and a newly acquired token
requires an empty slot. A replacement runs both transitions against
the local row before the single SDK write. The guard protects the
whole exchange, including an early refusal. Both retained objects
stay in Rust. No address is converted back to an SDK pointer.

The production overlay and the pinned Rust swap ran all 27 choices of
current, expected and replacement values over nil and two live tokens.
The comparison checked success, resulting identity, monitor exit, one
read and zero or one writes. Three additional probes returned the stock
answer on a fresh monitor after running the challenged operation. All
three failed the corresponding swap, claim or release assertion. The
native group now rejects 21 of 21 stock-result substitutions.

### Claim measurement rule

Use the recording monitor to acquire, refuse a second claim, refuse
a stale release, replace and release. Verify both identities and all
read and write counts. Preallocate the two live tokens and repeat the
five operations 250,000 times after 10,000 warmup cycles. Time the
whole loop, excluding allocation of the tokens and process startup.
Compare nine alternating Rust and K pairs, with an extra Rust run per
pair for noise. Report medians, paired differences and their range,
absolute Rust repeat differences and maximum resident set size from
`/usr/bin/time -l`. Use the part of claim_probe.rs before `fn main() {`
from the native check and append [the timer](oracle/bench_claims.rs).
Compile once in the group scratch directory with
`rustc --edition=2024 -Awarnings -O -L . -lstatic=claims_ordinary -lstatic=native_host`
and pass rust or k to the same executable. The mock measures the host
boundary and state transition. It excludes actual Objective-C retain
costs, contention and GPU work.

[The nine pairs](oracle/claims-baseline.csv) gave 4.766 ms for the
stock swap and 8.134 ms with K. The extra time ranged from 1.654 to
5.152 ms with a median of 3.227 ms. The median absolute change on the
Rust repeat was 0.928 ms. Median peak RSS was 1,966,080 bytes for
both paths. Neither allocates during the loop. The K path lends a
stack row to the checked ABI on each transition and crosses it twice
on replacement. All pairs favored Rust. The timings do not isolate
the ABIs from the different transition logic.

## Pipeline callback delivery

### Measurement rule

Compare the original and overlaid start_pipeline on the recording SDK.
Exercise a live channel with one completion, alternating a retained
success and an error. Check the token identity or error string, the
disconnection after the single result and the final retain count.
Include registration, channel creation, dispatch, receive and release.
Exclude 10,000 warmups and process startup. Use 250,000 registrations
per run and nine pairs, alternating order. Repeat Rust after each pair.
Report median elapsed time, paired differences and range, median absolute
repeat change and median process peak RSS with `/usr/bin/time -l`.
The synchronous double excludes GPU compilation and real SDK scheduling.

Use pipeline_probe.rs from the native check through the line before
`fn main() {`. Append [the timer](oracle/bench_pipeline.rs) and compile
with `rustc --edition=2024 -Awarnings -O -L . -lstatic=ordinary`. Pass
rust or k to that executable from the same group scratch directory.
[The nine pairs](oracle/pipeline-baseline.csv) gave medians of 31.826 ms
for Rust and 40.381 ms with K. K took 5.004 to 18.963 ms longer with a
paired median of 9.897 ms. Rust repeat times changed by 2.377 ms in the
median. Both paths reached 2,146,304 bytes median peak RSS. Every pair
favored stock Rust. The overlay adds an uncontended lock and two checked
ABI calls to a workload with a real channel and a simulated SDK.

### One completion per registration

The production block captures a GmSignal opened with tag 4. The ticket
is consumed before entering the delivery closure. K selects success,
error or discard. The receiver can disappear at any time. A channel
send observes that atomically and its failure releases the returned
value. Testing whether the receiver was live before the send would race
its drop. The registered closure itself is always live, so this adapter
does not use action 7 for a missing destination. That alternative stays
covered by shared/callback_tests.lsrk.

The native check extracted the original and overlaid pipeline bodies.
Both agreed for a state, an error and two nil pointers, each with the
receiver connected and disconnected. The K version additionally
consumed just the first of three deliveries in each of six duplicate
sequences. All observations returned the token to its original retain
count. A changed K success action suppressed delivery. Restoring the
stock operation on a fresh recorder then failed the compile_pipeline
assertion. The native group now refuses 22 stock-result controls.

### Simultaneous duplicate experiment

I also ran a separate stress probe in scratch. It uses simulated
callbacks outside the normal one-completion contract. The pinned body
calls its destination twice on this input. The K ticket permits one
delivery. This difference is intentional and is outside the real SDK
comparison.

To repeat, use the same pipeline_probe.rs prefix as for the timer.
Give the mock completion reference a Sync bound and invoke it twice
from a scoped thread and its caller. Synchronize them with a two-party
barrier immediately before the call. Each invocation has its own error
and its own clone of the same state token. Run observe 32 times for
each pair of responses from success and failure in both orders, including
two successes and two failures. Repeat with and without the receiver.
Compare the single K output with the two stock outputs as a membership
check. Both recorders must return to one retain. All 256 races passed.
K delivered 127 states and 129 errors. Which thread wins a mixed race
is unspecified. This exercise does not establish the ordering of real
GPU events.

## Texture uploads and readback

### Measurement rule

Use the production overlay and original Rust method on the same recording
encoder. Precompute the 64 calls and their expected messages, alternating
directions. Time 4,096 rounds of all calls after 128 warmup rounds.
Include argument construction, dispatch and verification of every word.
Exclude data generation and process startup. Measure nine alternating
pairs with a Rust repeat after each pair. Report median elapsed time,
paired differences and range, absolute repeat noise and median process
peak RSS using `/usr/bin/time -l`. This measures SDK argument preparation
and a synchronous recorder. It excludes GPU timing and memory traffic.

The [recording encoder](../shared/copy.rs) runs the pinned TextureCopy
method against 32 descriptors in both directions. The oracle includes
a padded second staging run and synthetic high-bit arguments, without
dereferencing large ranges. K now consumes the shared row with a slice
of unmodified GdRect records and emits the 13 ordered selector arguments.
The host resolves the two tokens and calls the SDK. The standalone
overlay agreed on all 64 traces. Changing the layer to the mip level
in K changed the recorder output in both directions. Two independent
controls that ran K and then used the Rust result both failed. The
native count is now 24 rejected substitutions.

From the native check's copy directory take copy_probe.rs before
`fn main() {`, append [the timer](oracle/bench_copy.rs) and compile
with `rustc --edition=2024 -Awarnings -O -L . -lstatic=ordinary`.
Run the same executable with rust or k. [The nine pairs](oracle/copy-baseline.csv)
gave median times of 3.260 ms for Rust and 7.119 ms for K for 262,144
requests. The median paired increase was 3.638 ms with a range of
−0.375 to 6.918 ms. The median Rust repeat difference was 0.083 ms.
Both paths used stack packets and reached 1,982,464 bytes median peak
RSS. The K path includes the checked ABI and constructing a second
argument packet. This comparison does not isolate either cost.
