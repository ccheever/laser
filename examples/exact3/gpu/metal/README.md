# exact-gpu-metal in Laser K

Experimental port for Apple devices. [PLAN.md](PLAN.md) specifies the
ownership transfers and [GROUPS.tsv](GROUPS.tsv) lists the single writer
for each Rust file. The contract below includes debug, macOS and snapshot
APIs. A name is planned until its file has evidence in the owning group's
coverage table. [Lead coverage](coverage.csv) is confined to reports.

## Public interface

Each method in a comma-separated list maps in order to the same suffix
on the indicated K prefix, unless a specific operation is given. Re-exports
appear once. Public fields use [shared.lsrk](shared.lsrk) names, with
floating values represented by their bits and optional or owned values
by indices into the publishing owner's tables. Derived debug, equality,
clone and default operations project those values. A host clone retains
its underlying native token until release.

| Rust public API | K counterpart | Owner and publication |
|---|---|---|
| target | gm_target | Build target projected to a manifest MetalTarget tag. |
| MetalDevice, supported_capabilities, new, for_host | GmDevice, gm_device_supported_capabilities, gm_device_new, gm_device_for_host | Device thread claims a session, grants capabilities and retains the selected device and queue. |
| Device for MetalDevice, capabilities, generation, compiles_source, submit, poll | GmDevice.capabilities and generation, false, gm_device_submit, gm_device_poll | Device commits one checked frame or publishes refusal. Poll drains replies in order. |
| MetalDevice::register_shaders | gm_device_register_shaders | Device publishes a whole validated batch, drops replaced variants and invalidates archive entries. |
| install_binary_archive, save_binary_archive | gm_archive_install, gm_archive_save | Archive owns staged payload, lock, origin identity and descriptor cache. |
| presentation_evictions, has_pending_work, commands_in_flight | gm_feedback_evicted, gm_device_has_pending_work, gm_device_commands_in_flight | Read receipt history and live queue lengths without consuming work. |
| attach_surface, detach_surface | gm_device_attach_surface, gm_device_detach_surface | Device owns table membership and deferred layer releases. |
| adapter_identity, current_allocated_size, texture_storage_mode_is_memoryless, host_time_ns | gm_device_ prefix | Device reads registry identity, byte count, generation-checked texture mode and monotonic clock. |
| lose_device, recover_device, is_lost | gm_device_ prefix | Device drains old receipts and resources before opening the next generation. |
| MetalMemory, MetalDevice::memory | GmMemory, gm_memory | Device returns a copy of device, textures, buffers, belt_idle, in_flight, retired, snapshots and zeros. |
| MetalCounters (all 18 macro fields), MetalFrameRecord (calls, encoders_before_first_drawable), counters, frame_record, reset_counters | GmCounters, GmFrameRecord, gm_device_ prefix | Device owns totals and last submission delta. Reset clears both. |
| hold_completion_at, fail_nth_allocation, fail_next_command_buffer, fail_next_background_command_buffer, seed_bypass_indirect_clamp, failed_buffer_released | gm_device_ prefix | Development-only device state and weak staging probe. |
| HostLayer, new, set_pixel_size, release | GmLayer, gm_host_ prefix | Main thread configures the host retain. Failed release returns it intact. |
| MetalDevice::attach_host_layer, attach_metal_layer, metal_surface | gm_surface_ prefix | Surface owns attachment claim and returns a borrowed row. |
| MetalSurfaceConfig (width, height, format, allows_next_drawable_timeout), MetalSurface, fits_pending, first_picture_presented, Drop | GmSurfaceConfig, GmSurface, gm_surface_fits_pending, gm_surface_first_picture_presented, gm_surface_detach | Surface holds one pending drawable and the last committed snapshot through detach. |
| MetalDevice::set_surface_visible, resize_metal_layer, set_surface_snapshot_sink, supply_next_drawable | gm_surface_ prefix | Surface replaces configuration, sink and source. Release displaced drawable on handoff. |
| CapturedFrame (width, height, generation, bgra8), SnapshotSink (offscreen_probe, enabled, latest), enable, is_enabled, is_offscreen_probe, publish, read | GmCapturedFrame, GmSnapshotSink, gm_snapshot_ prefix | Session owns mailbox. Publish complete BGRA bytes and saturating generation together. Reader gets a copy. |
| WINDOW_FORMAT, UNSEEN_CAUSES | GM_WINDOW_FORMAT, GM_UNSEEN_CAUSES | Immutable BGRA8 format and diagnostic bytes. |
| WindowLayer, from_window, same, layers_in_view, shown_as, Drop | GmLayer, gm_window_ prefix, gm_window_release | Window owns view retain. Queries borrow the layer and publish copied rows. |
| ShownAs (ours, format, colour_space, opaque), Session (present, on_console, asleep), now, unseen | GmShownAs, GmSession, gm_session_now, gm_session_unseen | Session owns observations and text. |
| MetalDevice::attach_window, acquire_drawable, holds_drawable, release_drawable, read_window | gm_window_ prefix | Window transfers attachment to device. One acquired drawable and optional next read belong to surface. |
| apple_gpu, has_display_link, name | gm_window_ prefix | Borrowed device and platform probes, copied text. |
| DisplayUpdate (serial, arrived, target, target_presentation, drawable_id), Presented (submission, shown) | GmUpdate, GmPresented | Link lends one update. Per-surface log holds handler results and error text. |
| Pacing (DisplayLink, NextDrawable, Stopping, Undetached) | GmPacing.kind 0 through 3 and reason | Link retains claim until successful detach. |
| MetalDevice::pace_metal_layer, pace_metal_layer_with_latency, metal_pacing, set_metal_frame_rate, set_metal_frame_latency | gm_link_ prefix | Link owns pacing worker and validated rate and latency. |
| next_display_update, display_link_updates, record_presentations, presentations, pacing_probe | gm_link_ prefix | Link hands off a pending update and returns copied observations. |
| PacingProbe, created_on_pacing_thread, alive | GmProbe, gm_probe_ prefix | Probe holds weak handles only. |
| MetalFrameExecutor, new, with_snapshot_sink, with_latency, with_host, with_capabilities, surface, set_surface | GmExecutor, gm_executor_ prefix | Frame thread owns update source, host lease, deadlines, options and surface selection. |
| attach_and_pace, bind_surface, unbind | gm_executor_ prefix | Executor binds one update slot. Retiring links stay owned until detach. |
| FrameExecutor::Binding, MetalFrameBinding, Debug, Drop | GmBinding, gm_binding_live, gm_binding_release | Frame owns a single live binding, dropping it returns unused drawable and clears guard. |
| FrameExecutor::wait, updates, poll_by, expires, visible, rate, register | gm_executor_ prefix | Executor selects deadlines, retains forecast through wakes and consumes one update per binding. |
| end_generation, close_retained_generation, recover | gm_executor_ prefix | Executor closes old generation and waits for retired links before replacement. |

## Checks and boundary

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE set. Use `./check.sh bench`
for the paired baseline. The host continues to own Apple SDK objects,
synchronization and physical effects. Tests and harnesses are scaffolding.

The initial oracle has 60 Rust lines plus 146 Python driver lines and no
adapter. It adds a test sibling to a scratch copy, preserving Rust bodies.
The release K build uses direct imports of shared calibration records and
the unchanged base 005 integral provider. The first comparison covers
gm_convert_ticks only. Build K independently with `./check.sh build`.
