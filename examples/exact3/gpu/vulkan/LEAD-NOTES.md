# Vulkan integration

## Staffing after Update 7

[GROUPS.tsv](GROUPS.tsv) is the staffing record. Core is done and the
lead is working on adapter. The other 13 groups are open and ready. All
15 directories already exist. Each contains a starting ledger and oracle.
Use the existing directory and edit only the group you were assigned.
Build the group with its own check.sh. The combined check stages a copy
of each open group so its evidence stays with the assigned writer.

The 32 [published modules](EXPORTS.md) cover the inventoried Vulkan
dependencies. See the sections below for imports and the Rust files
they serve. An unfinished final dependency does not prevent starting
a file. Keep any required temporary fixture isolated and report it.
Requests for other owners are in [NEEDS.md](NEEDS.md).

## All groups

### Fixed-vector mutation checks

The root check verifies saved hashes before scheduling mutations.
Workers now use their own published campaign ledger. A group with
its own runner should supply the
file's fixed Rust answers to `kmutate --fast`, reserve `--run` for
survivors, use at most 40 changes and two jobs and check the original
program first. Do not regenerate Rust answers inside a mutation.
See [the replay recipe](oracle/fault_run.py). The original compiler
pin stays with each result until the shared freeze.

### Device imports after aa4e82d684

The [device modules](vendor/device/shared/) are now available unchanged
from cfe368932f. Stage handle.lsrk, shader_key.lsrk and command.lsrk as
siblings. Import the types named in each function signature explicitly.
See the [tested consumer](oracle/device_rows.lsrk) and [remaining requests](NEEDS.md).

* **Objects, queue and admission** can use GdHandles, GdHandleSlot and
  gd_handles_commit/cancel for a generation's handle table. Store a
  stable resource row plus one as the value. Cancel a refused frame.
* **Commands, access, windows and present** can use GdTextureDesc,
  GdColorTarget, GdPresent and GdStream for typed command construction.
  The writer has no immutable command cursor for executor reads.
* **Workers and adapter** can use GdShaderKey, GdShaderModules and
  gd_shader_modules_module to check module liveness before finding a
  GvShaderEntry. Retain a stable token in the handle table. Positions
  in the sorted key table can move on insertion. Reflection and
  verified shader words still need their own backing storage.

The integrations at 03cc742837 and aa4e82d684 found no pending `## For the lead` requests.
All 103 original and added records passed [the array trial](row-evidence.json).
For ordinary modules, import the same type on both sides of a mutable
slice call and pass `edit rows: rows.as_mut_slice()`. For a standalone
owner, import the schema and join its executable helpers. The compiler
accepts record-only dependencies for the owner. See [PLAN.md](PLAN.md).

All 64 public exchange records (407 fields) pass a cross-module round trip
under the schema introduced before Update 7. Copy the single schema into scratch beside consumers,
import exactly the names used, and keep type layouts unchanged. Ordinary sibling
functions can borrow and edit records and arenas. See PLAN.md for
the exceptions and the provider order. Keep each group's production sources
in its own join.txt. List relative filenames one per line and omit the
shared schema, tests, standalone owner shells and vendored providers.
An oracle-only group may supply an empty join.txt. Include a check.sh in
each landed group. Use NOTES.md under the group's directory with a heading
named “For the lead” to request a schema change or an extra shared provider.

## Workers

This group is open. Compile threads, task order, join retention,
warm-up policy and cache envelopes will share the existing exchange rows.
No change to the frozen schema is requested.

## Integration through aa1a78cb3

The refresh at 12:01 UTC still pointed at 9a723f226. The merge at
12:17 UTC included the first worker owner implementations, with no other
Vulkan group directory and no pending request under “For the lead”.
The group assignments, dependency order and readiness are unchanged.
The device and manifest vendor files still match their source trees.
The lead adopted the base 006 formatter. No group needs to duplicate
the SHA-256 implementation or the formatter.

The lead now checks the aggregate source counts, including partial and
unlanded files. Group checkers run with a disposable copy of the Vulkan
directory so regenerated evidence stays with the writer of that group.
Keep the current working directory local to the group. Use the environment
for the immutable Rust tree, compiler, cache and Cargo output.

The 12:26 UTC refresh was up to date at aa1a78cb3. No additional
directories or requests appeared. The first full run after that merge
passed with both allocations, including the worker tests linked to the
combined archive, and the three Android metadata checks.

## Historical solo integration

The subsequent steering reassigned each remaining group to this lead.
No directory from another Vulkan writer arrived in the intervening
merges. After each group commit the joined root check rebuilt the schema
consumers and aggregate library and checked the current ledgers. The
full root run repeats the separate checks. It may refresh the lead's
own evidence files in place. Other writers still use a disposable copy.

The current group interfaces and limits are in PLAN.md, the group
directories and REPORT.md. The walk campaigns intentionally repeat
present. The corpus comparison uses the commands classifier on each
whole generated frame and separately attempts the actual shader bake.
Neither introduces a second implementation or duplicates a ledger row.

## Update 6 shared interfaces

Each section lists the affected files and their replacements. Take the
named siblings from shared/ and stage them with the frozen shared.lsrk.
The names, contracts and field order are stable. Existing numeric probes
remain useful during integration. A publication by itself earns no
coverage. See EXPORTS.md for lifetimes and NEEDS.md for other owners.
The [checkpoints](shared/checkpoints.tsv) give each successful build
in publication order. The first adoption was src/native_result.rs. The provider row also uses
its published module end to end. The partial ffi.rs and ffi/adapter.rs
paths now consume context and adapter. Full-file line counts in SEAMS.tsv
describe the starting inventory and overlap across modules.

