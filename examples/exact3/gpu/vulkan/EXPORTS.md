# Stable Vulkan shared interfaces

Stage the named files as siblings of the frozen shared.lsrk schema.
Import each named type directly from its defining module, including
nested fields. The caller owns each arena, lends it for one operation and
keeps all referenced handles alive. Arena indices are valid only for that
arena and generation. A failed push publishes no row. Functions with a
requires clause must be called within its published domain.

Create an empty typed arena in K with `arena_new(0)`. A `*_find`
operation returns the matching index or `rows.len` for a miss. A
`*_store` operation replaces a matching key in place or pushes a new
row and returns whether it succeeded. Use each record's published key
fields when calling its lookup. Keep bytes, referenced rows and opaque
native handles alive while a row uses them. In Wasm the arena loan
lasts within a single invocation. Persist state across calls by retaining
the backing data in the enclosing owner and passing it back explicitly.
None of the arena functions is a host ABI.

A published seam is available to its consumers. Only an adopted seam
has an end-to-end replacement in a coverage row. Waiting line counts
overlap and describe the original inventory. The eleven adopted modules have complete
consumers in adapter, access or workers. See [the inventory](SEAMS.tsv)
for the current list. A partially ported consumer alone leaves a module
published.

## [native_result](shared/native_result.lsrk)

A pending call retains its injection site and the entire error union.

`GvNativeOutcome`, `gv_native_error`, `gv_native_lost`, `gv_submit_error`, `gv_native_outcome`, `gv_native_find`, `gv_native_store`

The frozen schema supplies GvError and GvSubmitError. The joined `gv_native_render` in adapter/reason.lsrk also uses the worker formatter. Tags 0 through 3 render Error, 4 renders failure, 5 and 6 render SubmitError, and 7 names a Point. Bit 33 marks success, bit 32 reports loss, and the low word is the length.

## [context](shared/context.lsrk)

Replace the Context loss cell and retain the device while an idle wait is pending.

`GvContextLease`, `gv_context_find`, `gv_context_store`, `gv_context_observe`, `gv_context_can_release`

## [objects](shared/objects.lsrk)

Replace the live and staged Objects map keyed by resource namespace and ID. Publish only the matching generation.

`GvObjectEntry`, `gv_objects_find`, `gv_objects_store`, `gv_objects_publish`

## [surface](shared/surface.lsrk)

Replace the per-view Surface table and keep a retired chain until its release is acknowledged.

`GvSurfaceEntry`, `gv_surface_find`, `gv_surface_store`, `gv_surface_install`

## [encoder](shared/encoder.lsrk)

Replace OwnedEncoder and its pool loan. A shared or dedicated buffer returns only after its submitted serial completes.

`GvEncoderLease`, `gv_encoder_find`, `gv_encoder_store`, `gv_encoder_release`

## [flight](shared/flight.lsrk)

Replace Flight payloads and advance the ordered completed prefix without dropping unaccepted resources.

`GvFlightEntry`, `gv_flight_find`, `gv_flight_store`, `gv_flight_prefix`

## [pass_bindings](shared/pass_bindings.lsrk)

Replace the checked pass binding cache. A changed generation or slice invalidates previous validation.

`GvPassBinding`, `gv_pass_bindings_find`, `gv_pass_bindings_store`, `gv_pass_bindings_rebind`

## [pass_cache](shared/pass_cache.lsrk)

Replace the pass and framebuffer cache entries. Select the oldest completed serial and break ties by canonical key order.

`GvPassCacheRow`, `gv_pass_cache_find`, `gv_pass_cache_store`, `gv_pass_cache_older`, `gv_pass_cache_victim`

## [format_properties](shared/format_properties.lsrk)

Replace Formats.images and Formats.features with per-usage query rows. A failed query grants no sample counts.

`GvFormatSnapshot`, `gv_format_properties_find`, `gv_format_properties_store`, `gv_format_properties_allows`

## [shader](shared/shader.lsrk)

Replace the ShaderKey registry with interned owner keys and immutable word and reflection spans. Publish a staged module once.

`GvShaderEntry`, `gv_shader_find`, `gv_shader_store`, `gv_shader_commit`

