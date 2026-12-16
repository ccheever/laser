# Surface, window and host layer

This group supplies production modules in join.txt and a production overlay
for the lead's scratch Cargo tree. See [PLAN](../PLAN.md) for ownership at
the group boundaries. The table maps each public operation and the relevant internal methods.
[Coverage](coverage.csv) records the verified subset. Shared rows name the
exchange format. The native object graph still lives on the Rust side.

| Rust interface | K operation or record | State and effects |
|---|---|---|
| HostLayer, HostLayer::new, Clone | GmLayer, gm_layer_open, gm_surfaces_step | Main holds the view. The host lends device and layer retains. K orders configuration and cleanup. |
| HostLayer::set_pixel_size, release | gm_surfaces_size, gm_surfaces_release_view | Main writes nonzero changed sizes. A refused release returns the live retain. |
| DeviceThread::claim, Drop, MetalDevice::for_host | gm_surfaces_reservation, gm_surfaces_claim_error, GmSurfacesReservations, GmDeviceThread | K updates count and exclusivity together. Host supplies TLS, Rc and main-thread marker. Queue creates the device. |
| MetalDevice::attach_host_layer, attach_view | gm_surfaces_host, gm_surfaces_wrong_device, gm_surface_attach | K checks session and all three identity words before claim. |
| WINDOW_FORMAT, UNSEEN_CAUSES | gm_surfaces_format, gm_surfaces_unseen | Constant BGRA8 and static Rust diagnostic at the public ABI. |
| WindowLayer::from_window, same, Drop | GmSurfacesWindow, gm_surfaces_install, gm_surfaces_remove_view, gm_surfaces_window_error, gm_surfaces_same | AppKit owns the view. Only the installer removes a sublayer on main. |
| WindowLayer::layers_in_view, shown_as, ShownAs | GmShownAs | Native owns SDK enumeration and host strings for ours, format, colour_space and opaque. |
| Session, Session::now, unseen | GmSession, gm_surfaces_session, gm_surfaces_unseen | Native reads present, on_console and asleep. K selects the first cause. |
| WindowSize::request, check | GmWindowSize, gm_on_main, gm_surfaces_issue, gm_surfaces_complete, gm_surfaces_failure | Main queue borrows a weak completion. Supersession cancels queued writes. |
| MetalDevice::attach_window, convert_presents | gm_surfaces_conversion, gm_surfaces_step | K sequences conversion, attachment, size, pacing fallback and detach on error. |
| MetalDevice::acquire_drawable, holds_drawable, release_drawable | gm_surfaces_step, gm_surfaces_holds, gm_surface_submitted | Pacing owns the display link. K selects its wait or a layer acquisition and consumes a held update once. |
| MetalDevice::apple_gpu, has_display_link, is_lost, name | native family, pacing class, GmDevice, native name | Host SDK probes and string conversion, queue loss flag. |
| MetalDevice::read_window | GmSurface.read | Rust stores the full readback ID in the surface for transfer until submission or release. |
| MetalSurfaceConfig, MetalSurface, MetalDevice::metal_surface | GmSurfaceConfig, GmSurfaceState, GmSurface, gm_layers_find | K owns configuration and ordered layer keys. Device lends Format and retains. |
| MetalDevice::attach_metal_layer, attach_layer, check_extent | gm_surface_attach, gm_surfaces_extent, gm_surface_open, gm_layers_edit | Validate before claim. Release on configuration failure. Publish to device only on success. |
| MetalDevice::set_surface_visible, resize_metal_layer | gm_surface_show, gm_surfaces_step, gm_surface_resize | Commit dimensions after writes and retirement, preserve a matching update, invalidate snapshots. |
| MetalDevice::supply_next_drawable, check_present_texture | gm_surfaces_supply, gm_surfaces_texture, gm_surfaces_present | Validate pacing, staged texture extent and conversion before accepting. |
| MetalSurface::executor_slot, held, next_drawable, visible, drawable_known_missing, fits_pending | GmExecutorSlot, gm_surfaces_pick, gm_surface_drawable, gm_surface_visible, gm_surface_missing, gm_surface_fits | Host locks the executor slot. K gives a held update precedence over the layer. |
| MetalSurface::acquire, config_size, format, check_size | gm_surface_observe, gm_surface_acquire, gm_surfaces_mismatch, GmSurfaceState | K rejects stale loans, counts consecutive mismatches and validates the texture. |
| MetalSurface::present, first_picture_presented | gm_surfaces_register, gm_surfaces_record, GmSignal, GmPresented, gm_surfaces_log | Native retains callbacks and atomics. K selects registrations, consumes one recording ticket and decides eviction. |
| MetalSurface::submitted, fall_back, settle, stop_link, Drop | gm_surface_submitted, gm_surface_detach, gm_surfaces_stop_at, gm_surfaces_step | K chooses reset, timeout and claim disposition. Pacing owns orphaned claims. Queue defers retained layers through the last serial. |
| DrawableSettings::new, read, apply, layer_change | GmSurfacesSettings, gm_surfaces_settings, gm_surfaces_batch, gm_surfaces_rollback | K selects setters and their numeric payloads. Metal lends device, colour space and size. |
| CapturedFrame, SnapshotSink::enable, is_enabled, is_offscreen_probe, publish, read, MetalDevice::set_surface_snapshot_sink | GmCapturedFrame, GmSnapshotSink, gm_surfaces_enable, gm_surfaces_capture | K publishes complete width, height, generation and BGRA8 slot. Host synchronizes atomic flags, mutex and vector lifetime. |

