# exact-game-android in Laser K

Experimental interface for Exact3 fa6a2bcc. The Rust crate stays the oracle.
The table maps the public interface to the implemented subset. See [coverage.csv](coverage.csv)
for implementation status. All K names use the ga_ prefix. An effect request
borrows its arguments only until the matching completion. A failed operation
returns a status. Only a successful completion publishes a new resource.
Host objects and callbacks remain opaque to K.

| Rust interface (including reexports and implementations) | K counterpart | State and responsibility |
|---|---|---|
| android, SurfaceStage | shell boundary | Host owns JNI, window references and Android entry points |
| KEY_TABLE, android_keycode_to_physical | ga_codes, ga_names, ga_key | K owns ordered static bytes and lookup. The caller borrows a name |
| map_memory_trim, map_thermal_status | ga_trim, ga_thermal | Pure pressure mappings |
| PressureTracker { memory, thermal, api_level }, new, on_trim, on_thermal, on_start | GaPressure, ga_pressure | K initializes and changes one dimension per request |
| facts_from_holder_pixels | ga_facts | K validates dimensions, recovers points and checks host pixels before returning the four insets |
| MobileAudioController new, set_foreground, poll, poll_at, stop, drop | GaAudio, ga_audio | K requests open, configure, pause, start, stop and release. Host holds stream, pull and clock handles |
| INITIAL_AUDIO_BACKOFF, MAX_AUDIO_BACKOFF, next_retry_delay, next_retry_delay_at, is_open, is_started, is_foreground, sample_rate_hz, reconnects, open_failures | ga_delay, GaAudio | K owns retry timing, flags and saturating counts. The device supplies its rate |
| AndroidMotionAction, AndroidMotionSample, AndroidTouchBatch, AndroidKeyAction | ga_touch, ga_key_event | Input caller lends ordered samples with action, index and time |
| AndroidEvent (Pointer, Key, Focus, PadButton, PadAxis, PadRemoved), From for Posted, posted | ga_pointer, ga_device, ga_axis | K converts pointer coordinates and pad identity. Rust packs the Posted variants |
| AndroidInputAdapter new, set_density, active_pointer_id, active_holds, derived_focused, forget_world_focus, has_pending, waiting, drain, dropped_downs | GaInput, ga_focus (drain op 4), ga_holds, ga_derived, ga_density | K owns focus, deferred gain, pointer, pending events and release credit. GaContact rows hold the sparse chains and free list. The private injected visitor still takes a Rust map |
| on_shell_input, on_touch_batch, on_key_event, set_resumed, set_window_focused | ga_touch, ga_tail, ga_contact, ga_clear, ga_key_event, ga_focus, shell pad reservations | K admits inputs and coalesces only adjacent moves. Drain transfers queued events |
| AndroidClocks, PlatformClocks, monotonic_ns, boottime_ns | clock requests | Rust samples each clock. Shell launch clock converts boot time |
| AndroidSurfaceOps (Window, attach, resize, fits, detach, close_lost) | ga_surface | Host performs device operations and retains the native object until release |
| AndroidFrameHost new, outputs, take_outputs, dropped_outputs, saves, ANDROID_FORMAT, OUTPUTS | ga_output, ga_sequence, GaOutputs, ga_keep, ga_slot, ga_drain | K charges and orders slots and drain, including after wrap. Rust lends 32 Option slots for borrowed Output values |
| FrameHost Executor, Window, executor, format, monotonic, wall, attach, resize, fits, detach, close_lost, envelope, output | ga_surface, ga_output, ga_sequence | Host supplies executor and clock effects, K charges a sequence even on refusal |
| Hosted, HostedWithAssets, Registered { name, hosted, bundle_sha256, hosted_with_assets }, chosen, make, make_with, make_with_assets | ga_choose, ga_make | K selects game, constructor, digest, preparation, restore and wrapping. Host invokes closures on the owned world |
| host_facts | ga_host_facts | K rotates safe area sides |
| FrameReading { index, frame_ns, through_submit_ns, picture }, Readings new, clone, kept, counts, writes, observe | ga_ring, ga_observe, GaHistory, GaReading, ga_record, ga_snapshot, ga_lost | K writes frame, tick and hash payloads, counts losses and exports oldest first. Rust holds the shared reference, time and World |
| KEPT, NAMED, MAX_HASHES, DevelopmentReadings new, requested, frames, prepare, report, write | ga_readings, ga_ticks, ga_leaf, ga_record | K bounds and parses tick names and records hashes in a separate ring. Rust installs the observer and dispatches file calls |
| ReadingsReport { frames, ticks, hashes, frames_overwritten, ticks_overwritten, hashes_overwritten }, text | ga_line | Snapshot caller owns returned bytes. K formats rows in report order |
| SaveSeq { mount_id, seq }, Mounted { kept, mount_id }, AtomicSaveWriter open, open_mount, last_written, write_envelope, read_latest | ga_save, ga_header, ga_number, ga_leaf, ga_io_code, ga_reason | K orders locks, migration, reservation and publication, generates filenames and renders refusals. Rust joins PathBufs and owns handles, buffers and OS error details |
| Lease owner, drop, Pumped { ended, overflow }, refuse_overflow | ga_lease, ga_overflow | Host controls atomic release and borrowed window lifetime. K selects refusal and end requests |
| FirstPicture, Pictured (Presented, Queued), latch, first, settled, Pictures first_picture | ga_picture, ga_settled | K retains earliest qualifying submission, publishes after earlier work settles |
| Pump new, restoring, held, waiting, refused_presses, dropped, opening, apply, take, flush, settle | GaCarrier, ga_carrier, ga_edge, ga_flush, ga_lease, GaDispatch, ga_batch, ga_post, ga_front, ga_finish | K orders input drains, lifecycle notices and pressure updates. It maintains retries, delivered pad ids and save credits. Rust supplies backing storage, invokes handles and retains lease owners |
| register_wake, shell_wake, clear_wake, park, drive, drive_with_surface, drive_with_surface_and_audio | ga_drive, ga_resume, ga_wait | Host owns thread wakeups, post inbox and callbacks. K selects foreground, wake, completion and sleep duration. Rust invokes the callbacks |
| SURFACE, CAPABILITIES, OPTIONAL_CAPABILITIES, select_capabilities | ga_caps | K selects base and supported optional bits |
| Owner, WindowOf, VulkanSurface new, DetachDevice is_lost, detach_surface, free detach_surface | ga_surface, ga_detach, ga_target | K selects window attachment, offscreen and resize operations, fit, close and loss during detach. Rust calls the device |
| Library GAMES, window, api_level, open_audio, HostedProduct run, claims_key | ga_launch, ga_leaf, ga_key | K schedules asset and mount requests, restoration and first window. Rust supplies Android assets, text, haptics, audio and game callbacks |
| bake_shaders example main | ga_bake, ga_game | K selects commands and known games. Rust dispatches verification, baking and filesystem effects |

