# Game session

Experimental port of `exact-game-session`. Shipping Rust remains in place.
Run ./check.sh with RUST_TREE pointing to the Exact3 checkout and LASER
and LASER_LEAN_CHECK pointing to the pinned executables. Set LASER_CACHE_DIR
and CARGO_TARGET_DIR outside the source tree. Supply EXACT3_PIN, K_PIN
(or its alias LASER_PIN) and RUSTUP_TOOLCHAIN from the port environment.
See [coverage](coverage.csv) for implemented scope. The following interface is a
plan. Unimplemented entries still belong to Rust. All transfers are synchronous.
Expected failure carries a code and progress. A trapped operation loses its
unpublished work, has unknown charge and quarantines the session. Never retain
a borrowed view across callbacks. The host owns wall time and external effects.
Core owns world internals, input owns binding internals, asset owns catalogue
validation and render core owns device commands until handoff.

## Public interface

Fields and variants keep their names under the corresponding K type. Option and
payload alternatives use a tag beside the payload. Callbacks become requests and
completions. The unit view store selects the single view path. Reexports retain
their dependency's type. Debug controls are included.

### src/arrive.rs

Shelf owns upload progress and layer budget.

| Rust | K |
|---|---|
| `BOUND` | `GS_BOUND` |
| `Arrive` | `GsArrive` |
| `supported_encodings` | `gs_encodings` |
| `Session::shelve` | `gs_shelve` |
| `Session::wanted` | `gs_wanted` |
| `Session::record` | `gs_record` |
| `Session::absent` | `gs_absent` |
| `Session::arrived` | `gs_arrived` |
| `Session::shelved` | `gs_shelved` |
| `Session::upload` | `gs_upload` |
| `Session::arrival_work` | `gs_arrival_work` |
| `Session::layer_bound` | `gs_layer_bound` |
| `Arrives` | `GsArrives` |
| `Arrives::wanted` | `gs_arrives_wanted` |
| `Arrives::record` | `gs_arrives_record` |
| `Arrives::missing` | `gs_arrives_missing` |
| `Arrives::step` | `gs_arrives_step` |
| `Session::shelve_with` | `gs_shelve_with` |
| `Session::arrives` | `gs_arrives` |

### src/clock.rs

Clock owns elapsed credit and presentation flags. gs_clock_can_live checks the constructor arguments. A zero-rate result from gs_clock_live signals refusal. The dormant default has no rate or cap.

| Rust | K |
|---|---|
| `Clock` | `GsClock` |
| `Clock::seed` | `GsClock.seed` |
| `Clock::live` | `gs_clock_live` |
| `Clock::due` | `gs_clock_due` |
| `Clock::until_next` | `gs_clock_until_next` |
| `Clock::hz` | `gs_clock_hz` |
| `Clock::period` | `gs_clock_period` |
| `Clock::stop` | `gs_clock_stop` |
| `Clock::suspend` | `gs_clock_suspend` |
| `Clock::rest` | `gs_clock_rest` |
| `Clock::resting` | `gs_clock_resting` |

### src/deliver.rs

Queue owns history, retained entries, checkpoints and per-reader credit.

| Rust | K |
|---|---|
| `KEPT` | `GS_KEPT` |
| `DeliverySeed` | `GsDeliverySeed` |
| `DeliverySeed::Keep` | `GsDeliverySeed.Keep` |
| `DeliverySeed::SingleSlot` | `GsDeliverySeed.SingleSlot` |
| `DeliverySeed::Unowned` | `GsDeliverySeed.Unowned` |
| `DeliverySeed::QuietLoad` | `GsDeliverySeed.QuietLoad` |
| `DeliverySeed::Retag` | `GsDeliverySeed.Retag` |
| `DeliverySeed::LostOnly` | `GsDeliverySeed.LostOnly` |
| `DeliverySeed::Early` | `GsDeliverySeed.Early` |
| `Reader` | `GsReader` |
| `Entry` | `GsEntry` |
| `Entry::Out {history, out}` | `GsEntry.Out` |
| `Entry::Replaced {old, new}` | `GsEntry.Replaced` |
| `Unread` | `GsUnread` |
| `Unread::lost` | `GsUnread.lost` |
| `Unread::entries` | `GsUnread.entries` |
| `Unread::history` | `GsUnread.history` |

### src/devices/data.rs

Caller lends raw inputs. Rules retain validated controls.

