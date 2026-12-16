# Surface, window and host layer

This group supplies production modules in join.txt and a production overlay
for the lead's scratch Cargo tree. See [PLAN](../PLAN.md) for ownership at
the group boundaries. The table describes the intended interface. See
[coverage](coverage.csv) for the subset verified so far.

| Rust interface | K operation or record | State and effects |
|---|---|---|
| HostLayer, HostLayer::new, Clone | GmLayer, gm_layer_open, gm_surfaces_step | Main holds the view. The host lends device and layer retains. K orders configuration and cleanup. |
| HostLayer::set_pixel_size, release | gm_surfaces_size, gm_surfaces_release | Main writes nonzero changed sizes. A refused release returns the live retain. |
| DeviceThread::claim, Drop, MetalDevice::for_host | gm_surfaces_claim, GmDeviceThread | K updates count and exclusivity together. Host supplies TLS, Rc and main-thread marker. Queue creates the device. |
| MetalDevice::attach_host_layer, attach_view | gm_surfaces_host, gm_surface_attach | K checks session and all three identity words before claim. |
| WINDOW_FORMAT, UNSEEN_CAUSES | gm_surfaces_format, gm_surfaces_unseen | Constant BGRA8 and static Rust diagnostic at the public ABI. |
| WindowLayer::from_window, same, Drop | GmLayer, gm_surfaces_step, gm_surfaces_same | AppKit owns the view. Only the installer removes a sublayer on main. |
| WindowLayer::layers_in_view, shown_as, ShownAs | GmShownAs | Native owns SDK enumeration and host strings for ours, format, colour_space and opaque. |
| Session, Session::now, unseen | GmSession, gm_surfaces_unseen | Native reads present, on_console and asleep. K selects the first cause. |
| WindowSize::request, check | GmWindowSize, gm_on_main, gm_surfaces_size | Main queue borrows a weak completion. Supersession cancels queued writes. |
| MetalDevice::attach_window, convert_presents | gm_surfaces_step | K sequences conversion, attachment, size, pacing fallback and detach on error. |
| MetalDevice::acquire_drawable, holds_drawable, release_drawable | gm_surfaces_step, gm_surfaces_holds, gm_surface_submitted | Pacing owns the display link. K selects its wait or a layer acquisition and consumes a held update once. |
| MetalDevice::apple_gpu, has_display_link, is_lost, name | native family, pacing class, GmDevice, native name | Host SDK probes and string conversion, queue loss flag. |
| MetalDevice::read_window | GmSurface.read | Transfer owns the full readback ID until submission or release. |
| MetalSurfaceConfig, MetalSurface, MetalDevice::metal_surface | GmSurfaceConfig, GmSurfaceState, GmSurface, gm_layers_find | K owns configuration and ordered layer keys. Device lends Format and retains. |
| MetalDevice::attach_metal_layer, attach_layer, check_extent | gm_surface_attach, gm_surfaces_extent, gm_surface_open, gm_layers_edit | Validate before claim. Release on configuration failure. Publish to device only on success. |
| MetalDevice::set_surface_visible, resize_metal_layer | gm_surface_show, gm_surfaces_step, gm_surface_resize | Commit dimensions after writes and retirement, preserve a matching update, invalidate snapshots. |
| MetalDevice::supply_next_drawable, check_present_texture | gm_surfaces_supply, gm_surfaces_present | Validate pacing, staged texture extent and conversion before accepting. |
| MetalSurface::executor_slot, held, next_drawable, visible, drawable_known_missing, fits_pending | GmExecutorSlot, gm_surface_drawable, gm_surface_visible, gm_surface_missing, gm_surface_fits | Host locks the executor slot. K gives a held update precedence over the layer. |
| MetalSurface::acquire, config_size, format, check_size | gm_surface_observe, gm_surface_acquire, GmSurfaceState | K rejects stale loans, counts consecutive mismatches and validates the texture. |
| MetalSurface::present, first_picture_presented | gm_surfaces_presenting, GmPresentationLog | Native retains callbacks and atomics. K selects registrations and eviction. |
| MetalSurface::submitted, fall_back, settle, stop_link, Drop | gm_surface_submitted, gm_surface_detach, gm_surfaces_step | K chooses reset, timeout and claim disposition. Pacing owns orphaned claims. Queue defers retained layers through the last serial. |
| CapturedFrame, SnapshotSink::enable, is_enabled, is_offscreen_probe, publish, read, MetalDevice::set_surface_snapshot_sink | GmCapturedFrame, GmSnapshotSink, gm_surfaces_capture | K publishes complete width, height, generation and BGRA8 slot. Host synchronizes atomic flags, mutex and vector lifetime. |

Measure an alternating order of optimized Rust and K decisions on identical
extent queries. Compare checksums, record raw nanoseconds and process peak
memory and keep a repeat Rust control. This baseline cannot establish parity
for an interactive application.

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md).
The parent check also combines this overlay with the other groups.
Initial scaffolding has 234 Rust oracle lines and 23 Rust adapter lines.