### workers

The lead fixed both inventory failures. Keep the six portable units in
join.txt and the private session files under owner/. The root checks
compiler, handoff, warm_queue and compiler_owner in assembly order.
At 2eb275736a the old reader still expected them beside join.txt.
Commit e6167f85d5 checks the four relocated source bodies on both
production targets. Only the separate native archive exports a session.

The joint build reads all six entries from join.txt. The four session
sources are private declarations in the two target checks. The native
session uses the production assemble call from oracle/owner.py. We link
libgvcompiler.a and expose gvcompiler.rs as worker_bridge::compiler.
All five adapters compiled together for Android. Keep the kit alive
through the last release or transfer, including repeated loss and end.

The updated registration code passed on Darwin without a rustix
override. Your checker now validates all ten committed campaigns on
its own. The lead removed the scratch checker rewrite. No new shared
record is needed for the retained queue.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/ffi/pipelines.rs`, `src/resources/warm.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/ffi/pipelines.rs`, `src/resources/warm.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/prepared.lsrk](shared/prepared.lsrk) for `src/ffi/pipelines.rs`, `src/resources/warm.rs`. Replace Pending and Prepared handoff slots. Match a completion to its dispatch ticket and retain its native failure or pipeline. Use `GvPreparedJob`, `gv_prepared_find`, `gv_prepared_store`, `gv_prepared_finish`.

Import [shared/compile_turn.lsrk](shared/compile_turn.lsrk) for `src/ffi/pipelines.rs`, `src/resources/warm.rs`. Replace Dealt.turn and Returned. Only the first completion releases a waiting second call. Use `GvCompileTurn`, `gv_compile_turn_find`, `gv_compile_turn_store`, `gv_compile_turn_return`.

### access

The joined build now reads all twelve entries from access/join.txt.
The six owner/ entries are ordinary production units. The root hoists
their imports and keeps shared/hazards.lsrk separate from the kernel.
The older four-entry replay still serves the targeted checks.

Import GvFlightLoan, GvReadbackSlot, gv_loan_slot and gv_loan_retire from
[flight_loans](shared/flight_loans.lsrk). Carry the slot table until
publication. Never return an unaccepted loan on terminal loss. See
[the completion contract](EXPORTS.md#flight_loans).

Your fixture relocation passed all four support tests without a lead
override. The Darwin run reports native qualification skipped. Keep the
full symbol requirements on Vulkan hosts. Use the pool and dedicated
fields on GvEncoderLease when commands supplies the real pool. Queue
must match them, the encoder index and the completed serial against
GvFlightLoan before retirement. A borrowed command buffer alone does
not transfer pool ownership.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/timestamps.rs`, `src/transfer.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/timestamps.rs`, `src/transfer.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/objects.lsrk](shared/objects.lsrk) for `src/hazards.rs`. Replace the live and staged Objects map keyed by resource namespace and ID. Publish only the matching generation. Use `GvObjectEntry`, `gv_objects_find`, `gv_objects_store`, `gv_objects_publish`.

Import [shared/encoder.lsrk](shared/encoder.lsrk) for `src/ffi/legacy_barriers.rs`, `src/timestamps.rs`, `src/transfer.rs`. Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes. Use `GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`.

Import [shared/flight.lsrk](shared/flight.lsrk) for `src/timestamps.rs`, `src/transfer.rs`. Replace Flight payloads and advance the ordered completed prefix without dropping unaccepted resources. Use `GvFlightEntry`, `gv_flight_find`, `gv_flight_store`, `gv_flight_prefix`.

Import [shared/staging_belt.lsrk](shared/staging_belt.lsrk) for `src/transfer.rs`. Replace the Belt idle list and staging Chunk metadata. Return only recycled chunks on an aborted frame. Use `GvStagingChunk`, `gv_staging_belt_find`, `gv_staging_belt_store`, `gv_staging_belt_return`.

Import [shared/hazards.lsrk](shared/hazards.lsrk) for `src/ffi/legacy_barriers.rs`, `src/hazards.rs`, `src/transfer.rs`. Replace Accesses state lookup. A changed subresource shadows only its own prior layout and visibility spans. Use `GvHazardEntry`, `gv_hazards_find`, `gv_hazards_store`, `gv_hazards_changed`.

Import [shared/query_pool.lsrk](shared/query_pool.lsrk) for `src/timestamps.rs`. Replace the timestamp free list. Reuse the first available pool that fits the rounded pair count and retain per-submission overflow. Use `GvQueryPoolLease`, `gv_query_pool_find`, `gv_query_pool_store`, `gv_query_pool_needed`, `gv_query_pool_take`.

### adapter

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/ffi.rs`, `src/ffi/submit.rs`, `src/native_result.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/ffi.rs`, `src/ffi/provider.rs`, `src/ffi/submit.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/encoder.lsrk](shared/encoder.lsrk) for `src/ffi/submit.rs`. Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes. Use `GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`.

Import [shared/flight.lsrk](shared/flight.lsrk) for `src/ffi/submit.rs`. Replace Flight payloads and advance the ordered completed prefix without dropping unaccepted resources. Use `GvFlightEntry`, `gv_flight_find`, `gv_flight_store`, `gv_flight_prefix`.