| Rust | K |
|---|---|
| `DeviceEvent` | `GsDeviceEvent` |
| `DeviceEvent::Key` | `GsDeviceEvent.Key` |
| `DeviceEvent::Button` | `GsDeviceEvent.Button` |
| `DeviceEvent::Pointer` | `GsDeviceEvent.Pointer` |
| `DeviceEvent::Contact` | `GsDeviceEvent.Contact` |
| `DeviceEvent::PointerLock` | `GsDeviceEvent.PointerLock` |
| `DeviceEvent::Motion` | `GsDeviceEvent.Motion` |
| `DeviceEvent::Wheel` | `GsDeviceEvent.Wheel` |
| `DeviceEvent::Pad` | `GsDeviceEvent.Pad` |
| `DeviceEvent::Focus` | `GsDeviceEvent.Focus` |
| `DeviceEvent::Action` | `GsDeviceEvent.Action` |
| `At` | `GsAt` |
| `At::view` | `GsAt.view` |
| `At::at` | `GsAt.at` |
| `At::origin` | `GsAt.origin` |
| `At::ratio` | `GsAt.ratio` |
| `At::phase` | `GsAt.phase` |
| `Pad` | `GsPad` |
| `Pad::Joined` | `GsPad.Joined` |
| `Pad::Left` | `GsPad.Left` |
| `Pad::Button` | `GsPad.Button` |
| `Pad::Axis` | `GsPad.Axis` |
| `Pad::standard_axis` | `gs_pad_standard_axis` |
| `Held` | `GsHeld` |
| `Held::Bindings` | `GsHeld.Bindings` |
| `Held::Key` | `GsHeld.Key` |
| `Held::Button` | `GsHeld.Button` |
| `Held::Contact` | `GsHeld.Contact` |
| `Held::Pad` | `GsHeld.Pad` |
| `Held::PadButton` | `GsHeld.PadButton` |
| `Held::PadAxis` | `GsHeld.PadAxis` |
| `Held::Action` | `GsHeld.Action` |
| `Session::binding_visits` | `gs_binding_visits` |

### src/devices/travel.rs

Capture owns motion and scroll residuals.

| Rust | K |
|---|---|
| `Session::wheel_scaled` | `gs_wheel_scaled` |
| `Session::canvas_wheel` | `gs_canvas_wheel` |
| `Session::device_epoch` | `gs_device_epoch` |
| `Session::wants_pointer` | `gs_wants_pointer` |
| `Session::wants_canvas_wheel` | `gs_wants_canvas_wheel` |

### src/devices.rs

Rules own bindings, hub, held inputs and capture.

| Rust | K |
|---|---|
| `refusal::wheel_unavailable` | `gs_refusal_wheel_unavailable` |
| `refusal::binding_row` | `gs_refusal_binding_row` |
| `bindings_refusal` | `gs_bindings_refusal` |
| `Session::devices` | `gs_devices` |
| `Session::devices_with_wheel` | `gs_devices_with_wheel` |
| `Session::device` | `gs_device` |
| `Session::host_pad` | `gs_host_pad` |
| `Session::wheel_pixels` | `gs_wheel_pixels` |
| `Session::virtual_motion` | `gs_virtual_motion` |
| `Session::rebind_seeded_refusal` | `gs_rebind_seeded_refusal` |
| `Session::rebind` | `gs_rebind` |
| `Session::held` | `gs_held` |
| `Session::device_bindings` | `gs_device_bindings` |
| `Session::resume` | `gs_resume` |
| `Session::resume_physical` | `gs_resume_physical` |

### src/hosted/native.rs

Origin retains typed arguments. Session charges simulation time.

| Rust | K |
|---|---|
| `Origin::drawn_by` | `gs_origin_drawn_by` |
| `Origin::native` | `gs_origin_native` |
| `Session::install_shader_keys` | `gs_install_shader_keys` |
| `Session::rebuild_for` | `gs_rebuild_for` |
| `Session::save_whole` | `gs_save_whole` |
| `Session::discard_confirmed` | `gs_discard_confirmed` |
| `Session::advance_timed` | `gs_advance + gs_complete` |

### src/hosted.rs

The page method only passes a Renderer callback to rebuild_inner. Its policy lives in lib.rs.

Session owns generation and retirement.

| Rust | K |
|---|---|
| `Session::rebuild` | `gs_rebuild` |

### src/keys.rs

Renderer retains shader registrations.

