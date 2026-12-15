# Game session

Experimental port of `exact-game-session`. Shipping Rust remains in place.
Run `./check.sh` with RUST_TREE pointing at the Exact3 checkout, LASER and LASER_LEAN_CHECK
pointing at the pinned executables and both cache and target directories set.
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
| `supported_encodings` | `gs_supported_encodings` |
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

Clock owns elapsed credit and presentation flags.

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
| `Session::advance_timed` | `gs_advance_timed` |

### src/hosted.rs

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

| Rust | K |
|---|---|
| `refusal` | `Gsrefusal` |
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
| `Session::load` | `gs_load` |
| `Session::sim` | `gs_sim` |
| `Session::next_tick` | `gs_next_tick` |
| `Session::reading` | `gs_reading` |
| `Session::reader` | `gs_reader` |
| `Session::take` | `gs_take` |
| `Session::seed_delivery` | `gs_seed_delivery` |
| `Session::hold` | `gs_hold` |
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

Caller selects development faults.

| Rust | K |
|---|---|
| `Seed` | `GsSeed` |
| `Seed::ArrivingInputPolls` | `GsSeed.ArrivingInputPolls` |
| `Seed::FutureInputRests` | `GsSeed.FutureInputRests` |
| `Seed::FutureInputDraws` | `GsSeed.FutureInputDraws` |
| `Seed::ForeignContact` | `GsSeed.ForeignContact` |
| `Seed::OldSizeRule` | `GsSeed.OldSizeRule` |
| `Seed::Truncates` | `GsSeed.Truncates` |
| `Seed::TargetInPoints` | `GsSeed.TargetInPoints` |
| `Seed::ResizeIgnoresScale` | `GsSeed.ResizeIgnoresScale` |
| `Seed::IdentityDropped` | `GsSeed.IdentityDropped` |
| `Seed::LoadAnyIdentity` | `GsSeed.LoadAnyIdentity` |
| `Seed::LoadStartsOver` | `GsSeed.LoadStartsOver` |
| `Seed::WallPhase` | `GsSeed.WallPhase` |
| `Seed::ClearsPoison` | `GsSeed.ClearsPoison` |
| `Seed::ReadsGoBack` | `GsSeed.ReadsGoBack` |
| `Seed::CapsTheSum` | `GsSeed.CapsTheSum` |
| `Seed::RestKeepsTime` | `GsSeed.RestKeepsTime` |
| `Seed::SumOverflows` | `GsSeed.SumOverflows` |
| `Seed::DefaultIdentity` | `GsSeed.DefaultIdentity` |
| `Seed::ResizeRemakes` | `GsSeed.ResizeRemakes` |
| `Seed::Unguarded` | `GsSeed.Unguarded` |
| `Seed::TimeTruncated` | `GsSeed.TimeTruncated` |
| `Seed::LateBind` | `GsSeed.LateBind` |
| `Seed::StampLate` | `GsSeed.StampLate` |
| `Seed::FocusKeepsHeld` | `GsSeed.FocusKeepsHeld` |
| `Seed::ActionOwnedTwice` | `GsSeed.ActionOwnedTwice` |
| `Seed::ActionsUnheld` | `GsSeed.ActionsUnheld` |
| `Seed::ResumeKeepsActions` | `GsSeed.ResumeKeepsActions` |
| `Seed::PointerRoundsAway` | `GsSeed.PointerRoundsAway` |
| `Seed::RayUpsideDown` | `GsSeed.RayUpsideDown` |
| `Seed::ContactKeepsPress` | `GsSeed.ContactKeepsPress` |
| `Seed::PadOnKeys` | `GsSeed.PadOnKeys` |
| `Seed::LeaveForgets` | `GsSeed.LeaveForgets` |
| `Seed::RebindDropsReleases` | `GsSeed.RebindDropsReleases` |
| `Seed::ResumeAdmits` | `GsSeed.ResumeAdmits` |
| `Seed::LoadKeepsDevices` | `GsSeed.LoadKeepsDevices` |
| `Seed::RebuildForgetsHeld` | `GsSeed.RebuildForgetsHeld` |
| `Seed::HubScansAll` | `GsSeed.HubScansAll` |
| `Seed::RawAllocates` | `GsSeed.RawAllocates` |
| `Seed::ContactResumedAsRead` | `GsSeed.ContactResumedAsRead` |
| `Seed::PadButtonsNotHeld` | `GsSeed.PadButtonsNotHeld` |
| `Seed::PadAxesNotHeld` | `GsSeed.PadAxesNotHeld` |
| `Seed::LeftPadHeld` | `GsSeed.LeftPadHeld` |
| `Seed::PadsResumedOnePlayer` | `GsSeed.PadsResumedOnePlayer` |
| `Seed::RebindKeepsAxes` | `GsSeed.RebindKeepsAxes` |
| `Seed::ResumeDataUnchecked` | `GsSeed.ResumeDataUnchecked` |
| `Seed::ResumeIgnoresBindings` | `GsSeed.ResumeIgnoresBindings` |
| `Seed::RestoreCallsNobody` | `GsSeed.RestoreCallsNobody` |
| `Seed::ReconcilePresses` | `GsSeed.ReconcilePresses` |
| `Seed::ReconcileSkipsAxes` | `GsSeed.ReconcileSkipsAxes` |
| `Seed::ReconcileSkipsContacts` | `GsSeed.ReconcileSkipsContacts` |
| `Seed::InstalledSettled` | `GsSeed.InstalledSettled` |
| `Seed::LiveResumeDoesNothing` | `GsSeed.LiveResumeDoesNothing` |
| `Seed::LiveResumeAtTick` | `GsSeed.LiveResumeAtTick` |
| `Seed::OnePointer` | `GsSeed.OnePointer` |
| `Seed::DigestUnchecked` | `GsSeed.DigestUnchecked` |
| `Seed::ShowsArriving` | `GsSeed.ShowsArriving` |
| `Seed::LayersNotReplayed` | `GsSeed.LayersNotReplayed` |
| `Seed::OpensAtCopy` | `GsSeed.OpensAtCopy` |
| `Seed::ChecksEachStep` | `GsSeed.ChecksEachStep` |
| `Seed::RebuildLeavesGateOpen` | `GsSeed.RebuildLeavesGateOpen` |
| `Seed::TapeOncePerAdvance` | `GsSeed.TapeOncePerAdvance` |
| `Seed::CoalesceOnlyTaped` | `GsSeed.CoalesceOnlyTaped` |
| `Seed::FlushEveryContact` | `GsSeed.FlushEveryContact` |
| `Seed::HoldLatestOnly` | `GsSeed.HoldLatestOnly` |
| `Seed::CommitWhilePaused` | `GsSeed.CommitWhilePaused` |
| `Seed::TapeBeforeDetach` | `GsSeed.TapeBeforeDetach` |
| `Seed::UntapeDropsHeld` | `GsSeed.UntapeDropsHeld` |
| `Seed::SupplyReconciles` | `GsSeed.SupplyReconciles` |
| `Seed::DetachDropsLog` | `GsSeed.DetachDropsLog` |
| `Seed::SaveDropsHeld` | `GsSeed.SaveDropsHeld` |
| `Seed::SaveFlushesHeld` | `GsSeed.SaveFlushesHeld` |
| `Seed::SupplyKeepsHeld` | `GsSeed.SupplyKeepsHeld` |
| `Seed::RefusedMoveDropped` | `GsSeed.RefusedMoveDropped` |
| `Seed::PresentEachTick` | `GsSeed.PresentEachTick` |
| `Seed::LateLitUnchecked` | `GsSeed.LateLitUnchecked` |
| `Seed::ArrivingTicks` | `GsSeed.ArrivingTicks` |
| `Seed::ArrivesUnguarded` | `GsSeed.ArrivesUnguarded` |
| `Seed::BoundIgnored` | `GsSeed.BoundIgnored` |
| `Seed::ShelfBoundDefault` | `GsSeed.ShelfBoundDefault` |
| `Seed::TimedViewsSettled` | `GsSeed.TimedViewsSettled` |
| `Seed::TimedClockSettled` | `GsSeed.TimedClockSettled` |
| `Seed::RebuildCommitsFirst` | `GsSeed.RebuildCommitsFirst` |

