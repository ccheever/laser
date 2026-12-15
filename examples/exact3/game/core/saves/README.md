# exact-game-core saves

[PLAN](../PLAN.md) defines the aggregate build. The interface below reserves names
for the whole group. See [coverage.csv](coverage.csv) for implemented scope.
Names omit the gc_saves_ prefix on functions. Each loan ends on return. The
session supplies backing slices, keeps successful spans paired with their
storage, and discards unpublished scratch on refusal or trap. Only history
installs a candidate simulation and releases the previous capture.

| Rust surface | K counterpart or planned entry | Owner |
|---|---|---|
| LoadError, From DecodeError, Display, Error | GcLoadError, GcLoadFailure and decode detail | reader owns position, ids and text spans, host renders |
| Entry, shape, Parsed, read, read_registered | parse | saves owns checked ranges, storage tags, decompressed bytes and work |
| SaveHeader (identity, content, description, tick, seed, arguments) | GcSaveHeader | saves owns header and ordered entry ranges, schema supplies input shapes |
| Sim::identity_of | head | saves checks only the first 28 bytes |
| Sim::inspect, inspect_capsule | inspect | saves checks sections and policy, events decodes pending input |
| Sim::hash, hash_uncached | digest | saves folds roots in canonical order, store and resources own caches |
| Sim::save, save_uncompressed, save_retained | write | saves selects packing and emits sections, delivery owns block codec |
| Sim::load, load_with, load_calls | load | saves stages detached data, content supplies initialisers, history rebuilds |
| Sim::load_seeded, load_hier_seeded | load with test provider | world and tree own injected faults |
| assemble_autosave, compact_save | archive assembly, repack | archives owns durable graph and frozen operations |
| AutosaveDelta, AutosaveError, AutosaveStats, AutosaveTracker, FrozenSnapshot, BackgroundSaver, SaverStatus | archives group reexports | archives owns pins, queue and durable store |
| LoadHook, Registration::continues, continues_chain | routes | registration retains ordered paths, saves validates and flattens |
| Registration::accepts_identity, continued_identities, continuation_target | accepts, routes, target | immutable migration table |
| Registration::migration_seeded | migration fault selection | test registration |
| Sim::identity_acceptance, accepts_identity | hook presence, accepts | schema lends migration table |
| Sim::load_migration_work, load_reported, load_reported_with | prepare, load | saves owns step order, scratch, change counts, rewritten sections and refusal |
| AdoptRefusal (reason, saved_identity, identity_changed), Display | refusal | saves chooses cause and flags, host owns rendered text |
| AdoptOutcome (Continued, Restored, Restarted), as_str, refusal, report | outcome, label and payload projections | caller retains selected report or reason |
| Sim::adopt_save | adopt | saves orders inspection, identity admission and reported load before classification |
| LoadWork (order, removed, scan_order, scan_removed) | test counters | test session |

Run ./check.sh with RUST_TREE pointing at the pinned Exact3 tree and the
tools and caches from the port environment. Production order follows base/join,
the prerequisite manifests and saves/join. Tests and adapters stay separate.