| Rust | K |
|---|---|
| `Session::shader_origin` | `gs_shader_origin` |
| `Session::record_shader_selections` | `gs_record_shader_selections` |
| `Session::prepare_shader_keys` | `gs_prepare_shader_keys` |
| `Session::commit_shader_keys` | `gs_commit_shader_keys` |

### src/lib.rs

Session retains the world, renderer, origin, pending commands and poison guard.

`with_content` reads core's Content table in Rust, flattens it into digest,
end and payload rows, and lets K size, validate and write the whole blob
(save, count, each digest, length and bytes, and the trailing table length).

| Rust | K |
|---|---|
| `refusal` | `refusal.lsrk` |
| `CAP` | `GS_CAP` |
| `MOST` | `GS_MOST` |
| `Seat` | `GsSeat` |
| `Seat::size` | `GsSeat.size` |
| `Seat::scale` | `GsSeat.scale` |
| `Session` | `GsSession` |
| `Session::seed` | `GsSession.seed` |
| `Session::new` | `gs_new` |
| `Session::new_single` | `gs_new_single` |
| `Session::seeded` | `gs_seeded` |
| `Session::healthy` | `gs_healthy` |
| `Session::poisoned` | `gs_poisoned` |
| `Session::set_capabilities` | `gs_set_capabilities` |
| `Session::capabilities` | `gs_capabilities` |
| `Session::make` | `gs_make` |
| `Session::make_with` | `gs_make_with` |
| `Session::make_with_format` | `gs_make_with_format` |
| `Session::pixels` | `gs_pixels` |
| `Session::seat` | `gs_seat` |
| `Session::view` | `gs_view` |
| `Session::install_look_rows` | `gs_install_look_rows` |
| `Session::install_look_part` | `gs_install_look_part` |
| `Session::target` | `gs_target` |
| `Session::detach` | `gs_detach` |
| `Session::made` | `gs_made` |
| `Session::input` | `gs_input` |
| `Session::advance` | `gs_advance` |
| `Session::read` | `gs_read` |
| `Session::hash` | `gs_hash` |
| `Session::save` | `gs_save` |
| `Session::with_content` | `gs_with_content` |
| `with_content` buffer size | `gs_with_content_size` |
| `Session::load` | `gs_load` |
| `Session::sim` | `gs_sim` |
| `Session::next_tick` | `gs_next_tick` |
| `Session::reading` | `gs_reading` |
| `Session::reader` | `gs_reader` |
| `Session::take` | `gs_take` |
| `Session::seed_delivery` | `gs_seed_delivery` |
| `Session::hold` | `gs_hold_delivery` |
| `Session::rewind` | `gs_rewind` |
| `Session::confirm` | `gs_confirm` |

### src/live.rs

Session advances its clock and commits pending frames.

| Rust | K |
|---|---|
| `Turn` | `GsTurn` |
| `Turn::ticks` | `GsTurn.ticks` |
| `Turn::phase` | `GsTurn.phase` |
| `Turn::draw` | `GsTurn.draw` |
| `Session::resume_live` | `gs_resume_live` |
| `Session::live` | `gs_live` |
| `Session::live_due` | `gs_live_due` |
| `Session::live_turn` | `gs_live_turn` |
| `Session::rest` | `gs_rest` |
| `Session::nudged` | `gs_nudged` |
| `Session::clock` | `gs_clock` |
| `Session::wake` | `gs_wake` |
| `Session::stop` | `gs_stop` |
| `Session::pipeline_hints` | `gs_pipeline_hints` |
| `Session::frame` | `gs_frame` |
| `Session::report` | `gs_report` |
| `Session::report_bytes` | `gs_report_bytes` |

### src/origin.rs

Origin owns arguments and game dispatch.

| Rust | K |
|---|---|
| `NativeProducers` | `GsNativeProducers` |
| `Origin` | `GsOrigin` |
| `Origin::identity` | `GsOrigin.identity` |
| `Origin::args` | `GsOrigin.args` |
| `Origin::seed` | `GsOrigin.seed` |
| `Origin::of` | `gs_origin_of` |
| `Origin::supplied` | `gs_origin_supplied` |
| `split_with_content` | `gs_split_with_content` |

### src/publications/work.rs

Publication reader owns counters.

| Rust | K |
|---|---|
| `PublicationReader::work` | `gs_publication_reader_work` |

### src/publications.rs

Each reader retains its own snapshot and epoch.

