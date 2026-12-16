# Vulkan ownership and parallel work

The lead owns this directory's root files, shared.lsrk, vendor, core and the
combined oracle. Each other writer edits only its named subdirectory, including
its own coverage.csv, check.sh, evidence, research and adapter fragments.
[GROUPS.tsv](GROUPS.tsv) assigns 120 files (48,021 physical lines) once.
A row includes inline tests, macros and feature variants of its files.
The root coverage table covers core only. No group counts a dependency.
Test support and fixtures remain Rust. Test-only groups supply replay inputs
and adapters for the K owners, never a second implementation.

## Frozen interface

[shared.lsrk](shared.lsrk) remains the only definition of the original
64 exchange records. Keep it byte-identical. Update 6 adds one defining
module per new record in [shared/](shared/). The published field order,
types and names are fixed. Add another record for any later variation.
[EXPORTS.md](EXPORTS.md) names the stable operations. [NEEDS.md](NEEDS.md)
lists the types to obtain from other crates.

Stage each module and the schema beside its consumer and import the
names it uses, including nested field types. Use Gv, gv_, GV_ and
test_gv_ prefixes and include the group name on private helpers. List
production files in join.txt in dependency order, relative to the
group. The combined runner assembles the private group helpers and
vendor providers in scratch and imports the frozen schema plus native_result, provider, context and
adapter as siblings. Keep conflicting vendor graphs separate.
Manifest includes its own shader snapshot. Pass validated device wire
tags or immutable bytes between them. Scalar and slice exports carry
host calls. The published storage and callback modules have a separate
shared consumer that tests their imports together.
See [the import trial](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).

A table reference is a u32 row in the owner's arena, 0xffffffff absent.
Collections name span rows (start and count, half open) or private tables.
A byte total, timestamp, serial, borrowed native identity or submission uses
all 64 bits. Lifetimes follow generation and ticket, never a saved pointer.
Use device wire tags and Vulkan raw numbers. Flags are 0/1, floats raw bits.
Other sums use Rust declaration order from zero including gated variants.
Platform is optional (0 none, 1 headless, 2 Xlib, 3 Wayland, 4 Android).
Path is legacy 0, core 1, extension 2. Error.kind selects extent, transform,
Vulkan or refused text. Receipt.kind is absent 0, unreported 1, presented 2.
GvResult.status is done 0, request 1, refusal 2, capacity 3 or stale 4.
Count attempted work in progress and return remaining credit on normal refusal.
Discard unpublished work on trap and report unknown charge.

### Published device inputs

Keep [device shared modules](vendor/device/shared/) together in scratch.
Import GdHandle and GdHandles from handle.lsrk, GdShaderKey and the
module table from shader_key.lsrk, and GdStream and descriptor types
from command.lsrk. Import result and argument types even if they are
only inferred in the caller. Use the device generation and index as
the local GvObjectEntry identity within its namespace. The value stored
in the handle table can identify the retained object or shader row.
Check the generation before publishing. See [the working example](oracle/device_rows.lsrk).
The device writer is usable for frame construction. Reading finished
commands and owning reflection across frames are separate requests.

## Owners and dependency order

The needs column describes final links. Ready groups can start on frozen rows
and recorded inputs while providers are in flight. Keep those fixtures out of
production. All groups can start. Full device replay still needs the live queue and corpus. Each
row below owns its state, reserves storage before mutation and releases its
own allocations on refusal or close unless the transfer below has committed.

