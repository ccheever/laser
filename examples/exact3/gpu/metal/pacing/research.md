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

## Final integrated check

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