| Rust | K |
|---|---|
| `PublicationReader` | `GsPublicationReader` |
| `PublicationReader::retained` | `gs_publication_reader_retained` |
| `Session::publications` | `gs_publications` |
| `Session::publication_history` | `gs_publication_history` |
| `Session::take_publications` | `gs_take_publications` |

### src/refusal.rs

Failure value owns arguments and diagnostic bytes.

| Rust | K |
|---|---|
| `Refusal` | `GsRefusal` |
| `Refusal::code` | `GsRefusal.code` |
| `Refusal::sentence` | `GsRefusal.sentence` |
| `Refusal::data` | `GsRefusal.data` |
| `Refusal::code` | `gs_refusal_code` |
| `Refusal::write_into` | `gs_refusal_write_into` |
| `refusal::world_absent` | `gs_refusal_world_absent` |
| `refusal::arriving` | `gs_refusal_arriving` |
| `refusal::asset` | `gs_refusal_asset` |
| `refusal::catalogue` | `gs_refusal_catalogue` |
| `refusal::unshelved` | `gs_refusal_unshelved` |
| `refusal::uncatalogued` | `gs_refusal_uncatalogued` |
| `refusal::no_content` | `gs_refusal_no_content` |
| `refusal::shelved_with` | `gs_refusal_shelved_with` |
| `refusal::alloc_failed` | `gs_refusal_alloc_failed` |
| `refusal::world_exists` | `gs_refusal_world_exists` |
| `refusal::missing_seed` | `gs_refusal_missing_seed` |
| `refusal::one_view` | `gs_refusal_one_view` |
| `refusal::bad_input` | `gs_refusal_bad_input` |
| `refusal::invalid_time` | `gs_refusal_invalid_time` |
| `refusal::decode_error` | `gs_refusal_decode_error` |

### src/reload.rs

Staged session owns candidate and temporary fork.

| Rust | K |
|---|---|
| `ForkProbe` | `GsForkProbe` |
| `ForkProbe::paused` | `GsForkProbe.paused` |
| `ForkProbe::ticks_run` | `GsForkProbe.ticks_run` |
| `ForkProbe::hash` | `GsForkProbe.hash` |
| `ReloadSeed` | `GsReloadSeed` |
| `ReloadSeed::SetupBeforeLoad` | `GsReloadSeed.SetupBeforeLoad` |
| `ReloadSeed::DeliverWhileStaged` | `GsReloadSeed.DeliverWhileStaged` |
| `ReloadSeed::ProbeOnLiveWorld` | `GsReloadSeed.ProbeOnLiveWorld` |
| `ReloadSeed::ProbeReportsUnpaused` | `GsReloadSeed.ProbeReportsUnpaused` |
| `ReloadSeed::ReconcileSkipsRelease` | `GsReloadSeed.ReconcileSkipsRelease` |
| `ReloadSeed::ReconcilePresses` | `GsReloadSeed.ReconcilePresses` |
| `Session::is_staged` | `gs_is_staged` |
| `Session::set_reload_seed` | `gs_set_reload_seed` |
| `Session::adopt_staged` | `gs_adopt_staged` |
| `Session::adopt_staged_with` | `gs_adopt_staged_with` |
| `Session::adopt_staged_with_format` | `gs_adopt_staged_with_format` |
| `Session::probe_fork` | `gs_probe_fork` |
| `Session::take_fork_save` | `gs_take_fork_save` |
| `Session::discard_fork` | `gs_discard_fork` |
| `Session::commit_staged` | `gs_commit_staged` |
| `Session::reconcile_actions` | `gs_reconcile_actions` |
| `Session::holding_actions` | `gs_holding_actions` |

### src/seed.rs

The public enum maps in declaration order to u32 tags. The no-seed sentinel is u32::MAX.

Caller selects development faults.