| Group | Lines | K entry points and transfers |
|---|---:|---|
| core | 816 | gv_profile_select consumes GvFeatures and publishes GvProfile or refusal. gv_supported_capabilities and gv_grant read that copy. gv_convert and usage functions translate device tags. gv_slot_get/set update one pass's bindings. gv_timing_step owns a ten-receipt FIFO per chain, publishes eviction, report, expiry or drain exactly once. |
| workers | 3,108 | gv_workers_step handles a generation-local ticket queue. gv_join_step and gv_pipeline_step handle join and compile completions. Keep the worker and unfinished join until collection. gv_cache_read/seal and gv_cache_warm own the envelope, refusal and GvCacheReport, releasing rejected bytes. |
| access | 1,877 | gv_access_enter/flush stage GvAccess, GvScope and GvBarrier rows. gv_transfer_reserve/finish/abort own staging chunks and readbacks. gv_timestamp_begin/finish loan query pools through a flight. Publish layout changes and quotas only on acceptance. |
| admission | 2,744 | gv_preflight_begin/command bind GvFormat limits, descriptors, GvBound and minimums to a validation view. Stop at first failing command. Drop overlays without touching live resources. |
| adapter | 3,589 | gv_adapter_probe/choose/open and gv_submit_step consume properties, extensions, GvProfile and native results. Publish GvContext and a borrowed GvBinding only after grant. Roll back partially built devices in reverse order. Distinguish pre-submit from queue failure. Own native result classification and diagnostic text. |
| objects | 2,717 | gv_objects_stage/commit/abort and gv_pass_evict build GvObject, view, layout, pipeline and framebuffer tables. Retain dependent refs. Move displaced rows to GvRetired, drop at completion. Cache invalidation uses view identity. |
| commands | 2,958 | gv_classify and gv_record_step turn a command range and GvPicture rows into GvWork and GvRecording. Own encoder and pool until flight transfer. Abort private passes and transfers. Keep borrowed attachment views until drain, never destroy the lent image. |
| windows | 4,086 | gv_window_step and gv_chain_step consume platform, GvConfiguration, acquisition and present results. Retain the native window through chain destruction. Emit per-image GvImage and GvAcquireSlot, release temporary draw resources on completion. |
| clock | 4,876 | gv_source_step, gv_sink_publish and gv_executor_step own run, pending update, deadline, worker and closing generation. Accept only current requests, collect the stopped worker, retain timed-out joins. Drive core timing queues. |
| present | 4,097 | gv_surface_step, gv_acquire and gv_present_step own current and retired chains, ordered pictures and pending faults. An aborted recording retains acquisition for retry. Track image fences separately from submission completion. Release by evidence, closure or confirmed loss. |
| queue | 3,796 | gv_queue_open/submit/poll/recover/close own GvQueue and generation. Verify manifests before publishing shaders. Commit table, staged objects, hazards and GvFlight together on queue acceptance. Reap in serial order, deliver replies once. Retain uncertain flights through closure or loss. |
| walk | 3,064 | Replay presentation model prefixes, witnesses and driver events against gv_surface_step and gv_queue_recover. Compare order, retained handles and outstanding work after every call. |
| corpus | 3,100 | Feed baked fixtures, generated frames and lifecycle traces into gv_queue_submit/poll. Compare reply order, pixels, refusals and counters. Keep build.rs and baking as oracle support. |
| processor | 2,062 | Supply CPU observation traces and processor test vectors for GvSample consumers. OS counters and test parsers remain oracle inputs. |
| readings | 5,131 | Drive the integrated queue with probes. gv_reading_step owns example scheduling, sample rows and cache file requests. Replay admission, launch and frame-bar judges against those rows. |

## Host effects and integration

K emits one GvRequest carrying generation, fresh ticket, operation, target,
arguments and an optional span. Use the frozen operation ranges from the initial assignment.
Multiply the group number by 256 and add local opcode 0..255. The first
thirteen groups have their one-based row number. Readings has 14 and
processor has 15 even though processor fixtures precede readings in link order. Document
each opcode locally. The shim performs that one effect and returns the same
generation and ticket, raw result, status, value and count. Consume it once.
Reject stale completions without republishing or retrying the operation.
Keep prior effects and the current owner across suspension. Cancellation
must schedule owned releases before forgetting the owner. Host calls include
Vulkan dispatch, mapping, window handles, clocks, files and worker primitives.
Do not hide ranking, allocation decisions, synchronization policy or retries
in the shim. Pure platform binding files may stay untouched under PORTING.md.

Run group checks independently, then link in the order above. The root oracle
owns the final overlay of unmodified tests and a real dependent (gpu-census
on Linux). The portable presentation sample is useful on macOS even though
the shipping library is gated off there. A gated-out test is no evidence.

