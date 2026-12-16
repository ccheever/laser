# Display pacing study

The first new slice compares measured native sizes against requested
pixels. The unmodified Pending::matches body runs against a texture loan
in the oracle. Absence of the drawable succeeds while absence of its
texture fails. Truncating the SDK width would accept a different texture
after a resize. The first three-arm replay passed 276 observations in
28 batches, including 90 extent combinations. Lean approved 10 sites
and left 26 checked. Nine seeded changes were refused.

The latency baseline in oracle/baseline.csv uses 1.2 million calls per
process, passing the same six words through optimized Rust or the native
K binding and materializing the same error on refusal. Both accepted
600,000 in every pair. Across nine alternating pairs the wall medians
were 15.95 ms Rust and 10.40 ms K. Peak process RSS medians were
2,179,072 bytes for Rust and 2,113,536 bytes for K. This is a
noisy shared host. A separate process measures runtime and adapter
overheads together. It does not measure GPU latency or establish parity.

The lifecycle slice passed 414 observations in 43 batches. It refused
20 seeded changes. The 23 default pacing and fault tests passed on the
group overlay. The unmodified Shared, Pacer and Paced methods see a
texture loan, weak-link probe and thread double in the differential run.
A real callback enters the generated GmPacingSlot binding under the
existing lock. A separate presence bit preserves serial zero. The lead's
gm_visitors calls gm_pacing_step, so importing the visitor into that file
would form a cycle. The owner imports both as siblings. No declarations
are duplicated and no K sources are concatenated for production.

A channel fixture executes the original pacing_thread loop. The real
receiver supplies jobs. Scripted SDK failures and a clock that advances
when the loop runs let the test compare reply versus fault, first-update
grace, shutdown ordering and invalidation failure. K issues operations
1280 through 1287. A duplicate reply and an answer from another run
leave a live ticket pending. The fixture never sends a stale native
completion because the original call is synchronous.

The 469-observation run passed 50 batches and private checks on all three
arms and refused 27 edits. An independent result perturbation at each of
14 binding entries changed an observation or failed an assertion. Restoring
the matching source method from the Rust tree at each entry made the
perturbation invisible, which the liveness gate rejected. The mutation
sweep tried 40 faults in each of the slot, owner and job modules. One
comparison on the wait cap was equivalent at equality.

The device slice preserves the generated GmPacingSlot row across calls.
Two fixed native retain slots replace the callback's transient Vec. The
first stores the displaced drawable and the second holds a fresh update
retired on idle. The host releases them in array order after unlocking.
K controls visibility and update handoff, lookup refusals and whether a
failed start quarantines the layer. The error loan comes from Rust String.
A seeded generator compares a million diagnostic strings through the
original pace_metal_layer method and the K binding, including exact and
almost complete markers, repetition, Unicode prefixes and embedded NULs.
The exception text sent by the SDK and the formatting of Rust public
errors still belong to the host. This is a substring check, with no file
or wire decoder. No external library was reimplemented. No private copy
of the device or manifest crate was needed. The native provider remains
in the joined graph.

The directory example's separation of identity and payload and the
layout graph's reserve-before-publish rule apply here. No source from
either example is copied. The fixed one-pending and two-release bounds
avoid an arena crossing threads. There is no new language proposal.
See NOTES.md for the remaining shared-owner changes.

## Live and differential results

The fourth module brings the suite to 503 observations in 51 batches
plus three private checks. All 54 passed native O3, ASan with UBSan,
Pilot and Node Wasm. Lean approved 48 of 91 sites for the independent
library and 331 of 375 for the Wasm replay. Residual checks stay active.
Changing the result of each of the 17 binding entries independently broke
agreement. All 17 stock substitutions were detected. This is per binding,
not a claim that each individual call site has an independent check.
All 30 explicit faults failed replay. In oracle/sweeps, kmutate sampled
40 more edits per implementation file. It refused 159 of 160. The wait
cap equality in mutation-survivors.tsv is equivalent. The sweeps used
the corresponding slice's vectors at the time of its introduction.
The replay command now includes all slices.

