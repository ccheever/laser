# Vulkan adapter

K owns the preferred-device fold, selected-version bounds, full-width fence slot, terminal loss observation, Error::lost and modeled image sample and feature masks. Rust supplies the typed native results, provider calls and original candidate list. Only the version test without a live provider is replayed here.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 91 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 21 lines.

The pinned provider needs a live loader to open the required instance, enumerate its physical devices and recover a session. The Rust library excludes this host. Layer and confinement tests cover native calls and the shape of the original Rust sources, which a scalar decision replay cannot replace.

    cargo test --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --features runtime-creation --lib -- --list

## Native result ownership on compiler Update 6

The additional check compiles the unchanged native_result.rs as an oracle
and uses the K result types and renderer for the answer. The adapter
translates ABI words and lends storage. It has no diagnostic templates or
fallback. A skipped call returns no success bit and a replaced answer
flips the loss bit. Both must fail the real comparison. The K replay
includes every captured answer and short-storage controls. The joined
Wasm test checks the mutable buffer and guards a byte beyond its end.

The new files are shared/native_result.lsrk and adapter/reason.lsrk.
The existing worker code supplies ash result names and signed fallback.
The test-only Point variants occupy the same positions on every target.
The stored Refused range indexes a caller-owned byte arena. The backing
bytes must outlive the associated outcome. The runner also checks a
refusal longer than the bound for fixed messages.

## Runtime creation and retained instances

`runtime.lsrk` owns the request sequence of `with_provider`,
`checked_version` and `ReopenInstance::open`. Lend a zeroed 15-word row
to `gv_runtime` for one operation, retaining the row across replies. The
first word is both the input operation and the next host request. The
remaining words hold the capability token, validation flag, instance,
physical device, timeline flag, adapter, context, device, binding, trace
or version ceiling, destruction observation or selected version, output
length, boundary presence and raw injected result.

| Start | Host requests | Terminal answer |
|---|---|---|
| 0 | 1 open instance, 2 physical selection, 3 enumerate, 4 fences, 5 probe, 6 grant, 7 context, 8 device, 9 binding | 10 device and binding |
| 20 | 21 choose API version | 22 selected version |
| 30 | 31 retain instance and optional trace, 32 record destruction observation, 33 ask for fault, 37 count injection, 34 record returned fault, 35 open on retained instance | 36 new context |
| 38 | Repeat opening on the same retained instance | 36 new context |
| 39 | Release the retained instance and trace loans | 40 cleared identities |

A completion carries the failure flag, native code, value, optional
enumeration and borrowed reason bytes. Host identifiers are opaque u64s.
Provide 128 output bytes or the entire external error length, whichever
is larger. Status 11 returns an error and the exact byte count in word
12. A short loan or unknown operation returns zero. The caller must
keep the instance and trace alive until release, and must let the old
logical device go before requesting recovery.

The native oracle compiles the original method bodies with a scripted
instance and context. The loader, actual device and OS callbacks remain
host operations. The script compares each requested argument, including
the order of failure and cleanup, then replays the recorded responses
in K. It exercises full-width handle membership and an injected error
with a zero native code. It does not execute the ignored driver tests.

## Submission and wait requests

`gv_submit_next` consumes a borrowed row of 26 words followed by five
words per picture in presentation order. A step returns the next request
in word 0. A truncated row returns zero. Host completions use status 0
for success, 1 for a native failure or a held completion, 2 for a receive
timeout and 3 for a disconnected receiver. The raw error is a separate
i32. The caller performs one requested action and lends the same row
back. It retains the loader and device while the idle receiver is live.

| Words | Meaning |
|---|---|
| 0–3 | operation, serial, timeline semaphore or zero, extension dispatch |
| 4–8 | three fence handles, command buffer, queue |
| 9–14 | idle receiver live, absolute deadline, current time, late return gate, forced truncation for the reference model, picture count |
| 15–19 | reserved, error bits, idle operation, boundary recorder present, WSI present |
| 20–25 | arguments for the current request. A submission carries queue, command, fence, signal count, timeline semaphore and value. A wait carries timeout, object and timeline value. |
| 26 onward | acquired semaphore, signal semaphore, stage, wait value and signal value per picture |

