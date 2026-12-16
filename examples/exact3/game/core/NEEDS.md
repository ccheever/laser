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

2,424 lines across the following rows.

- `game/core/src/engine.rs` (381)
- `game/core/src/order.rs` (66)
- `game/core/src/present/driver.rs` (235)
- `game/core/src/watch.rs` (262)
- `game/core/src/world.rs` (388)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_fixes.rs` (498)

## game/store · `Marks / ChangedPages`

Store published [effective.lsrk](shared/effective.lsrk). Pass both primary and fallback stamps, presence and membership to the scan. Count the visited words before filtering.
No additional Store operation is requested for this interface. Supply lower-bound page positioning with separate entity-life marks and seek charges. Lend the actual stamp windows and live masks for the captured World revision.

2,071 lines across the following rows.

- `game/core/src/engine.rs` (381)
- `game/core/src/present/targets.rs` (219)
- `game/core/src/watch.rs` (262)
- `game/core/src/why.rs` (117)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_fixes.rs` (498)

## game/store · `Capture / Column`

Tree needs a live page loan over presence words and row bytes for Links, WorldPose, WorldMatrix and InHierarchy. Supply generation, stride, ownership and mark metadata for each loan. Tools also needs a time-ordered write observation with source site, prior and new ranges and the primary or fallback access route.
Store published [versions.lsrk](shared/versions.lsrk). Pin column directories, versions and allocator before comparing runs or restoring a detached candidate. Core must retain referenced payloads.

3,307 lines across the following rows.

- `game/core/src/checkpoints.rs` (293)
- `game/core/src/diff.rs` (623)
- `game/core/src/hier.rs` (820)
- `game/core/src/save.rs` (957)
- `game/core/src/watch.rs` (262)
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

Tree needs a public Shape::skip over the registered graph that reports End after a short repeated field. Supply named, positional and unit forms, field unit, marked reference, defaults and a host-compatible descriptor for saved tags and skips. The current private graph layout is insufficient as a stable interface.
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

For Tree expose the stock cursor position on an invalid flag, including the byte Reader::bool consumed. Preserve the error offset independently of the position.
Game Data published this provider. Use [values.lsrk](shared/values.lsrk) with records.lsrk and shapes.lsrk for typed events, writes and custom failures. Each game still has to apply its own effects. Delivery can use [payloadread.lsrk](shared/payloadread.lsrk) over the existing Data primitives for recoverable nested reads without a shape. Bind every other caller to its typed constructor. Preserve the result lifetime without imposing a static bound.

5,557 lines across the following rows.

- `game/core/src/diff.rs` (623)
- `game/core/src/hier.rs` (820)
- `game/core/src/lib.rs` (485)
- `game/core/src/look_rows.rs` (313)
- `game/core/src/outbox.rs` (289)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/resources.rs` (433)
- `game/core/src/save.rs` (957)
- `game/core/src/watch.rs` (262)
- `game/core/tests/data.rs` (327)

## game/data · `Fragment / DecodeError`

Content needs the borrowed versus owned text distinction on a projected receipt and the ownership transfer into an owned Fragment.
Game Data published this provider. Use [diagnostics.lsrk](shared/diagnostics.lsrk) with records.lsrk. Keep the immutable notes bytes live with every fragment through scope and load errors. Saves needs a retained failure site and path, original message and immutable notes, including non-five-byte custom codes.

2,293 lines across the following rows.

- `game/core/src/content.rs` (671)
- `game/core/src/diff.rs` (623)
- `game/core/src/look_read.rs` (113)
- `game/core/src/look_rows.rs` (313)
- `game/core/src/save/adopt.rs` (138)
- `game/core/src/sim/types.rs` (182)
- `game/core/src/staged.rs` (109)
- `game/core/src/warn.rs` (144)

## game/derive · `Data derive`

[Game Derive](../derive/EXPORTS.md) published the fixed Core layouts, checked construction and Data operations. Core now carries its four gdr_ modules unchanged in shared/. Use gdr_core_register for the selected contact mode and gdr_stage and gdr_retain for construction. Each game still supplies its own effects, custom reader, default, owner and destructor operations. Preserve failure paths and typed rollback when binding those operations. Queued and evolving payloads need the original registered field plan.

4,238 lines across the following rows.

- `game/core/src/authoring.rs` (660)
- `game/core/src/input.rs` (1,213)
- `game/core/src/lib.rs` (485)
- `game/core/src/outbox.rs` (289)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/sim/types.rs` (182)
- `game/core/tests/games/mod.rs` (361)

## game/math · `Lerp`

Fulfilled by the [Math provider](shared/lerp.lsrk). Core now checks the
quaternion and channel composition against Track. Looks owns adoption
in the generic sample path. No new Math operation is requested.

1,222 lines across the following rows.

- `game/core/src/looks.rs` (1,222)