| Rust | K |
|---|---|
| `Seed` | u32 tag in seed.lsrk |
| `Seed::ArrivingInputPolls` | `GS_SEED_ARRIVING_INPUT_POLLS` |
| `Seed::FutureInputRests` | `GS_SEED_FUTURE_INPUT_RESTS` |
| `Seed::FutureInputDraws` | `GS_SEED_FUTURE_INPUT_DRAWS` |
| `Seed::ForeignContact` | `GS_SEED_FOREIGN_CONTACT` |
| `Seed::OldSizeRule` | `GS_SEED_OLD_SIZE_RULE` |
| `Seed::Truncates` | `GS_SEED_TRUNCATES` |
| `Seed::TargetInPoints` | `GS_SEED_TARGET_IN_POINTS` |
| `Seed::ResizeIgnoresScale` | `GS_SEED_RESIZE_IGNORES_SCALE` |
| `Seed::IdentityDropped` | `GS_SEED_IDENTITY_DROPPED` |
| `Seed::LoadAnyIdentity` | `GS_SEED_LOAD_ANY_IDENTITY` |
| `Seed::LoadStartsOver` | `GS_SEED_LOAD_STARTS_OVER` |
| `Seed::WallPhase` | `GS_SEED_WALL_PHASE` |
| `Seed::ClearsPoison` | `GS_SEED_CLEARS_POISON` |
| `Seed::ReadsGoBack` | `GS_SEED_READS_GO_BACK` |
| `Seed::CapsTheSum` | `GS_SEED_CAPS_THE_SUM` |
| `Seed::RestKeepsTime` | `GS_SEED_REST_KEEPS_TIME` |
| `Seed::SumOverflows` | `GS_SEED_SUM_OVERFLOWS` |
| `Seed::DefaultIdentity` | `GS_SEED_DEFAULT_IDENTITY` |
| `Seed::ResizeRemakes` | `GS_SEED_RESIZE_REMAKES` |
| `Seed::Unguarded` | `GS_SEED_UNGUARDED` |
| `Seed::TimeTruncated` | `GS_SEED_TIME_TRUNCATED` |
| `Seed::LateBind` | `GS_SEED_LATE_BIND` |
| `Seed::StampLate` | `GS_SEED_STAMP_LATE` |
| `Seed::FocusKeepsHeld` | `GS_SEED_FOCUS_KEEPS_HELD` |
| `Seed::ActionOwnedTwice` | `GS_SEED_ACTION_OWNED_TWICE` |
| `Seed::ActionsUnheld` | `GS_SEED_ACTIONS_UNHELD` |
| `Seed::ResumeKeepsActions` | `GS_SEED_RESUME_KEEPS_ACTIONS` |
| `Seed::PointerRoundsAway` | `GS_SEED_POINTER_ROUNDS_AWAY` |
| `Seed::RayUpsideDown` | `GS_SEED_RAY_UPSIDE_DOWN` |
| `Seed::ContactKeepsPress` | `GS_SEED_CONTACT_KEEPS_PRESS` |
| `Seed::PadOnKeys` | `GS_SEED_PAD_ON_KEYS` |
| `Seed::LeaveForgets` | `GS_SEED_LEAVE_FORGETS` |
| `Seed::RebindDropsReleases` | `GS_SEED_REBIND_DROPS_RELEASES` |
| `Seed::ResumeAdmits` | `GS_SEED_RESUME_ADMITS` |
| `Seed::LoadKeepsDevices` | `GS_SEED_LOAD_KEEPS_DEVICES` |
| `Seed::RebuildForgetsHeld` | `GS_SEED_REBUILD_FORGETS_HELD` |
| `Seed::HubScansAll` | `GS_SEED_HUB_SCANS_ALL` |
| `Seed::RawAllocates` | `GS_SEED_RAW_ALLOCATES` |
| `Seed::ContactResumedAsRead` | `GS_SEED_CONTACT_RESUMED_AS_READ` |
| `Seed::PadButtonsNotHeld` | `GS_SEED_PAD_BUTTONS_NOT_HELD` |
| `Seed::PadAxesNotHeld` | `GS_SEED_PAD_AXES_NOT_HELD` |
| `Seed::LeftPadHeld` | `GS_SEED_LEFT_PAD_HELD` |
| `Seed::PadsResumedOnePlayer` | `GS_SEED_PADS_RESUMED_ONE_PLAYER` |
| `Seed::RebindKeepsAxes` | `GS_SEED_REBIND_KEEPS_AXES` |
| `Seed::ResumeDataUnchecked` | `GS_SEED_RESUME_DATA_UNCHECKED` |
| `Seed::ResumeIgnoresBindings` | `GS_SEED_RESUME_IGNORES_BINDINGS` |
| `Seed::RestoreCallsNobody` | `GS_SEED_RESTORE_CALLS_NOBODY` |
| `Seed::ReconcilePresses` | `GS_SEED_RECONCILE_PRESSES` |
| `Seed::ReconcileSkipsAxes` | `GS_SEED_RECONCILE_SKIPS_AXES` |
| `Seed::ReconcileSkipsContacts` | `GS_SEED_RECONCILE_SKIPS_CONTACTS` |
| `Seed::InstalledSettled` | `GS_SEED_INSTALLED_SETTLED` |
| `Seed::LiveResumeDoesNothing` | `GS_SEED_LIVE_RESUME_DOES_NOTHING` |
| `Seed::LiveResumeAtTick` | `GS_SEED_LIVE_RESUME_AT_TICK` |
| `Seed::OnePointer` | `GS_SEED_ONE_POINTER` |
| `Seed::DigestUnchecked` | `GS_SEED_DIGEST_UNCHECKED` |
| `Seed::ShowsArriving` | `GS_SEED_SHOWS_ARRIVING` |
| `Seed::LayersNotReplayed` | `GS_SEED_LAYERS_NOT_REPLAYED` |
| `Seed::OpensAtCopy` | `GS_SEED_OPENS_AT_COPY` |
| `Seed::ChecksEachStep` | `GS_SEED_CHECKS_EACH_STEP` |
| `Seed::RebuildLeavesGateOpen` | `GS_SEED_REBUILD_LEAVES_GATE_OPEN` |
| `Seed::TapeOncePerAdvance` | `GS_SEED_TAPE_ONCE_PER_ADVANCE` |
| `Seed::CoalesceOnlyTaped` | `GS_SEED_COALESCE_ONLY_TAPED` |
| `Seed::FlushEveryContact` | `GS_SEED_FLUSH_EVERY_CONTACT` |
| `Seed::HoldLatestOnly` | `GS_SEED_HOLD_LATEST_ONLY` |
| `Seed::CommitWhilePaused` | `GS_SEED_COMMIT_WHILE_PAUSED` |
| `Seed::TapeBeforeDetach` | `GS_SEED_TAPE_BEFORE_DETACH` |
| `Seed::UntapeDropsHeld` | `GS_SEED_UNTAPE_DROPS_HELD` |
| `Seed::SupplyReconciles` | `GS_SEED_SUPPLY_RECONCILES` |
| `Seed::DetachDropsLog` | `GS_SEED_DETACH_DROPS_LOG` |
| `Seed::SaveDropsHeld` | `GS_SEED_SAVE_DROPS_HELD` |
| `Seed::SaveFlushesHeld` | `GS_SEED_SAVE_FLUSHES_HELD` |
| `Seed::SupplyKeepsHeld` | `GS_SEED_SUPPLY_KEEPS_HELD` |
| `Seed::RefusedMoveDropped` | `GS_SEED_REFUSED_MOVE_DROPPED` |
| `Seed::PresentEachTick` | `GS_SEED_PRESENT_EACH_TICK` |
| `Seed::LateLitUnchecked` | `GS_SEED_LATE_LIT_UNCHECKED` |
| `Seed::ArrivingTicks` | `GS_SEED_ARRIVING_TICKS` |
| `Seed::ArrivesUnguarded` | `GS_SEED_ARRIVES_UNGUARDED` |
| `Seed::BoundIgnored` | `GS_SEED_BOUND_IGNORED` |
| `Seed::ShelfBoundDefault` | `GS_SEED_SHELF_BOUND_DEFAULT` |
| `Seed::TimedViewsSettled` | `GS_SEED_TIMED_VIEWS_SETTLED` |
| `Seed::TimedClockSettled` | `GS_SEED_TIMED_CLOCK_SETTLED` |
| `Seed::RebuildCommitsFirst` | `GS_SEED_REBUILD_COMMITS_FIRST` |

