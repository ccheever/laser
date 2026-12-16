# exact-game-core in Laser K

This lane leads the shared types and the first implementation group.
The [plan](PLAN.md) assigns every source, example and test. Coverage is
per file. A declaration in this index alone earns no coverage. Shipping
Rust remains the engine and the oracle. No handwritten Rust belongs to
the K implementation.

## Shared providers

[PROVIDERS.md](PROVIDERS.md) maps each published Rust dependency to
its K operations and waiting groups. [SEAMS.tsv](SEAMS.tsv) gives
the paths and affected lines. See [EXPORTS.md](EXPORTS.md) for the frozen K contracts and
[NEEDS.md](NEEDS.md) for outside providers. The combined build runs
each imported test module on native and Wasm and links the same
bodies into the production join. [World](world/dense/ordinary.lsrk)
uses the shared look arena for Shown in the twins fixture.
The shared tests contain 13,413 K lines and 1,382 lines of test drivers.

## What runs today

The [aggregate report](oracle/ledger.py) takes one maintained row per
Rust file. Run `python3 oracle/ledger.py --groups` for the full CSV.
The [root table](coverage.csv) holds only unclaimed assignments until
their group tables land. See [the ownership plan](GROUPS.tsv).
The latest merge includes
[delivery](delivery/coverage.csv), [schema](schema/coverage.csv),
[pages](pages/coverage.csv), [events](events/coverage.csv),
[motion](motion/coverage.csv), [World](world/coverage.csv),
[pose](pose/coverage.csv), [tree](tree/coverage.csv),
[content](content/coverage.csv), [reads](reads/coverage.csv),
[looks](looks/coverage.csv), [queue](queue/coverage.csv),
[frames](frames/coverage.csv), [history](history/coverage.csv),
[views](views/coverage.csv), [saves](saves/coverage.csv) and
[archives](archives/coverage.csv). Tools and Integration have yet to land.
The [lead receipt](evidence.json) gives
the integrated scope for each of the three complete base files and
the roll projections of World. [The World receipt](world/evidence.json)
covers additional partial implementations and replayed transactions.
Each source row counts the entire original file once, including any
unported methods. The individual ledger includes the World run at b7979ac57,
including all cases in scratch_boundaries.rs.
The 17:58 merge restored registry.rs to rung 3 after Schema
exercised the typed reader route. The file remains partial.
The 19:18 merge moved read.rs back to partial after the Reads audit
found wide slot panics, Wasm omissions and missing tests.
The 22:18 UTC merge restored read.rs and completed both outstanding
Archives sources. Tree returned hier.rs to partial for typed columns,
derived codecs and loan storage. The group receipts include two at
335a4d45, four at 91ed8193, two at 2f0700f0 and nine at 9d7587d8.
The current compiler is 335a4d45. The highest rungs from zero
through three contain 12, 0, 51 and 103 files respectively.
The full combined rerun is pending. See [the merge notes](LEAD-NOTES.md).

| Status | Files | Assigned Rust lines |
|---|---:|---:|
| Complete | 26 | 5,345 |
| Partial | 49 | 23,888 |
| Replayed | 79 | 20,775 |
| Adapter | 0 | 0 |
| Untouched | 12 | 5,073 |
| Total | 166 | 55,081 |

For the newline audit use `python3 oracle/ledger.py --groups --newlines`
with `RUST_TREE` set. Its 54,915 lines omit the final empty line the
assignment counts in each file.

The last combined receipt covers seven earlier groups at its own pin.