Import [shared/format_properties.lsrk](shared/format_properties.lsrk) for `src/ffi/model.rs`. Replace Formats.images and Formats.features with per-usage query rows. A failed query grants no sample counts. Use `GvFormatSnapshot`, `gv_format_properties_find`, `gv_format_properties_store`, `gv_format_properties_allows`.

Import [shared/prepared.lsrk](shared/prepared.lsrk) for `src/ffi/model.rs`. Replace Pending and Prepared handoff slots. Match a completion to its dispatch ticket and retain its native failure or pipeline. Use `GvPreparedJob`, `gv_prepared_find`, `gv_prepared_store`, `gv_prepared_finish`.

Import [shared/compile_turn.lsrk](shared/compile_turn.lsrk) for `src/ffi/model.rs`. Replace Dealt.turn and Returned. Only the first completion releases a waiting second call. Use `GvCompileTurn`, `gv_compile_turn_find`, `gv_compile_turn_store`, `gv_compile_turn_return`.

Import [shared/adapter.lsrk](shared/adapter.lsrk) for `src/ffi.rs`, `src/ffi/adapter.rs`, `src/ffi/model.rs`, `src/ffi/provider.rs`. Replace the adapter Choice list. Rank successful probes in enumeration order and retain the first equal candidate. Use `GvAdapterCandidate`, `gv_adapter_find`, `gv_adapter_store`, `gv_adapter_best`.

Import [shared/transient_image.lsrk](shared/transient_image.lsrk) for `src/ffi/adapter.rs`. Replace TransientImage and LazyMemory ownership. Release the image before the bound allocation and never free either twice. Use `GvTransientAllocation`, `gv_transient_image_find`, `gv_transient_image_store`, `gv_transient_image_take`.

Import [shared/provider.lsrk](shared/provider.lsrk) for `src/ffi.rs`, `src/ffi/adapter.rs`, `src/ffi/provider.rs`. Replace VulkanProvider callback state. Dispatch stored API, instance, physical device and device calls and reject foreign adapter identities. Use `GvProviderCall`, `gv_provider_find`, `gv_provider_store`, `gv_provider_accept`.

The native_result.rs replacement uses gv_native_render for failure, reason, loss, submission diagnostics and point names. The real and both damaged bindings are checked in adapter/oracle/native.py. The controller and field contracts are in the [adapter README](adapter/README.md).
The provider, reopening, submission and model files now have full
rung-2 counterparts. The instance and physical adapter paths still need
live integration. Other consumers still need their device and queue adapters.

### objects

On Darwin arm64, objects/oracle/adapter/run.py:125 raises AssertionError
at the required gv_objects_lazy call. Both stock and overlay report
59 passes. The pinned library excludes this target. After running
the portable controls, report native qualification as skipped on Darwin.
Keep the trace assertion and dependent comparison on a Vulkan host.
The 171 fixed tests passed on all four builds.

The context row now includes src/ffi/resources.rs. Its 9,074 lines
include the device loan used by render-pass creation. Use GvContextLease
for that loan and GvTransientAllocation for allocation identity. Keep the
1536–1551 dispatch range in the native owner. Publication follows queue
acceptance exactly once. Retire only after completion. Feed the sorted
GvMinimum spans and verified shader views into staging. The immutable
command reader and resource changes remain [device requests](NEEDS.md).

For resources.rs maps at 512, 526, 561 and the constructor at 1124,
publish one sorted GvMinimum span per pipeline in GvDescriptorView.
GvObjectEntry.payload selects that descriptor. GvShaderEntry.reflection
selects GvReflectionView. Import [validation_view](shared/validation_view.lsrk)
and retain backing stores for the frame's validation generation.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/ffi/transient.rs`, `src/legacy.rs`, `src/resources.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/ffi/transient.rs`, `src/legacy.rs`, `src/resources.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/objects.lsrk](shared/objects.lsrk) for `src/legacy.rs`, `src/resources.rs`. Replace the live and staged Objects map keyed by resource namespace and ID. Publish only the matching generation. Use `GvObjectEntry`, `gv_objects_find`, `gv_objects_store`, `gv_objects_publish`.

Import [shared/encoder.lsrk](shared/encoder.lsrk) for `src/legacy.rs`. Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes. Use `GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`.

Import [shared/pass_bindings.lsrk](shared/pass_bindings.lsrk) for `src/resources.rs`. Replace the checked pass binding cache. A changed generation or slice invalidates previous validation. Use `GvPassBinding`, `gv_pass_bindings_find`, `gv_pass_bindings_store`, `gv_pass_bindings_rebind`.

Import [shared/pass_cache.lsrk](shared/pass_cache.lsrk) for `src/legacy.rs`, `src/resources.rs`. Replace the pass and framebuffer cache entries. Select the oldest completed serial and break ties by canonical key order. Use `GvPassCacheRow`, `gv_pass_cache_find`, `gv_pass_cache_store`, `gv_pass_cache_older`, `gv_pass_cache_victim`.

Import [shared/format_properties.lsrk](shared/format_properties.lsrk) for `src/resources.rs`. Replace Formats.images and Formats.features with per-usage query rows. A failed query grants no sample counts. Use `GvFormatSnapshot`, `gv_format_properties_find`, `gv_format_properties_store`, `gv_format_properties_allows`.