Measure an alternating order of optimized Rust and K decisions on identical
extent queries. Compare checksums, record raw nanoseconds and process peak
memory and keep a repeat Rust control. This baseline cannot establish parity
for an interactive application.

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md).
The parent check also combines this overlay with the other groups.
Use `./check.sh build` for the Rust-free K builds, `./check.sh portable`
for the Rust fragment differentials and committed K replays, and
`./check.sh bench` for the baseline. On macOS the default also builds
the joined archive and Wasm module and runs the stock probe, combined
overlay, snapshot probe, bypass controls and windowed tests. The last
step needs an awake console session. In the lead's temporary group copy
the parent owns the integration. Cargo uses `--offline --locked`.

## Request protocol

The request belongs to a single synchronous invocation. The driver never
stores a request across calls. Each operation has a distinct ticket within
that invocation. The host lends a generation and the first diagnostic.
K rejects old generations, duplicate tickets and replies after completion.
The table gives local opcodes. Add 1536 for the group operation number.

| Local codes | Effect in order |
|---|---|
| 5–7 | Choose device, retain backing layer, configure view |
| 11–13 | Build host, pin contents, remove a new layer on failure |
| 20–26 | Convert, validate size, attach, size request, pace, inspect fallback, detach |
| 30–34 | Size and visibility, link wait, settle, native acquire, supply |
| 40–43 | Claim, configure raw, release on fault, admit insertion |
| 50–55 | Inspect pending, check size, set size, retire, queue layout, commit |
| 60–64 | Stop, enable timeout, observe stopping, wait, settle |
| 70–71 | Apply, restore on failure |
| 101–107 | Device, size, format, colour space, framebuffer, timeout and pool setters in one SDK exception scope |

The step function returns 0 on success, 2 for the original fault, 3
after failed restoration and 4 for a stale reply. Every other returned
value is a request. The synchronous scope supplies the native captures.
On a trap abandon unpublished work and treat its charge as unknown.

## Scaffolding

The group has 908 Rust oracle lines including the benchmark and snapshot
probe, 468 Rust adapter lines plus the Python overlay edits and the
lead's shared retain and drawable projections. These lines earn no port
credit. The public probe uses the unchanged Metal crate. The private
oracle compiles verbatim method excerpts with small host doubles.
The call inventory rejects a stock body substitution before compilation.
The runtime controls exercise a separate subset of early returns in Cargo.
See [research](research.md) for limits and earlier failures.

## Shared record checks

`gm_surface_slots.lsrk` imports the published types and the callback,
object, surface, layer and arena operations. It has no local copies of
shared declarations. Run `./check.sh slots-replay` for its private loan
and misuse tests. The default check builds the graph with Lean as well.
The native test driver verifies the expected calls before compiling
the overlay. It also compiles three changes that replace a K result after
calling it, plus the held-update control and the early returns.

The resource provider lends a live texture token. The validation map
lends an optional staged descriptor. The selector inspects the borrowed
GmObject and GmPending directly.
Neither operation allocates a temporary arena.
The recording callback lends its signal while holding the lock. No
user callback runs with that lock held. The log count is relative to
the current front of the pacing provider's deque. For the remaining
consumer changes see [the handoff](NOTES.md).

## Settings, presentation and ownership checks

The production join now includes `gm_surface_actions.lsrk`. The module
imports the existing shared records and defines three group-local rows.
Run `./check.sh actions-replay` for nine fixed tests or
`./check.sh actions-quick` for those tests and 4,096 generated inputs.
The full check uses 1,000,000. Generated comparisons cover size equality,
presentation payload bits and two numeric diagnostics. The pinned
fragments and the public Metal probes cover different parts of the API.

The reviewed calls in `oracle/entries` and the method digests in
`oracle/consumers` cover 48 consumers. Review both when changing an
adapter. A scratch Cargo build script checks the digests before type
checking, including on substitutions that keep the K calls. The reference
bodies still mention fields removed by the overlay. A separate set of
compiled substitutions checks runtime behavior. The live window harness
runs stock and joined in succession and records both failure sets.
Both Metal builds use two libtest workers. The pacing threads, 50 ms
stop deadline, event loops and teardown limits are unchanged.
A stock match does not count as a clean run of the affected row.

The three files in `repro/` are deliberately rejected capability probes.
They are excluded from the production graph.

## Reproducing the independent audit

Set `RUST_TREE` to the pinned Exact3 root and supply the compiler,
immutable pins and writable build directories from the port environment.
`./check.sh build` needs no Rust tree. On Apple the full check adds the
temporary test in `oracle/held.rs` to each copy of the crate and removes
it before the unmodified suites. That test uses an actual CAMetalLayer
drawable. It checks the held, empty and released executor slot. Run
`./check.sh slots-replay` for the portable one-axis and pending tests.
The M6 and M7 controls in `oracle/audit.py` compile two scratch variants
of the shared K provider and check which test rejected each variant.

The fixed replay has 2,058 Rust fragment cases, four selector traces
and 68 public observations. The generated comparison uses Rust equality
on the four size inputs. A NaN size always compares unequal. The
presentation timestamp is an opaque u64 payload, so it must preserve
the input bits including a NaN payload and the sign of zero. This code
has no floating result computed by arithmetic. For computed NaNs the
oracle convention is comparison by class.

`./check.sh fast-replay`, `fast-slots` and `fast-actions` compile the
respective fixed K cases to Wasm and run them with Node. They stop on
the first refusal. The normal check includes the three-arm replay, the
full Rust comparison and verification of mutation input hashes. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for findings and evidence.

The paired detach and live probes use distinct Cargo target directories.
The driver extracts the executable names from Cargo output and checks
their surface symbols with `nm`. The stock arm must have none. The
joined arm must define the extent, drawable, reservation and stop
functions. Both live binary digests are retained in evidence and must
differ. An equal failure set is still reported as failed live cases.
