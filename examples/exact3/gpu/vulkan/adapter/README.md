# Vulkan adapter

K owns native result handling, provider negotiation, retained-instance
recovery, submission and completion, and the test driver model. The
probe and context paths still need the live instance and device opening
code, native registration and the integrated queue. Use
[coverage.csv](coverage.csv) for the exact boundary.

Run `./check.sh` from this directory with the port environment sourced
and RUST_TREE set to the pinned checkout. [evidence.json](evidence.json)
covers the original scalar comparisons. The additional reports here
are named after their K unit, with `native` for the result renderer.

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
and callback decisions. The model also uses the state and violation operations below. The context still needs live device integration.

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

## Per-thread model and violation records

The host keeps a separate zeroed 14-word row per thread. K controls
publication and consumption. The [model replay](model-evidence.json)
checks 173 transitions. This includes all ten matched flags, replacing
and consuming a pending cache result, thread isolation controls, and
lazy log and profile reads. A cache error value of zero is still a
present injection.

| `gv_model_next` operation | Input and action |
|---|---|
| 1, 2 | Select a model or replace the ten matched flags in declaration order. Supply word 10. Here 0 clears selection and 1–4 select the four Rust models. |
| 3, 4 | Set cold creation or truncated fence serials using word 10. |
| 5, 6 | Save an injected result from the signed code, or take it once into words 10–11 as presence and raw value. Word 9 counts injections. |
| 7, 8 | Count a legacy render pass when word 10 is zero, or read the selected model. |
| 9 | Ask whether to evaluate the logging closure. Words 10–12 return the request plus its eight-byte prefix and newline. |
| 10 | Determine whether to read the environment for sampling. Append the format of each image or 2^32 for an empty group. Word 10 asks for one read only at the first image without a selected override. |

Words 1–7 retain selection, matched flags, both toggles, pending result
presence and code, and the legacy pass count. Word 8 returns effective
selection. Supply a restriction's byte length in word 11 and the first
16 bytes in words 12–13, little-endian. All recognized names are shorter
than 16 bytes. Explicit selection wins. The rules and audit interfaces
use zero-based model IDs with 4 for none. Convert selection 0 to 4 and
the other values to selection minus one before lending a snapshot.

The [boundary replay](audit-evidence.json) checks the order and indices
of violations from 1,105 device, image, pass, pipeline, index and
sampling calls. `gv_audit_next` takes operation 1–6 in that order, model,
input end and output count in words 0–3. The remaining inputs use raw
Vulkan values. A short output returns zero and publishes no events.
Retry with a larger loan. Accept only the published prefix starting at
the input end. Each entry holds a tag in the low word and a source
index in the high word.

| Operation | Payload after the four header words |
|---|---|
| 1 | Packed 55 enabled core features |
| 2 | Format, usage, samples, width, height, depth, layers, byte-count output |
| 3 | Constructor flag, then triples of format, samples and final layout |
| 4 | Samples, depth format or 2^32, four counts for blends, targets, bindings and attributes, then the four arrays. Blend rows hold enable, mask, source and destination. Targets hold a format. Bindings pair number with stride. Attributes hold binding, format and offset. |
| 5 | Index type |
| 6 | Linear sampler flag and format per image, with 2^32 for an empty group. Repeat the flag across multiple images. |

`gv_note_next` takes one event in word 3 and the corresponding original
payload, including image byte count. Lend the retained log after that
payload. Its first word counts occupied words after the count. Each
record starts with a byte count followed by the exact UTF-8 bytes in
little-endian words. A short loan preserves the previous prefix. Op 7
drains that prefix, returning the word count in word 3 and resetting
the log. Consume the bytes before reusing the loan. The [text comparison](note-evidence.json)
covers 1,280 distinct cases and all 19 executor image and vertex formats.
This interface accepts the executor's formats and sample counts.

## Device enablement and refusals

`gv_device_next` compares [609 cases](device-evidence.json). Operation 1
takes the 25 core profile words in 1–25, requested capabilities,
presentation, present fences and queue family in 26–29. Words 30–35
return the enabled core features, chained structures, extension suffix,
extension loaders, feedback filter and queue family. The suffix appends
four possible IDs to the profile's prior extension list, in order. They
are shader float16/int8, 16-bit storage, swapchain and swapchain
maintenance. Each occupies four bits. The oldest ID is most significant.