Import [shared/shader.lsrk](shared/shader.lsrk) for `src/resources.rs`. Replace the ShaderKey registry with interned owner keys and immutable word and reflection spans. Publish a staged module once. Use `GvShaderEntry`, `gv_shader_find`, `gv_shader_store`, `gv_shader_commit`.

Import [shared/prepared.lsrk](shared/prepared.lsrk) for `src/resources.rs`. Replace Pending and Prepared handoff slots. Match a completion to its dispatch ticket and retain its native failure or pipeline. Use `GvPreparedJob`, `gv_prepared_find`, `gv_prepared_store`, `gv_prepared_finish`.

Import [shared/compile_turn.lsrk](shared/compile_turn.lsrk) for `src/resources.rs`. Replace Dealt.turn and Returned. Only the first completion releases a waiting second call. Use `GvCompileTurn`, `gv_compile_turn_find`, `gv_compile_turn_store`, `gv_compile_turn_return`.

Import [shared/view_lease.lsrk](shared/view_lease.lsrk) for `src/resources.rs`. Replace the descriptor SetLease and PresentTransient holdings. A recording abort releases immediately, a submission waits for completion. Use `GvViewLease`, `gv_view_lease_find`, `gv_view_lease_store`, `gv_view_lease_release`.

Import [shared/transient_image.lsrk](shared/transient_image.lsrk) for `src/ffi/transient.rs`, `src/resources.rs`. Replace TransientImage and LazyMemory ownership. Release the image before the bound allocation and never free either twice. Use `GvTransientAllocation`, `gv_transient_image_find`, `gv_transient_image_store`, `gv_transient_image_take`.

### commands

The lead now includes both the four private worker units and the five
admission units. Your separate oracle/graph.py copies join.txt entries
only. On 2eb275736a plus e6167f85d5, running that script with the shared
oracle on PYTHONPATH fails with FileNotFoundError for admission/owner.txt.
Invoke the parent ./check.sh build from the crate root on the intact
graph. Copying just the listed files also drops workers/owner/. In
oracle/linked.py hash the provider files listed in build.json under
joined.providers_sha256. The old interfaces.lsrk is no longer emitted.

The combined group check reproduced the missing manifest after the
41 original and 136 extended tests passed. The lead replayed all 646
additional command rows on the production archive and Wasm image.

The geometry functions, slots and lease providers are in the joined
graph. Keep the 1793–1806 operations with commands. Lend the resolved
generation, GvViewLease, layouts and group spans until the last reply.
Keep the pool identity and dedicated flag in GvEncoderLease for queue.
The non-advancing device reader is listed in [NEEDS.md](NEEDS.md).

Pass the real u64 pool identity and dedicated flag from ffi/commands.rs
with each held encoder and keep the native destructor there. Read group
bindings and pipeline minimums from [validation_view](shared/validation_view.lsrk)
for encode, render and compute. Preserve the first read error.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/encode.rs`, `src/ffi/borrowed.rs`, `src/render.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/objects.lsrk](shared/objects.lsrk) for `src/encode.rs`, `src/render.rs`. Replace the live and staged Objects map keyed by resource namespace and ID. Publish only the matching generation. Use `GvObjectEntry`, `gv_objects_find`, `gv_objects_store`, `gv_objects_publish`.

Import [shared/surface.lsrk](shared/surface.lsrk) for `src/encode.rs`. Replace the per-view Surface table and keep a retired chain until its release is acknowledged. Use `GvSurfaceEntry`, `gv_surface_find`, `gv_surface_store`, `gv_surface_install`.

Import [shared/encoder.lsrk](shared/encoder.lsrk) for `src/encode.rs`, `src/ffi/borrowed.rs`, `src/render.rs`. Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes. Use `GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`.

Import [shared/flight.lsrk](shared/flight.lsrk) for `src/encode.rs`, `src/ffi/borrowed.rs`. Replace Flight payloads and advance the ordered completed prefix without dropping unaccepted resources. Use `GvFlightEntry`, `gv_flight_find`, `gv_flight_store`, `gv_flight_prefix`.

Import [shared/pass_bindings.lsrk](shared/pass_bindings.lsrk) for `src/encode.rs`, `src/render.rs`. Replace the checked pass binding cache. A changed generation or slice invalidates previous validation. Use `GvPassBinding`, `gv_pass_bindings_find`, `gv_pass_bindings_store`, `gv_pass_bindings_rebind`.

Import [shared/pass_cache.lsrk](shared/pass_cache.lsrk) for `src/encode.rs`, `src/render.rs`. Replace the pass and framebuffer cache entries. Select the oldest completed serial and break ties by canonical key order. Use `GvPassCacheRow`, `gv_pass_cache_find`, `gv_pass_cache_store`, `gv_pass_cache_older`, `gv_pass_cache_victim`.

Import [shared/presentation.lsrk](shared/presentation.lsrk) for `src/encode.rs`, `src/ffi/borrowed.rs`. Replace the Presentation picture map. Retain acquisition order and record the first unconsumed draw for each view. Use `GvPictureEntry`, `gv_presentation_find`, `gv_presentation_store`, `gv_presentation_take`.

Import [shared/staging_belt.lsrk](shared/staging_belt.lsrk) for `src/encode.rs`. Replace the Belt idle list and staging Chunk metadata. Return only recycled chunks on an aborted frame. Use `GvStagingChunk`, `gv_staging_belt_find`, `gv_staging_belt_store`, `gv_staging_belt_return`.