The lead's archive joined 36 production modules and 50 shared records.
With hooks and providers, the compiler built 54 modules and approved 601
of 1,082 sites. Node ran
the graph and checked 17 thread products. The Rust overlay matched stock
suite counts with 247 Metal and 60 painter passes. Five and seven tests
respectively were ignored by the original suites. The harness compares
the four assigned test files byte for byte and requires the 15 pacing,
8 fault and 3 compatibility cases by name. Three-arm comparison uses the
extracted Rust methods with controlled loans. Only the Cargo run exercises
the actual crate, native classes and dependent. A passed test of a native
observation alone cannot show K ownership.

## Display timing

Running the unmodified extra instrument with cargo test --offline --locked
-p exact-gpu-metal --test pacing -- --ignored on the 120 Hz display
first exited 1 on both the joined overlay and stock. The only failing
case name in each run was events / rate change. See oracle/window-initial.txt
and oracle/window-stock.txt for full instrument output. The overlay missed
cycles 119 and 153. Stock missed 147, 149 and 151. Neither the cycles nor
the measured rates were identical. The common failure name leaves the
cause unresolved. No assertion, deadline, rate tolerance or seed was
changed. The separate real-window result is reported even though the
ordinary Cargo suites skip this part.

## Harness corrections

The first attempt to call the generated record bindings failed at compile
time. The relevant rustc diagnostics were

```text
error[E0308]: mismatched types
expected `&GmLinkJob`, found `GmLinkJob`
error[E0308]: mismatched types
expected `&GmCompletion`, found `GmCompletion`
```

Passing both inputs by reference fixed the calls. A moved scripted
Instant (E0382) required the test clock to be Copy like std::time::Instant.
The overlay also needed the full timestamp comment to match one field.
The first intentional change of timeout to wait in the liveness probe
gave `subprocess.TimeoutExpired` after 30 seconds. A zero-duration wait
kept polling. The probe now returns the invalid tag 5 and the adapter
rejects it immediately. The timeout limit is unchanged. All 17 controls
ran to completion.

## Integrated check before the shared storage update

The final joined library passed the full window command with zero failures
on a 120 Hz display. The output in evidence.json includes 200 cycles per
event and teardown scenario, both 600-frame cadences on fallback and
display link, the idle check, and refusals of swapped, dropped, rate and
resize seeds. Passing the assertions does not mean every frame met its
deadline. Full-cadence display link recorded five misses, 43 doubles
and five late frames. The prior failures above remain evidence against
claiming reliable timing.

The standalone build succeeded with RUST_TREE set to a nonexistent
directory. A second nine-pair run (oracle/bench-final.csv) measured
8.47 ms Rust and 9.39 ms K with peak RSS medians of 2,195,456 and
2,113,536 bytes. K took longer on this run. Both accepted 600,000 of
1.2 million inputs per sample. The reversal from the initial baseline
makes a speed claim unwarranted.

## Shared rows, first pass

After merging aa4e82d684 the old code still matched 503 observations
and refused all 30 faults. A user interruption during the Cargo stage
required resuming that stage with ./check.sh integrate. The default suites
passed 247 and 60. The separate window instrument exited 1 with rate-change
failures in cycles 9, 17 and 31. See oracle/window-baseline.txt. This is
the same named check as the earlier stock failures.

The new GmPacingCell nests the published GmPending and GmUpdate. A single
K call exchanges the payload, chooses the outgoing retain class and
assigns the callback serial. The host converts clocks to binary64 words
at input and back at output. The mutex stores only one K row and the
native retain. There is no per-frame Rust collection. The worker's
take operation now uses the same K exchange as the callback. The queue
of presentation history belongs to the surface callback, separate from
this cell. See NOTES.md for the producer changes still required.

The first 36-edit sweep found one survivor, changing the operation
precondition from 2 to 3. A new explicit status 3 refuses invalid
operations and the regression test checks that neither row changes.
The new sweep refused 40 of 40. All sweeps in this directory use
3214567e49a7c269f30b969994aa3e2fde1541a2. Unchanged implementations
retain their original sample data and inputs. Sweeps are supplementary
measurements, never reused to satisfy the live seeded-fault check.

