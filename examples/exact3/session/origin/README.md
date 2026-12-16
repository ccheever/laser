# Origin collections in the resident session

This group owns session/src/origin.rs and origin/observed.rs. Its 16 test
modules remain Rust. The interface below describes the intended ownership
boundary. See coverage.csv and evidence.json for the tested subset.

| Rust item | K entry or operation | Owner and lifetime |
| --- | --- | --- |
| NO_REMAKE, END, LAUNCH | ses_origin_message, ses_origin_wait | Immutable restart explanation and millisecond bounds. Door may shorten the end wait. |
| PreparedCollection, compile, compile_in, validate, PrepareLink | ses_origin_prepare, ses_origin_manifest, ses_origin_path | One candidate holds compiled plan, authored flag, identity, directory and default flag. Release on refusal or transfer to launch. Contract owns the compiled object. |
| ProcessLink, start, start_with, ModuleLink, start_module | ses_origin_start | Session consumes one factory or discards it without app sources. Arm only after startup, publish ready once. |
| launch, launch_prepared, collection_directory | ses_origin_launch, ses_origin_pump | Session owns directory choice, deadline and inbox ordering. Store and engine providers own native directory, writer, epoch and schema. |
| Door, Posts, Worker implementation, post, pumped, close, observe_end, answers, wait, schema | ost_run, ses_origin_observe, ses_origin_wait | Each outstanding post retains one capability until delivery or return. The test door supplies its own answers and wake. |
| Posts AsyncClose, detach_on_drop, worker_ended, begin_close | ost_run, ost_writer | Worker handle lives until close completion or deliberate detach. |
| Opened, Deref, DerefMut, Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals, paged_worker | ost_launch, ost_run, ost_hand | Engine retains pending edits and served requests. Start selects paged or ordinary writer, consumes capabilities and accounts for refused deliveries. |
| rendered | ses_origin_message | K selects and emits the refusal into a caller loan. Borrow path display, error, declaration and manifest names for one call. |
| admitted, edit_admitted | ses_origin_admit | Borrow fixed reason and operation. Refusal precedes host or journal writes. |
| Collected, Deref, DerefMut, collecting, Drop, end | ses_origin_end, ost_run | Started collection owns engine before door. Cancel served work, sample debts, drain, close once, observe before releasing. Drop repeats only the idempotent end. |
| Engine info, post, run, sync, deliver, take_work, take_cancelled, resize, acknowledge, refuse, take_revision, open, url, turns, next_turn_index, forget_turns | ses_origin_release, engine provider | Engine owns typed projections. Flush only releasing calls, even after refusal. |
| Carries take_calls, dispatch_type, replay_event, replay_clock_step, finish_journal_replay, deliver_recorded, collected, fixed | ses_origin_release, ses_origin_pump, ses_origin_admit | Session rejects replay, posts ordinary releases after admission, pumps on wake. |
| Resolved state, state_schema, screen, resolved, style_trace | ses_origin_release, development provider | Read current engine tables. Style trace may release work. |
| Provenance detail, declared, place, mounted, mounted_at, enclosing_callers, development_locations, plain_mounts, scene, selection_scene, located, excluded | ses_origin_release, engine and provenance providers | Borrow live engine. Only located can release work here. |
| observed::start_observed_module_collection, Observed Door | ses_origin_observed, ses_origin_observe | Require source then module. Bind one observer to its writer, take before reading the drained result and invoking it. |

The host owns OS handles, channel endpoints, clocks, entropy and opaque
registered callback values. Never carry a slice across a wait. An unexpected
trap invalidates unpublished state and leaves its exact charge unknown.

Run ./check.sh with the compiler environment and RUST_TREE pointing to
Exact3. Run ./check.sh k for portable checks and ./check.sh bench for paired
optimized measurements. The benchmark compares the same clean and dirty
close observations, alternates order and reports elapsed nanoseconds for
each batch. Memory includes the live observer state. No shipping claim.