## Ownership and evidence

This is a partial port. Pressure, keys, holder facts and mobile audio
have K implementations for their full state and decisions. Other files
are mixed. Android startup has K schedule tests only. An integrated Linux
run covers the executable hostless paths. Both Android dependent packages
have zero tests, so there is no rung 3 claim. The exact scope of each
row is in [coverage.csv](coverage.csv). A partial row's rung applies
only to the behavior compared in that row.

[types.lsrk](types.lsrk) contains the Android records. Treat these
records as opaque between calls. Use the constructors, pass back the
last state and finish a request before beginning another. The host lends
the inputs and backing storage, including 65 event rows and 130 pad words
per input adapter. K charges occupancy and writes rows. Rust releases
backing stores, OS objects and typed payloads. Safe Rust strings supply
UTF-8 at name boundaries. The tick reader validates raw bytes.

The build joins private helper fragments in [check.py](oracle/check.py).
Each compilation root imports its referenced public records from the
unchanged sibling types.lsrk file. No record body is pasted into a root.
The script checks every vendored byte against sibling ports and
the newest numbered base snapshot before joining. Shared imports are combined
once at the root. No Rust source supplies K code or tables. The adapter exposes
KEY_TABLE by materializing the committed K bytes as a Rust constant.
All calls to key lookup still run K.

Scaffolding is excluded from coverage. There are 1,916 Rust oracle and
benchmark lines and 1,149 K test lines. The adapter has 919 lines of Rust
modules, 209 lines of Rust fragments, 284 lines of binding and public
shim probes and a 433-line Python overlay builder. The builder includes
Rust replacement bodies. The counts exclude generated declarations and
the portions of the original modules retained in the mixed workspace.

The runner checks skips and answer substitutions on every Android ABI
entry. A second path tests the actual Rust shims for the complete files
against unmodified Rust calls. For other modules many checks observe
internal requests and counters. They cannot establish that every
public method in a mixed module uses K. See [research.md](research.md).

## Checks

Use the pinned environment with LASER, LASER_PIN or K_PIN, LASER_LEAN_CHECK,
EXACT3_PIN and RUSTUP_TOOLCHAIN. The runner defaults to private output
directories when CARGO_TARGET_DIR and LASER_CACHE_DIR are unset.
Run from this directory. The Linux check used the game
workspace's cached locked dependencies, a JDK, Python, Node and the ALSA
runtime. RUST_TREE defaults to EXACT3_BASE. On macOS the Linux Vulkan
oracle is unavailable. A missing Wasm linker there skips execution only. Avoid concurrent Cargo
checks sharing that directory because both examples have the same name.

```sh
RUST_TREE=/path/to/exact3 ./check.sh
```

The runner builds a native release archive and ABI, compares regenerated
reference bytes with the committed vectors, runs optimized, checked
sanitizer and Pilot tests, verifies both widths with Lean, runs the
Wasm exports in Node using the bulk-memory launcher, and tests both feature sets in a scratch Cargo
workspace. It compares command status and output, then runs the library
oracle over the adapter. Only the generated bindings in the scratch
library are allowed unsafe code. Test files are checked against the
reference. One seeded fault per implementation file must fail. The
results go to [evidence.json](evidence.json).

* `./check.sh k` builds and runs both K targets with no reference tree.
* `./check.sh replay input` runs one vector group. To repeat a recorded
  sweep use `kmutate input.lsrk --root . --fast './check.sh replay input' --run './check.sh joined' --max 40 --jobs 1`.
  Substitute the file stem for other groups. The default check verifies
  the archived source locations, equivalent changes, compiler pins,
  vector and test hashes and all vendored files. It does not rerun the full
  offline mutation campaign.
* `./check.sh math` reports exact Rust libm agreement and the distribution
  of ULP differences against platform hypot on large pointer inputs.
* `./check.sh record` refreshes vectors from the unmodified reference.
  Run the complete check afterward to refresh integration results.
* `./check.sh bench` compares 12 alternating pairs of 272,500 pressure
  events over equal inputs and checksums. The raw timing and Rust
  allocator counters are in [bench.csv](oracle/bench.csv).

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for counter saturation, run-time
name and header comparisons, and the density boundaries. Float results in
the edge check compare NaNs by class and other values by bits.
See [research.md](research.md) for the missed device paths, the observed
rounding differences on large coordinates and the [benchmark rerun](oracle/bench-final.csv).