## [presentation](shared/presentation.lsrk)

Replace the Presentation picture map. Retain acquisition order and record the first unconsumed draw for each view.

`GvPictureEntry`, `gv_presentation_find`, `gv_presentation_store`, `gv_presentation_take`

## [prepared](shared/prepared.lsrk)

Replace Pending and Prepared handoff slots. Match a completion to its dispatch ticket and retain its native failure or pipeline.

`GvPreparedJob`, `gv_prepared_find`, `gv_prepared_store`, `gv_prepared_finish`

## [compile_turn](shared/compile_turn.lsrk)

Replace Dealt.turn and Returned. Only the first completion releases a waiting second call.

`GvCompileTurn`, `gv_compile_turn_find`, `gv_compile_turn_store`, `gv_compile_turn_return`

## [device_fault](shared/device_fault.lsrk)

Replace queued fault payloads. Keep reasons in the generation byte arena and publish each eligible reply once.

`GvQueuedFault`, `gv_device_fault_find`, `gv_device_fault_store`, `gv_device_fault_publish`

## [update_source](shared/update_source.lsrk)

Replace UpdateSink callback posting. Remember the run before requesting a post and suppress duplicate, stopped or backlogged requests.

`GvUpdateCallback`, `gv_update_source_find`, `gv_update_source_store`, `gv_update_source_post`

## [swapchain](shared/swapchain.lsrk)

Replace Swapchain.pending. Preserve the original slot and image on abort and consume them only on submission.

`GvChainAcquisition`, `gv_swapchain_find`, `gv_swapchain_store`, `gv_swapchain_hold`, `gv_swapchain_submitted`

## [adapter](shared/adapter.lsrk)

Replace the adapter Choice list. Rank successful probes in enumeration order and retain the first equal candidate.

`GvAdapterCandidate`, `gv_adapter_find`, `gv_adapter_store`, `gv_adapter_best`

## [staging_belt](shared/staging_belt.lsrk)

Replace the Belt idle list and staging Chunk metadata. Return only recycled chunks on an aborted frame.

`GvStagingChunk`, `gv_staging_belt_find`, `gv_staging_belt_store`, `gv_staging_belt_return`

## [hazards](shared/hazards.lsrk)

Replace Accesses state lookup. A changed subresource shadows only its own prior layout and visibility spans.

`GvHazardEntry`, `gv_hazards_find`, `gv_hazards_store`, `gv_hazards_changed`

## [view_lease](shared/view_lease.lsrk)

Replace the descriptor SetLease and PresentTransient holdings. A recording abort releases immediately, a submission waits for completion.

`GvViewLease`, `gv_view_lease_find`, `gv_view_lease_store`, `gv_view_lease_release`

## [display_update](shared/display_update.lsrk)

Replace State.pending and last_taken. Ignore stale runs and nonadvancing targets before replacing the single pending update.

`GvDisplaySlot`, `gv_display_update_find`, `gv_display_update_store`, `gv_display_update_publish`

## [transient_image](shared/transient_image.lsrk)

Replace TransientImage and LazyMemory ownership. Release the image before the bound allocation and never free either twice.

`GvTransientAllocation`, `gv_transient_image_find`, `gv_transient_image_store`, `gv_transient_image_take`

## [generation](shared/generation.lsrk)

Replace the recovery gate in GraphicsQueue. Retain the lost generation until replacement succeeds and refuse exhausted identities.

`GvGenerationState`, `gv_generation_find`, `gv_generation_store`, `gv_generation_next`

## [processor_record](shared/processor_record.lsrk)

Replace the checked record process table. Keep the capacity list, most capable core and counter availability per interned process.

`GvProcessRecord`, `gv_processor_record_find`, `gv_processor_record_store`, `gv_processor_record_counters`

## [processor_sample](shared/processor_sample.lsrk)

Replace the numeric Block payload. Compute the busy fraction and the cycle estimate from the retained CPU time and clock.

`GvProcessorBlock`, `gv_processor_sample_find`, `gv_processor_sample_store`, `gv_processor_sample_busy`, `gv_processor_sample_estimate`

## [query_pool](shared/query_pool.lsrk)