### src/settings.rs

Player owns bindings and sorted volumes outside saves. K borrows a u64 pair per volume slot, in bus then level order. Short space and an invalid level return separate statuses.

| Rust | K |
|---|---|
| `Volume` | `GsVolume` |
| `Volume::bus` | `GsVolume.bus` |
| `Volume::level` | `GsVolume.level` |
| `PlayerSettings` | `GsPlayerSettings` |
| `PlayerSettings::new` | `gs_player_settings_new` |
| `PlayerSettings::bindings` | `gs_player_settings_bindings` |
| `PlayerSettings::volumes` | `gs_player_settings_volumes` |
| `PlayerSettings::set_volume` | `gs_set_volume` |
| `PlayerSettings::encode` | `gs_encode_settings` |
| `PlayerSettings::decode` | `gs_settings_header + gs_decode_volumes` |
| `Session::restore_settings` | `gs_restore_settings` |
| `Session::restore_volumes` | `gs_restore_volumes` |
| `Session::volumes` | `gs_volumes` |
| `Session::settings` | `gs_settings` |

### src/tape.rs

Session owns the tape until detached.

| Rust | K |
|---|---|
| `Tape` | `GsTape` |
| `Tape::input` | `gs_tape_input` |
| `Tape::before` | `gs_tape_before` |
| `Tape::after` | `gs_tape_after` |
| `Tape::detach` | `gs_tape_detach` |
| `Tape::attach` | `gs_tape_attach` |
| `Tape::supplies` | `gs_tape_supplies` |
| `Session::tape` | `gs_tape` |
| `Session::untape` | `gs_untape` |