The [frozen shared declarations](types.lsrk) and [base join](base/join)
are ready for other writers. The [import recipe](PLAN.md#native-imports-and-portable-builds)
covers 37 shared layouts on 335a4d45. Keep the checked phase private.
Twelve other records depend on sums and still require the join.
The base implementation covers
addressed chance, World's four roll projections and compact save blocks.
K constructs keys, validates strings, mixes addresses and owns the
section hash table, byte ranges, validation, error offsets and commit
cursor. See [the call contract](base/README.md). The K code has no
handwritten Rust dependencies. The pinned game/data text and digest
files are vendored unchanged for gd_utf8 and gd_fnv1a.

The integration adapter links the joined production library. The
root check starts from the [Schema overlay](schema/oracle/adapter)
and installs World and [Delivery](delivery/oracle/adapter) in the same
scratch tree. All three use the joined ABI and archive.
World also links generated bindings for seven native K owners. The
[owner build](oracle/adapter/owner.py) uses the same implementation
sources as the portable replays.

| K owner | Retained state | Release or reuse |
|---|---|---|
| [Pending pose breaks](world/break_owner.lsrk) | Entity handles on a page | Drain consumes the page. A later append reuses it. |
| [Staged keys](world/stage_owner.lsrk) | Occupied ordinals per column | Commit or drop the staging. |
| [Saved columns](world/column_owner.lsrk) | Ids, slots and writer flags | Release the immutable schema. |
| [Scratch loans](world/scratch_owner.lsrk) | Epochs, tickets and clear charges | Return the ticket on drop. Retain the slot across ticks. |
| [Resource lists](world/list_owner.lsrk) | List ids and bases in registration order | Release the World. |
| [Resource guards](world/guard_owner.lsrk) | Readers, writer and content flags | Return a hold on drop. Retain the slot for the World. |
| [Resource cells](world/cell_owner.lsrk) | Revision, presence and cached digest | Release with the last slot of the World. |

Rust keeps the session handles, the break page directory, typed
payloads and the callbacks that operate on them.

Only Delivery's separate names helper uses RUSTC_BOOTSTRAP=gc_names
for const_eval_select. Its runtime constructors call K. The game,
Cargo tests and rustdoc use their normal settings. World still has
a standalone manifest for its own differential and integrated tests.

The [lead overlay](oracle/adapter) delegates
the methods above, Tick construction, tick frequency, fixed-step duration
and length-prefixed ordinary resource hashing to the generated ABI.
It also delegates scratch storage sizing, epochs, loan conflicts, clear
and retry policy to [World](world/scratch.lsrk). K schedules the
[proof histories](world/proof.lsrk) and decides when to stop,
which scratch keys to report and when to release the two copies.
The [boundary scheduler](world/boundary.lsrk) selects each registered
hook, rejects a second outstanding invocation and restores the prior
access mode. The [adapter](oracle/adapter/boundary.rs) lends the actual
capabilities, holds the store guard and restores the boxes on unwind.
The [emission planner](world/emission.lsrk) refuses frozen writes
before a cue lookup and selects the counter to charge. The
adapter answers the schema query and publishes the typed effect.
The [constructor](world/construct.lsrk) selects the next factory and
its optional list key, discards the prefix on panic and supplies the
initial clock, seed, pose revision and simulation key at publication.
Rust invokes the selected factory and holds each returned box.
The [pose cursor](world/propagation.lsrk) captures the revision
before the hierarchy runs and publishes it only after success.
Restore and rebuild adopt the resulting revision directly.
A missing required component uses the [K formatter](world/missing.lsrk)
on the native host. Rust supplies the type name and an optional
allocator row. [K checks the handle generation](world/vendor/game/store/store/allocator.lsrk).
The release Wasm host keeps its numeric refusal.
The [capability search](world/capabilities.lsrk) asks for type
comparisons through the first match. The adapter supplies the game's
as_any answers and performs the selected downcast.
K selects scratch slots by [ordered type search](world/scratch_search.lsrk)
and [formats scratch mismatches](world/scratch_text.lsrk).
Rust answers TypeId comparisons, retains typed boxes, lends each
type name as Unicode scalars and invokes game callbacks. The three
simulation histories and unwind mechanism stay in Rust at runtime.
The [closed-game replay](world/oracle/proof/games.lsrk) also executes
the Example and Delay proof steps and computes all three hashes in K.
Rust supplies a Vec backing for ABI output, wraps errors, provides the
raw clock and fault flag and still owns general storage, resource
serialization, backing cells and the registered typed page callback.
K maps the registered list and ordinal to a slot. The
[reason writer](world/resource_text.lsrk) formats guard failures
around the borrowed resource name. The resource
[directory](world/directory.lsrk) chooses whether each slot is sealed
and which typed operation to use for a paged value. The
[seal check](world/seals.lsrk) admits ordinary inserts and decoded
values, refuses writes to content and reads a sealed digest. A
missing digest produces the same owned panic text on both paths.
The [resource admission code](world/access.lsrk) tracks readers and the
exclusive writer for each slot, including conflicts with host borrows.
A guard drop returns the slot to K even on unwind.
[Retained comparisons](world/difference.lsrk) use K for identity,
missing values and the decision to delegate a typed comparison.
K records the resource revision and digest option together. It also
chooses first-write marking, detachment and replacement order in
[the write guard](world/writes.lsrk). The host reports Rc counts,
advances the Store clock and executes typed copies and drops on request.
K selects the resource digest source, reuse policy, publication and
byte charge in [the hash plan](world/hash_plan.lsrk). The
[checkpoint planner](world/restore.lsrk) selects captured digests,
writes, revisions and deferred release order. Rust pins both sets of
references until planning ends and runs their destructors after
installing a history. K also handles saved column selection in
[staged writes](world/columns.lsrk). The bridge caches the registered
descriptors and passes an accepted slot to the Rust store for typed
decoding and installation. The K resource owner
in [World](world/README.md) is a separate specialization. Rust still owns the generic
registry. The adapter takes the chance constant from the K declaration
during overlay generation. No Rust compressor, decoder or chance fold remains
in the scratch integration build. Retain the original engine for use
outside this experiment.

## Calling convention

The K operations below use the same semantic inputs in source order.
Replace a read borrow with an immutable K argument, a mutable borrow
with `edit`, a text argument with a UTF-8 checked `Slice[u8]` and a typed
collection with a loan of its owner's storage. Use a typed sum for
expected failure and explicit progress for bounded output. Preserve
source ordering, absence, and the difference between rejection and an
empty success. A returning iterator becomes an owner-local cursor with
checked next and release operations. Avoid storing borrowed pointers in
a cursor. Generic callbacks become concrete K functions in the final join.

| Rust state | K owner and responsibility |
|---|---|
| World, store, resources and scratch | GcWorld owns mutable rows and generations. The store owns page holds. A scratch loan ends in the same epoch. |
| Sim, checkpoint, fork, identity and queued inputs | GcSim advances credit, confirms ticks, stages captures and releases replaced roots. A GcCheckpoint owns independent pins. |
| Registration, engine keys, content, arguments | Schema and content owners freeze validated rows. Sim retains the selected version per history. |
| Read, looks, publications, deadlines and views | Read borrows. Frame commit publishes rows and dependency changes. Each view owns and retires its own overlay, rig and camera. |
| Events, messages, cues and delivery | Input owns pending and held events. Outbox owns payloads until the confirmed handoff. Delivery owns the history token. |
| Saves, migrations, autosave, tools | Writer owns staged bytes. Loader owns a detached capture until adoption. Archive retains roots through acknowledgement. Observers own comparison cursors and diagnostic buffers. |
| Clock, roll keys and compact sections | World lends the clock. Chance owns no continuing state. The compact codec owns its scratch, publishes a length to the save writer and releases scratch on every return. |


## Public interface index

The table is a design inventory. Use the [aggregate report](oracle/ledger.py) for
implementation status. It uses rustdoc JSON for the public paths of the debug
library, including hidden exports and the optional two-contact API.
Source locations are relative to `game/core/` at the pin. The writer
column identifies the implementing group. Its state owner, publisher
and cleanup rules are in [PLAN.md](PLAN.md#dependency-and-publication-order).
Methods borrow their receiver unless the operation explicitly creates,
publishes or releases state. Values belong to the receiving owner.
The four World chance projections receive only a borrowed GcClock.

Fields and variant payloads follow their enclosing type in Rust order.
Named fields map by name and tuples by position. The shared declarations
document representation changes. Constructors, trait impls and derive
expansions specialize on concrete K types. For a public trait method
`T::f`, the implementation for X is the listed function with an
`_x` suffix. External traits use that same rule, e.g.
`Data::encode for Tick` becomes `gc_data_encode_tick`.
Sealed and Dependency occur in public bounds or results through
private modules. Their rows are for internal use. Specialize GameBundle
on single components and tuples, GameQuery on terms and tuples,
Writable, AnyResource and Capability on their bounded concrete types,
Authored on unit, and TrackValue on the supported scalar, array and math
types. Core-owned impls are grouped by receiver in the table.
No generic Rust dispatch remains in the proposed K surface.
`RollKey::words` specializes as `gc_roll_key_words_entity`,
`gc_roll_key_words_u64` and `gc_roll_key_words_str`. A custom key
supplies both words. Compile-time marker bounds constrain which
specializations are available. Keep debug and native-only declarations
out of the corresponding delivery builds.

| Rust item | K counterpart | Writer | Source |
|---|---|---|---|
| constant `CHANCE_ID` | `GC_CHANCE_ID` | delivery | src/chance.rs#10 |
| trait `RollKey` | `GcRollKey (specialize)` | delivery | src/chance.rs#13 |
| function `RollKey::words` | `gc_roll_key_words` | delivery | src/chance.rs#15 |
| function `World::roll` | `gc_world_roll` | world | src/world.rs#268 |
| function `World::roll_n` | `gc_world_roll_n` | world | src/world.rs#273 |
| function `World::roll_at` | `gc_world_roll_at` | world | src/world.rs#375 |
| function `World::roll_n_at` | `gc_world_roll_n_at` | world | src/world.rs#380 |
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
| trait `PagedResource` | `GcPagedResource (specialize)` | pages | src/paged.rs#8 |
| function `PagedResource::paged_hash` | `gc_paged_resource_paged_hash` | pages | src/paged.rs#9 |
| function `PagedResource::paged_difference` | `gc_paged_resource_paged_difference` | pages | src/paged.rs#11 |
| function `Registration::paged` | `gc_registration_paged` | pages | src/paged.rs#20 |
| struct `PagedMap` · impl Clone, Data, Default, PartialEq, SavedField | `GcPagedMap` | pages | src/paged.rs#57 |
| enum `MapFault` &nbsp; ForgetPoison, KeepVacancies, Allocation, ShareRows, TouchedSlots, IdentityEq, MarkChanges, WalkAll, RangeFromFirst, RangeSeeksEachLeaf, ChangesUnaligned · impl Clone, Copy, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcMapFault` | pages | src/paged.rs#69 |
| function `PagedMap::new` | `gc_paged_map_new` | pages | src/paged.rs#116 |
| function `PagedMap::inject` | `gc_paged_map_inject` | pages | src/paged.rs#160 |
| function `PagedMap::storage_rows` | `gc_paged_map_storage_rows` | pages | src/paged.rs#173 |
| function `PagedMap::len` | `gc_paged_map_len` | pages | src/paged.rs#178 |
| function `PagedMap::is_empty` | `gc_paged_map_is_empty` | pages | src/paged.rs#182 |
| function `PagedMap::contains_key` | `gc_paged_map_contains_key` | pages | src/paged.rs#186 |
| function `PagedMap::get` | `gc_paged_map_get` | pages | src/paged.rs#190 |
| function `PagedMap::update` | `gc_paged_map_update` | pages | src/paged.rs#199 |
| function `PagedMap::upsert` | `gc_paged_map_upsert` | pages | src/paged.rs#218 |
| function `PagedMap::retain` | `gc_paged_map_retain` | pages | src/paged.rs#235 |
| function `PagedMap::insert` | `gc_paged_map_insert` | pages | src/paged.rs#252 |
| function `PagedMap::remove` | `gc_paged_map_remove` | pages | src/paged.rs#293 |
| function `PagedMap::iter` | `gc_paged_map_iter` | pages | src/paged.rs#303 |
| function `PagedMap::first_key` | `gc_paged_map_first_key` | pages | src/paged.rs#307 |
| function `PagedMap::pop_first_if` | `gc_paged_map_pop_first_if` | pages | src/paged.rs#313 |
| function `PagedMap::range` | `gc_paged_map_range` | pages | src/paged.rs#337 |
| function `PagedMap::digest` | `gc_paged_map_digest` | pages | src/paged.rs#342 |
| function `PagedMap::changes` | `gc_paged_map_changes` | pages | src/paged.rs#364 |
| function `PagedMap::first_difference` | `gc_paged_map_first_difference` | pages | src/paged.rs#404 |
| function `PagedMap::depth` | `gc_paged_map_depth` | pages | src/paged.rs#426 |
| function `PagedMap::directory_work` | `gc_paged_map_directory_work` | pages | src/paged.rs#432 |
| function `PagedMap::work` | `gc_paged_map_work` | pages | src/paged.rs#436 |
| type alias `EntityMap` | `GcEntityMap` | pages | src/paged.rs#530 |
| function `prune_dead_entities` | `gc_prune_dead_entities` | pages | src/paged.rs#534 |
| function `PagedMap::prune_dead` | `gc_paged_map_prune_dead` | pages | src/paged.rs#545 |
| function `PagedMap::sorted_reader` | `gc_paged_map_sorted_reader` | pages | src/paged/stream.rs#6 |
| function `PagedMap::insert_hinted` | `gc_paged_map_insert_hinted` | pages | src/paged/stream.rs#27 |
| module `development` | `gc_development_*` | events | src/development.rs#1 |
| constant `development::PREFIX` | `GC_DEVELOPMENT_PREFIX` | events | src/development.rs#6 |
| constant `development::DELIVERY` | `GC_DEVELOPMENT_DELIVERY` | events | src/development.rs#8 |
| function `development::topic_reserved` | `gc_development_topic_reserved` | events | src/development.rs#11 |
| function `development::reserved` | `gc_development_reserved` | events | src/development.rs#24 |
| function `development::capsule_input` | `gc_development_capsule_input` | events | src/development.rs#29 |
| function `development::topic` | `gc_development_topic` | events | src/development.rs#56 |
| function `development::event` | `gc_development_event` | events | src/development.rs#62 |
| function `Input::development` | `gc_input_development` | events | src/development.rs#76 |
| enum `PointerPhase` &nbsp; Down, Move, Up, Cancel · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcPointerPhase` | events | src/input.rs#21 |
| struct `Ray` (origin, direction) · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcRay` | events | src/input.rs#30 |
| struct `Pointer` (position, view_size, view, phase, ray) · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcPointer` | events | src/input.rs#38 |
| struct `Inbound` (topic, payload) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcInbound` | events | src/input.rs#51 |
| function `Inbound::value` | `gc_inbound_value` | events | src/input.rs#60 |
| enum `InputFault` &nbsp; UnsavedPressBuffer, PausePlaysBacklog, ArrivalOrderedPresses, FoldReportsPress, FoldDropsReleases, FoldScansQueue, PauseReencodes, DuplicatePresent, UnboundedPresses, FoldStreamOrder, FoldOwnsContacts, ReverseStream, HashOmitsHeldMoves, AdmissionKeepsHeldMove, FrontRemovedArguments · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcInputFault` | events | src/input.rs#68 |
| enum `InputKind` &nbsp; Pressed (0), Released (0), Axis (0, 1), Pointer (0), Arguments (0), Message (0), Content (resource, digest), Contact (0, 1) · impl Clone, Data, Debug, Named, PartialEq, Printed, SavedField, StructuralPartialEq | `GcInputKind` | events | src/input.rs#88 |
| function `InputKind::cancelled_pointer` | `gc_input_kind_cancelled_pointer` | events | src/input.rs#123 |
| function `InputKind::pointer_sample` | `gc_input_kind_pointer_sample` | events | src/input.rs#138 |
| struct `InputEvent` (at, player, kind) · impl Clone, Data, Debug, Named, PartialEq, SavedField, StructuralPartialEq | `GcInputEvent` | events | src/input.rs#150 |
| function `Sim::input_waits` | `gc_sim_input_waits` | events | src/input.rs#367 |
| function `Sim::held_moves` | `gc_sim_held_moves` | events | src/input.rs#376 |
| function `Sim::contact_anchor` | `gc_sim_contact_anchor` | events | src/input.rs#383 |
| function `Sim::slot_anchor` | `gc_sim_slot_anchor` | events | src/input.rs#388 |
| function `Sim::contact_cancellations` | `gc_sim_contact_cancellations` | events | src/input.rs#429 |
| function `Sim::holding` | `gc_sim_holding` | events | src/input.rs#468 |
| struct `Input` · impl Clone, Debug, Default | `GcInput` | events | src/input.rs#513 |
| function `Input::messages` | `gc_input_messages` | events | src/input.rs#960 |
| function `Input::player` | `gc_input_player` | events | src/input.rs#965 |
| struct `PlayerInput` · impl Clone, Copy, TrivialClone | `GcPlayerInput` | events | src/input.rs#975 |
| assoc const `PlayerInput::MAX_WINDOW` | `GC_PLAYER_INPUT_MAX_WINDOW` | events | src/input.rs#982 |
| assoc const `PlayerInput::MAX_ACTIONS` | `GC_PLAYER_INPUT_MAX_ACTIONS` | events | src/input.rs#984 |
| function `PlayerInput::pressed` | `gc_player_input_pressed` | events | src/input.rs#1002 |
| function `PlayerInput::pressed_within` | `gc_player_input_pressed_within` | events | src/input.rs#1009 |
| function `PlayerInput::consume` | `gc_player_input_consume` | events | src/input.rs#1021 |
| function `PlayerInput::released` | `gc_player_input_released` | events | src/input.rs#1029 |
| function `PlayerInput::held` | `gc_player_input_held` | events | src/input.rs#1035 |
| function `PlayerInput::axis` | `gc_player_input_axis` | events | src/input.rs#1044 |
| function `PlayerInput::pointers` | `gc_player_input_pointers` | events | src/input.rs#1052 |
| function `PlayerInput::contacts` | `gc_player_input_contacts` | events | src/input.rs#1062 |
| enum `ContactSlot` &nbsp; First, Second · impl Clone, Copy, Data, Debug, Eq, Named, Ord, PartialEq, PartialOrd, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcContactSlot` | events | src/input/contacts.rs#9 |
| struct `Keep` | `GcKeep` | motion | src/deadlines.rs#26 |
| assoc const `Keep::DEADLINES` | `GC_KEEP_DEADLINES` | motion | src/deadlines.rs#39 |
| enum `DeadlineFault` &nbsp; OneTickEarly, KeptAfterRemoval, RereadsEveryRow, ReplaysLastBatch, KeepsStorage, ReadAfterPublication, MovesWhilePaused, IgnoresOverlay · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcDeadlineFault` | motion | src/deadlines.rs#50 |
| function `Sim::looks_until` | `gc_sim_looks_until` | motion | src/deadlines.rs#305 |
| function `Sim::tracks_moving` | `gc_sim_tracks_moving` | motion | src/deadlines.rs#312 |
| function `Sim::deadline_work` | `gc_sim_deadline_work` | motion | src/deadlines.rs#333 |
| function `Sim::deadline_storage` | `gc_sim_deadline_storage` | motion | src/deadlines.rs#341 |
| function `Registration::seed_deadlines` | `gc_registration_seed_deadlines` | motion | src/deadlines.rs#352 |
| module `sampling` | `gc_sampling_*` | motion | src/sampling.rs#1 |
| constant `sampling::TEXT` | `GC_SAMPLING_TEXT` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_colour` | `gc_sampling_exact_track_colour` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_ease` | `gc_sampling_exact_track_ease` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_f32` | `gc_sampling_exact_track_f32` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_fraction` | `gc_sampling_exact_track_fraction` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_past` | `gc_sampling_exact_track_past` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_started` | `gc_sampling_exact_track_started` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_ticks` | `gc_sampling_exact_track_ticks` | motion | src/sampling.rs#15 |
| function `sampling::exact_track_units` | `gc_sampling_exact_track_units` | motion | src/sampling.rs#15 |
| struct `Message` (tick, topic, payload) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcMessage` | delivery | src/outbox.rs#11 |
| function `Message::value` | `gc_message_value` | delivery | src/outbox.rs#21 |
| struct `CueKind` (id, name) · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcCueKind` | delivery | src/outbox.rs#28 |
| function `CueKind::named` | `gc_cue_kind_named` | delivery | src/outbox.rs#34 |
| struct `CueKey` (tick, kind, source, n) · impl Clone, Copy, Data, Debug, Eq, Hash, Named, Ord, PartialEq, PartialOrd, SavedField, StructuralPartialEq, TrivialClone | `GcCueKey` | delivery | src/outbox.rs#46 |
| struct `Cue` (key, payload) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcCue` | delivery | src/outbox.rs#56 |
| function `Cue::value` | `gc_cue_value` | delivery | src/outbox.rs#64 |
| enum `Outbound` &nbsp; Message (0), Cue (0), Replayed (0) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcOutbound` | delivery | src/outbox.rs#71 |
| enum `Policy` &nbsp; Live, Staged, Replay · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcPolicy` | delivery | src/outbox.rs#80 |
| struct `Delivery` · impl Clone, Debug | `GcDelivery` | delivery | src/outbox.rs#275 |
| function `Delivery::new` | `gc_delivery_new` | delivery | src/outbox.rs#282 |
| trait `AnyResource` | `GcAnyResource (specialize)` | world | src/resources.rs#14 |
| function `AnyResource::clone_rc` | `gc_any_resource_clone_rc` | world | src/resources.rs#16 |
| function `AnyResource::encode` | `gc_any_resource_encode` | world | src/resources.rs#18 |
| function `AnyResource::as_any` | `gc_any_resource_as_any` | world | src/resources.rs#20 |
| function `AnyResource::as_any_mut` | `gc_any_resource_as_any_mut` | world | src/resources.rs#22 |
| struct `Res` · impl Deref | `GcRes` | world | src/resources.rs#374 |
| struct `ResMut` · impl Deref, DerefMut | `GcResMut` | world | src/resources.rs#385 |
| trait `Scratch` | `GcScratch (specialize)` | world | src/scratch.rs#13 |
| function `Scratch::clear` | `gc_scratch_clear` | world | src/scratch.rs#14 |
| function `World::with_scratch` | `gc_world_with_scratch` | world | src/scratch.rs#45 |
| struct `ScratchMismatch` (tick, types) · impl Clone, Debug, Display, Eq, Error, PartialEq, StructuralPartialEq | `GcScratchMismatch` | world | src/scratch.rs#115 |
| function `Sim::prove_scratch` | `gc_sim_prove_scratch` | world | src/scratch.rs#131 |
| enum `Unstaged` &nbsp; Column (0), Row (0) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcUnstaged` | world | src/staged.rs#33 |
| struct `Staging` | `GcStaging` | world | src/staged.rs#45 |
| function `World::staging` | `gc_world_staging` | world | src/staged.rs#53 |
| function `Staging::entity` | `gc_staging_entity` | world | src/staged.rs#67 |
| function `Staging::world` | `gc_staging_world` | world | src/staged.rs#72 |
| function `Staging::stage` | `gc_staging_stage` | world | src/staged.rs#85 |
| function `Staging::commit` | `gc_staging_commit` | world | src/staged.rs#103 |
| struct `World` | `GcWorld` | world | src/world.rs#28 |
| function `World::try_resource` | `gc_world_try_resource` | world | src/world.rs#118 |
| function `World::propagate` | `gc_world_begin_pose`, `gc_world_finish_pose`, `gc_world_adopt_pose` | world | src/world.rs#126 |
| function `World::spawn` | `gc_world_spawn` | world | src/world.rs#154 |
| function `World::despawn` | `gc_world_despawn` | world | src/world.rs#164 |
| function `World::insert` | `gc_world_insert` | world | src/world.rs#170 |
| function `World::remove` | `gc_world_remove` | world | src/world.rs#176 |
| function `World::alive` | `gc_world_alive` | world | src/world.rs#181 |
| function `World::has` | `gc_world_has` | world | src/world.rs#186 |
| function `World::len` | `gc_world_len` | world | src/world.rs#191 |
| function `World::is_empty` | `gc_world_is_empty` | world | src/world.rs#195 |
| function `World::get` | `gc_world_get` | world | src/world.rs#201 |
| function `World::get_mut` | `gc_world_get_mut` | world | src/world.rs#208 |
| function `World::require` | `gc_world_require` | world | src/world.rs#214 |
| function `World::require_mut` | `gc_world_require_mut` | world | src/world.rs#220 |
| function `World::query` | `gc_world_query` | world | src/world.rs#227 |
| function `World::resource` | `gc_world_resource` | world | src/world.rs#233 |
| function `World::resource_mut` | `gc_world_resource_mut` | world | src/world.rs#239 |
| function `World::insert_resource` | `gc_world_insert_resource` | world | src/world.rs#245 |
| function `World::tick` | `gc_world_tick` | world | src/world.rs#251 |
| function `World::hz` | `gc_world_hz` | world | src/world.rs#256 |
| function `World::dt` | `gc_world_dt` | world | src/world.rs#261 |
| function `World::emit` | `gc_world_emit` | world | src/world.rs#287 |
| function `World::cue` | `gc_world_cue` | world | src/world.rs#301 |
| function `World::teleport` | `gc_world_teleport` | world | src/world.rs#328 |
| function `World::capability` | `gc_world_capability` | world | src/world.rs#344 |
| function `World::capability_mut` | `gc_world_capability_mut` | world | src/world.rs#353 |
| function `World::for_each_with` | `gc_world_for_each_with` | world | src/world.rs#365 |
| struct `WorldMatrix` (0) · impl Clone, Component, Copy, Data, Debug, Derived, Named, PartialEq, Rebuild, SavedField, Stored, StructuralPartialEq, TrivialClone, WrittenBy | `GcWorldMatrix` | tree | src/hier.rs#63 |
| enum `ParentRefused` &nbsp; Dead (0), ItsOwnParent (0), Cycle (child, parent), Singular (parent), NotFinite (child) · impl Clone, Copy, Debug, Display, Eq, Error, PartialEq, StructuralPartialEq, TrivialClone | `GcParentRefused` | tree | src/hier.rs#101 |
| enum `LinkRule` &nbsp; Dead (0), NotReciprocal, NotAnEnd, NotInItsParentsList, Cycle · impl Clone, Copy, Debug, Display, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcLinkRule` | tree | src/hier.rs#145 |
| enum `HierFault` &nbsp; PoseForShear, DetachKeepsLast, NoCycleCheck, DespawnLeavesChildren, RebuildFlat, BreakEntityAlone, SubtreesYieldDescendants, EpochsSurviveRestore, AcceptAnyLinks, ValidateByAncestors, NoSingularCheck, ShearByStructure, SingularIdentity, RotationAsGiven, SubtreesFromPoses, RecomposeChain, BreaksOverlap, NoAncestorMemo, ReparentUnmarked, PlaceRootsOnly, PoseOutlivesTransform, DoorIgnoresKey, FiniteUnderParentOnly, UnscaledDecomposition, FarScaleAtOrigin, ReachedByIndex, CollectedByQuery, PassThroughUncounted, SearchRoots, RewriteMembership, CopyAsGiven, AllocateMemo, DenseMemo, AllocateSort, ScanBeforeExit, CopyParentless · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcHierFault` | tree | src/hier.rs#175 |
| struct `HierWork` (compositions, ancestors, broken, checked, searches, merged, placed, memo) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcHierWork` | tree | src/hier.rs#257 |
| function `World::set_parent` | `gc_world_set_parent` | tree | src/hier/api.rs#37 |
| function `World::set_parent_keep_world` | `gc_world_set_parent_keep_world` | tree | src/hier/api.rs#54 |
| function `World::parent` | `gc_world_parent` | tree | src/hier/api.rs#115 |
| function `World::children` | `gc_world_children` | tree | src/hier/api.rs#120 |
| function `World::descendants` | `gc_world_descendants` | tree | src/hier/api.rs#132 |
| function `World::forge_links` | `gc_world_forge_links` | tree | src/hier/api.rs#140 |
| function `Read::parent` | `gc_read_parent` | tree | src/hier/api.rs#156 |
| function `Read::children` | `gc_read_children` | tree | src/hier/api.rs#160 |
| function `Read::descendants` | `gc_read_descendants` | tree | src/hier/api.rs#164 |
| function `Read::pose_epoch` | `gc_read_pose_epoch` | tree | src/hier/api.rs#196 |
| function `Read::epochs_start_over` | `gc_read_epochs_start_over` | tree | src/hier/api.rs#205 |
| struct `Children` · impl DoubleEndedIterator, Iterator | `GcChildren` | tree | src/hier/api.rs#212 |
| function `World::pose_now` | `gc_world_pose_now` | tree | src/hier/copy.rs#123 |
| function `Read::poses_marked` | `gc_read_poses_marked` | tree | src/hier/copy.rs#135 |
| struct `Transform` (0) · impl Clone, Component, Copy, Data, Debug, Default, Named, PartialEq, Saved, SavedField, Stored, StructuralPartialEq, TrivialClone, WrittenBy | `GcTransform` | pose | src/pose.rs#14 |
| struct `WorldPose` (0) · impl Clone, Component, Copy, Data, Debug, Default, Derived, Named, PartialEq, Rebuild, SavedField, Stored, StructuralPartialEq, TrivialClone, WrittenBy | `GcWorldPose` | pose | src/pose.rs#24 |
| function `World::pose_admissions` | `gc_world_pose_admissions` | pose | src/pose.rs#29 |
| function `World::admit_world_pose` | `gc_world_admit_world_pose` | pose | src/pose.rs#36 |
| function `Read::admit_pose_slot` | `gc_read_admit_pose_slot` | pose | src/pose.rs#55 |
| function `Read::admit_world_pose` | `gc_read_admit_world_pose` | pose | src/pose.rs#62 |
| function `list` | `gc_list` | pose | src/pose.rs#76 |
| module `authoring` | `gc_authoring_*` | content | src/authoring.rs#1 |
| trait `authoring::LookRow` | `GcAuthoringLookRow (specialize)` | content | src/authoring.rs#16 |
| assoc const `authoring::LookRow::BAKE` | `gc_authoring_look_row_BAKE` | content | src/authoring.rs#18 |
| trait `authoring::Authored` | `GcAuthoringAuthored (specialize)` | content | src/authoring.rs#26 |
| function `authoring::Authored::list` | `gc_authoring_authored_list` | content | src/authoring.rs#28 |
| assoc const `authoring::Authored::BAKE` | `gc_authoring_authored_BAKE` | content | src/authoring.rs#30 |
| function `authoring::Authored::bake` | `gc_authoring_authored_bake` | content | src/authoring.rs#32 |
| trait `authoring::Listing` | `GcAuthoringListing (specialize)` | content | src/authoring.rs#38 |
| function `authoring::Listing::params` | `gc_authoring_listing_params` | content | src/authoring.rs#43 |
| function `authoring::Listing::rows` | `gc_authoring_listing_rows` | content | src/authoring.rs#45 |
| function `authoring::Listing::looks` | `gc_authoring_listing_looks` | content | src/authoring.rs#47 |
| struct `authoring::Declared` (name, kind, code, path, facts, file, line) · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcAuthoringDeclared` | content | src/authoring.rs#61 |
| function `authoring::describe` | `gc_authoring_describe` | content | src/authoring.rs#80 |
| constant `authoring::FORMAT` | `GC_AUTHORING_FORMAT` | content | src/authoring.rs#97 |
| struct `authoring::Description` (format, hz, chance, lists, columns, tools, nodes, assets) · impl Clone, Data, Debug, Named, PartialEq, SavedField, StructuralPartialEq | `GcAuthoringDescription` | content | src/authoring.rs#104 |
| struct `authoring::Asset` (name, kind, code, path, facts, file, line) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcAuthoringAsset` | content | src/authoring.rs#124 |
| struct `authoring::Listed` (id, path) · impl Clone, Data, Debug, Named, PartialEq, SavedField, StructuralPartialEq | `GcAuthoringListed` | content | src/authoring.rs#140 |
| struct `authoring::Column` (id, list, name, short, sort, node) · impl Clone, Data, Debug, Named, PartialEq, SavedField, StructuralPartialEq | `GcAuthoringColumn` | content | src/authoring.rs#150 |
| enum `authoring::Sort` &nbsp; Saved, SavedByEngine, Derived, DerivedByEngine, Look, Resource, Content · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcAuthoringSort` | content | src/authoring.rs#164 |
| struct `authoring::Tool` (role, node, path) · impl Clone, Data, Debug, Eq, Named, PartialEq, SavedField, StructuralPartialEq | `GcAuthoringTool` | content | src/authoring.rs#178 |
| enum `authoring::Role` &nbsp; Args, Input, Params, Row, Look, LookKey, Commands · impl Clone, Copy, Data, Debug, Eq, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcAuthoringRole` | content | src/authoring.rs#186 |
| enum `authoring::Node` &nbsp; Leaf (0), Str (0), Seq (item, cap), Array (item, n), Option (0), Record (0, 1, 2, 3), Enum (0, 1, 2), Hint (node, extent, step, group, kind) · impl Clone, Data, Debug, Named, PartialEq, Printed, SavedField, StructuralPartialEq | `GcAuthoringNode` | content | src/authoring.rs#200 |
| enum `authoring::Form` &nbsp; Named, Positional, Unit · impl Clone, Copy, Data, Debug, Eq, From, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcAuthoringForm` | content | src/authoring.rs#240 |
| struct `authoring::Member` (tag, name, node, defaulted, default, unit) · impl Clone, Data, Debug, Default, Named, PartialEq, SavedField, StructuralPartialEq | `GcAuthoringMember` | content | src/authoring.rs#259 |
| function `authoring::Description::numeric_kind` | `gc_authoring_description_numeric_kind` | content | src/authoring.rs#404 |
| function `authoring::Description::check_command_extents` | `gc_authoring_description_check_command_extents` | content | src/authoring.rs#419 |
| function `authoring::Description::commands` | `gc_authoring_description_commands` | content | src/authoring.rs#466 |
| function `authoring::Description::declare` | `gc_authoring_description_declare` | content | src/authoring.rs#481 |
| function `authoring::Description::digest` | `gc_authoring_description_digest` | content | src/authoring.rs#498 |
| function `authoring::Description::export` | `gc_authoring_description_export` | content | src/authoring.rs#505 |
| function `authoring::Description::unchecked` | `gc_authoring_description_unchecked` | content | src/authoring.rs#515 |
| function `authoring::Description::digest_without_names` | `gc_authoring_description_digest_without_names` | content | src/authoring.rs#524 |
| function `authoring::Description::check_command_value` | `gc_authoring_description_check_command_value` | content | src/authoring/command_value.rs#42 |
| struct `Content` · impl Clone, Default | `GcContent` | content | src/content.rs#11 |
| function `Content::seed_duplicate_resolutions` | `gc_content_seed_duplicate_resolutions` | content | src/content.rs#36 |
| function `Content::world_constructions` | `gc_content_world_constructions` | content | src/content.rs#42 |
| function `Content::add` | `gc_content_add` | content | src/content.rs#46 |
| function `Content::each` | `gc_content_each` | content | src/content.rs#53 |
| function `Content::add_seeded` | `gc_content_add_seeded` | content | src/content.rs#71 |
| struct `ContentWork` (setups, makers, resolutions, decoded, hashed, encoded) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcContentWork` | content | src/content.rs#79 |
| function `Registration::computed` | `gc_registration_computed` | content | src/content.rs#270 |
| function `Registration::supplied` | `gc_registration_supplied` | content | src/content.rs#285 |
| function `Registration::content_seeded` | `gc_registration_content_seeded` | content | src/content.rs#367 |
| function `Sim::content` | `gc_sim_content` | content | src/content.rs#522 |
| function `Sim::content_work` | `gc_sim_content_work` | content | src/content.rs#592 |
| struct `authoring::LookBake` · impl Clone, Copy, TrivialClone | `GcAuthoringLookBake` | content | src/look_read.rs#6 |
| function `authoring::LookBake::new` | `gc_authoring_look_bake_new` | content | src/look_read.rs#14 |
| function `authoring::LookBake::description` | `gc_authoring_look_bake_description` | content | src/look_read.rs#24 |
| function `authoring::look_bake` | `gc_authoring_look_bake` | content | src/look_read.rs#29 |
| function `GlobalOut::look_row` | `gc_global_out_look_row` | content | src/look_read.rs#80 |
| function `Out::look_row` | `gc_out_look_row` | content | src/look_read.rs#97 |
| function `ViewTick::look_row` | `gc_view_tick_look_row` | content | src/look_read.rs#103 |
| struct `LookRows` · impl Clone, Default | `GcLookRows` | content | src/look_rows.rs#11 |
| function `LookRows::work` | `gc_look_rows_work` | content | src/look_rows.rs#27 |
| function `LookRows::set` | `gc_look_rows_set` | content | src/look_rows.rs#32 |
| function `Sim::lend_look_rows` | `gc_sim_lend_look_rows` | content | src/look_rows.rs#76 |
| struct `LookPart` | `GcLookPart` | content | src/look_rows.rs#112 |
| function `LookPart::decode` | `gc_look_part_decode` | content | src/look_rows.rs#169 |
| function `LookPart::digest` | `gc_look_part_digest` | content | src/look_rows.rs#173 |
| function `LookPart::read` | `gc_look_part_read` | content | src/look_rows.rs#181 |
| struct `WorldInstance` · impl Clone, Debug, PartialEq | `GcWorldInstance` | reads | src/read.rs#46 |
| struct `Read` · impl Clone, Copy, TrivialClone | `GcRead` | reads | src/read.rs#84 |
| function `Read::get` | `gc_read_get` | reads | src/read.rs#109 |
| function `Read::require` | `gc_read_require` | reads | src/read.rs#116 |
| function `Read::query` | `gc_read_query` | reads | src/read.rs#123 |
| function `Read::resource` | `gc_read_resource` | reads | src/read.rs#132 |
| function `Read::tick` | `gc_read_tick` | reads | src/read.rs#148 |
| function `Read::before` | `gc_read_before` | reads | src/read.rs#154 |
| function `Read::world_instance` | `gc_read_world_instance` | reads | src/read.rs#177 |
| function `Read::hz` | `gc_read_hz` | reads | src/read.rs#182 |
| function `Read::dt` | `gc_read_dt` | reads | src/read.rs#187 |
| function `Read::alive` | `gc_read_alive` | reads | src/read.rs#192 |
| function `Read::has` | `gc_read_has` | reads | src/read.rs#198 |
| function `Read::len` | `gc_read_len` | reads | src/read.rs#204 |
| function `Read::is_empty` | `gc_read_is_empty` | reads | src/read.rs#209 |
| function `Read::revision` | `gc_read_revision` | reads | src/read.rs#216 |
| function `Read::changed` | `gc_read_changed` | reads | src/read.rs#221 |
| function `Read::marked` | `gc_read_marked` | reads | src/read.rs#228 |
| function `Read::changed_pages` | `gc_read_changed_pages` | reads | src/read.rs#235 |
| function `Read::changed_subtrees` | `gc_read_changed_subtrees` | reads | src/read.rs#243 |
| function `Read::pages` | `gc_read_pages` | reads | src/read.rs#252 |
| enum `Dependency` &nbsp; Row (0, 1), Column (0), Resource (0), Look (0, 1), Life (0), Lives, Epoch (0), Tick, Revision, Reset, Before (0) | `GcDependency` | reads | src/read.rs#269 |
| enum `Owner` &nbsp; Entity (0), Instance (scope, key) · impl Clone, Debug, Eq, Ord, PartialEq, PartialOrd, StructuralPartialEq | `GcOwner` | looks | src/looks.rs#76 |
| function `Owner::ordered_ordinal` | `gc_owner_ordered_ordinal` | looks | src/looks.rs#89 |
| enum `Change` &nbsp; Added, Changed, Removed · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcChange` | looks | src/looks.rs#104 |
| struct `LookChange` · impl Clone, Copy, Debug, TrivialClone | `GcLookChange` | looks | src/looks.rs#117 |
| function `LookChange::owner` | `gc_look_change_owner` | looks | src/looks.rs#128 |
| function `LookChange::look` | `gc_look_change_look` | looks | src/looks.rs#134 |
| function `LookChange::change` | `gc_look_change_change` | looks | src/looks.rs#140 |
| function `LookChange::value` | `gc_look_change_value` | looks | src/looks.rs#148 |
| struct `Looks` · impl Clone, Default, PartialEq | `GcLooks` | looks | src/looks.rs#280 |
| function `Looks::serial` | `gc_looks_serial` | looks | src/looks.rs#378 |
| function `Looks::reset_serial` | `gc_looks_reset_serial` | looks | src/looks.rs#383 |
| function `Looks::starts_over` | `gc_looks_starts_over` | looks | src/looks.rs#389 |
| function `Looks::restart` | `gc_looks_restart` | looks | src/looks.rs#396 |
| function `Looks::changes` | `gc_looks_changes` | looks | src/looks.rs#404 |
| function `Looks::row` | `gc_looks_row` | looks | src/looks.rs#499 |
| function `Looks::get` | `gc_looks_get` | looks | src/looks.rs#504 |
| function `Looks::before` | `gc_looks_before` | looks | src/looks.rs#510 |
| function `Looks::instances` | `gc_looks_instances` | looks | src/looks.rs#515 |
| function `Looks::len` | `gc_looks_len` | looks | src/looks.rs#523 |
| function `Looks::is_empty` | `gc_looks_is_empty` | looks | src/looks.rs#527 |
| function `Looks::breaks` | `gc_looks_breaks` | looks | src/looks.rs#533 |
| function `Looks::searches` | `gc_looks_searches` | looks | src/looks.rs#539 |
| enum `Curve` &nbsp; Linear, EaseIn, EaseOut, EaseInOut, Step · impl Clone, Copy, Data, Debug, Default, Eq, Named, PartialEq, Printed, SavedField, StructuralPartialEq, TrivialClone | `GcCurve` | looks | src/looks.rs#965 |
| function `Curve::ease` | `gc_curve_ease` | looks | src/looks.rs#978 |
| struct `Phase` · impl Clone, Copy, Data, Debug, Default, Eq, Hash, Named, Ord, PartialEq, PartialOrd, SavedField, StructuralPartialEq, TrivialClone | `GcPhase` | looks | src/looks.rs#987 |
| assoc const `Phase::ZERO` | `GC_PHASE_ZERO` | looks | src/looks.rs#990 |
| function `Phase::from_bits` | `gc_phase_from_bits` | looks | src/looks.rs#992 |
| function `Phase::bits` | `gc_phase_bits` | looks | src/looks.rs#996 |
| function `Phase::as_f32` | `gc_phase_as_f32` | looks | src/looks.rs#1000 |
| trait `TrackValue` | `GcTrackValue (specialize)` | looks | src/looks.rs#1006 |
| function `TrackValue::is_finite` | `gc_track_value_is_finite` | looks | src/looks.rs#1008 |
| enum `TrackFault` &nbsp; FloatBoundary, ZeroDurationValue, NonFiniteTarget · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcTrackFault` | looks | src/looks.rs#1041 |
| struct `Track` (value, target, start, phase, ticks, curve) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq | `GcTrack` | looks | src/looks.rs#1051 |
| function `Track::constant` | `gc_track_constant` | looks | src/looks.rs#1063 |
| function `Track::ends` | `gc_track_ends` | looks | src/looks.rs#1075 |
| function `Track::deadline` | `gc_track_deadline` | looks | src/looks.rs#1085 |
| function `Track::at` | `gc_track_at` | looks | src/looks.rs#1091 |
| function `Track::at_fraction` | `gc_track_at_fraction` | looks | src/looks.rs#1096 |
| function `Track::at_seeded` | `gc_track_at_seeded` | looks | src/looks.rs#1103 |
| function `Track::retarget` | `gc_track_retarget` | looks | src/looks.rs#1169 |
| function `Track::retarget_seeded` | `gc_track_retarget_seeded` | looks | src/looks.rs#1176 |
| module `publish` | `gc_publish_*` | looks | src/publish.rs#1 |
| struct `Publication / publish::Publication` · impl Clone, Copy | `GcPublication` | looks | src/publish.rs#10 |
| function `Publication::named` | `gc_publication_named` | looks | src/publish.rs#22 |
| function `Publication::shape` | `gc_publication_shape` | looks | src/publish.rs#29 |
| struct `Publish / publish::Publish` · impl Clone, Debug, Eq, PartialEq | `GcPublish` | looks | src/publish.rs#50 |
| function `Publish::new` | `gc_publish_new` | looks | src/publish.rs#79 |
| function `Publish::name` | `gc_publish_name` | looks | src/publish.rs#90 |
| function `Publish::born` | `gc_publish_born` | looks | src/publish.rs#94 |
| function `Publish::bytes` | `gc_publish_bytes` | looks | src/publish.rs#98 |
| function `Publish::refusal` | `gc_publish_refusal` | looks | src/publish.rs#102 |
| struct `publish::PublicationRefusal` (0, 1, 2, 3) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcPublishPublicationRefusal` | looks | src/publish.rs#109 |
| function `publish::list` | `gc_publish_list` | looks | src/publish.rs#183 |
| function `Looks::publications` | `gc_looks_publications` | looks | src/publish.rs#190 |
| function `Looks::publication_changes` | `gc_looks_publication_changes` | looks | src/publish.rs#196 |
| function `Looks::has_publication` | `gc_looks_has_publication` | looks | src/publish.rs#203 |
| function `Looks::read_publication` | `gc_looks_read_publication` | looks | src/publish.rs#206 |
| function `Looks::publication` | `gc_looks_publication` | looks | src/publish.rs#223 |
| struct `publish::PublicationChange` · impl Clone | `GcPublishPublicationChange` | looks | src/publish.rs#241 |
| function `publish::PublicationChange::name` | `gc_publish_publication_change_name` | looks | src/publish.rs#247 |
| function `publish::PublicationChange::value` | `gc_publish_publication_change_value` | looks | src/publish.rs#251 |
| function `publish::PublicationChange::bytes` | `gc_publish_publication_change_bytes` | looks | src/publish.rs#255 |
| function `publish::PublicationChange::withdrawn` | `gc_publish_publication_change_withdrawn` | looks | src/publish.rs#259 |
| function `publish::PublicationChange::stated` | `gc_publish_publication_change_stated` | looks | src/publish.rs#263 |
| struct `publish::Names` · impl Clone, Default | `GcPublishNames` | looks | src/publish.rs#281 |
| function `publish::Names::get` | `gc_publish_names_get` | looks | src/publish/name_work.rs#62 |
| function `publish::Names::insert` | `gc_publish_names_insert` | looks | src/publish/name_work.rs#66 |
| function `publish::Names::remove` | `gc_publish_names_remove` | looks | src/publish/name_work.rs#73 |
| function `publish::Names::reserve` | `gc_publish_names_reserve` | looks | src/publish/name_work.rs#79 |
| function `publish::Names::work` | `gc_publish_names_work` | looks | src/publish/name_work.rs#88 |
| function `publish::Names::seed_linear_search` | `gc_publish_names_seed_linear_search` | looks | src/publish/name_work.rs#94 |
| function `publish::Names::seed_withdrawal_rebuild` | `gc_publish_names_seed_withdrawal_rebuild` | looks | src/publish/name_work.rs#100 |
| function `Looks::publication_name_work` | `gc_looks_publication_name_work` | looks | src/publish/name_work.rs#107 |
| function `Looks::seed_publication_name_work` | `gc_looks_seed_publication_name_work` | looks | src/publish/name_work.rs#114 |
| enum `Restart` &nbsp; Restore (0), AnotherHistory · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcRestart` | looks | src/restarts.rs#6 |
| struct `InputRecording` · impl Drop | `GcInputRecording` | queue | src/input_recording.rs#11 |
| function `InputRecording::is_attached` | `gc_input_recording_is_attached` | queue | src/input_recording.rs#23 |
| function `InputRecording::detach` | `gc_input_recording_detach` | queue | src/input_recording.rs#27 |
| function `InputRecording::attach` | `gc_input_recording_attach` | queue | src/input_recording.rs#40 |
| function `Sim::check_capsule_inputs` | `gc_sim_check_capsule_inputs` | queue | src/input_recording.rs#68 |
| function `Sim::record_capsule_inputs` | `gc_sim_record_capsule_inputs` | queue | src/input_recording.rs#75 |
| function `Sim::input` | `gc_sim_input` | queue | src/sim/inputs.rs#6 |
| function `Sim::set_args` | `gc_sim_set_args` | queue | src/sim/inputs.rs#57 |
| function `Sim::send` | `gc_sim_send` | queue | src/sim/inputs.rs#86 |
| function `Sim::is_paused` | `gc_sim_is_paused` | queue | src/sim/inputs.rs#95 |
| function `Sim::inject_input_fault` | `gc_sim_inject_input_fault` | queue | src/sim/inputs.rs#106 |
| function `Sim::record_inputs` | `gc_sim_record_inputs` | queue | src/sim/inputs.rs#116 |
| function `Sim::input_cursor` | `gc_sim_input_cursor` | queue | src/sim/inputs.rs#149 |
| function `Sim::input_log_usage` | `gc_sim_input_log_usage` | queue | src/sim/inputs.rs#155 |
| function `Sim::inputs_queued` | `gc_sim_inputs_queued` | queue | src/sim/inputs.rs#161 |
| function `Sim::release_inputs` | `gc_sim_release_inputs` | queue | src/sim/inputs.rs#185 |
| struct `Settings` (reduced_motion, increased_contrast, dark, prove_present, prove_scratch) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcSettings` | frames | src/present.rs#46 |
| struct `PresentReport` (added, changed, removed, kept, scopes_rerun, scopes_always, outside_changed, outside_read) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcPresentReport` | frames | src/present.rs#60 |
| struct `PresentMismatch` (owner, look) · impl Clone, Debug, Display, Eq, PartialEq, StructuralPartialEq | `GcPresentMismatch` | frames | src/present.rs#78 |
| enum `PresentSeed` &nbsp; KeepStaged, AssumeSameKeys, PrejudgeAnyRow, WalkEveryMark, ForgetPendingCleanup, WrongMembers, KeepSpares, BulkRetirement · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcPresentSeed` | frames | src/present.rs#99 |
| struct `Instance` | `GcInstance` | frames | src/present.rs#299 |
| function `Instance::look` | `gc_instance_look` | frames | src/present.rs#311 |
| struct `GlobalOut` | `GcGlobalOut` | frames | src/present.rs#318 |
| function `GlobalOut::look` | `gc_global_out_look` | frames | src/present.rs#332 |
| function `GlobalOut::instance` | `gc_global_out_instance` | frames | src/present.rs#343 |
| function `GlobalOut::resource` | `gc_global_out_resource` | frames | src/present.rs#353 |
| struct `Out` | `GcOut` | frames | src/present.rs#360 |
| function `Out::instance` | `gc_out_instance` | frames | src/present.rs#367 |
| function `Out::resource` | `gc_out_resource` | frames | src/present.rs#373 |
| function `Out::look` | `gc_out_look` | frames | src/present.rs#378 |
| struct `Present` | `GcPresent` | frames | src/present.rs#389 |
| function `Present::each` | `gc_present_each` | frames | src/present.rs#550 |
| function `Present::each_always` | `gc_present_each_always` | frames | src/present.rs#556 |
| function `Present::global` | `gc_present_global` | frames | src/present.rs#566 |
| function `Sim::seed_present` | `gc_sim_seed_present` | frames | src/present/scopes.rs#378 |
| function `Read::shared_fold` | `gc_read_shared_fold` | frames | src/present/shared.rs#8 |
| struct `Checkpoint` | `GcCheckpoint` | history | src/checkpoints.rs#32 |
| function `Checkpoint::release_inputs` | `gc_checkpoint_release_inputs` | history | src/checkpoints.rs#46 |
| function `Checkpoint::input_log_usage` | `gc_checkpoint_input_log_usage` | history | src/checkpoints.rs#51 |
| function `Checkpoint::tick` | `gc_checkpoint_tick` | history | src/checkpoints.rs#55 |
| function `Checkpoint::open` | `gc_checkpoint_open` | history | src/checkpoints.rs#61 |
| function `Sim::checkpoint` | `gc_sim_checkpoint` | history | src/checkpoints.rs#217 |
| function `Sim::restore` | `gc_sim_restore` | history | src/checkpoints.rs#234 |
| function `Sim::fork` | `gc_sim_fork` | history | src/checkpoints.rs#272 |
| trait `Game` | `GcGame (specialize)` | history | src/sim.rs#29 |
| assoc type `Game::Args` | `gc_game_Args` | history | src/sim.rs#31 |
| function `Game::registration` | `gc_game_registration` | history | src/sim.rs#33 |
| function `Game::finalize_description` | `gc_game_finalize_description` | history | src/sim.rs#36 |
| function `Game::look_bake` | `gc_game_look_bake` | history | src/sim.rs#38 |
| function `Game::setup` | `gc_game_setup` | history | src/sim.rs#42 |
| function `Game::tick` | `gc_game_tick` | history | src/sim.rs#44 |
| function `Game::present` | `gc_game_present` | history | src/sim.rs#47 |
| function `Game::view` | `gc_game_view` | history | src/sim.rs#49 |
| struct `Sim` | `GcSim` | history | src/sim.rs#140 |
| function `Sim::registered_name` | `gc_sim_registered_name` | history | src/sim.rs#208 |
| function `Sim::describe` | `gc_sim_describe` | history | src/sim.rs#213 |
| function `Sim::new` | `gc_sim_new` | history | src/sim.rs#257 |
| function `Sim::new_with` | `gc_sim_new_with` | history | src/sim.rs#263 |
| function `Sim::input_work` | `gc_sim_input_work` | history | src/sim.rs#394 |
| function `Sim::step` | `gc_sim_step` | history | src/sim.rs#473 |
| function `Sim::advance` | `gc_sim_advance` | history | src/sim.rs#535 |
| function `Sim::advance_with` | `gc_sim_advance_with` | history | src/sim.rs#546 |
| function `Sim::advance_views` | `gc_sim_advance_views` | history | src/sim.rs#557 |
| function `Sim::tick` | `gc_sim_tick` | history | src/sim.rs#634 |
| function `Sim::lifetime` | `gc_sim_lifetime` | history | src/sim.rs#639 |
| function `Sim::world` | `gc_sim_world` | history | src/sim.rs#647 |
| function `Sim::edit` | `gc_sim_edit` | history | src/sim.rs#654 |
| function `Sim::rebuild_derived` | `gc_sim_rebuild_derived` | history | src/sim.rs#668 |
| function `Sim::confirmed_through` | `gc_sim_confirmed_through` | history | src/sim.rs#689 |
| function `Sim::hold_confirmation` | `gc_sim_hold_confirmation` | history | src/sim.rs#696 |
| function `Sim::confirm` | `gc_sim_confirm` | history | src/sim.rs#701 |
| function `Sim::deliver` | `gc_sim_deliver` | history | src/sim.rs#715 |
| function `Sim::discard_confirmed` | `gc_sim_discard_confirmed` | history | src/sim.rs#767 |
| function `Sim::emitted_digest` | `gc_sim_emitted_digest` | history | src/sim.rs#775 |
| function `Sim::pending_cues` | `gc_sim_pending_cues` | history | src/sim.rs#782 |
| function `Sim::counters` | `gc_sim_counters` | history | src/sim.rs#788 |
| function `Sim::pages_copied` | `gc_sim_pages_copied` | history | src/sim.rs#793 |
| function `Sim::reset_counters` | `gc_sim_reset_counters` | history | src/sim.rs#797 |
| function `Sim::column_stats` | `gc_sim_column_stats` | history | src/sim.rs#805 |
| function `Sim::present_work` | `gc_sim_present_work` | history | src/sim.rs#811 |
| function `Sim::inject_present` | `gc_sim_inject_present` | history | src/sim.rs#818 |
| function `Sim::hier_work` | `gc_sim_hier_work` | history | src/sim.rs#825 |
| function `Sim::inject` | `gc_sim_inject` | history | src/sim.rs#832 |
| function `Sim::inject_hier` | `gc_sim_inject_hier` | history | src/sim.rs#839 |
| function `Sim::inject_unsound` | `gc_sim_inject_unsound` | history | src/sim.rs#852 |
| struct `CopyAudit` (columns, findings) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcCopyAudit` | history | src/sim/types.rs#9 |
| enum `CopyFinding` &nbsp; HighCopyAmplification (component, bytes_copied, projected_64_row_bytes, amplification), SparseColumn (component, live_rows, allocated_pages, occupancy, row_bytes) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcCopyFinding` | history | src/sim/types.rs#16 |
| struct `Identity` (logic, content) · impl Clone, Copy, Data, Debug, Default, Eq, Named, PartialEq, SavedField, StructuralPartialEq, TrivialClone | `GcIdentity` | history | src/sim/types.rs#41 |
| struct `Description` (arguments, columns, resources, content, input_shapes, chance, tick_rate) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcDescription` | history | src/sim/types.rs#48 |
| struct `Lifetime` · impl Clone, Debug, PartialEq | `GcLifetime` | history | src/sim/types.rs#62 |
| struct `ForkBudget` (ticks, bytes) · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcForkBudget` | history | src/sim/types.rs#84 |
| struct `ForkRefused` (capability, bytes, budget) · impl Clone, Debug, Display, Eq, PartialEq, StructuralPartialEq | `GcForkRefused` | history | src/sim/types.rs#94 |
| enum `Refused` &nbsp; Content (0), PressLimit (player, action), InputBeforeNow (at, now), RestoreConfirmed (checkpoint, confirmed), RestoreOtherHistory, RestoreOtherRecording, ConfirmAhead (through, now), DeliveryOtherHistory, Arguments (0) · impl Clone, Debug, Display, Eq, Error, PartialEq, StructuralPartialEq | `GcRefused` | history | src/sim/types.rs#114 |
| function `Sim::advance_around` | `gc_sim_advance_around` | views | src/around.rs#14 |
| function `Sim::copy_audit` | `gc_sim_copy_audit` | views | src/sim/presentation.rs#5 |
| function `Sim::present` | `gc_sim_present` | views | src/sim/presentation.rs#41 |
| function `Sim::present_all` | `gc_sim_present_all` | views | src/sim/presentation.rs#71 |
| function `Sim::view` | `gc_sim_view` | views | src/sim/presentation.rs#114 |
| function `Sim::prepare_view` | `gc_sim_prepare_view` | views | src/sim/presentation.rs#121 |
| function `Sim::looks` | `gc_sim_looks` | views | src/sim/presentation.rs#148 |
| struct `Size` (width, height) · impl Clone, Copy, Debug, Default, PartialEq, StructuralPartialEq, TrivialClone | `GcSize` | views | src/view.rs#17 |
| struct `Rect` (x, y, width, height) · impl Clone, Copy, Debug, Default, PartialEq, StructuralPartialEq, TrivialClone | `GcRect` | views | src/view.rs#24 |
| struct `Insets` (top, right, bottom, left) · impl Clone, Copy, Debug, Default, PartialEq, StructuralPartialEq, TrivialClone | `GcInsets` | views | src/view.rs#33 |
| enum `Lens` &nbsp; Orthographic (height, shift), Perspective (fov_y, near, shift) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcLens` | views | src/view.rs#58 |
| function `Lens::orthographic` | `gc_lens_orthographic` | views | src/view.rs#70 |
| function `Lens::perspective` | `gc_lens_perspective` | views | src/view.rs#79 |
| function `Lens::with_shift` | `gc_lens_with_shift` | views | src/view.rs#87 |
| function `Lens::validate` | `gc_lens_validate` | views | src/view.rs#100 |
| function `Lens::shift` | `gc_lens_shift` | views | src/view.rs#132 |
| struct `Camera` (pose, lens) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcCamera` | views | src/view.rs#159 |
| function `Camera::new` | `gc_camera_new` | views | src/view.rs#166 |
| struct `RigTick` (tick, size, safe, settings) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcRigTick` | views | src/view.rs#175 |
| function `RigTick::new` | `gc_rig_tick_new` | views | src/view.rs#184 |
| struct `Shot` (camera, cut, moving) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcShot` | views | src/view.rs#197 |
| function `Shot::new` | `gc_shot_new` | views | src/view.rs#207 |
| trait `Rig` | `GcRig (specialize)` | views | src/view.rs#228 |
| function `Rig::step` | `gc_rig_step` | views | src/view.rs#230 |
| function `Rig::reframe` | `gc_rig_reframe` | views | src/view.rs#234 |
| function `Rig::reframe_shot` | `gc_rig_reframe_shot` | views | src/view.rs#239 |
| function `Rig::cut` | `gc_rig_cut` | views | src/view.rs#246 |
| function `Rig::clone_rig` | `gc_rig_clone_rig` | views | src/view.rs#248 |
| struct `KeptView` · impl Clone, Default | `GcKeptView` | views | src/view.rs#332 |
| function `KeptView::transfer` | `gc_kept_view_transfer` | views | src/view.rs#352 |
| struct `ViewId` (0) · impl Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, StructuralPartialEq, TrivialClone | `GcViewId` | views | src/view.rs#381 |
| struct `View` · impl Default | `GcView` | views | src/view.rs#386 |
| function `View::lit` | `gc_view_lit` | views | src/view.rs#408 |
| function `View::linear_scene` | `gc_view_linear_scene` | views | src/view.rs#418 |
| function `View::check_scene` | `gc_view_check_scene` | views | src/view.rs#424 |
| function `View::new` | `gc_view_new` | views | src/view.rs#431 |
| function `View::id` | `gc_view_id` | views | src/view.rs#445 |
| function `View::resize` | `gc_view_resize` | views | src/view.rs#451 |
| function `View::size_pixels` | `gc_view_size_pixels` | views | src/view.rs#458 |
| function `View::scale` | `gc_view_scale` | views | src/view.rs#464 |
| function `View::with_safe_area` | `gc_view_with_safe_area` | views | src/view.rs#468 |
| function `View::safe_area` | `gc_view_safe_area` | views | src/view.rs#474 |
| function `View::set_safe_area` | `gc_view_set_safe_area` | views | src/view.rs#479 |
| function `View::with_anchor` | `gc_view_with_anchor` | views | src/view.rs#484 |
| function `View::looks` | `gc_view_looks` | views | src/view.rs#491 |
| function `View::camera` | `gc_view_camera` | views | src/view.rs#496 |
| function `View::keep` | `gc_view_keep` | views | src/view.rs#505 |
| function `View::put_back` | `gc_view_put_back` | views | src/view.rs#517 |
| function `View::rig_moving` | `gc_view_rig_moving` | views | src/view.rs#551 |
| function `View::presentation_generation` | `gc_view_presentation_generation` | views | src/view.rs#556 |
| function `View::cut_rig` | `gc_view_cut_rig` | views | src/view.rs#560 |
| struct `ViewReport` (added, changed, removed, kept) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcViewReport` | views | src/view.rs#744 |
| struct `ViewTick` | `GcViewTick` | views | src/view.rs#754 |
| function `ViewTick::size_points` | `gc_view_tick_size_points` | views | src/view.rs#767 |
| function `ViewTick::size_pixels` | `gc_view_tick_size_pixels` | views | src/view.rs#772 |
| function `ViewTick::scale` | `gc_view_tick_scale` | views | src/view.rs#777 |
| function `ViewTick::safe_area` | `gc_view_tick_safe_area` | views | src/view.rs#781 |
| function `ViewTick::anchor` | `gc_view_tick_anchor` | views | src/view.rs#786 |
| function `ViewTick::look` | `gc_view_tick_look` | views | src/view.rs#795 |
| function `ViewTick::instance` | `gc_view_tick_instance` | views | src/view.rs#800 |
| function `ViewTick::ordered_instance` | `gc_view_tick_ordered_instance` | views | src/view.rs#807 |
| function `ViewTick::rig` | `gc_view_tick_rig` | views | src/view.rs#816 |
| function `ViewTick::clear_rig` | `gc_view_tick_clear_rig` | views | src/view.rs#835 |
| function `ViewTick::cut_camera` | `gc_view_tick_cut_camera` | views | src/view.rs#841 |
| function `ViewTick::camera` | `gc_view_tick_camera` | views | src/view.rs#845 |
| enum `LoadError` &nbsp; Content (0), NotASave, Version (saved), Chance (saved, current), UnknownComponent (id), UnknownResource (id), DuplicateResource (id), ContentSection (id), UnknownCapability (name), DuplicateCapability (name), UnknownStorage (id, storage), ResourceClass (id, name, saved_content), Mismatch (what, saved, current), ContentMismatch (id, name, saved, current), Registration (0), Decode (0), Links (entity, rule) · impl Clone, Debug, Display, Eq, Error, From, PartialEq, StructuralPartialEq | `GcLoadError` | saves | src/save.rs#43 |
| struct `SaveHeader` (identity, content, description, tick, seed, arguments) · impl Clone, Debug, PartialEq, StructuralPartialEq | `GcSaveHeader` | saves | src/save.rs#130 |
| function `Sim::identity_of` | `gc_sim_identity_of` | saves | src/save.rs#377 |
| function `Sim::inspect` | `gc_sim_inspect` | saves | src/save.rs#382 |
| function `Sim::inspect_capsule` | `gc_sim_inspect_capsule` | saves | src/save.rs#387 |
| function `Sim::hash` | `gc_sim_hash` | saves | src/save.rs#499 |
| function `Sim::hash_uncached` | `gc_sim_hash_uncached` | saves | src/save.rs#505 |
| function `Sim::save` | `gc_sim_save` | saves | src/save.rs#511 |
| function `Sim::save_uncompressed` | `gc_sim_save_uncompressed` | saves | src/save.rs#519 |
| function `Sim::load` | `gc_sim_load` | saves | src/save.rs#647 |
| function `Sim::load_seeded` | `gc_sim_load_seeded` | saves | src/save.rs#654 |
| function `Sim::load_hier_seeded` | `gc_sim_load_hier_seeded` | saves | src/save.rs#662 |
| function `Sim::load_with` | `gc_sim_load_with` | saves | src/save.rs#671 |
| function `assemble_autosave` | `gc_assemble_autosave` | saves | src/save.rs#926 |
| function `compact_save` | `gc_compact_save` | saves | src/save.rs#940 |
| struct `AdoptRefusal` (reason, saved_identity, identity_changed) · impl Clone, Debug, Display, Eq, PartialEq, StructuralPartialEq | `GcAdoptRefusal` | saves | src/save/adopt.rs#9 |
| enum `AdoptOutcome` &nbsp; Continued, Restored (0), Restarted (0) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcAdoptOutcome` | saves | src/save/adopt.rs#23 |
| function `AdoptOutcome::as_str` | `gc_adopt_outcome_as_str` | saves | src/save/adopt.rs#34 |
| function `AdoptOutcome::refusal` | `gc_adopt_outcome_refusal` | saves | src/save/adopt.rs#43 |
| function `AdoptOutcome::report` | `gc_adopt_outcome_report` | saves | src/save/adopt.rs#51 |
| function `Sim::adopt_save` | `gc_sim_adopt_save` | saves | src/save/adopt.rs#99 |
| function `Registration::continues` | `gc_registration_continues` | saves | src/save/migration.rs#99 |
| function `Registration::continues_chain` | `gc_registration_continues_chain` | saves | src/save/migration.rs#130 |
| function `Registration::accepts_identity` | `gc_registration_accepts_identity` | saves | src/save/migration.rs#265 |
| function `Registration::continued_identities` | `gc_registration_continued_identities` | saves | src/save/migration.rs#276 |
| function `Registration::continuation_target` | `gc_registration_continuation_target` | saves | src/save/migration.rs#284 |
| function `Registration::migration_seeded` | `gc_registration_migration_seeded` | saves | src/save/migration.rs#298 |
| function `Sim::identity_acceptance` | `gc_sim_identity_acceptance` | saves | src/save/migration.rs#312 |
| function `Sim::accepts_identity` | `gc_sim_accepts_identity` | saves | src/save/migration.rs#321 |
| function `Sim::load_migration_work` | `gc_sim_load_migration_work` | saves | src/save/migration.rs#330 |
| function `Sim::load_reported` | `gc_sim_load_reported` | saves | src/save/migration.rs#350 |
| function `Sim::load_reported_with` | `gc_sim_load_reported_with` | saves | src/save/migration.rs#354 |
| enum `AutosaveError` &nbsp; Store (0), Decode (0), Corrupt (0), NoCommittedRoot, InvalidPrefix, StaleHistory · impl Clone, Debug, Display, Eq, Error, From, PartialEq, StructuralPartialEq | `GcAutosaveError` | archives | src/save/autosave.rs#29 |
| struct `AutosaveDelta` · impl Clone, Debug | `GcAutosaveDelta` | archives | src/save/autosave.rs#114 |
| function `AutosaveDelta::captured_revision` | `gc_autosave_delta_captured_revision` | archives | src/save/autosave.rs#145 |
| function `AutosaveDelta::spans_encoded` | `gc_autosave_delta_spans_encoded` | archives | src/save/autosave.rs#149 |
| function `AutosaveDelta::rows_encoded` | `gc_autosave_delta_rows_encoded` | archives | src/save/autosave.rs#153 |
| struct `AutosaveStats` (generation, attempt, spans_encoded, rows_encoded, compacted_spans, delta_bytes, root_bytes, puts, reclaimed_blobs) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcAutosaveStats` | archives | src/save/autosave.rs#160 |
| struct `AutosaveTracker` | `GcAutosaveTracker` | archives | src/save/autosave.rs#174 |
| function `AutosaveTracker::new` | `gc_autosave_tracker_new` | archives | src/save/autosave.rs#188 |
| function `AutosaveTracker::open` | `gc_autosave_tracker_open` | archives | src/save/autosave.rs#207 |
| function `AutosaveTracker::adopt_loaded_sim` | `gc_autosave_tracker_adopt_loaded_sim` | archives | src/save/autosave.rs#219 |
| function `AutosaveTracker::invalidate_history` | `gc_autosave_tracker_invalidate_history` | archives | src/save/autosave.rs#254 |
| function `AutosaveTracker::is_uncertain` | `gc_autosave_tracker_is_uncertain` | archives | src/save/autosave.rs#259 |
| function `AutosaveTracker::reclaim_owed` | `gc_autosave_tracker_reclaim_owed` | archives | src/save/autosave.rs#263 |
| function `AutosaveTracker::capture_delta` | `gc_autosave_tracker_capture_delta` | archives | src/save/autosave.rs#318 |
| function `AutosaveTracker::commit` | `gc_autosave_tracker_commit` | archives | src/save/autosave.rs#531 |
| struct `FrozenSnapshot` · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcFrozenSnapshot` | archives | src/save/frozen.rs#98 |
| function `FrozenSnapshot::identity` | `gc_frozen_snapshot_identity` | archives | src/save/frozen.rs#106 |
| function `FrozenSnapshot::tick` | `gc_frozen_snapshot_tick` | archives | src/save/frozen.rs#110 |
| function `FrozenSnapshot::uncompressed_bytes` | `gc_frozen_snapshot_uncompressed_bytes` | archives | src/save/frozen.rs#115 |
| function `FrozenSnapshot::supplied_content` | `gc_frozen_snapshot_supplied_content` | archives | src/save/frozen.rs#120 |
| function `FrozenSnapshot::to_save_bytes` | `gc_frozen_snapshot_to_save_bytes` | archives | src/save/frozen.rs#125 |
| function `FrozenSnapshot::open` | `gc_frozen_snapshot_open` | archives | src/save/frozen.rs#132 |
| function `FrozenSnapshot::open_with_content` | `gc_frozen_snapshot_open_with_content` | archives | src/save/frozen.rs#147 |
| function `Sim::freeze` | `gc_sim_freeze` | archives | src/save/frozen.rs#163 |
| function `Sim::freeze_with_content` | `gc_sim_freeze_with_content` | archives | src/save/frozen.rs#173 |
| struct `SaverStatus` (last_committed_tick, pending, last_error) · impl Clone, Debug, Default, Eq, PartialEq, StructuralPartialEq | `GcSaverStatus` | archives | src/save/frozen.rs#186 |
| struct `BackgroundSaver` · impl Drop | `GcBackgroundSaver` | archives | src/save/frozen.rs#233 |
| function `BackgroundSaver::spawn` | `gc_background_saver_spawn` | archives | src/save/frozen.rs#241 |
| function `BackgroundSaver::submit_keep` | `gc_background_saver_submit_keep` | archives | src/save/frozen.rs#311 |
| function `BackgroundSaver::submit_put_raw` | `gc_background_saver_submit_put_raw` | archives | src/save/frozen.rs#331 |
| function `BackgroundSaver::submit_update` | `gc_background_saver_submit_update` | archives | src/save/frozen.rs#343 |
| function `BackgroundSaver::submit_drop` | `gc_background_saver_submit_drop` | archives | src/save/frozen.rs#360 |
| function `BackgroundSaver::poll_status` | `gc_background_saver_poll_status` | archives | src/save/frozen.rs#368 |
| function `BackgroundSaver::flush` | `gc_background_saver_flush` | archives | src/save/frozen.rs#384 |
| enum `Section` &nbsp; Identity, Schema, Clock, Arguments, ContentArguments, Allocator, Component (0), Resource (0), Input, Messages, Cues, Emitted, Capability (0) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcSection` | tools | src/diff.rs#12 |
| struct `Difference` (section, entity, field, a, b) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcDifference` | tools | src/diff.rs#38 |
| function `Difference::at` | `gc_difference_at` | tools | src/diff.rs#52 |
| function `Difference::describe` | `gc_difference_describe` | tools | src/diff.rs#80 |
| function `first_difference` | `gc_first_difference` | tools | src/diff.rs#415 |
| function `first_difference_shallow` | `gc_first_difference_shallow` | tools | src/diff.rs#421 |
| function `Sim::first_difference` | `gc_sim_first_difference` | tools | src/diff.rs#427 |
| function `Sim::first_difference_except` | `gc_sim_first_difference_except` | tools | src/diff.rs#433 |
| struct `Script` (events, ticks) · impl Clone, Debug, Default | `GcScript` | tools | src/order.rs#6 |
| struct `OrderDependence` (tick, difference) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcOrderDependence` | tools | src/order.rs#13 |
| function `Sim::permuted` | `gc_sim_permuted` | tools | src/order.rs#23 |
| function `first_order_dependence` | `gc_first_order_dependence` | tools | src/order.rs#33 |
| enum `WarningKind` &nbsp; Tie, ResourceWhole, HeldOnly, PresentOutside · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcWarningKind` | tools | src/warn.rs#7 |
| struct `Warning` (kind, at, name, count, text) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcWarning` | tools | src/warn.rs#16 |
| function `Sim::warnings` | `gc_sim_warnings` | tools | src/warn.rs#49 |
| struct `WatchId` · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcWatchId` | tools | src/watch.rs#71 |
| struct `RowChange` (tick, how, before, after, at) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcRowChange` | tools | src/watch.rs#76 |
| function `Sim::watch` | `gc_sim_watch` | tools | src/watch.rs#178 |
| function `Sim::unwatch` | `gc_sim_unwatch` | tools | src/watch.rs#243 |
| function `Sim::watched` | `gc_sim_watched` | tools | src/watch.rs#257 |
| struct `Marked` (name, rows, entities) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcMarked` | tools | src/why.rs#12 |
| struct `Waiting` (unconfirmed, untaken) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcWaiting` | tools | src/why.rs#23 |
| struct `Running` (owner, look, ends) · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcRunning` | tools | src/why.rs#32 |
| struct `Awake` (marked, input, messages, cues, tracks, arguments) · impl Clone, Debug, Default, Eq, PartialEq, StructuralPartialEq | `GcAwake` | tools | src/why.rs#43 |
| function `Awake::is_empty` | `gc_awake_is_empty` | tools | src/why.rs#59 |
| function `Sim::why_awake` | `gc_sim_why_awake` | tools | src/why.rs#71 |
| constant `TRACK_WGSL` | `GC_TRACK_WGSL` | integration | src/lib.rs#231 |
| struct `Tick` (0) · impl Clone, Copy, Data, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, SavedField, StructuralPartialEq, TrivialClone | `GcTick` | integration | src/lib.rs#304 |
| struct `Player` (0) · impl Clone, Copy, Data, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, SavedField, StructuralPartialEq, TrivialClone | `GcPlayer` | integration | src/lib.rs#310 |

### External re-exports

The provider retains its implementation and lifetime rules. Core uses a
local value projection for Entity until the store joins. Names below are
local K binding names, including the two separate Data namespaces.

| Public path | Provider | K binding |
|---|---|---|
| `Bundle` | `exact_game_store::Bundle` | `GcBundle` |
| `Class` | `exact_game_store::Class` | `GcClass` |
| `ColumnStats` | `exact_game_store::ColumnStats` | `GcColumnStats` |
| `Component` | `exact_game_store::Component` | `GcComponent` |
| `Counters` | `exact_game_store::Counters` | `GcCounters` |
| `Data` | `exact_game_data::Data` | `GcData` |
| `Data` | `exact_game_derive::Data` | `gc_derive_data` |
| `Dense` | `exact_game_store::Dense` | `GcDense` |
| `Entity` | `exact_game_store::Entity` | `GcEntity` |
| `Fault` | `exact_game_store::Fault` | `GcFault` |
| `Fetch` | `exact_game_store::Fetch` | `GcFetch` |
| `How` | `exact_game_store::How` | `GcHow` |
| `Iter` | `exact_game_store::Iter` | `GcIter` |
| `Key` | `exact_game_store::Key` | `GcKey` |
| `Kind` | `exact_game_store::Kind` | `GcKind` |
| `ListId` | `exact_game_store::ListId` | `GcListId` |
| `Listed` | `exact_game_store::Listed` | `GcListed` |
| `Mut` | `exact_game_store::Mut` | `GcMut` |
| `OtherRows` | `exact_game_store::OtherRows` | `GcOtherRows` |
| `Page` | `exact_game_store::Page` | `GcPage` |
| `PagedDifference` | `exact_game_store::PagedDifference` | `GcPagedDifference` |
| `PagedMut` | `exact_game_store::PagedMut` | `GcPagedMut` |
| `PagedPage` | `exact_game_store::PagedPage` | `GcPagedPage` |
| `PagedVec` | `exact_game_store::PagedVec` | `GcPagedVec` |
| `Pages` | `exact_game_store::Pages` | `GcPages` |
| `PresentFault` | `exact_game_store::PresentFault` | `GcPresentFault` |
| `PresentWork` | `exact_game_store::PresentWork` | `GcPresentWork` |
| `Query` | `exact_game_store::Query` | `GcQuery` |
| `Reads` | `exact_game_store::Reads` | `GcReads` |
| `Ref` | `exact_game_store::Ref` | `GcRef` |
| `Revision` | `exact_game_store::Revision` | `GcRevision` |
| `Rounded` | `exact_game_store::Rounded` | `GcRounded` |
| `Rows` | `exact_game_store::Rows` | `GcRows` |
| `RowsOwned` | `exact_game_store::RowsOwned` | `GcRowsOwned` |
| `Run` | `exact_game_store::Run` | `GcRun` |
| `Stored` | `exact_game_store::Stored` | `GcStored` |
| `Term` | `exact_game_store::Term` | `GcTerm` |
| `authored` | `exact_game_data::authored` | `gc_authored` |
| `authoring::LookKind` | `exact_game_data::LookKind` | `GcAuthoringLookKind` |
| `authoring::Row` | `exact_game_data::Row` | `GcAuthoringRow` |
| `authoring::TableKind` | `exact_game_data::TableKind` | `GcAuthoringTableKind` |
| `authoring::TableRow` | `exact_game_data::TableRow` | `GcAuthoringTableRow` |
| `components` | `exact_game_derive::components` | `gc_components` |
| `data` | `exact_game_data` | `gc_data` |
| `development` | `exact_game_derive::development` | `gc_development` |
| `development::DevelopmentCommands` | `exact_game_data::DevelopmentCommands` | `GcDevelopmentDevelopmentCommands` |
| `development_commands` | `exact_game_derive::development_commands` | `gc_development_commands` |
| `development_only` | `exact_game_derive::development_only` | `gc_development_only` |
| `look_bytes` | `exact_game_derive::look_bytes` | `gc_look_bytes` |
| `math` | `exact_game_math` | `gc_math` |

### Example exports

| Rust | K | Writer |
|---|---|---|
| `dense_digest` | `gc_dense_digest` | world |
| `physics_baseline::run` | `gc_physics_baseline` | history |

## Reproduction

Run from this directory or pass the path to check.sh from elsewhere.
Set LASER and LASER_LEAN_CHECK to the installed compiler and checker.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable build directories.
The production build needs Python, Clang and wasm-ld and reads no Rust
tree. Full checks also need RUST_TREE pointing to the Exact3 checkout,
its offline Cargo dependencies, the workspace toolchain, Node and the
pinned Bun 1.4.5 on PATH or under ~/.bun-1.4.5/bin. The coordinator
supplies KPORT with both pins. Outside that environment set K_PIN
(or LASER_PIN or COMPILER_PIN) and EXACT3_PIN. Without a
compiler revision the evidence records the binary digest.

```bash
./check.sh build
./check.sh
./check.sh bench
```

[Group assignments](GROUPS.tsv) and the [plan](PLAN.md) fix the source
order. The check builds the joined production library on native64 and
wasm32 and runs each landed group's check in its own directory. Each
group maintains a separate ledger. [Lead notes](LEAD-NOTES.md) record
integration decisions. The full check writes [evidence.json](evidence.json)
after all checks succeed. The bench command measures a million growth
rolls independently. The following steps cover the finished base slice.

1. Harvest the three call boundaries during the default core test suite
   in a private copy. Logs identify the test thread. Preserve its order
   in order.json. Intern repeated calls to the pure kernels by exact
   input bytes. Ignored Rust cases stay ignored.
2. Link the original release library, include the original crate-private
   codec by path and record Rust answers in vectors.bin and reference.txt.
   Boundary and seeded inputs supplement the harvested inputs. Rebuild
   these large vectors on each run. [The retained subset](oracle/base/samples.txt)
   contains every Garden call in order plus 166 codec cases. The check
   compares it against fresh Rust output before writing evidence.
   The K replay drivers under
   oracle/base compare statuses, offsets, lengths, key words and values
   including each published byte. The largest laser test fills a local
   byte arena and lends its initialized slice to the same decoder.
   See [research](research.md).
3. Run the separate ownership, negative and previously restated tests,
   reject each mutation with a test failure, and verify both library
   targets and the native test join with Lean. Runtime checks stay enabled
   for residual sites.
4. Build and link the native K library. Compare the supplementary Rust
   record, then apply [the adapter](oracle/adapter) to another scratch
   copy and run core and Drift tests. The adapter checks Rust test source
   identity. Finally run the Wasm library on every vector.

The [native generator](oracle/base/generated.rs) compares seeded
UTF-8 admission, name words and draws, compressed blocks, decoded
bytes and refusal offsets. It checks the raw codec and append
operation separately and verifies the writer prefix. The three
generated populations each contain 1,048,576 cases. They are
supplementary to the three-arm and Wasm counts.

The [adapter audit](oracle/adapter/bypass.py) compiles a separate
test executable against the same native archive. Each lead binding
records the first test to reach it. A second executable preserves
the packed queue and staging controls alongside both live owners.
The audit runs the first test or a dedicated observer again with
an early error on the first invocation of
the binding, requires the omission marker and a failed test, and
records the test name. Any unexercised binding fails the audit.
The full Cargo suites use uninstrumented bindings. The
[Delivery audit](oracle/adapter/delivery.sh) then uses the same
joined archive in a separate target with Delivery's probes and
skip controls. It restores the private exposures after the run.

The 11,237 lines of oracle/base code and 2,092 lines of oracle/adapter
code are scaffolding, excluded from Rust coverage. Of the latter, 1,235
lines bridge Rust calls, 108 exercise the adapter and 749 prepare
and run the overlay and bypass checks.
Another 933 lines in oracle/ build and diagnose the join, probe imports,
verify the tools and count scaffolding. The 175 lines in oracle/ledger.py
validate group coverage against receipts and print a new aggregate CSV.
The combined check emits coverage.csv in its output directory. The
root coverage.csv contains the 12 untouched Tools and Integration
assignments. Refresh it with `python3 oracle/ledger.py --groups --pending`
after a new group lands. Both the join and the aggregate derive the
inventory from PLAN.md. Each group maintains its own rows. Pass --groups
to report individual receipts. The command identifies each group
awaiting a matching aggregate receipt and prints its compiler pin to
standard error. Exact3 must match throughout. During the rollout,
this individual summary accepts
the last combined pin, Update 2 (378c10b8), Update 3 (2f0700f0),
Update 4 (9d7587d8), Update 5 (91ed8193), Update 6 (335a4d45)
and the active pin. Before the root check writes a new receipt,
[the collector](oracle/base/receipts.py) requires a receipt for each
executed group with the same compiler and Exact3 revision. The
root check verifies the active compiler and checker before each
capture. The collector checks any reported tool digests both at
capture and before publication. The strict ledger then checks all receipt hashes against that run.
The combined output keeps fresh receipts under `receipts/<group>/`.
Use `python3 oracle/ledger.py --receipts "$out/receipts"` to verify
them against the combined record. The collector looks first in
the group's private build directory and otherwise accepts only a
receipt written by the group during that check. An older file in
the checkout cannot substitute for a missing result.
Run `python3 oracle/lines.py` to recount the lead scaffolding.
These counts exclude retained vectors, timing CSV files, vendored
dependencies, the root check.sh and generated build output.