The new million-input comparison passes raw f32 rate and latency words
and all three binary64 update clocks through the Rust oracle and K.
It includes negative zero, both infinities, NaNs and subnormal values.
The diagnostic comparison now uses overlapping byte loans of 17 through
80 bytes to exercise the same boundary that splits a native string too
large for one u32-length binding. No multi-gigabyte allocation is needed.

With the new slot the independent library approved 195 of 239 sites.
All 527 observations passed in 57 tests including four private checks.
The Wasm replay passed 57 with 355 of 399 sites approved. The binding
audit refused 18 substitutions and replay rejected 33 explicit faults.

One unmodified Metal boundary test returned an early PresentSkipped
after Committed. The first ./check.sh exited 1 at that point. Its output
is in oracle/boundaries-failure.txt. This test supplies a drawable
directly and never starts a pacer. The identical joined build and a
separate stock run then passed all seven boundaries. Repeating the
integration stage passed 247 Metal and 60 painter tests. The cause of
the early reply remains open. The pending-row checkpoint combines the
differential logs with the resumed integration log.

The pending-row window instrument passed. Its output is in oracle/window-pending.txt.

## Shared link configurations and jobs

The old sandbox overlay unpacked a Rust Job only after dequeue. K now
constructs and validates the row before enqueue. The Rust enum exists
only while converting the caller's command. The mpsc message consists of
the generated GmLinkJob plus the native reply loan. The spawned closure
also receives a GmLinkConfig prepared by K. Core Animation ignores
latency and Metal receives its original binary32 payload. The scheduling
fixture compiles the original schedule body, including its target guards,
with observing stand-ins for the SDK. Of one million generated plans,
500,000 exercised the original Metal scheduling path. The other half
compared the projection for CA using the original range and typed input.
They do not validate iOS or tvOS scheduling. For each plan the driver
also checked a rate message and a latency message.

The first attempt at perturbing a queued command flipped its low bit.
This made Stop into a poll. The deliberately broken control gave
`subprocess.TimeoutExpired` after 30 seconds. Using the invalid external
operation 7 now makes the consumer refuse it immediately. The timeout
was unchanged. The final audit includes a separate build restoring the
original Option for the cell only. The other controls keep the K cell.
It compares all 20 binding entries with and without their result changes.

The unmodified Rust cases now yield 543 observations, plus seven private
tests in 62 batches. Two of the private tests exercise arena exchanges
through the lead's types in one invocation. They do not count as live
callbacks. All 62 passed native O3, ASan with UBSan, Pilot and Node Wasm.
The independent library approved 195 of 239 sites. The Wasm replay
approved 520 of 564. No other group's implementation is credited here.

Both changed production modules refused 40 kmutate edits apiece.
oracle/sweeps/inputs.tsv records the compiler and a digest of the
implementation, generated test entry with the selected original vectors,
and its imported providers. The focused commands print the same digest.
No vendored file enters these two graphs. Results for the other three
implementation modules are the historical samples from the same compiler,
not a second measurement. The group link hook contains no adapter entry.

## Repository checks at the shared row revision

The combined npm run check reached its budget. The exact errors are in
oracle/repository-timeout.txt. Per COMPILER.md, I ran the four parts in
sequence. All seven budget categories passed, the budget tests passed
22 of 22, issue format passed and ref-check checked 2,371 references in
337 LLP documents with zero errors and zero unchecked references.

## Link results before the independent audit

Rung 3 covers 5 files (2,160 lines). One replayed instrument (535 lines) remains at rung 0. No files are at rungs 1, 2 or 4.

The final group check rejected 37 seeded mutations. The
38-module join passed 247 Metal tests (5 ignored)
and 60 painter tests (7 ignored), including 26 named pacing, fault
and compatibility cases. Lean approved 629 sites
and retained 482 checks in the joined archive. The
joined Wasm run also verified 17 thread products.

The separate full window instrument failed. The group command exited nonzero. The final output follows.