Import [shared/hazards.lsrk](shared/hazards.lsrk) for `src/encode.rs`, `src/render.rs`. Replace Accesses state lookup. A changed subresource shadows only its own prior layout and visibility spans. Use `GvHazardEntry`, `gv_hazards_find`, `gv_hazards_store`, `gv_hazards_changed`.

Import [shared/view_lease.lsrk](shared/view_lease.lsrk) for `src/encode.rs`, `src/ffi/borrowed.rs`. Replace the descriptor SetLease and PresentTransient holdings. A recording abort releases immediately, a submission waits for completion. Use `GvViewLease`, `gv_view_lease_find`, `gv_view_lease_store`, `gv_view_lease_release`.

Import [shared/transient_image.lsrk](shared/transient_image.lsrk) for `src/render.rs`. Replace TransientImage and LazyMemory ownership. Release the image before the bound allocation and never free either twice. Use `GvTransientAllocation`, `gv_transient_image_find`, `gv_transient_image_store`, `gv_transient_image_take`.

Import [shared/query_pool.lsrk](shared/query_pool.lsrk) for `src/encode.rs`. Replace the timestamp free list. Reuse the first available pool that fits the rounded pair count and retain per-submission overflow. Use `GvQueryPoolLease`, `gv_query_pool_find`, `gv_query_pool_store`, `gv_query_pool_needed`, `gv_query_pool_take`.

### windows

The lead maps your surface_entry.lsrk import to the published
shared/surface.lsrk. Your local surface.lsrk remains part of the root.
Keep GvWindowsPast private while the timing ABI uses five words. Use a
single generation-wide ticket allocator for outstanding requests. Route
50 and 65 through gv_windows_sets and retain the pool selection through
gv_windows_flight and draw cleanup. Preserve both worker message helpers
when linking the adapter.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/ffi/present_draw.rs`, `src/ffi/swapchain.rs`, `src/ffi/swapchain/chain.rs`, `src/ffi/swapchain/surface.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/ffi/present_draw.rs`, `src/ffi/swapchain.rs`, `src/ffi/swapchain/surface.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/surface.lsrk](shared/surface.lsrk) for `src/ffi/swapchain.rs`, `src/ffi/swapchain/surface.rs`. Replace the per-view Surface table and keep a retired chain until its release is acknowledged. Use `GvSurfaceEntry`, `gv_surface_find`, `gv_surface_store`, `gv_surface_install`.

Import [shared/encoder.lsrk](shared/encoder.lsrk) for `src/ffi/present_draw.rs`. Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes. Use `GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`.

Import [shared/format_properties.lsrk](shared/format_properties.lsrk) for `src/ffi/swapchain/surface.rs`. Replace Formats.images and Formats.features with per-usage query rows. A failed query grants no sample counts. Use `GvFormatSnapshot`, `gv_format_properties_find`, `gv_format_properties_store`, `gv_format_properties_allows`.

Import [shared/presentation.lsrk](shared/presentation.lsrk) for `src/ffi/present_draw.rs`. Replace the Presentation picture map. Retain acquisition order and record the first unconsumed draw for each view. Use `GvPictureEntry`, `gv_presentation_find`, `gv_presentation_store`, `gv_presentation_take`.

Import [shared/swapchain.lsrk](shared/swapchain.lsrk) for `src/ffi/present_draw.rs`, `src/ffi/swapchain.rs`, `src/ffi/swapchain/chain.rs`, `src/ffi/swapchain/surface.rs`. Replace Swapchain.pending. Preserve the original slot and image on abort and consume them only on submission. Use `GvChainAcquisition`, `gv_swapchain_find`, `gv_swapchain_store`, `gv_swapchain_hold`, `gv_swapchain_submitted`.

Import [shared/view_lease.lsrk](shared/view_lease.lsrk) for `src/ffi/present_draw.rs`. Replace the descriptor SetLease and PresentTransient holdings. A recording abort releases immediately, a submission waits for completion. Use `GvViewLease`, `gv_view_lease_find`, `gv_view_lease_store`, `gv_view_lease_release`.

Import [shared/display_update.lsrk](shared/display_update.lsrk) for `src/ffi/swapchain/chain.rs`. Replace State.pending and last_taken. Ignore stale runs and nonadvancing targets before replacing the single pending update. Use `GvDisplaySlot`, `gv_display_update_find`, `gv_display_update_store`, `gv_display_update_publish`.

### present

Walk needs gv_surface_step to report each window handle, acquired
image, outstanding fence and final release or abandonment. Keep the
surface and chain records live for that observation. This owner supplies
the operation. The shared lookup helpers cannot infer physical outcomes.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/present.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/present.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/surface.lsrk](shared/surface.lsrk) for `src/present.rs`. Replace the per-view Surface table and keep a retired chain until its release is acknowledged. Use `GvSurfaceEntry`, `gv_surface_find`, `gv_surface_store`, `gv_surface_install`.

Import [shared/flight.lsrk](shared/flight.lsrk) for `src/present.rs`. Replace Flight payloads and advance the ordered completed prefix without dropping unaccepted resources. Use `GvFlightEntry`, `gv_flight_find`, `gv_flight_store`, `gv_flight_prefix`.

Import [shared/presentation.lsrk](shared/presentation.lsrk) for `src/present.rs`. Replace the Presentation picture map. Retain acquisition order and record the first unconsumed draw for each view. Use `GvPictureEntry`, `gv_presentation_find`, `gv_presentation_store`, `gv_presentation_take`.