Operation 2 takes the maintenance flag, headless flag and fixed FIFO
override. Request 31 creates a temporary surface, 32 queries FIFO and
33 destroys it even on query failure. Supply the mode count in word 4.
Answers 90, 91 and 92 report success, creation error and query error.
Words 5 and 6 publish fixed FIFO and present fence support. Operation 3
takes the refusal count and input end. Pack each already typed reason as
a byte length and little-endian words after the four-word header. K
renders the original message, including the empty list and separators,
in storage starting at the input end. Word 3 returns its byte length.

## Instance setup

[gv_instance_next](instance.lsrk) returns 90 on success and zero for a
malformed loan or insufficient space. Word zero is the operation and
then the answer. The [472 comparisons](instance-evidence.json) use the
original loader checks, platform methods and ash creation structures.

* Start at 1 with the loader version in word 1, zero if absent. Status 2
  indicates loader failure (95), another nonzero status indicates query
  failure (94). Below 1.1 returns 91. On success use the clamped word 1
  as the ceiling for provider negotiation.
* Start at 2 with platform, validation, available count and provider count
  in words 1–4. Supply the two lists at word 8 followed by room for the
  output. Intern names by exact bytes for this loan. Surface is 1,
  headless through Android are 2–5 in platform order, maintenance and
  capabilities are 6–7 and debug utils is 8. Assign other names unique
  u64 values above 8. A nonzero query status returns 93 when a query is
  required. On 92 word 7 identifies the first missing extension. On 90
  read maintenance and count in 5–6 and the ordered enabled suffix after
  both input lists. Ignore scratch beyond the published count.
* Start at 3 with selected API, validation and matched-engine selection
  in 1–3. Use 4–10 for application API, application and engine versions,
  validation layer count, setting bits for synchronization and best
  practices, severity and type masks. Nonzero versions select the
  original application and engine names. Chain the messenger before
  the settings when validation is enabled.

## Context creation

[gv_bootstrap_next](bootstrap.lsrk) drives [75 context scenarios](bootstrap-evidence.json).
Start at 1 with platform, instance, physical device, profile, requested
capabilities and saved cache length in 1–6. Lend 18 words throughout.
Supply the completed handle in 17 and preserve the row between requests.

| Request | Host action |
|---|---|
| 11–13 | Create the device and its queue, load extensions, then create WSI only for a surface. |
| 14–16 | Install a compiler with a null cache, run the existing queue preparation protocol, then install the compiler with the prepared cache. |
| 17–18 | Create separate device and staging pools. Use the two allocation sizes and buffer address flag in 10–12. |
| 19–20 | Release an unpublished first pool on staging failure and run context teardown. |

On 90, word 15 authorizes publication of the device, cache and two pools
in 7, 8, 13 and 14. Word 9 retains the raw cache refusal from a successful
prepare. Status is nonzero on failure. Answers 91, 92 and 93 distinguish
creation, preparation and allocation failures. Preserve the original
host error until cleanup has completed.

## Instance lifetime

Use [gv_dispatch_next](dispatch.lsrk) after the instance plan is ready.
The creator retains the native entry and callback data until destruction
finishes. Lend an 18-word row throughout and put each completed handle
in word 17. Start at 1 with validation and provider flags in 1 and 2,
and zero in 5. Status reports a failed operation. The returned operation
also replaces word zero.

| Request | Host work |
|---|---|
| 11 | Create the instance through the native entry. |
| 12–13 | Ask the provider to create it and load the transferred non-null handle through the retained entry. |
| 14 | Filter the creation log using a separate operation 3 loan for each message. |
| 15 | Create the validation messenger. |
| 16–17 | Destroy the messenger, if installed, before destroying the instance. |

On 90 the instance and messenger occupy words 3 and 4, with word 5
authorizing publication. Start destruction at 2 on that published row.
A failed messenger creation releases the instance before reporting 93.
Answers 91, 92 and 94 mean creation failure, a null provider handle and
completed destruction respectively. Operation 3 takes the byte length in
word 3 and UTF-8 packed in little-endian words starting at 5. It returns
90 with the keep flag in 4. The diagnostic loan is independent of the
lifetime row. See the [117 comparisons](dispatch-evidence.json).

## Scaffolding

The original 91 Rust template lines are in *.in. The other adapter oracle
files contain 2,881 Rust, 428 Python, 101 JavaScript and 905 K lines.
The local shell runner adds 29 lines. Counts exclude vectors and generated
bindings. The 1,456 production K lines here exclude all this scaffolding.