```text
host layer lifecycle: passed
window on a screen of Some(120) frames a second
live resize: 1/61 pictures skipped
pacing fallback at the Full cadence of a 120 Hz display: 600 frames over 5.048 s, period 8.33 ms: missed 0, doubled 1, late 455
pacing display link at the Full cadence of a 120 Hz display: 600 frames over 5.000 s, period 8.33 ms: missed 1, doubled 2, late 0
pacing seed swap of two valid updates at the Full cadence of a 120 Hz display: refused: ["frame 10 presented drawable 1274; its update handed 1273", "frame 11 presented drawable 1273; its update handed 1274"]
pacing seed dropped presented handler at the Full cadence of a 120 Hz display: refused: ["frame 20: no presented handler ran"]
pacing fallback at the Half cadence of a 120 Hz display: 600 frames over 9.989 s, period 16.67 ms: missed 0, doubled 4, late 0
pacing display link at the Half cadence of a 120 Hz display: 600 frames over 9.983 s, period 16.67 ms: missed 0, doubled 0, late 0
pacing seed swap of two valid updates at the Half cadence of a 120 Hz display: refused: ["frame 10 presented drawable 2479; its update handed 2478", "frame 11 presented drawable 2478; its update handed 2479"]
pacing seed dropped presented handler at the Half cadence of a 120 Hz display: refused: ["frame 20: no presented handler ran"]
power: paused true after 200 ms idle; updates in the next second 0; process CPU 0:03.82 -> 0:03.82
cycles resize away and back: 200; threads 9 after the first, 8 at the end; device bytes 2768896, 2768896
cycles rate change: 200; threads 9 after the first, 8 at the end; device bytes 2768896, 2506752
cycles occlusion: 200; threads 9 after the first, 10 at the end; device bytes 2768896, 3031040
cycles suspension and return: 200; threads 11 after the first, 10 at the end; device bytes 3031040, 2768896
cycles lost device: 200; threads 10 after the first, 16 at the end; device bytes 2768896, 2768896
cycles seeded rate setter that sets nothing: 4; threads 17 after the first, 16 at the end; device bytes 2768896, 2768896
cycles seeded resize that skips every present: 4; threads 11 after the first, 8 at the end; device bytes 2211840, 1982464
cycles seed rate setter: refused: seeded rate setter that sets nothing cycle 0: updates at 120.0 Hz after setting 30
cycles seed resize: refused: seeded resize that skips every present cycle 0: drawableSize changed outside the executor; fix: disable automatic drawable resizing and reattach the layer
FAIL events: lost device: 6 threads outlived their cycles
teardown first update after the stop: 200 cycles; threads back to the first cycle's 7 after 7.911542ms
teardown a layer that stays suspended: 200 cycles; threads back to the first cycle's 7 after 5.6294185s
teardown a device lost at once: 200 cycles; threads back to the first cycle's 6 after 5.666961708s
pacing: 1 failures
```

## Matched events check

I ran the unchanged events subset on the joined archive and then on
the stock tree. Both commands exited 1. See oracle/events-comparison.json,
oracle/events-joined.txt and oracle/events-stock.txt. The command was
`cargo test --offline --locked -p exact-gpu-metal --test pacing -- --ignored --only events`.

| Event | Full joined run | Events only, joined | Events only, stock |
|---|---|---|---|
| Lost device | 10 to 16 threads | 10 to 15 | 10 to 32 |
| Occlusion | 9 to 10 threads | 8 to 25 | 9 to 11 |
| Rate change | Passed | Three misses | Passed |

The full run and both controls passed the per-cycle pacing-object and
device-byte checks. In the full run all three teardown probes returned
to their first-cycle thread counts. The event limit counts every thread
in the process with ps. It does not identify the owners of those threads.
The paired stock failure makes device-loss attribution uncertain. The
additional joined failures on rate and occlusion remain unexplained.
No repeat supersedes the failed full run.

The events-only failures follow, joined first and stock second.

