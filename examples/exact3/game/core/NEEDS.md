# Dependencies on other Exact3 crates

These requests cover the provider side of [SEAMS.tsv](SEAMS.tsv).
Each count uses the Rust inventory in PLAN.md. Rows overlap. A request
is for the missing operation or binding on top of existing K. Core must
vendor the provider implementation unchanged and exercise it against Rust.
The paths below are relative to the Exact3 root.

## game/store · `PreparedMap<K,V>`

Store published [banks.lsrk](shared/banks.lsrk). Use both reservation banks through commit or abort, then settle the spare bank. Pin key tails and game-specific typed values through settlement.
No additional Store operation is requested for this interface. Frames and Looks also need lower-bound seek with predecessor and successor, stable comparison counts, and reservation of every typed staging and release bank before publication.

4,197 lines across the following rows.

- `game/core/src/looks.rs` (1,222)
- `game/core/src/present.rs` (785)
- `game/core/src/present/publish.rs` (401)
- `game/core/src/present/scopes.rs` (484)
- `game/core/src/tests/present_prepare.rs` (907)
- `game/core/src/tests/scope_turns.rs` (398)

## game/store · `Staged / Kind`

Store published [detached.lsrk](shared/detached.lsrk). Use with kind.lsrk and versions.lsrk for detached decode, validation and install. Open codecs and type-specific destruction stay with the game.
No additional Store operation is requested for this interface. Saves and Schema need typed install against the live allocator generation, unwinding retirement and a retained write loan through the last Mut or Pages borrow.

2,829 lines across the following rows.

- `game/core/src/registry.rs` (1,048)
- `game/core/src/save.rs` (957)
- `game/core/src/staged.rs` (109)
- `game/core/src/world.rs` (388)
- `game/core/tests/data.rs` (327)

## game/store · `Fetch / Query / Holds`

Store published [fetch.lsrk](shared/fetch.lsrk). Use with versions.lsrk for read holds, fetched rows and the observer loan. Foreign reference projection and unwinding still require a game binding.
No additional Store operation is requested for this interface.

2,096 lines across the following rows.

- `game/core/src/engine.rs` (381)
- `game/core/src/present/driver.rs` (235)
- `game/core/src/world.rs` (388)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_fixes.rs` (498)

## game/store · `Marks / ChangedPages`

Store published [effective.lsrk](shared/effective.lsrk). Pass both primary and fallback stamps, presence and membership to the scan. Count the visited words before filtering.
No additional Store operation is requested for this interface. Supply lower-bound page positioning with separate entity-life marks and seek charges. Lend the actual stamp windows and live masks for the captured World revision.

1,692 lines across the following rows.

- `game/core/src/engine.rs` (381)
- `game/core/src/present/targets.rs` (219)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_fixes.rs` (498)

## game/store · `Capture / Column`

Store published [versions.lsrk](shared/versions.lsrk). Pin column directories, versions and allocator before comparing runs or restoring a detached candidate. Core must retain referenced payloads.
No additional Store operation is requested for this interface.

2,422 lines across the following rows.

- `game/core/src/checkpoints.rs` (293)
- `game/core/src/hier.rs` (820)
- `game/core/src/save.rs` (957)
- `game/core/tests/declarations.rs` (352)

## game/store · `Work / PresentWork`

Store published [meter.lsrk](shared/meter.lsrk). Charge each operation at the site doing the work and snapshot the same meter on entry and return.
No additional Store operation is requested for this interface. Report allocations, builds and retained byte capacities per run for nested read, key, reverse and deadline storage, including canceled staging and an index cleared before reset.

1,731 lines across the following rows.

- `game/core/src/present.rs` (785)
- `game/core/src/present/targets.rs` (219)
- `game/core/src/tests/present_table.rs` (133)
- `game/core/tests/gather.rs` (594)

## game/data · `Shape / About / Wire`

Game Data published this provider. Use the retained shape graph, declarations, defaults, evolution and wire plans in [shapes.lsrk](shared/shapes.lsrk) with records.lsrk. Keep the original display path for render and first_difference.

5,588 lines across the following rows.

- `game/core/src/authoring.rs` (660)
- `game/core/src/hier.rs` (820)
- `game/core/src/publish.rs` (509)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/save.rs` (957)
- `game/core/src/save/migration.rs` (915)
- `game/core/tests/data.rs` (327)
- `game/core/tests/declarations.rs` (352)

## game/data · `Data::encode / decode`

Game Data published this provider. Use [values.lsrk](shared/values.lsrk) with records.lsrk and shapes.lsrk for typed events, writes and custom failures. Each game still has to apply its own effects. Delivery can use [payloadread.lsrk](shared/payloadread.lsrk) over the existing Data primitives for recoverable nested reads without a shape. Bind every other caller to its typed constructor. Preserve the result lifetime without imposing a static bound.

4,187 lines across the following rows.

- `game/core/src/hier.rs` (820)
- `game/core/src/look_rows.rs` (313)
- `game/core/src/outbox.rs` (289)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/resources.rs` (433)
- `game/core/src/save.rs` (957)
- `game/core/tests/data.rs` (327)

## game/data · `Fragment / DecodeError`

Game Data published this provider. Use [diagnostics.lsrk](shared/diagnostics.lsrk) with records.lsrk. Keep the immutable notes bytes live with every fragment through scope and load errors. Saves needs a retained failure site and path, original message and immutable notes, including non-five-byte custom codes.

1,526 lines across the following rows.

- `game/core/src/content.rs` (671)
- `game/core/src/look_read.rs` (113)
- `game/core/src/look_rows.rs` (313)
- `game/core/src/save/adopt.rs` (138)
- `game/core/src/sim/types.rs` (182)
- `game/core/src/staged.rs` (109)

## game/derive · `Data derive`

Generate fixed K game descriptors and operations for fields, tags, defaults, owned values and checked construction. Preserve type-specific implementations. Select a custom decoder by the concrete game type even when its declared shape is scalar. Delivery needs to construct the result and restore the specified reader state after a rejected field. Saves needs the same binding for evolution and queued arguments. Keep authoring names, hints and defaults alongside the wire shape. Schema, Looks and Saves need paired accessors and constructors for owned fields, custom codecs, defaults evaluated on demand and rollback after partial construction. Include stable codec identity, typed clone and drop, and the original failure location.

4,212 lines across the following rows.

- `game/core/src/authoring.rs` (660)
- `game/core/src/hier.rs` (820)
- `game/core/src/input.rs` (1,213)
- `game/core/src/outbox.rs` (289)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/sim/types.rs` (182)

## game/math · `Lerp`

Fulfilled by the [Math provider](shared/lerp.lsrk). Core now checks the
quaternion and channel composition against Track. Looks owns adoption
in the generic sample path. No new Math operation is requested.

1,222 lines across the following rows.

- `game/core/src/looks.rs` (1,222)
