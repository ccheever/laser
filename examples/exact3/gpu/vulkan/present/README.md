# Vulkan presentation

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE and the two pin variables set. See
[coverage](coverage.csv) for measured scope. The table is the interface
plan. A planned operation earns no credit until exercised.

| Rust item in src/present.rs | K interface | Owner and lifetime |
|---|---|---|
| SurfacePlatform (Headless, Xlib, Wayland, Android), extensions, listed, extension | gv_present_platform | K selects ordered names, stops at the first missing extension and formats the refusal. The loader owns its list. |
| Attachment (ExactFormat, Window, Renewal), Call (Attach, Resize, Detach), Release (Evidence, Closure, Loss) | gv_surface_step operation and rule tags | One generation retains the native window until release. |
| BOUND, left | gv_present_left | The clock supplies nanoseconds. K spends one closure deadline. |
| Slot, Image, Swapchain, new, touched, acquire, finish | GvAcquireSlot, GvImage, GvChain, gv_present_acquire, gv_acquire, gv_surface_step | Three submission slots per chain. Image fences and completion semaphores follow each image. A recording abort keeps its slot and image. |
| Surface (native, size, format, convert), unbuilt, build, recovered, replace, touched, finish, release | GvSurface, gv_surface_step | K keeps the current and one retired chain. A failed replacement can still retire the old chain. The host holds opaque native allocations. |
| Picture (image, view, index, wait, signal, command, format, extent, rotation, readback), Presentation (pictures, skipped), has_fault | GvPicture, GvPresentation, gv_acquire, gv_present_step | One frame owns command order, readback transfers, skipped IDs and faults until publication. |
| GraphicsQueue::surface_live, check_attach, check_extent, attach_headless_surface, attach, attach_created, own_surface | gv_present_extent, gv_surface_step | Validate before dispatch. The queue publishes the resource table entry only on acceptance. |
| surface_error, fault, queued, Queued | gv_present_step, gv_present_queued, gv_present_reason | K classifies raw results. The generation retains fault text through the serial barrier. |
| rebuild_surface, resize_surface, resize_window, resize, read_surface, surface_lost, detach_surface | gv_surface_step | A view retains its requested size through a window race. Failed closure keeps ownership. |
| picture, acquire_surface, acquire_surfaces, uncertain_surfaces, present | gv_acquire, gv_present_step | Visit each view once in first-command order. Uncertain submission records the serial. Only accepted submission consumes acquisition. |
| picture_receipt, unreported, flush_timing, flush_all_timings, poll_timings, PacedVulkanDevice::timing_expiry, earliest_timing_expiry, pending_timings | gv_present_receipt, core gv_timing_step | Per-view queues retain submissions until report, expiry, eviction or drain. |
| answer_presents | gv_present_step, queue gv_queue_faults | Publish skips before faults. Loss supersedes earlier faults. The queue owns delivery. |
| accounting::Account and Surface::account, forget_credit, status_flags, handles, fence_masks | oracle snapshots of chain and slot state | Rust test instrumentation only. |

The inherited harness has 80 lines of Rust plus 10 lines of staging.
It checks the three entry points in present.lsrk. The host owns native
effects, the live queue, surface and picture containers, and the timed
reply path at this checkpoint. The shipping library is gated off on macOS.
The portable sample exercises a scripted driver. Device and dependent
tests require a supported target with a Vulkan loader and validation.

The baseline workload is the three-slot acquisition scan with a mixture
of available slots and pending retries. Compare optimized Rust and K on
identical loans, alternating order, retaining raw elapsed times and
storage sizes. It measures the call boundary too. No parity claim.