```text
FAIL events: rate change cycle 15: updates at 11.8 Hz after setting 60
FAIL events: rate change cycle 16: updates at 4.3 Hz after setting 30
FAIL events: rate change cycle 17: updates at 31.5 Hz after setting 60
FAIL events: occlusion: 17 threads outlived their cycles
FAIL events: lost device: 5 threads outlived their cycles
pacing: 5 failures
FAIL events: lost device: 22 threads outlived their cycles
pacing: 1 failures
```

After staging the final evidence files, npm run check passed all four parts
in 49.58 seconds. The earlier timeout output remains recorded.

## Pacing checks after the lane handoff

The lead took pacing in 0846c3ee3f after its lane retired. The merged
driver reran the same 37 fixed faults on every invocation. The full
afb487de6a scratch run and the group's published evidence agreed on
both pins and every positive refusal count. The recorded run contained
37 failing test invocations on the changed copies. The original
generator and positive and negative test functions were unchanged.
All imported K, templates, expressions and the 90,111-byte generated
test program matched that run.

The driver now verifies the five [per-file records](oracle/seeded/)
using the lead's common checker. These cover 9 faults in gm_pacing,
3 in device, 11 in jobs, 11 in owner and 3 in store. Each record
includes both pins, all imported K, the generated program, vector
and script hashes, edits, failure counts and checksum. Nine stale
input trials failed, covering the two pins, a K module, the shared
schema, vectors, replay source, driver, specification and saved result.
No new sweep was needed. The separate broad sweep accepts only one
changed module at a time. The fast wasm32 stage passed the unchanged
cell, job and full programs with 4, 12 and 62 tests respectively.

The combined driver exercised 543 observations in 62 tests per arm
and on wasm32, verified the 37 recorded refusals and rejected 20
binding substitutions. Its command log contains one positive Laser
test invocation. The joined Metal and painter suites passed 247
and 60 tests respectively, with five and seven ignored. The host
layer lifecycle passed. The display was asleep and the optional
instrument returned 77. Its coverage stays at rung 0. The pacing
row remains partial and now lists the shared history used in the
joined overlay for publication and ordered readback.

## Executor and direct display cells at b055591f52

