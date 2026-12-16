# Core dependency index

Find a Rust dependency below, then follow an operation to the K file
that declares it. Import nested records from their defining siblings
as described in [the build plan](PLAN.md). For generated siblings see
[the import build](shared/check.sh). Read the [ownership contracts](EXPORTS.md)
before transferring a value or releasing its backing storage.

The consumer column tracks the waiting paths in [SEAMS.tsv](SEAMS.tsv).
A publication supplies a binding for the described cases. Check the
group ledger for actual use in the runtime and remaining Rust work.

| Rust dependency | Consumers | K operations |
| --- | --- | --- |
| `authoring::Description / Node / Asset` | content, history, saves | [`gc_build_description`](shared/describe.lsrk) |
| `authoring::Listing / Authored reflection` | content, saves | [`gc_listing_add`](shared/listing.lsrk) |
| `checkpoints::Checkpoint roots` | frames, history, tools | [`gc_roots_hold`](shared/roots.lsrk) |
| `content::ContentOps.Load / Prepare` | content, saves | [`gc_loadcontent_prepare`](shared/loadcontent.lsrk) |
| `content::Initialised` | content, history | [`gc_initialised_install`](shared/initialised.lsrk) |
| `content::Make` | content, history, saves | [`gc_make_blob`](shared/maker.lsrk) |
| `content::SuppliedOps.CheckSource` | content, history | [`gc_initialised_check`](shared/initialised.lsrk) |
| `content::sealed roots` | content, history, saves | [`gc_seal_capture`](shared/seal.lsrk) |
| `engine::effective mark cache` | frames, schema, tools | [`gc_marks_append`](shared/markcache.lsrk) |
| `game/data::Data::encode / decode` | content, delivery, integration, saves, schema, tools, tree, world | [`gds_read_next`](shared/values.lsrk) [`gds_write_begin`](shared/values.lsrk) |
| `game/data::Fragment / DecodeError` | content, history, saves, tools, world | [`gds_fragment_new`](shared/diagnostics.lsrk) [`gds_notes`](shared/diagnostics.lsrk) |
| `game/data::Shape / About / Wire` | content, looks, saves, schema, tree | [`gds_shape_declare`](shared/shapes.lsrk) [`gds_field`](shared/fields.lsrk) |
| `game/derive::Data derive` | content, delivery, events, history, integration, schema | [`gdr_core_register`](shared/gdr_core.lsrk) [`gdr_stage`](shared/gdr_construct.lsrk) [`gdr_retain`](shared/gdr_construct.lsrk) [`gdr_evolve`](shared/gdr_codec.lsrk) |
| `game/math::Lerp` | looks | [`gm_lerp`](shared/lerp.lsrk) |
| `game/store::Capture / Column` | history, saves, schema, tools, tree | [`gs_capture_pin`](shared/versions.lsrk) [`gs_column_allocate`](shared/versions.lsrk) |
| `game/store::Fetch / Query / Holds` | frames, schema, tools, world | [`gs_fetch_term`](shared/fetch.lsrk) [`gs_fetch_open`](shared/fetch.lsrk) |
| `game/store::Marks / ChangedPages` | frames, schema, tools | [`gs_marks_page`](shared/effective.lsrk) [`gs_marks_probe`](shared/effective.lsrk) |
| `game/store::PreparedMap<K,V>` | frames, looks | [`gs_banks_new`](shared/banks.lsrk) [`gs_banks_commit`](shared/banks.lsrk) |
| `game/store::Staged / Kind` | saves, schema, world | [`gs_stage_begin`](shared/detached.lsrk) [`gs_stage_put`](shared/detached.lsrk) [`gs_kind_install`](shared/kind.lsrk) |
| `game/store::Work / PresentWork` | frames | [`gs_meter_open`](shared/meter.lsrk) |
| `game_core::Camera` | render-core | [`gc_camera_make`](shared/camera.lsrk) |
| `game_core::LookChange` | render-core | [`gc_change_begin`](shared/change.lsrk) |
| `game_core::Owner` | render-core | [`gc_owner_empty`](shared/owner.lsrk) |
| `game_core::Registration, EngineKey, Capability` | physics/3d | [`gc_enginework_register`](shared/enginework.lsrk) [`gc_enginework_owns`](shared/enginework.lsrk) [`gc_enginework_take`](shared/enginework.lsrk) [`gc_enginework_return`](shared/enginework.lsrk) [`gc_enginework_retire`](shared/enginework.lsrk) |
| `game_core::Revision, engine::Marks` | physics/3d | [`gc_activity_reopen`](shared/activity.lsrk) [`gc_activity_begin`](shared/activity.lsrk) [`gc_activity_mark`](shared/activity.lsrk) [`gc_activity_next`](shared/activity.lsrk) [`gc_activity_finish`](shared/activity.lsrk) |
| `game_core::Sim` | render-core | [`gc_simread_new`](shared/simread.lsrk) |
| `game_core::World, Entity, Transform` | physics/3d | [`gc_spatial_begin`](shared/spatial.lsrk) [`gc_spatial_node`](shared/spatial.lsrk) [`gc_spatial_borrow`](shared/spatial.lsrk) [`gc_spatial_write`](shared/spatial.lsrk) [`gc_spatial_propagate`](shared/spatial.lsrk) [`gc_spatial_finish`](shared/spatial.lsrk) |
| `input::Input held and edge vectors` | events, history | [`gc_actions_register`](shared/actions.lsrk) |
| `input::Pending / InputEvent` | events, history, saves | [`gc_pending_edit`](shared/pending.lsrk) |
| `input::Pending borrowed directory` | events, history, saves, tools | [`gc_pending_at_slice`](shared/loanq.lsrk) |
| `input::contacts::Anchors` | events, saves | [`gc_anchors_index`](shared/anchors.lsrk) |
| `look_rows::Decode` | content | [`gc_look_decode`](shared/lookdecode.lsrk) |
| `look_rows::Held / LookRows` | content, frames, views | [`gc_held_set`](shared/held.lsrk) |
| `looks::Buffer<L> / Erased` | frames, history, looks, views | [`gc_buffer_put`](shared/look_buffer.lsrk) |
| `looks::Declaration / Resolved` | frames, looks, views | [`gc_decl_prepare`](shared/declaration.lsrk) |
| `looks::LookValue::as_any` | frames, looks, views | [`gc_look_downcast`](shared/typed.lsrk) |
| `looks::LookValue::boxed / empty / clear` | frames, history, looks, views | [`gc_box_fill`](shared/boxes.lsrk) |
| `looks::LookValue::same` | frames, history, looks, views | [`gc_look_same`](shared/equality.lsrk) |
| `looks::Owner::Instance key` | frames, looks, views | [`gc_instance_intern`](shared/instance.lsrk) |
| `looks::Owner::Instance segmented key` | frames, looks, views | [`gc_pieces_begin`](shared/pieces.lsrk) |
| `looks::Projection` | frames, looks | [`gc_projection_begin`](shared/projection.lsrk) |
| `looks::TrackValue` | looks | [`gc_track_splice`](shared/track.lsrk) |
| `outbox::Message / Cue backing` | delivery, history, tools | [`gc_mail_capture`](shared/mail.lsrk) |
| `outbox::typed decode` | delivery | [`gc_outread_read`](shared/payloadread.lsrk) [`gc_outread_custom`](shared/payloadread.lsrk) |
| `paged::PagedHash` | pages, schema, world | [`gc_pagehash_call`](shared/pagehash.lsrk) |
| `paged::typed block bindings` | pages, tools | [`gc_bound_new`](shared/blockbind.lsrk) |
| `paged_index::Node<K> tickets` | pages | [`gc_ticket_new`](shared/tickets.lsrk) |
| `paged_index::Ord comparisons` | pages | [`gc_ord_begin`](shared/ordkeys.lsrk) |
| `present::Dep lower bound` | frames | [`gc_dep_lower`](shared/depusers.lsrk) |
| `present::PendingBreaks` | frames, views | [`gc_breaks_push`](shared/breaks.lsrk) |
| `present::Run declaration index` | frames | [`gc_run_declare`](shared/runindex.lsrk) |
| `present::ScopeTable` | frames | [`gc_scope_new`](shared/scopetable.lsrk) |
| `present::Scopes proof snapshot` | frames, history, views | [`gc_proof_snapshot`](shared/proof.lsrk) |
| `present::Scopes segmented capture` | frames, views | [`gc_stream_begin`](shared/scopeloans.lsrk) |
| `present::Wake` | frames, tools | [`gc_wake_build`](shared/wake.lsrk) |
| `present::shared fold body` | frames | [`gc_summary_begin`](shared/summary.lsrk) |
| `publish::retained name and value table` | frames, looks, views | [`gc_pubvalue_bank`](shared/pubvalue.lsrk) [`gc_pubvalue_put`](shared/pubvalue.lsrk) [`gc_pubvalue_borrow`](shared/pubvalue.lsrk) [`gc_pubvalue_hold`](shared/pubvalue.lsrk) [`gc_pubvalue_drop`](shared/pubvalue.lsrk) |
| `publish::shape directory` | content, looks | [`gc_pubshape_bind`](shared/pubshape.lsrk) |
| `read::Dependencies / Recorder` | content, frames, schema | [`gc_recording_start`](shared/recording.lsrk) |
| `registry::Boundary` | history, saves, schema, world | [`gc_boundary_call`](shared/boundary.lsrk) |
| `registry::Capability / Make` | history, saves, schema, world | [`gc_capability_make`](shared/capability.lsrk) |
| `registry::Capability factory key and state loan` | history, saves, schema, world | [`gc_factory_bind`](shared/factory.lsrk) [`gc_factory_open`](shared/factory.lsrk) |
| `registry::Capability::checkpoint / restore` | history, saves | [`gc_capability_checkpoint`](shared/capability.lsrk) [`gc_capability_restore`](shared/capability.lsrk) |
| `registry::Capability::save / load` | history, saves, schema | [`gc_capability_save`](shared/capwire.lsrk) [`gc_capability_load`](shared/capwire.lsrk) |
| `registry::ColumnEntry.kind` | saves, schema, world | [`gc_column_kind`](shared/columnkind.lsrk) |
| `registry::ColumnEntry.rebuild` | history, saves, schema | [`gc_rebuild_run`](shared/rebuild.lsrk) |
| `registry::GameBundle / GameQuery` | schema, world | [`gc_game_bundle`](shared/gameterms.lsrk) [`gc_game_query`](shared/gameterms.lsrk) |
| `registry::Look::until` | frames, looks | [`gc_look_until`](shared/until.lsrk) |
| `registry::ResourceEntry.decode` | saves, schema, world | [`gc_resource_decode`](shared/resourcewire.lsrk) |
| `registry::ResourceEntry.shape / about` | content, saves, schema | [`gc_resource_shape`](shared/resourceinfo.lsrk) [`gc_resource_about`](shared/resourceinfo.lsrk) |
| `registry::resource body directory` | content, history, saves, schema, world | [`gc_resbind_add`](shared/resbind.lsrk) [`gc_resbind_find`](shared/resbind.lsrk) [`gc_resbind_shape`](shared/resbind.lsrk) [`gc_resbind_about`](shared/resbind.lsrk) |
| `resources::AnyResource::clone_rc / encode` | history, saves, world | [`gc_resource_clone_rc`](shared/resourcewire.lsrk) [`gc_resource_encode`](shared/resourcewire.lsrk) |
| `resources::ResourceCapture` | content, history, schema, world | [`gc_captured_hold`](shared/capture.lsrk) |
| `resources::Slot.value / AnyResource` | content, history, saves, schema, tools, world | [`gc_payload_put`](shared/payload.lsrk) [`gc_edit_begin`](shared/resourceedit.lsrk) [`gc_edit_assign`](shared/resourceedit.lsrk) |
| `save::Parsed typed provider` | history, saves, schema, tools | [`gc_parsed_read`](shared/parsed.lsrk) |
| `save::adopt candidate and report` | saves | [`gc_adopt_load`](shared/adopted.lsrk) [`gc_adopt_take`](shared/adopted.lsrk) |
| `save::migration::LoadHook` | history, saves | [`gc_load_select`](shared/loadhook.lsrk) |
| `save::migration::Migrations / Plan` | saves | [`gc_paths_plan`](shared/paths.lsrk) |
| `save::migration::Prepare / PrepareLoad` | saves | [`gc_prepare_begin`](shared/prepare.lsrk) |
| `save::segmented section cursor` | saves | [`gc_section_reader`](shared/sections.lsrk) [`gc_section_writer`](shared/sections.lsrk) |
| `save::typed step directory` | history, saves, schema | [`gc_stepbind_step`](shared/stepbind.lsrk) [`gc_stepbind_speed`](shared/stepbind.lsrk) [`gc_stepbind_apply`](shared/stepbind.lsrk) [`gc_stepbind_default`](shared/stepbind.lsrk) |
| `scratch::Scratch proof body` | world | [`gc_scratch_run`](shared/scratchrun.lsrk) |
| `scratch::Slot.value` | world | [`gc_slot_take`](shared/scratchslot.lsrk) |
| `sim::Calls.look_bake` | content, history | [`gc_calls_look_bake`](shared/bake.lsrk) |
| `sim::Calls.present / view` | frames, history, integration, views | [`gc_calls_present`](shared/presentation.lsrk) [`gc_calls_view`](shared/presentation.lsrk) |
| `sim::Calls.registration / args_shape` | content, history, integration, saves, schema | [`gc_game_register_bind`](shared/registration.lsrk) [`gc_game_register_shape`](shared/registration.lsrk) |
| `sim::Calls.setup / tick` | content, history, integration, tools | [`gc_calls_setup`](shared/calls.lsrk) [`gc_calls_tick`](shared/calls.lsrk) |
| `sim::DecodeArgs / EncodeArgs` | content, history, saves, schema | [`gc_wire_decode`](shared/argwire.lsrk) [`gc_wire_encode`](shared/argwire.lsrk) |
| `sim::Identity / provider metadata` | history, saves | [`gc_identity_bind`](shared/identity.lsrk) [`gc_identity_select`](shared/identity.lsrk) |
| `sim::QueuedArgs / Args` | content, history, saves | [`gc_args_insert`](shared/arguments.lsrk) |
| `sim::integration game catalog` | history, integration, schema, tools | [`gc_gamecatalog_register`](shared/gamecatalog.lsrk) [`gc_gamecatalog_list`](shared/gamecatalog.lsrk) |
| `staged::saved row decoder` | schema, world | [`gc_rowread_decode`](shared/rowread.lsrk) [`gc_batch_add`](shared/stagebatch.lsrk) [`gc_batch_commit`](shared/stagebatch.lsrk) [`gc_worldbatch_stage`](shared/worldbatch.lsrk) [`gc_worldbatch_commit`](shared/worldbatch.lsrk) |
| `view::AnchorRevision` | views | [`gc_anchorkey_next`](shared/anchorkey.lsrk) |
| `view::RigSlot` | history, tools, views | [`gc_rigslot_install`](shared/rigslot.lsrk) |
| `view::View overlay root` | history, views | [`gc_overlay_begin`](shared/overlayroot.lsrk) |