## Core calls available now

Read [core/join.txt](core/join.txt) in order. For profile selection place the
unchanged [radix formatter](vendor/base/006/radix.lsrk) and the public
gd_has function from [device](vendor/device/table.lsrk) before the group.
The build extracts only this complete function from the vendored table.
Use the import shown in oracle/check.py for the shared types. Native ABI
callers never expose an arena. Inside a joined K owner call the slot helpers
directly. The adapter under oracle/ is test scaffolding.

### Wire conversions

gv_convert takes a kind and a device wire value, returning the native tag
or UINT32_MAX. Kinds 0 through 16 in order are format, samples, vertex
format, step, topology, cull, front face, index, compare, blend factor,
blend operation, address, filter, mipmap, stages, binding and store.
Sample counts use 1, 2 and 4. gv_buffer_usage consumes usage bits.
gv_texture_usage consumes format, samples, usage and a presentation flag.
The caller supplies admitted device descriptors.

### Profile

Pass ten words in GvFeatures order, an initially empty slice of answers,
and space for 25 result words in GvProfile order. The feature bit indices
from zero are robust buffer access, dynamic rendering, synchronization2,
timeline semaphore, extended dynamic state, maintenance5, robust buffer
access2, independent blend, indirect first instance, anisotropy, full
32-bit draw index, ASTC LDR, BC, ETC2, shader float16, 16-bit storage
buffer, 16-bit uniform and storage buffer, and a lazily allocated heap.

gv_profile_select returns 1 through 14 for the next lookup. Append the
answer as 0 or 1 and repeat with the same inputs. A recorded provider
can read bit (lookup minus one) of the extensions word. Live providers
may return different answers to repeated probes. The order of bit indices
is dynamic rendering, renderpass2, depth/stencil resolve, synchronization2,
copy commands2, timeline semaphore, extended dynamic state, pipeline
creation feedback, maintenance5, robustness2, display timing, swapchain,
shader float16/int8 and 16-bit storage. Only 0 publishes the profile.
15 refuses the device, and 16 needs a larger loan. At most 16 answers fit
the protocol. gv_profile_refusal writes the 83-byte refusal.

gv_profile_names takes the profile and a paced flag and returns the number
of zero-based extension indices written into 11 words. gv_clamp_anisotropy
takes enabled, limit and requested. gv_supported_capabilities returns the
mask. gv_grant takes the profile and request mask. It returns zero on
success or a UTF-8 byte count in a 384-byte loan. The two text writers
and the name writer return UINT32_MAX on insufficient output storage.

### Slots and receipts

Start a fresh Arena[GvSlot] per binding namespace and pass. gv_slot_set
takes the mutable arena and item, returning 0 unchanged, 1 changed or 3
refused without change. gv_slot_get returns a live position or UINT32_MAX.
Read words 0 through 3 with gv_slot_word before inserting again. The pass
owns and discards the arena. Do not retain indices across set calls.

For gv_timing_step lend 32 zeroed u64 words once per chain, retain them
opaquely, then pass op, present id, submission, time and 11 scratch reply
words on each call. Operations 1 through 11 are issue tag, latest tag,
exhausted, push, replace expiry, earliest expiry, expire, reported, drain,
length and empty. Only push needs a nonzero present id. A missing answer
returns 0, values and unreported receipts return 1, presentation with time
returns 2, short loans return 3 and invalid operations or tag misuse return
4. Reply word zero counts following words. Expire and drain return the
ordered submissions. Reported returns the submission and optionally its
time. Consume each reply before the next operation. Drain before releasing
a chain that still owes replies.

## Verified imports and combined build

With 3214567e all 64 integer records and 407 fields pass through two
consumers of the same declaration file on native O3, native sanitizers,
Pilot and wasm32. The graph also builds for explicit native64 with Lean.
The probe in oracle/schema.py supplies a distinct value for each field,
including negative i32s and u64s above 32 bits, and checks the result.

