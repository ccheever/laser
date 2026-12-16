# Vulkan windows

The windows group owns the portable decisions for surface configuration,
swapchain effects, synchronization requests, presentation draws and Xlib
polling. The boundary test file is replayed. Eight rows remain partial. See [coverage](coverage.csv) for
what each file covers and [the call reference](ABI.md) for the state
layouts and operation numbers. [Research](research.md) explains the
evidence limits and [the report](REPORT.md) records failures.

## Reproduce

Run from this directory after sourcing the port environment. Set
RUST_TREE to the pinned Exact3 checkout if the environment does not
supply LANE_ROOT. The driver uses LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and the pinned
Rust toolchain. It uses the sibling Vulkan oracle and frozen shared
modules. Cargo runs offline with the lock file. Node runs Wasm tests.

    ./check.sh
    ./check.sh link
    ./check.sh bench

For a short development run, use `./check.sh focus fixtures::boundary`
or another Rust test name. This compares only the selected cases and
replays their vectors under all three native arms in scratch. It never
writes coverage or published evidence. The full counts before each
file commit are in [checkpoints.csv](oracle/checkpoints.csv).

The first command checks the inherited two exports, then every source
in join.txt. It compares fresh captures with both committed vector files,
replays on all three arms and Wasm, runs bypass controls, and verifies
fixed-input mutation records or sweeps changed inputs. The original
[evidence](evidence.json) fields remain available to the lead. The
extended object includes the original cases, so use its totals alone.
The second command compares the same Rust harness against the archive
built from all 15 manifests and writes [link evidence](link-evidence.json).
[Notes](NOTES.md) describes the separate workers archive and the
manifest differences from the root inventory check. The last
command prints seven alternating pairs of rotation samples.

The local Rust harness has 1,805 lines including 19 benchmark lines.
The isolated Rust adapter adds 37 lines. The four local Python files
have 453 lines and the private K test files have 1,112. Counts exclude
pinned bodies, generated bindings, vectors and the common root harness.
K production sources and shader data build without the Rust tree.

## Interface and ownership plan

The ledger records the implemented subset of this interface. All native values
are opaque. A host keeps backing objects alive through the release request.
Only the owning K state may issue a new ticket or accept a completion. The
queue owns admission, submission and retirement evidence. The present group
owns retry across frames and its choices of slot and chain.

| Rust path and items | K counterpart or remaining boundary | State owner |
|---|---|---|
| swapchain.rs Wsi, new, selects_modes | gv_windows_context, gv_windows_outcome, gv_window_step and host loaders | Device retains family, capability flags and dispatch loaders |
| NativeSurface, Chain, Drop | gv_window_step, gv_chain_step, gv_windows_live, gv_windows_owners, gv_windows_parts | Window holds surface through last chain release. Chain holds image identities |
| Configuration, format, vk_format, readable, color_attachable, rotation, extent, limits, modes | gv_windows_config, gv_windows_select, GvConfiguration | Query publishes a value. Test double retains driver and listed modes |
| Context platform, headless, GraphicsQueue attach_native_surface, request_surface_rate | gv_window_step | Attachment retains native owner, borrows instance and schedules callbacks |
| Context binary, fence, wait_wsi, wait_wsi_for, reset_wsi, present_fences | gv_chain_step | Caller owns synchronization handles, chain borrows for one effect |
| Context load_display_timing, display_timing, timing_now | Host loader and clock, gv_chain_step and gv_windows_past for timing query | Context holds optional loader, host reads monotonic time |
| Context received, boundary, note_queue_idle, settle_simulated_loss, fixed_fifo, Window re-export | Rust surface-tests fixtures | Trace owns injected answers and observations |
| swapchain/surface.rs NativeSurface configuration, chain | gv_window_step, gv_windows_select, gv_windows_probe, gv_windows_creation | Query owns lists and retry. Creation retains old handle through retirement and destroys unpublished chains on failure |
| set_android_frame_rate, GraphicsQueue attach_window, reattach_window | gv_window_step | Native window owns display and window handles through detach |
| swapchain/chain.rs Chain acquire, driver_acquire, present, past_timing, destroy, handle, profile | gv_chain_step, gv_windows_answer, gv_windows_chain_event, gv_windows_delivery | Caller lends semaphore, fence and stamp. Surface remembers suboptimal turn. Test boundary owns profile |
| present_draw.rs PresentRotation Deg0/Deg90/Deg180/Deg270, from_transform, swaps_axes, chain_extent, first_vertex | gv_windows_config, gv_windows_rotation | Value only, quarter turns 0 through 3 |
| PRESENT_VS_SPV, PRESENT_FS_SPV | gv_windows_shader | Immutable K shader words |
| PresentDrawer new, draw, Context color_view, PresentTransient destination, SetLease drop | gv_windows_draw, gv_windows_sets, gv_windows_flight, gv_windows_pictures | Drawer owns layout, shaders, sampler, pools and format cache. Flight holds views and lease through completion |
| xlib.rs Window open, attach, resize, Drop | gv_windows_xlib, gv_windows_x_owner and Xlib host | Linux qualification owns display connection and window |
| surface_tests.rs FrontImage new, acquire, displayed, Chain finish_front, Window alias/in_use/attach/attach_with, NativeSurface record_android_rate/end, Configuration driver_min_images | gv_windows_front and gv_chain_step with the Rust fixture | Double owns spare acquisition, aliases and scripted loss |
| tests/support/host_window.rs Fault, test_window_fault, hold_test_completion, attach_test_window | gv_windows_host, gv_window_step and gv_chain_step | Device trace owns scripts |
| tests/support/surface_boundary.rs Event, Queued, queued, Simulated, Profile, Made, ChainModel, Boundary and methods | gv_windows_status, gv_windows_arm, gv_windows_wait and gv_windows_release with the independent Rust judge | Boundary owns event history, waits, release judge and violations |
| tests/support/surface_rotation.rs | gv_windows_rotation, gv_windows_draw, gv_windows_pixels and Rust pixel oracle | Device owns readbacks through poll |

The boundary fixture keeps Profile.format, ChainModel.persists and
answer, plus Boundary.release_chain, successor, android, transform, turn,
capabilities, listed_modes, only_format, starved_for, simulates_fences,
live_chains, present_fence, simulated_wait, needs_idle, simulated_reset,
credited, returned, call, check, outstanding_fences, check_releases,
release_account and release_rules. The Rust judge retains the complete
release history. The adapter covers only the isolated transform and
rotation tests. The integrated graphics queue and native owner are still
required for the rest.