### src/views.rs

The private sealed::Sealed bound restricts the storage tag to indexed or single.

The K owner GsViewSlots ([slots.lsrk](slots.lsrk)) owns the multi-view
index: the id held by each slot, the table from id to slot, the sparse dirty
list, each slot's place in it, the settled epoch and the development counters.
It is a separate `--owner` build; the Rust `ViewIndex` keeps only its handle.
Rust still owns the `View` values, seats and renderer target handles, which
belong to core and render core.

| Rust | K |
|---|---|
| `IndexedViews` | `GsIndexedViews` |
| `ViewStorage` | `GsViewStorage` |
| `ViewStorage::indexed` | `gs_view_storage_indexed` |
| `ViewStorage::indexed_mut` | `gs_view_storage_indexed_mut` |
| `Session::set_target_format` | `gs_set_target_format` |
| `Session::view_lookup_work` | `gs_view_lookup_work` |
| `Session::attach` | `gs_attach` |
| `Session::attach_with_safe_area` | `gs_attach_with_safe_area` |
| `Session::attach_single` | `gs_attach_single` |
| `Session::resize` | `gs_resize` |
| `Session::resize_with_safe_area` | `gs_resize_with_safe_area` |
| `Session::wants` | `gs_wants` |
| `Session::wants_frame` | `gs_wants_frame` |
| `Session::pixel_view_comparisons` | `gs_pixel_view_comparisons` |
| `Session::renderer_forget_visits` | `gs_renderer_forget_visits` |
| `Session::geometry_scope_probes` | `gs_geometry_scope_probes` |
| `Session::renderer_target_visits` | `gs_renderer_target_visits` |
| `Session::view_visits` | `gs_view_visits` |
| `Session::view_index_rewrites` | `gs_view_index_rewrites` |
| `Session::view_dirty_visits` | `gs_view_dirty_visits` |
| `Session::seed_scanned_dirty_removal` | `gs_seed_scanned_dirty_removal` |
| `Session::seed_shifted_view_removal` | `gs_seed_shifted_view_removal` |
| private `ViewIndex` (`ViewSlots` impl) | `GsViewSlots` owner: `insert`, `find`, `remove`, `mark`, `settle`, `dirty_count`, `dirty_slot`, `rewrites`, `dirty_visits`, `shifts`, `seed_shifts`, `seed_scan` |

### Dependency reexports

| Rust | K owner |
|---|---|
| core | game/core |
| Adding, Renderer | game/render-core |
| POINTER_MOTION, AxisConfig, Bindings, GamepadAxis, GamepadButton, PointerButton | game/input |
| refusal::{binding_row, bindings_refusal, wheel_unavailable} | gs_refusal_binding_row, gs_bindings_refusal, gs_refusal_wheel_unavailable |
| ScenePicture | GsScenePicture |
| scene_start, scene_focus, scene_key, scene_advance, scene_present, scene_close | AppKit host owns FFI handles and invokes gs_scene_* |
| elapsed_level main | gs_tick and gs_pending, with the host running the script |

## What runs

The [ledger](coverage.csv) credits 15 complete source files. The nine
partial files include both examples. The table above is the design index.
The runtime names below and the source paths in the ledger identify the
implemented portions. Only the original Rust tests run in the overlay.