The old LSR0203 restriction on arena and record edits no longer applies
to these ordinary imports. The calling K owner creates an arena, lends
it to a sibling and retains its storage for the enclosing invocation.
Use a private function parameter for a named local predicate. A retained
choice uses a tag with a match.

Run `./check.sh rows` to reproduce the [mutable array trial](row-evidence.json).
All 103 public records in the schema and 32 sibling modules work in
`FixedArray[Record,2]`. Import the declaration into both the caller and
the writer. Pass `edit rows: rows.as_mut_slice()` to a sibling taking
`edit rows: Slice[Record]`. No private copy of a type is needed. This
also works for GvNativeOutcome with its nested GvError. The two-element
trial checks 717 scalar leaves across 712 direct fields, rejects an
out-of-range write and checks that the other row is unchanged.

The standalone GvSlots owner now imports GvSlot from shared.lsrk.
Its executable slot methods must still precede the owner in that file.
The compiler only accepts schema dependencies in owner mode. Ordinary
consumers can import public operations. Join private implementations
where another fragment calls them by name, or publish a public function
for use across modules. A sibling's ABI is emitted in its own bindings.
The combined harness retains one root binding for its callers. See [the publication record](shared/checkpoints.tsv) for
the per-module native and wasm32 checks.

Run `./check.sh build` for the fleet's joined build. Both native64 and
wasm32 compile the same production graph with `--release --lean`.
Read GROUPS.tsv and each join.txt in order. Access lists its six owner/
units directly after the six kernels. Follow admission/join.txt with
admission/owner.txt. Resolve the Windows surface_entry.lsrk alias to
shared/surface.lsrk so the local surface implementation stays distinct.
Hoist imports by module and symbol. Stage the original shared.lsrk and
the published providers by name. In particular, shared/hazards.lsrk is
an imported sibling and access/hazards.lsrk contributes root code.
Append the remaining unreferenced helpers to the staged native_result
sibling. This covers all 32 modules without adding public Arena functions
to the Wasm ABI. Group sources and provider files stay unchanged.

The workers manifest supplies six portable units. Under workers/owner/
the compiler, handoff,
warm_queue and compiler_owner sources are private in the production
graph. Both targets check them with their callers. Only owner mode emits
a persistent session. The full integration check separately runs the
production recipe in workers/oracle/owner.py. Owner mode compiles Rust
metadata internally, so keep it outside the fleet build. Link worker/libgvcompiler.a beside
libvulkan.a and load worker/ownerabi/gvcompiler.rs as worker_bridge::compiler.
The generated session keeps its own private copies of executable helper
bodies. No Rust compiler runs in build mode.

An empty manifest explicitly marks a group with no production K. A
missing manifest or omitted source fails the build. The full check
invokes the same build command with the Rust tree and lane paths unset.
Require a fresh build.json recording exactly two K target builds.
Before replay, compare its digest to the compiled root. Enumerate the K
files in every group and its owner directory independently of join.txt.
Check for a single entry in the report and one complete body in the root
after import hoisting. Private units have no portable ABI to inspect.
Replay the resulting artifacts directly under $CARGO_TARGET_DIR/vulkan_join.

Run ./check.sh joined to check the shared rows and assemble the production
archive without invoking each group's oracle. The default ./check.sh
runs core and each landed group's check in ledger order, then builds
the combined archive and writes combined-evidence.json. Group checkers
must be independently runnable from their own directory. The lead stages
one copy of each vendor provider. Group paths in join.txt must name local
production units only, never tests, generated helpers or copies of other
groups. A standalone owner is qualified separately by its group. Oracle
groups may have no production units. See LEAD-NOTES.md for current issues.

## Worker calls available now

The workers group is open. Its [calling convention](workers/README.md)
describes the generation-local queue, launch, native job, cache and join
loans. For a joined production build, read [the worker order](workers/join.txt)
after core. Prepend GM_SPACE from vendor/manifest/bytes.lsrk and the
unchanged vendor/manifest/hash.lsrk once. Use core's copy of the base
radix functions. A local step number identifies a synchronous
operation only. For work that survives the calling scope, transport the
step with the containing GvTask generation and ticket as specified above.
The integrated queue and actual Vulkan host are still needed for that path.