The old executor held an Option of a Rust Pending under the surface
mutex. The direct paced source also held a Rust Pending across frames.
The joined adapter now stores the same K cell as the callback in each
of those places. The cells have distinct owners. The link can deliver
another update while a frame still holds the first. The old serial is
checked when the frame gives the update back. The native drawable is
borrowed under its lock. A replaced or unused retain drops after the
guard expires. The [transfer contract](../EXPORTS.md#pending-display-updates)
describes the exact operation tags.

The [binding probe](../oracle/binding_probe.rs) checks the raw payload
of a NaN, negative zero, a subnormal timestamp, serial zero and the
largest pointer-sized drawable id. A tick without a drawable allows
a different frame extent. The retained 32 by 32 drawable rejects a
64 by 64 extent. The probe checks its identity on return through the
resize path and rejects the stale return after a newer callback.
Submission consumes an update once. An abandoned binding clears both
the slot and the live flag. Five isolated omissions each failed their
specific assertion. The three additional startup, state and take
checks now run inside the combined driver on the original test names.

### Handoff timing and memory

Run `GM_PACING_BENCH=handoff ./check.sh bench` here. The optimized
Rust and K paths share the same driver and types extracted from the
pinned source. The driver clones the reference to the slot, locks
once to replace and once to take, then compares every field and the
optional token. The K path uses the actual cell adapter and generated
binding. A nonzero machine word stands in for an opaque drawable.
There are no SDK calls, native reference operations or concurrent
writers in this measurement.

The [nine alternating pairs](oracle/handoff-baseline.csv) accepted
all 250,000 transfers per arm. Median elapsed time was 2,476,125 ns
for Rust and 8,955,542 ns for the K path. The K path was slower in
seven pairs. These samples vary under fleet load. They measure this
isolated loop only. Both processes had a median peak resident size of
1,982,464 bytes. The payload inside the mutex grew from 56 bytes to
72. A separate scratch test of the integrated Apple types confirmed
both sizes and the single-word optional drawable. Four unmodified
handoff, resize and wake tests passed alongside the layout check.
The default benchmark still accepted 600,000 latency inputs per arm
in each of nine pairs.

## Independent audit and replay

The first audit observed the paused flag only through a desktop Apple
test. The new delivery matrix uses the original seed to make the
distinction portable. The M12 omission failed seven batches. Adding
the 22 stock limit observations before changing K reproduced the
integer overflow trap in three batches. Each counter now wraps at the
width of its Rust field. The checked path returns the snapshot after
earlier writes, including the resize flag and the update timestamp
when idle is the first overflow. The live adapter agreed with both
stock builds on results, pending serials and post-panic fields.

All 629 observations and eight private tests passed in 71 batches
on each of native O3, sanitized native, Pilot and Wasm. The library
approved 222 of 242 Lean sites and the Wasm test entry 637 of 660.
The checker rejected 38 explicit mutations and 20 correct-answer
substitutions. Each of three generated streams matched on a million
inputs. Of the diagnostic strings, 509,932 required quarantine.
The production chunk iterator also covered u32::MAX offsets and
the scanner covered all 16 possible marker splits on smaller inputs.

Both edited K modules were swept with at most two concurrent jobs
and a smaller first pass. That pass caught 69 of the 80 changes.
Ten more failed on the full focused cases. The only equivalent change
returns the 5 ms wait bound on equality. Three unaffected suites
matched their earlier staged sources exactly. All 200 samples now have
input hashes. See AUDIT-RESPONSE.md for the stale-input tests.

The post-audit latency validation medians across nine alternating pairs
were 9.16 ms Rust and 10.26 ms K. Each accepted the same 600,000 of
1.2 million words. Median maximum RSS was 2,195,456 bytes for Rust
and 2,113,536 bytes for K. The shared machine and the short duration
make these figures unsuitable for a performance claim.

### Isolating Cargo controls

After an immediate device loss, the first new joined run found a minimum
of six threads in 30 seconds against five after the first cycle. Every
weak probe released. The same executable later passed teardown alone
with a baseline of six. No per-thread attribution is available.

The first stock attempt used a fresh copy of the sources and the same
Cargo target. It reused the joined executable and is excluded from
stock results. The warnings came from the overlay and the executable
still defined _laser_gm_link_slot_profile. The revised control uses
a separate target and verifies the linked symbol in each executable.
The previous events-only and boundary stock runs did recompile the
original package according to their Cargo logs.

The isolated joined build included 46 production modules. Lean approved
969 sites and kept 602 runtime checks in both linked artifacts. Cargo
passed 247 Metal tests with five ignored and 60 painter tests with seven
ignored. The original full display test then reported zero failures.
Each teardown case ran 200 cycles. After immediate device loss, threads
returned to six in 5.46 seconds. The earlier first-cycle minimum was
five. No threshold or assertion changed. This earns Apple rung 3 for
the window row while leaving the earlier failure unexplained.

The isolated stock control compiled its own Metal package and lacked
the K slot symbol. The executable hashes and symbol observations are
in evidence.json. Stock reported one failure, "FAIL events: occlusion:
4 threads outlived their cycles". It passed the device-loss teardown at
a baseline of nine. The joined and stock runs used the same test inputs
and limits. These variable process counts do not establish attribution.

The final repository check passed in 45.95 seconds, including all
22 budget tests and 2,475 checked references with zero errors.

## Merge with 2eb275736a

The merge keeps the presentation history and executor handoff along
with the link counter overflow profile and pause handling. The joined
check at 1274e566b9 replayed 629 observations in 71 tests per build,
checked the staged sources and edits for all 38 saved refusals and
verified the five sweep records. The joined Apple run passed 247 Metal
and 60 painter tests. Five Metal and seven painter tests were ignored.

The separate window instrument passed host layer lifecycle and exited
77 because the display was asleep. The new evidence records that run.
The earlier successful live run and its stock comparison are preserved
in the integration revision 2eb275736a, in this study and in the saved
window logs. The coverage row relies on that earlier live run.
