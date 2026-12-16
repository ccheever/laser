# exact-game-android in Laser K

Experimental interface for Exact3 fa6a2bcc. The Rust crate stays the oracle.
The table specifies the target interface. See [coverage.csv](coverage.csv)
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
| AndroidEvent (Pointer, Key, Focus, PadButton, PadAxis, PadRemoved), From for Posted, posted | ga_posted | K selects focus or device delivery, scales points once and assigns pad identity |
| AndroidInputAdapter new, set_density, active_pointer_id, active_holds, derived_focused, forget_world_focus, has_pending, waiting, drain, dropped_downs | GaInput, ga_focus, ga_drain | K owns focus, deferred gain, pointer, held contacts, pending events and release credit |
| on_shell_input, on_touch_batch, on_key_event, set_resumed, set_window_focused | ga_touch, ga_tail, ga_key_event, ga_focus, shell pad reservations | K admits inputs and coalesces only adjacent moves. Drain transfers queued events |
| AndroidClocks, PlatformClocks, monotonic_ns, boottime_ns | clock requests | Platform samples each clock. Shell launch clock converts boot time |
| AndroidSurfaceOps (Window, attach, resize, fits, detach, close_lost) | ga_surface | Host performs device operations and retains the native object until release |
| AndroidFrameHost new, outputs, take_outputs, dropped_outputs, saves, ANDROID_FORMAT, OUTPUTS | ga_output, ga_sequence | K chooses output eviction, next sequence and first picture before eviction. Host retains opaque payloads |
| FrameHost Executor, Window, executor, format, monotonic, wall, attach, resize, fits, detach, close_lost, envelope, output | ga_surface, ga_output, ga_sequence | Host supplies executor and clock effects, K charges a sequence even on refusal |
| Hosted, HostedWithAssets, Registered { name, hosted, bundle_sha256, hosted_with_assets }, chosen, make, make_with, make_with_assets | ga_choose, ga_make | K selects game, constructor, digest, preparation, restore and wrapping. Host invokes closures on the owned world |
| host_facts | ga_host_facts | K rotates safe area sides |
| FrameReading { index, frame_ns, through_submit_ns, picture }, Readings new, clone, kept, counts, writes, observe | ga_ring, ga_observe | One shared ring per stream. K selects slots and write order. Host supplies elapsed time and world calls |
| KEPT, NAMED, MAX_HASHES, DevelopmentReadings new, requested, frames, prepare, report, write | ga_readings, ga_ticks | K bounds names and retains hashes independently of frame and tick overwrites |
| ReadingsReport { frames, ticks, hashes, frames_overwritten, ticks_overwritten, hashes_overwritten }, text | ga_line | Snapshot caller owns returned bytes. K formats rows in report order |
| SaveSeq { mount_id, seq }, Mounted { kept, mount_id }, AtomicSaveWriter open, open_mount, last_written, write_envelope, read_latest | ga_save, ga_header, ga_number | K compares sequences, requests lock, migration, reservation and publication. Host supplies paths, file handles and exact I/O results |
| Lease owner, drop, Pumped { ended, overflow }, refuse_overflow | ga_lease, ga_overflow | Host controls atomic release and borrowed window lifetime. K selects refusal and end requests |
| FirstPicture, Pictured (Presented, Queued), latch, first, settled, Pictures first_picture | ga_picture, ga_settled | K retains earliest qualifying submission, publishes after earlier work settles |
| Pump new, restoring, held, waiting, refused_presses, dropped, opening, apply, take, flush, settle | ga_edge, ga_flush, ga_lease | K orders lifecycle against inputs and accounts for saves, retries, drops, notices and windows |
| register_wake, shell_wake, clear_wake, park, drive, drive_with_surface, drive_with_surface_and_audio | ga_drive, ga_wait | Host owns thread wakeups, post inbox and callbacks. K requests turn, audio polling, record, picture and wait |
| SURFACE, CAPABILITIES, OPTIONAL_CAPABILITIES, select_capabilities | ga_caps | K selects base and supported optional bits |
| Owner, WindowOf, VulkanSurface new, DetachDevice is_lost, detach_surface, free detach_surface | ga_surface, ga_detach | K owns attachment transitions including loss during detach. Host owns Vulkan calls |
| Library GAMES, window, api_level, open_audio, HostedProduct run, claims_key | ga_boot, ga_key | Android product host supplies assets, text, haptics, audio and game callbacks |
| bake_shaders example main | ga_bake | K selects commands. Bake service and filesystem perform effects |

## Checks

Run `RUST_TREE=/path/to/exact3 ./check.sh` with the compiler, Lean checker,
cache and Cargo target directories set in the environment. The benchmark
`./check.sh bench` compares alternating optimized Rust and K pressure traces
with equal checksums, elapsed nanoseconds and allocation counts. Retain all
samples. A shared-host timing is a baseline only.
