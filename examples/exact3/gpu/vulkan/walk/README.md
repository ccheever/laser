# Vulkan presentation walks

This group owns six test files and no shipping API. Under [PLAN](../PLAN.md)
the Rust fixtures and their assertions stay authoritative. The empty
join.txt contributes no production code. The adapter links the other
owners' K at run time. A comparison against one operation establishes
only that operation. See coverage.csv for measured reach.

## Interface and state

| Rust test interface | K boundary and owner |
|---|---|
| presentation.rs, all seven direct tests, private GraphicsQueue::show | present owns gv_present_extent, gv_present_acquire and gv_present_queued. Rust supplies the frame, driver, replies and assertions. |
| trace::Seed, Boundary, Trace | Rust controls injection and observes diagnostics. |
| driver::PoolCache, DedicatedPools, PresentRotation, Owned and Drop | Rust double supplies empty pools, Deg0, native tokens and destruction checks. |
| Ledger, handles, fence_masks, covered, unfinished_images | Rust owns the ordered handle and fence oracle. gv_present_queued returns the image fence and retry obligations. |
| Context::new, call, platform, headless, binary, fence, color_view, present_fences | Rust issues fake handles and consumes the selected failure occurrence. |
| Context::observe, idle_until, wait_wsi_for, wait_wsi, reset_wsi, finish_idle_wait, received | Rust effects for gv_present_acquire and native lifetime checks. Shared gv_context_observe and gv_context_can_release handle loss and outstanding idle work. |
| Context::destroy_cached_commands, warming_lost, display_timing, timing_now | Rust no-op, false or unreachable controls. |
| NativeSurface::configuration, chain, Configuration::format, vk_format, readable, color_attachable, extent, rotation | Rust capabilities and handle allocation. gv_present_extent checks the requested dimensions. |
| Chain::acquire, present, past_timing, destroy, handle, finish_front | Rust WSI effects. present owns slot selection and enqueue classification. The driver separately refuses early destruction. |
| presentation_model::Status, Chain, Surface::chains, State::start, with_images, check, image, unarmed, step, MEMORY | Rust owns the two-window reference state, image order and predictions. Shared gv_generation_next guards recovery. Full gv_surface_step and gv_queue_recover await their owners. |
| Call, Event, Answer, alphabet State::events, continuations | Rust supplies ordered injections. Shared gv_native_outcome and gv_native_lost consume typed results, present owns queue classification. |
| presentation_walk private driver, prefixes and seeds | Rust supplies initial busy slots and effects. Queue owns gv_queue_reap. Physical handle retention, driver calls, validation and releases require the native run. |
| presentation_witnesses::walk and three tests | Rust owns directed paths and worker timing. Shared generation and context gates consume recovery and idle inputs. |

Run `./check.sh` with the port environment and RUST_TREE set to the
pinned Exact3 checkout. Use `./check.sh bench` for paired samples of
present-result classification on the same result stream. Measure elapsed
nanoseconds per batch in alternating order and report memory separately.
Count the present owner's overlapping checks only once in Vulkan totals.