Replace the timestamp free list. Reuse the first available pool that fits the rounded pair count and retain per-submission overflow.

`GvQueryPoolLease`, `gv_query_pool_find`, `gv_query_pool_store`, `gv_query_pool_needed`, `gv_query_pool_take`

## [offscreen](shared/offscreen.lsrk)

Replace GraphicsQueue.offscreen. Refuse an invalid extent or an existing native surface before changing the target.

`GvOffscreenTarget`, `gv_offscreen_find`, `gv_offscreen_store`, `gv_offscreen_resize`

## [provider](shared/provider.lsrk)

Replace VulkanProvider callback state. Dispatch stored API, instance, physical device and device calls and reject foreign adapter identities.

`GvProviderCall`, `gv_provider_find`, `gv_provider_store`, `gv_provider_accept`

## [worker_control](shared/worker_control.lsrk)

Replace Worker.stop and close retention. Signal control once, keep the join across timeouts and release after collection.

`GvPacingWorker`, `gv_worker_control_find`, `gv_worker_control_store`, `gv_worker_control_stop`, `gv_worker_control_collect`

## [saved_cache](shared/saved_cache.lsrk)

Replace the directory and saved file request state. Dispatch named creation, open, stat and relative file effects with a retained descriptor.

`GvCacheOpen`, `gv_saved_cache_find`, `gv_saved_cache_store`, `gv_saved_cache_flags`, `gv_saved_cache_mode`

## [validation_view](shared/validation_view.lsrk)

The object owner lends an immutable registry for one validation of a
frame. Pin its generation until validation ends. A continuation may
outlive a chunk, never the registry it indexes. Keep borrowed Rust
references, device handles and raw addresses outside these rows.

* Use GvObjectEntry.payload to index GvDescriptorView. Check the registry
  generation before reading a descriptor. Its bindings index GvBindingView
  rows in the group's order. Each handle has its own resource generation,
  independent of the registry generation. Offsets and byte sizes are u64.
  Mips index GvAttachmentMip rows starting at mip zero.
* The pipeline descriptor's minimums index the existing GvMinimum rows
  in shared.lsrk. Publish a contiguous prefix ordered by (group, binding)
  with unique keys and the maximum required byte size per key. This
  replaces the three object maps and the corresponding constructor input.
  Keep the current group index across chunks so its first minimum borrows
  the group once. Advance only after that minimum has been consumed.
* GvShaderEntry.reflection indexes GvReflectionView. Its entries index
  GvEntryView in the same generation. Names are checked UTF-8 byte
  ranges. Interface and vertex ranges count u32 words, bindings count
  GvReflectedBinding rows, layouts count sorted 32-byte digest rows.
  Local sizes retain all three components. Use the mip depth only for
  the attachment. GvFormatSnapshot remains the 2D format result.
* Use gv_view_span for each range against the corresponding row count.
  Use gv_view_open with a nonzero invalid-loan error for an ordered
  range. GvViewCursor.next and end are absolute and end is exclusive.
  Check cursor.error before using next. Supply a fresh chunk at next
  until next equals end. Before consuming each descriptor, binding or
  entry, call gv_view_read with that row's error and absolute index.
  Zero means success. Nonzero is the owner's exact error token into the
  frame's error table. Return that error immediately, without evaluating
  later rows. The first error sticks and next remains at the failed row.
  A wrong generation, index or exhausted range returns the designated
  invalid-loan error. Give nested reads their own cursor.

## [flight_loans](shared/flight_loans.lsrk)

The queue keeps a GvFlightLoan alongside each GvFlightEntry. Set encoder
to its GvEncoderLease index. Copy the actual u64 pool and dedicated bit
from the commands owner. The transfer owner lends a contiguous range of
GvReadbackSlot rows for that serial. Resolve GvRead.readback through
gv_loan_slot, check for rows.len before indexing, and publish the full u64
id. Retain the table until replies have been consumed.

Give gv_loan_retire only the front completion. It checks the serial,
encoder index, pool identity and dedicated flag before marking one
accepted loan retired. A stale completion, second completion or rejected
submission releases nothing. On loss the submitter still owns every
unaccepted resource. Only the native pool owner runs the destructor.
