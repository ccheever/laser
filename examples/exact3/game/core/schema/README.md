# Game core schema

This is the schema group's interface plan. See [coverage.csv](coverage.csv)
for implemented behavior. Each row below takes its public name from
the [core index](../README.md). Private resolution uses gc_schema_new,
gc_schema_check_layouts, gc_schema_owner, gc_schema_kinds,
gc_schema_has_cue and gc_schema_name.

| State | Owner and publication |
|---|---|
| Registration and list descriptors | The builder owns declaration order, defaults, pause selection and hook ids. The game supplies static list and shape data. No callback address enters K. |
| Schema | K reserves table space, resolves and validates a candidate in isolation. History keeps the immutable result and releases it after its last checkpoint. A refusal discards the candidate. |
| Writers, engine keys and marks | The schema determines the list owner. Only a capability or core step gets its key. World owns the live store and its revision. Marks borrow it during a read. |
| Capabilities | Each world owns its instances. Registration order determines execution, name order determines saves. A derived capability discards its cache on load and restore. |
| Shapes, hooks and errors | Data and game specializations supply shape, decoder and rebuild dispatch. K owns lookup, refusal precedence and diagnostics by index. The caller owns text and error lifetimes. |

## Interface targets

| Rust item | K counterpart | Group | Source |
|---|---|---|---|
| module `engine` | `gc_engine_*` | schema | src/engine.rs#1 |
| struct `engine::EngineKey` · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcEngineEngineKey` | schema | src/engine.rs#143 |
| function `engine::marks` | `gc_engine_marks` | schema | src/engine.rs#177 |
| function `engine::resource_digest` | `gc_engine_resource_digest` | schema | src/engine.rs#182 |
| struct `engine::Marks` · impl Clone, Copy, TrivialClone | `GcEngineMarks` | schema | src/engine.rs#193 |
| function `engine::Marks::revision` | `gc_engine_marks_revision` | schema | src/engine.rs#239 |
| function `engine::Marks::entity` | `gc_engine_marks_entity` | schema | src/engine.rs#244 |
| function `engine::Marks::changed` | `gc_engine_marks_changed` | schema | src/engine.rs#250 |
| function `engine::Marks::marked` | `gc_engine_marks_marked` | schema | src/engine.rs#257 |
| function `engine::Marks::marked_links` | `gc_engine_marks_marked_links` | schema | src/engine.rs#262 |
| function `engine::Marks::marked_entities` | `gc_engine_marks_marked_entities` | schema | src/engine.rs#267 |
| function `engine::Marks::changed_pages` | `gc_engine_marks_changed_pages` | schema | src/engine.rs#277 |
| function `engine::Marks::changed_subtrees` | `gc_engine_marks_changed_subtrees` | schema | src/engine.rs#289 |
| function `engine::Marks::pages` | `gc_engine_marks_pages` | schema | src/engine.rs#296 |
| function `engine::insert` | `gc_engine_insert` | schema | src/engine.rs#330 |
| function `engine::remove` | `gc_engine_remove` | schema | src/engine.rs#337 |
| function `engine::get_mut` | `gc_engine_get_mut` | schema | src/engine.rs#344 |
| trait `engine::DerivedCapability` | `GcEngineDerivedCapability (specialize)` | schema | src/engine.rs#350 |
| assoc const `engine::DerivedCapability::NAME` | `gc_engine_derived_capability_NAME` | schema | src/engine.rs#351 |
| function `engine::DerivedCapability::invalidate` | `gc_engine_derived_capability_invalidate` | schema | src/engine.rs#353 |
| trait `Saved` | `GcSaved (specialize)` | schema | src/registry.rs#21 |
| trait `Derived` | `GcDerived (specialize)` | schema | src/registry.rs#25 |
| trait `Look` | `GcLook (specialize)` | schema | src/registry.rs#34 |
| function `Look::until` | `gc_look_until` | schema | src/registry.rs#38 |
| trait `Writable` | `GcWritable (specialize)` | schema | src/registry.rs#221 |
| trait `Sealed` | `GcSealed (specialize)` | schema | src/registry.rs#225 |
| trait `WrittenBy` | `GcWrittenBy (specialize)` | schema | src/registry.rs#231 |
| assoc type `WrittenBy::Writer` | `gc_written_by_Writer` | schema | src/registry.rs#232 |
| enum `By` &nbsp; Game, Engine · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcBy` | schema | src/registry.rs#237 |
| enum `ByGame` &nbsp;  | `GcByGame` | schema | src/registry.rs#246 |
| enum `ByEngine` &nbsp;  | `GcByEngine` | schema | src/registry.rs#250 |
| trait `GameBundle` | `GcGameBundle (specialize)` | schema | src/registry.rs#256 |
| trait `GameQuery` | `GcGameQuery (specialize)` | schema | src/registry.rs#263 |
| trait `Resource` | `GcResource (specialize)` | schema | src/registry.rs#298 |
| enum `ContentFault` &nbsp; BytesInSave, SkipDigest, Rehash, RebuildOnOpen, CurrentArgsOnLoad, SkipRestore, DecodeOnAdmit, ResolveOnRestore, AdmitComputed, TrustResolver, BuildBeforeResolve, UnlimitedSource · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcContentFault` | schema | src/registry.rs#304 |
| trait `Rebuild` | `GcRebuild (specialize)` | schema | src/registry.rs#328 |
| assoc const `Rebuild::READS` | `gc_rebuild_READS` | schema | src/registry.rs#330 |
| function `Rebuild::rebuild` | `gc_rebuild_rebuild` | schema | src/registry.rs#333 |
| struct `Cleared` | `GcCleared` | schema | src/registry.rs#361 |
| struct `ColumnEntry` (id, name, short, writer, about, class, kind, reads, rebuild) | `GcColumnEntry` | schema | src/registry.rs#370 |
| struct `LookEntry` (id, name) | `GcLookEntry` | schema | src/registry.rs#391 |
| struct `ResourceEntry` (id, name, short, about, shape, decode) | `GcResourceEntry` | schema | src/registry.rs#397 |
| function `ResourceEntry::of` | `gc_resource_entry_of` | schema | src/registry.rs#411 |
| struct `List` (id, name, path, columns, looks, resources, cues, deadlines) | `GcList` | schema | src/registry.rs#432 |
| enum `Cost` &nbsp; Pages, Bytes (0) · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcCost` | schema | src/registry.rs#451 |
| trait `Capability` | `GcCapability (specialize)` | schema | src/registry.rs#460 |
| function `Capability::name` | `gc_capability_name` | schema | src/registry.rs#462 |
| function `Capability::checkpoint` | `gc_capability_checkpoint` | schema | src/registry.rs#464 |
| function `Capability::restore` | `gc_capability_restore` | schema | src/registry.rs#466 |
| function `Capability::save` | `gc_capability_save` | schema | src/registry.rs#468 |
| function `Capability::load` | `gc_capability_load` | schema | src/registry.rs#470 |
| function `Capability::checkpoint_cost` | `gc_capability_checkpoint_cost` | schema | src/registry.rs#472 |
| function `Capability::as_any` | `gc_capability_as_any` | schema | src/registry.rs#473 |
| function `Capability::as_any_mut` | `gc_capability_as_any_mut` | schema | src/registry.rs#474 |
| struct `Registration` · impl Clone, Default | `GcRegistration` | schema | src/registry.rs#483 |
| type alias `Boundary` | `GcBoundary` | schema | src/registry.rs#519 |
| function `Registration::new` | `gc_registration_new` | schema | src/registry.rs#530 |
| function `Registration::seed_one_map_identity` | `gc_registration_seed_one_map_identity` | schema | src/registry.rs#561 |
| function `Registration::list` | `gc_registration_list` | schema | src/registry.rs#567 |
| function `Registration::tick_rate` | `gc_registration_tick_rate` | schema | src/registry.rs#577 |
| function `Registration::supplied_ids` | `gc_registration_supplied_ids` | schema | src/registry.rs#582 |
| function `Registration::hz` | `gc_registration_hz` | schema | src/registry.rs#590 |
| function `Registration::page_rows` | `gc_registration_page_rows` | schema | src/registry.rs#596 |
| function `Registration::capability` | `gc_registration_capability` | schema | src/registry.rs#606 |
| function `Registration::capability_with_boundary` | `gc_registration_capability_with_boundary` | schema | src/registry.rs#620 |
| function `Registration::pause` | `gc_registration_pause` | schema | src/registry.rs#633 |
| function `Registration::lists` | `gc_registration_lists` | schema | src/registry.rs#639 |
| function `Registration::saved_column` | `gc_registration_saved_column` | schema | src/registry.rs#644 |
| function `Registration::read_rows` | `gc_registration_read_rows` | schema | src/registry.rs#656 |
| enum `SimError` &nbsp; InitialContent (0), DuplicateId (name, other), DuplicateList (name), DerivedReadsNothing (name), DerivedReadsUnknown (name, id), Shape (what), Pause (field, why), DuplicateCapability (name, first, second), Content (id, why) · impl Clone, Debug, Display, Eq, Error, PartialEq, StructuralPartialEq | `GcSimError` | schema | src/registry.rs#700 |

## Replay plan

Join the lead's base/join once, then the production files in join.
Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Measure admission of
a registration on identical inputs with alternating optimized builds,
checking outputs before recording paired times and storage.