### src/settings.rs

Player owns bindings and sorted volumes outside saves.

| Rust | K |
|---|---|
| `Volume` | `GsVolume` |
| `Volume::bus` | `GsVolume.bus` |
| `Volume::level` | `GsVolume.level` |
| `PlayerSettings` | `GsPlayerSettings` |
| `PlayerSettings::new` | `gs_player_settings_new` |
| `PlayerSettings::bindings` | `gs_player_settings_bindings` |
| `PlayerSettings::volumes` | `gs_player_settings_volumes` |
| `PlayerSettings::set_volume` | `gs_player_settings_set_volume` |
| `PlayerSettings::encode` | `gs_player_settings_encode` |
| `PlayerSettings::decode` | `gs_player_settings_decode` |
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

Session owns slots, targets and the dirty index.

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

### Dependency reexports

| Rust | K owner |
|---|---|
| core | game/core |
| Adding, Renderer | game/render-core |
| POINTER_MOTION, AxisConfig, Bindings, GamepadAxis, GamepadButton, PointerButton | game/input |
| refusal::{binding_row, bindings_refusal, wheel_unavailable} | gs_refusal_binding_row, gs_bindings_refusal, gs_refusal_wheel_unavailable |
| ScenePicture | GsScenePicture |
| scene_start, scene_focus, scene_key, scene_advance, scene_present, scene_close | AppKit host owns FFI handles and invokes gs_scene_* |
| elapsed_level main | gs_elapsed_level owns the elapsed time script |


## Clock integration

`./check.sh build` builds the K library without a Rust checkout. The full
check compiles the reference with Cargo offline and locked. Its test caller
logs each operation through a transparent clock proxy. Only the import and
doc comment syntax in that temporary caller differ. The original tests run
again unchanged in a fresh scratch copy with the generated K bindings in an
external rlib. The session crate keeps its unsafe code ban. The clock adapter
converts duration and panic results, and maps development seeds to K tags.
Only this module is replaced in the first slice. `./check.sh bench` runs
the matched reading benchmark. See [research](research.md) for limitations.

The first harness contains 69 lines of trace capture, 48 benchmark lines,
115 Python driver lines, 35 K replay lines and 30 Wasm runner lines.
The adapter is 43 Rust lines plus 22 Python overlay lines. All counts exclude
generated bindings and vectors. None count toward production coverage.