Import [shared/device_fault.lsrk](shared/device_fault.lsrk) for `src/present.rs`. Replace queued fault payloads. Keep reasons in the generation byte arena and publish each eligible reply once. Use `GvQueuedFault`, `gv_device_fault_find`, `gv_device_fault_store`, `gv_device_fault_publish`.

Import [shared/update_source.lsrk](shared/update_source.lsrk) for `src/present.rs`. Replace UpdateSink callback posting. Remember the run before requesting a post and suppress duplicate, stopped or backlogged requests. Use `GvUpdateCallback`, `gv_update_source_find`, `gv_update_source_store`, `gv_update_source_post`.

Import [shared/swapchain.lsrk](shared/swapchain.lsrk) for `src/present.rs`. Replace Swapchain.pending. Preserve the original slot and image on abort and consume them only on submission. Use `GvChainAcquisition`, `gv_swapchain_find`, `gv_swapchain_store`, `gv_swapchain_hold`, `gv_swapchain_submitted`.

Import [shared/staging_belt.lsrk](shared/staging_belt.lsrk) for `src/present.rs`. Replace the Belt idle list and staging Chunk metadata. Return only recycled chunks on an aborted frame. Use `GvStagingChunk`, `gv_staging_belt_find`, `gv_staging_belt_store`, `gv_staging_belt_return`.

Import [shared/display_update.lsrk](shared/display_update.lsrk) for `src/present.rs`. Replace State.pending and last_taken. Ignore stale runs and nonadvancing targets before replacing the single pending update. Use `GvDisplaySlot`, `gv_display_update_find`, `gv_display_update_store`, `gv_display_update_publish`.

### queue

Supply the encoder index, completed serial, pool and dedicated flag
to access from the live commands lease. Keep unaccepted resources on
terminal loss. Drive windows checkout and recycle through gv_windows_sets
before releasing the flight. The walk replay needs gv_queue_recover to
observe each lost generation, including release or abandonment.

Pin the [validation registry](shared/validation_view.lsrk) through the
last chunk of a frame. Keep [GvFlightLoan](shared/flight_loans.lsrk)
with GvFlightEntry, retain its GvReadbackSlot range and supply the
completed serial plus encoder index. Only a successful front retirement
can release accepted owners. A failed submit retains ownership.

Import [shared/native_result.lsrk](shared/native_result.lsrk) for `src/generation.rs`, `src/lib.rs`. A pending call retains its injection site and the entire error union. Use `GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`.