Start with 0 end, 1 submit, 2 poll, 3 bounded wait, 4 idle until,
5 finish idle or 6 direct queue idle. Requests 10–15 order injection
and native calls for end, reset and submit. Requests 16–17 publish a
successful submission to the optional trace and WSI. Requests 20–24
check injections and pending completion. Requests 25–30 wait on a
fence, extension timeline or core timeline, in poll and blocking pairs.
Requests 31–35 handle idle injection, worker creation, receiving a
result, observing loss and recording idle. The latter recording hooks
are inert outside the corresponding test build. Terminal answers 90–95
mean success, false, true, native error, before-queue failure and queue
failure. Keep a timed-out receiver for a later finish call. Refresh the
current time at worker creation and before collecting a pending wait.

The [submission oracle](submit-evidence.json) exercises the unchanged
Rust module against a recording device. It uses real channels and a
gated idle worker, with synthetic device replies. It compares the
arguments of each native request and the distinction between a failed
reset and possibly queued work. The 218 traces have 727 steps. The
linked Wasm run uses exactly sized rows. The K-only tests include an
allocation failure when spawning the worker and short output storage.

## Context and model coverage

`gv_lifetime_next` borrows 20 words. Start at 0 for preparation and 1
for teardown. Words 1–7 hold the pacing flag, completion mode, saved
byte count, instance and device identities, pending idle and boundary
presence. Words 8–14 hold the pool, cache, semaphore, three fences and
memory. Words 15–19 hold the refusal flag and code, returned handle,
failure and pool flags. Only the host writes the reply handle. It lends
the saved bytes for request 13. Request 11 checks an injected refusal,
12 creates the optional pool, 14 retries empty, and 15–18 acquire
completion objects. On teardown, 20 retains the owners if work is
pending. Otherwise 21–29 mark the boundary, destroy the semaphore,
three fences, cache and optional pool, release memory and destroy the
device in order. Answers 90–93 report prepared, failed, retained and
destroyed. Pass the partial row into teardown even after a failure.

`gv_rules_next` applies one of eight transforms to numeric snapshots.
Operations 1–6 narrow physical limits, features, format properties, image
limits, API and extension availability, and matched feature overrides.
The model IDs follow the Rust declaration order with 4 for none. For
operations 7 and 8 the caller supplies the severity, category and
little-endian packed message bytes. K decides whether to log the message
or whether it is an advisory about pipeline creation feedback.

The [lifetime traces](lifetime-evidence.json) compare 256 preparation
and teardown sequences, including refusal, partial creation and retained
work. The [rules oracle](rules-evidence.json) compares 1,050 snapshots
and callback decisions. These partial rows still need real device
integration and the remaining model state and violation text.

## Physical device probes

The [probe oracle](probe-evidence.json) checks 420 queue lists, 168
feature queries and 145 adapter lists against the pinned Rust expressions.
It walks each actual Vulkan feature chain before the borrowed structures
expire. The comparison covers chain membership and duplicate entries.
The host remains responsible for constructing the native pointers.

Pass one row to `gv_probe_next`. Operation 1 takes the reported and
instance API ceilings in words 1–2 and a queue count in word 3. Triples
of count, flags and timestamp width start at word 8. Words 4–6 receive
the selected API, family and width. Operation 2 takes the API, advertised
bits in Rust query order, maintenance switch and two 64-bit caps. Words
6–7 receive the required query bits and maximum buffer size. Operation
3 takes a count and triples of physical handle, kind and grant starting
at word 3. The first best grant from the shared candidate arena goes to
word 2. Answers 90, 91, 92 and 94 mean success, old API, missing queue
and no grant. Short and unknown operations return zero.
