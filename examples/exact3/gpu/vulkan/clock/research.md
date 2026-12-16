# Clock evidence limits

K computes display target phase, observation acceptance and wake requests, run rearming and terminal poll handling. The oracle compares against the unmodified State and worker polling functions including their wake count, retained error and update fields. Timestamps and rates are integers.

FrameExecutor startup, retirement and deadline cases require the full queue and a real or injected update source. Hardware callbacks use Android Choreographer and ALooper. Darwin does not compile the crate library with frame-pacing, so the original integrated cases do not execute here.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

The Rust reference uses u128. For a nonzero u32 rate, a full elapsed
second exceeds the threshold regardless of phase. The remainder of the
elapsed nanoseconds modulo a second, multiplied by that rate and added
to the carried phase, fits u64. Tests include u64::MAX, rate boundaries,
both sides of a rounded slot, regressions and the fourth missed event.

## Target phase baseline

[Raw alternating samples](oracle/phase-samples.txt) compare the original
State::target_phase against the generated ABI in optimized builds. One warmup
and nine measured pairs agree on all checksums. Neither inner loop allocates.
The 120-byte Rust State also holds unrelated fields. The 48-byte K loan
only holds the phase operation. These sizes exclude stack temporaries and
do not measure integrated memory use. On this loaded machine both series
show large outliers. No inference of parity follows.

## Callback handoff

The additional Rust probe calls the original private State and UpdateSink.
It records 141 before and after loans including the regression inputs,
stale requests, backlog and a deterministic seed. All 15 tests passed on
three native arms and Wasm. The fault wake bit in the capture is an
expected policy assertion because the park token has no query operation.
The adapter test is needed for live synchronization. The getter cursor
separates querying from publication, including a second run check.

## Executor decisions

A stopped join retains its deadline through failed probes. A ready replacement
gets its own deadline. The K transition returns a typed request serialized into
the state loan and consumes the echoed generation and ticket exactly once.
Separate per-worker storage survives the close timeout. The live queue, native
device, BTree collections and string ownership still require a host.
A first sweep of the source machine rejected 38 of 40 edits. Both survivors
change only which equal deadline supplies the same value.

## Platform and integration trial

A disposable Darwin enablement selected the library, normal dependencies,
the Window enum variant used by surface tests and the Darwin clock ID.
The 117 runnable Rust unit tests passed with 153 ignored. A first adapter
run passed 116 and failed the 100 ms worker interrupt bound at
pacing_worker.rs:247. Two of three isolated reruns passed. A repeat of
the entire binary failed at that bound again. The hardware tests did
not run. Keep the failed observations independent of later passes.

The Android protocol was exercised with scripted library, looper, readiness,
rate and attachment results. A poll error unpublishes the looper before
unloading. No native Android symbol or pointer was available to check.

## Mode ownership and costs

The K chain table uses one count and 272 bytes per reserved surface.
Insertion and removal move a suffix, lookup is binary search and next
pending walks in key order. Insertion refusal preserves the published
table. A caller can grow by copying the loan. A drain needs room for the
whole batch before it removes the row. A clock loan has one writer and
does not persist a borrowed native address. Unpublished trap work must
be discarded. The device keeps its real BTreeMap and BTreeSet in the
portable adapter. K drives the separate timing input replay.
The conversion of a thread handle or mutex-protected fault to a token
does not establish ownership of that host allocation.

The two generation survivors showed that stale fields outside an option
and an older end-generation call could overwrite the maximum. The new
tests give absent old devices a nonzero stale payload and end a generation
below the high-water mark. The second sweep rejected all 40 changes.

## Combined group check

The 29 extended checks include a fixed 141-vector Rust handoff replay,
private cursor and misuse checks, stale replies, signal and join ordering,
generation recovery and timing storage. The original group replay remains
separate so its 416 vectors and mutation history stay reproducible.
The new replay passed native optimized, forced-check sanitizer, Pilot and
release Wasm. At this revision Lean approved 527/681 production sites in
the group graph including the core and worker providers. The 154 residual
sites are still checked. The larger Wasm replay including tests reported
1144/1317. Native and Wasm totals cover different roots.

The full group suite includes host-only Rust controls. Passing one of
those controls does not establish execution of K. The differential compares
all loan words and return codes. Core receipt and workers join logic are
consumed unchanged and do not earn additional source rows here.