The root runs the thread tests twice, once with the worker library and
once with libvulkan.a from the joint build. The latter run must reproduce
the stock trace and pass the same number of thread tests. Where Android
is installed the aggregate also checks the five worker adapters alongside
the core adapters and both dependent interfaces. No cross build counts as
an executed Vulkan test.

## Available implementations for group lanes

All published input paths and needs remain fixed. Only adapter is assigned
to the lead. The other unfinished groups are open for staffing. The isolated entry points
below are available to callers. The broader queue owners in the design
table remain planned until their file ledgers claim them.

| Source group | Available K calls, with the group prefix | Lifetime at the current boundary |
|---|---|---|
| access | gv_access_enter, lower, ticks, reserve | One state per subresource. Keep the staging and timestamp loans through the decision. |
| admission | gv_admission_compute, binding, footprint, image, index | Borrow the selected format and limits. No effects on refusal. |
| adapter | gv_adapter_choose, version, slot, lost, observe, model | Preserve the winner across probes and the observed loss flag through a generation. |
| objects | gv_objects_lazy, evict, feedback, mip | Supply property flags or key-ordered last-use serials. Release the returned victim before the next selection. |
| commands | gv_commands_classify, zero, viewport | Command order, target information and viewport words are one-frame loans. |
| windows | gv_windows_config, answer | The caller retains a suboptimal observation across swapchain replacements. |
| clock | gv_clock_target, observe, rearm, poll | The source retains the callback state while K decides which pending update or fault survives. |
| present | gv_present_acquire, queued, extent | Feed the wait, reset and acquire answers back to the pending operation before advancing the slot. |
| queue | gv_queue_reap, faults, offscreen | Publish only the confirmed completion and fault prefixes. The live objects remain with the host. |
| processor | gv_processor_mean, spread | Consume a typed snapshot and a scratch column. No parsing at the K boundary. |
| readings | gv_readings_directory, spans, thermal | File metadata and clocks come from the host. K checks access and computes measurement outcomes. |

The adapter also provides [gv_instance_next and gv_bootstrap_next](adapter/README.md#instance-setup)
for version and extension negotiation, verification settings, queue
preparation and two-pool creation. [gv_dispatch_next](adapter/README.md#instance-lifetime)
owns instance and messenger publication, log filtering and release
ordering. The caller retains all native handles
and callback storage until K requests cleanup or publishes the context.

The remaining two groups, walk and corpus, are test drivers. They use the
present and commands implementations respectively and supply no duplicate
production code. Admission uses vendor/device/types.lsrk unchanged in the
standalone and combined builds. The root stages a single copy in the
combined archive. The validation and flight companions use separate
modules. Neither copies an upstream declaration.


## Adapter calls on Update 7

Read the [adapter ABI](adapter/README.md) before lending a row. Preserve
the row until a terminal answer. Native handles and echoed identifiers
are opaque 64-bit values. Keep their actual backing objects alive for
the requested duration. K decides whether to publish, destroy or retain
each partially created context. The caller must retain the instance
independently of the old device through a recovery.

| K entry | Rust counterpart and scope |
|---|---|
| gv_runtime | with_provider, checked_version and ReopenInstance retain, open and release |
| gv_submit_next | Submit, completion, fence and timeline waits, bounded queue idle, late collection |
| gv_rules_next | Model restrictions and validation message filters |
| gv_lifetime_next | Context::prepare and Drop |
| gv_probe_next | Adapter::probe query plan and choose over shared candidate rows |
| gv_device_next | Device enablement, loader selection, FIFO probe and choose refusal list |
| gv_model_next | Selection, matching, logging, injection and render pass counters on each calling thread |
| gv_audit_next | Device, image, pass, pipeline, index and sampling checks in the model |
| gv_note_next | Ordered model violation bytes and take_violations |

See the [adapter ledger](adapter/coverage.csv) for the two partial native
paths. All 13 other unfinished groups are open and ready. Every assigned
group already has a directory. Keep existing writer boundaries.