Import [shared/context.lsrk](shared/context.lsrk) for `src/lib.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/objects.lsrk](shared/objects.lsrk) for `src/lib.rs`. Replace the live and staged Objects map keyed by resource namespace and ID. Publish only the matching generation. Use `GvObjectEntry`, `gv_objects_find`, `gv_objects_store`, `gv_objects_publish`.

Import [shared/surface.lsrk](shared/surface.lsrk) for `src/generation.rs`, `src/host.rs`, `src/lib.rs`. Replace the per-view Surface table and keep a retired chain until its release is acknowledged. Use `GvSurfaceEntry`, `gv_surface_find`, `gv_surface_store`, `gv_surface_install`.

Import [shared/encoder.lsrk](shared/encoder.lsrk) for `src/lib.rs`. Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes. Use `GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`.

Import [shared/flight.lsrk](shared/flight.lsrk) for `src/generation.rs`, `src/lib.rs`. Replace Flight payloads and advance the ordered completed prefix without dropping unaccepted resources. Use `GvFlightEntry`, `gv_flight_find`, `gv_flight_store`, `gv_flight_prefix`.

Import [shared/pass_cache.lsrk](shared/pass_cache.lsrk) for `src/lib.rs`. Replace the pass and framebuffer cache entries. Select the oldest completed serial and break ties by canonical key order. Use `GvPassCacheRow`, `gv_pass_cache_find`, `gv_pass_cache_store`, `gv_pass_cache_older`, `gv_pass_cache_victim`.

Import [shared/shader.lsrk](shared/shader.lsrk) for `src/host.rs`, `src/lib.rs`. Replace the ShaderKey registry with interned owner keys and immutable word and reflection spans. Publish a staged module once. Use `GvShaderEntry`, `gv_shader_find`, `gv_shader_store`, `gv_shader_commit`.

Import [shared/presentation.lsrk](shared/presentation.lsrk) for `src/lib.rs`. Replace the Presentation picture map. Retain acquisition order and record the first unconsumed draw for each view. Use `GvPictureEntry`, `gv_presentation_find`, `gv_presentation_store`, `gv_presentation_take`.

Import [shared/prepared.lsrk](shared/prepared.lsrk) for `src/lib.rs`. Replace Pending and Prepared handoff slots. Match a completion to its dispatch ticket and retain its native failure or pipeline. Use `GvPreparedJob`, `gv_prepared_find`, `gv_prepared_store`, `gv_prepared_finish`.

Import [shared/device_fault.lsrk](shared/device_fault.lsrk) for `src/generation.rs`, `src/lib.rs`. Replace queued fault payloads. Keep reasons in the generation byte arena and publish each eligible reply once. Use `GvQueuedFault`, `gv_device_fault_find`, `gv_device_fault_store`, `gv_device_fault_publish`.

Import [shared/update_source.lsrk](shared/update_source.lsrk) for `src/generation.rs`, `src/lib.rs`. Replace UpdateSink callback posting. Remember the run before requesting a post and suppress duplicate, stopped or backlogged requests. Use `GvUpdateCallback`, `gv_update_source_find`, `gv_update_source_store`, `gv_update_source_post`.

Import [shared/staging_belt.lsrk](shared/staging_belt.lsrk) for `src/lib.rs`. Replace the Belt idle list and staging Chunk metadata. Return only recycled chunks on an aborted frame. Use `GvStagingChunk`, `gv_staging_belt_find`, `gv_staging_belt_store`, `gv_staging_belt_return`.

Import [shared/hazards.lsrk](shared/hazards.lsrk) for `src/lib.rs`. Replace Accesses state lookup. A changed subresource shadows only its own prior layout and visibility spans. Use `GvHazardEntry`, `gv_hazards_find`, `gv_hazards_store`, `gv_hazards_changed`.

Import [shared/generation.lsrk](shared/generation.lsrk) for `src/generation.rs`, `src/lib.rs`. Replace the recovery gate in GraphicsQueue. Retain the lost generation until replacement succeeds and refuse exhausted identities. Use `GvGenerationState`, `gv_generation_find`, `gv_generation_store`, `gv_generation_next`.

Import [shared/query_pool.lsrk](shared/query_pool.lsrk) for `src/lib.rs`. Replace the timestamp free list. Reuse the first available pool that fits the rounded pair count and retain per-submission overflow. Use `GvQueryPoolLease`, `gv_query_pool_find`, `gv_query_pool_store`, `gv_query_pool_needed`, `gv_query_pool_take`.

Import [shared/offscreen.lsrk](shared/offscreen.lsrk) for `src/host.rs`, `src/lib.rs`. Replace GraphicsQueue.offscreen. Refuse an invalid extent or an existing native surface before changing the target. Use `GvOffscreenTarget`, `gv_offscreen_find`, `gv_offscreen_store`, `gv_offscreen_resize`.

### admission

The production build reads all five owner.txt units after join.txt.
Keep the checked descriptor and reflection loans in the
[validation_view](shared/validation_view.lsrk) records. GvDescriptorView
selects binding, mip and GvMinimum spans. GvReflectionView selects
GvEntryView rows. Use gv_view_open and gv_view_read to stop at the
original error in registry order, including across chunks. See
[the lifetime and error contract](EXPORTS.md#validation_view).
Preserve GvFormatSnapshot for 2D. No 3D consumer has landed. Extend
the format result with a depth companion before 3D admission.

The Darwin manifest dependency now comes from your own test fixture.
Keep binding spans and GvMinimum rows on the selected GvDescriptorView
until that generation finishes. Retain entry names and reflection offsets
on GvEntryView. Read each row in order through GvViewCursor. Supply the
view's error at the read and leave the cursor at the failing position.
Advance by absolute row index across the 4,096-row loan boundary.

The unused nested text.lsrk belongs to gpu/manifest. The current peer
still publishes snapshot 001. The lead keeps that vendor tree unchanged
and has requested a refresh upstream in [NEEDS.md](NEEDS.md). The active
radix provider matches snapshot 007.

On Darwin arm64 the generated differential then stops at viewport 3900.
Run the staged generated binary with 3901 iterations. Input words are
[99,12,17,8,2139227331,3696562830,3197721612,906643072,2778022989,
2927671971,0,2147483648]. K returns 0 and writes 1. Rust returns 22
and writes 0. x is the signaling NaN 0x7f8204c3 and y is below zero.
In gv_admission_viewport replace the final negated disjunction with
four independent early returns for x<low, y<low, x+w>high and y+h>high,
then return true. A disposable build with just this edit passed all
four million generated comparisons, including 942,776 viewport refusals.
The reduced six-scalar function returns true on native and false on Wasm.
Please add the case to the permanent vectors, repeat the file's sweep
and publish the fix. The production join still uses your original code.

Import [shared/context.lsrk](shared/context.lsrk) for `src/preflight.rs`, `src/preflight/limits.rs`. Replace the Context loss cell and retain the device while an idle wait is pending. Use `GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`.

Import [shared/objects.lsrk](shared/objects.lsrk) for `src/preflight.rs`, `src/preflight/pipelines.rs`. Replace the live and staged Objects map keyed by resource namespace and ID. Publish only the matching generation. Use `GvObjectEntry`, `gv_objects_find`, `gv_objects_store`, `gv_objects_publish`.

Import [shared/surface.lsrk](shared/surface.lsrk) for `src/preflight.rs`. Replace the per-view Surface table and keep a retired chain until its release is acknowledged. Use `GvSurfaceEntry`, `gv_surface_find`, `gv_surface_store`, `gv_surface_install`.

Import [shared/pass_bindings.lsrk](shared/pass_bindings.lsrk) for `src/preflight.rs`, `src/preflight/limits.rs`, `src/preflight/pipelines.rs`. Replace the checked pass binding cache. A changed generation or slice invalidates previous validation. Use `GvPassBinding`, `gv_pass_bindings_find`, `gv_pass_bindings_store`, `gv_pass_bindings_rebind`.

Import [shared/format_properties.lsrk](shared/format_properties.lsrk) for `src/preflight.rs`, `src/preflight/limits.rs`, `src/preflight/pipelines.rs`. Replace Formats.images and Formats.features with per-usage query rows. A failed query grants no sample counts. Use `GvFormatSnapshot`, `gv_format_properties_find`, `gv_format_properties_store`, `gv_format_properties_allows`.

Import [shared/shader.lsrk](shared/shader.lsrk) for `src/preflight.rs`, `src/preflight/limits.rs`, `src/preflight/pipelines.rs`. Replace the ShaderKey registry with interned owner keys and immutable word and reflection spans. Publish a staged module once. Use `GvShaderEntry`, `gv_shader_find`, `gv_shader_store`, `gv_shader_commit`.

Import [shared/adapter.lsrk](shared/adapter.lsrk) for `src/preflight.rs`, `src/preflight/limits.rs`. Replace the adapter Choice list. Rank successful probes in enumeration order and retain the first equal candidate. Use `GvAdapterCandidate`, `gv_adapter_find`, `gv_adapter_store`, `gv_adapter_best`.

Import [shared/offscreen.lsrk](shared/offscreen.lsrk) for `src/preflight.rs`. Replace GraphicsQueue.offscreen. Refuse an invalid extent or an existing native surface before changing the target. Use `GvOffscreenTarget`, `gv_offscreen_find`, `gv_offscreen_store`, `gv_offscreen_resize`.

### walk

Use GvSurfaceEntry.native, GvChainAcquisition, GvImage.fence_pending and
GvGenerationState to carry the observations between calls. The lead
added all four partial replay files to the generation row. The requested
gv_surface_step and gv_queue_recover are the present and queue owners'
operations. Those owners have the required observations above. The
shared records are sufficient. Continue to report the physical walk
as pending until both owners expose the calls and a driver runs them.

### readings

Import [shared/compile_turn.lsrk](shared/compile_turn.lsrk) for `examples/reading/run.rs`. Replace Dealt.turn and Returned. Only the first completion releases a waiting second call. Use `GvCompileTurn`, `gv_compile_turn_find`, `gv_compile_turn_store`, `gv_compile_turn_return`.

Import [shared/processor_record.lsrk](shared/processor_record.lsrk) for `examples/reading/run.rs`. Replace the checked record process table. Keep the capacity list, most capable core and counter availability per interned process. Use `GvProcessRecord`, `gv_processor_record_find`, `gv_processor_record_store`, `gv_processor_record_counters`.

Import [shared/processor_sample.lsrk](shared/processor_sample.lsrk) for `examples/reading/run.rs`. Replace the numeric Block payload. Compute the busy fraction and the cycle estimate from the retained CPU time and clock. Use `GvProcessorBlock`, `gv_processor_sample_find`, `gv_processor_sample_store`, `gv_processor_sample_busy`, `gv_processor_sample_estimate`.

Import [shared/saved_cache.lsrk](shared/saved_cache.lsrk) for `examples/reading/private.rs`, `examples/reading/run.rs`. Replace the directory and saved file request state. Dispatch named creation, open, stat and relative file effects with a retained descriptor. Use `GvCacheOpen`, `gv_saved_cache_find`, `gv_saved_cache_store`, `gv_saved_cache_flags`, `gv_saved_cache_mode`.

### clock

Import [shared/device_fault.lsrk](shared/device_fault.lsrk) for `src/pacing.rs`, `src/pacing/worker.rs`. Replace queued fault payloads. Keep reasons in the generation byte arena and publish each eligible reply once. Use `GvQueuedFault`, `gv_device_fault_find`, `gv_device_fault_store`, `gv_device_fault_publish`.

Import [shared/update_source.lsrk](shared/update_source.lsrk) for `src/pacing.rs`, `src/pacing/worker.rs`. Replace UpdateSink callback posting. Remember the run before requesting a post and suppress duplicate, stopped or backlogged requests. Use `GvUpdateCallback`, `gv_update_source_find`, `gv_update_source_store`, `gv_update_source_post`.

Import [shared/display_update.lsrk](shared/display_update.lsrk) for `src/pacing.rs`, `src/pacing/worker.rs`. Replace State.pending and last_taken. Ignore stale runs and nonadvancing targets before replacing the single pending update. Use `GvDisplaySlot`, `gv_display_update_find`, `gv_display_update_store`, `gv_display_update_publish`.

Import [shared/generation.lsrk](shared/generation.lsrk) for `src/pacing.rs`. Replace the recovery gate in GraphicsQueue. Retain the lost generation until replacement succeeds and refuse exhausted identities. Use `GvGenerationState`, `gv_generation_find`, `gv_generation_store`, `gv_generation_next`.

Import [shared/worker_control.lsrk](shared/worker_control.lsrk) for `src/pacing.rs`, `src/pacing/worker.rs`. Replace Worker.stop and close retention. Signal control once, keep the join across timeouts and release after collection. Use `GvPacingWorker`, `gv_worker_control_find`, `gv_worker_control_store`, `gv_worker_control_stop`, `gv_worker_control_collect`.

### processor

Import [shared/processor_record.lsrk](shared/processor_record.lsrk) for `tests/support/processor.rs`. Replace the checked record process table. Keep the capacity list, most capable core and counter availability per interned process. Use `GvProcessRecord`, `gv_processor_record_find`, `gv_processor_record_store`, `gv_processor_record_counters`.

Import [shared/processor_sample.lsrk](shared/processor_sample.lsrk) for `tests/support/processor.rs`. Replace the numeric Block payload. Compute the busy fraction and the cycle estimate from the retained CPU time and clock. Use `GvProcessorBlock`, `gv_processor_sample_find`, `gv_processor_sample_store`, `gv_processor_sample_busy`, `gv_processor_sample_estimate`.
