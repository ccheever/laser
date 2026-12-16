# Vulkan windows

K chooses a supported pre-transform, rotation vertex, rotated extent, single advertised format, alpha, image count, usage and suboptimal-turn retention. Rust real configuration expressions run on synthetic capabilities with a supplied conversion capability and no physical device. Compare refusal classes in source order.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 73 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 14 lines.

WSI integration requires a surface loader, native window owner and submitted images. The stock Android surface-tests build also fails at host_window.rs with E0599 for Attachment::Window. Display, fence and pixel cases cannot be qualified on Darwin.

    cargo check --offline --locked --manifest-path gpu/Cargo.toml -p exact-gpu-vulkan --target aarch64-linux-android --features frame-pacing,runtime-creation,borrowed-presentation,surface-tests

## Interface and ownership plan

The ledger records the implemented subset of this interface. All native values
are opaque. A host keeps backing objects alive through the release request.
Only the owning K state may issue a new ticket or accept a completion. The
queue owns admission, submission and retirement evidence. The present group
owns retry across frames and its choices of slot and chain.

| Rust path and items | K counterpart or remaining boundary | State owner |
|---|---|---|
| swapchain.rs Wsi, new, selects_modes | gv_window_step | Device retains family, capability flags and dispatch loaders |
| NativeSurface, Chain, Drop | gv_window_step, gv_chain_step | Window holds surface through last chain release. Chain holds image identities |
| Configuration, format, vk_format, readable, color_attachable, rotation, extent, limits, modes | gv_windows_config, gv_windows_select, GvConfiguration | Query publishes a value. Test double retains driver and listed modes |
| Context platform, headless, GraphicsQueue attach_native_surface, request_surface_rate | gv_window_step | Attachment retains native owner, borrows instance and schedules callbacks |
| Context binary, fence, wait_wsi, wait_wsi_for, reset_wsi, present_fences | gv_chain_step | Caller owns synchronization handles, chain borrows for one effect |
| Context load_display_timing, display_timing, timing_now | gv_chain_step and clock host | Context holds optional loader, host reads monotonic time |
| Context received, boundary, note_queue_idle, settle_simulated_loss, fixed_fifo, Window re-export | Rust surface-tests fixtures | Trace owns injected answers and observations |
| swapchain/surface.rs NativeSurface configuration, chain | gv_window_step, gv_windows_select | Query owns lists and retry. Creation retains old handle through retirement and destroys unpublished chains on failure |
| set_android_frame_rate, GraphicsQueue attach_window, reattach_window | gv_window_step | Native window owns display and window handles through detach |
| swapchain/chain.rs Chain acquire, driver_acquire, present, past_timing, destroy, handle, profile | gv_chain_step, gv_windows_answer | Caller lends semaphore, fence and stamp. Surface remembers suboptimal turn. Test boundary owns profile |
| present_draw.rs PresentRotation Deg0/Deg90/Deg180/Deg270, from_transform, swaps_axes, chain_extent, first_vertex | gv_windows_config, gv_windows_rotation | Value only, quarter turns 0 through 3 |
| PRESENT_VS_SPV, PRESENT_FS_SPV | gv_windows_shader | Immutable K shader words |
| PresentDrawer new, draw, Context color_view, PresentTransient destination, SetLease drop | gv_windows_draw, gv_windows_sets | Drawer owns layout, shaders, sampler, pools and format cache. Flight holds views and lease through completion |
| xlib.rs Window open, attach, resize, Drop | Xlib host | Linux qualification owns display connection and window |
| surface_tests.rs FrontImage new, acquire, displayed, Chain finish_front, Window alias/in_use/attach/attach_with, NativeSurface record_android_rate/end, Configuration driver_min_images | Rust fixture | Double owns spare acquisition, aliases and scripted loss |
| tests/support/host_window.rs Fault, test_window_fault, hold_test_completion, attach_test_window | Rust fixture | Device trace owns scripts |
| tests/support/surface_boundary.rs Event, Queued, queued, Simulated, Profile, Made, ChainModel, Boundary and methods | Rust oracle | Boundary owns event history, waits, release judge and violations |
| tests/support/surface_rotation.rs | Rust pixel oracle | Device owns readbacks through poll |

The benchmark workload is repeated supported and refused pre-transform
decisions. Compare alternating optimized calls on identical inputs, reporting
all elapsed nanoseconds and storage. The result cannot establish WSI parity.