| Runtime path | K work | Host or provider |
|---|---|---|
| Time and stepping | GsClock owns credit, rates and sampling. gs_advance and gs_complete drive request ordering. Live selects resume, draw, frame and report actions. | Host supplies wall time and effect results. Sim and renderer own their resources. Rust guards unwinding. |
| Devices | K input runs the Hub and binding parser. Session K owns control translation, binding digests, rounding, travel accumulation, source selection and capture effects. | Rust still routes device events and supplies expandable storage. Sim owns actual input admission. |
| Contacts and tape | gs_store_move and gs_release_move write complete token order. Tape chooses retry, batching, attachment, rollback and release. | Adapter publishes the indicated permutation of borrowed event payloads and performs the callback. |
| Settings and keys | K restores and encodes volume rows, sequences binding installation and decides shader recording and refusal. | Input owns binding text. Renderer owns shader payloads. |
| Readers | K issues delivery requests, tracks retained ranges, loss, acknowledgement and work. Publication code selects full and incremental reads and edits a shared K name index. | The host lends identities, checkpoints and typed payloads and invokes readers. |
| Rendering | K checks sizes, insets, generation, formats and arrival gates. The GsViewSlots owner holds the whole multi-view index. gs_colours sorts, groups and paints. gs_report_bytes emits both formats. | Rust still manages targets, view lifetimes, renderer loans and arrival uploads. It projects report objects to token rows. |
| Origin and reload | K parses and dispatches origin operations and chooses reconciliation. gs_refusal joins a native code and sentence. | Core owns typed argument codecs, saves, adoption and fork. Rust still constructs nested typed errors. |
| Examples | gs_pending, gs_tick, gs_key and gs_walk own eligible time, level updates and actor input. | Host supplies Game resources, AppKit pointers, log replay and presentation. |

The caller must lend disjoint storage for each edit and keep the private
record layouts intact. The host owns lifetime and release of borrowed lists.
Sizes and positions are u32. Credit, serials, packed pairs and byte costs use
u64. One completion consumes a step request. Reentering during a callback
violates the loan. The public Rust session retains its poison guard.

## Checks and excluded scaffolding

* Run `./check.sh build` for a Rust-source-free build of the joined K session
  and input libraries. The session also builds for wasm32.
* Run `./check.sh` from a clean checkout with the environment above, Cargo,
  rustc, Python 3 and Node. It checks the pinned Rust vectors, executes
  optimized, forced sanitizer and Pilot replays, runs the clock traces on
  Wasm, then checks the session and hosted tests in a fresh overlay.
  The original session tests are byte-compared before running. The elapsed
  example and the safe AppKit scene run in both workspaces. Four
  supplemental probes compare stock and adapted builds after the original
  tests. They cover clock and wheel state, delivery, wall phase bounds
  and report serialization. They do not add to the two Cargo test counts.
  The scratch bindings emit a marker once per called function per process.
  The receipt separates direct crossings from K helpers reachable through
  those calls. The combined pixel helper has only differential coverage.
* The check writes evidence.json and guards.json under SESSION_RESULTS
  (default $CARGO_TARGET_DIR/game-session-check). The checked-in
  [receipt](evidence.json) and [guards](oracle/guards.json) are snapshots
  from a verified run. The audit compares source digests, file counts,
  both test totals, call sites, witnesses and mutation tables. Run
  ./check.sh guards for just the private failure and capacity checks.
* Run ./check.sh kmutate MODULE for a local implementation stem. It uses
  the same vector decoders in a private copy, sampling up to 40 faults
  per file. Compare $SESSION_RESULTS/kmutate/MODULE.tsv with
  [the explanations](mutation-survivors.tsv). The normal check audits
  the recorded samples. It does not repeat the sampling campaign.
* Computed NaNs compare by class, including arithmetic perimeter words
  inside binary reports. Signed zeros and input payloads remain bit exact.
* Run `./check.sh bench` for paired raw clock, contact, pixel, wheel and
  settings samples. See [research](research.md) for comparator limits.

The Rust sources stay outside the Laser checkout. The vendored sources
come from 57ddbe47c, including base snapshot 006 and base libm remainder.
The source list in `join` selects the session dependencies. The input library
has its own `modules` list. Other vendored provider code is a snapshot for
integration work. The generated bindings live only under the build target.

Shared game/data types, digest and index are unchanged. The join resolves
the one fields import in base snapshot 006 after checking its exact text.
See [the join helper](oracle/sources.py).

The excluded harness under oracle has 3,132 Rust, 1,222 Python,
671 K and 30 JavaScript lines. The session adapter has
1,661 Rust and 328 Python lines. The vendored input adapter has
692 Rust and 52 Python lines. The check.sh driver has
20 shell lines. Counts use wc -l and exclude raw vectors, generated
bindings, mutation tables and output.
The mixed overlay leaves unported bodies intact. Passing that suite alone
does not earn a test replay row.
