# Dependencies on other Exact3 crates

These requests cover the provider side of [SEAMS.tsv](SEAMS.tsv).
Each count uses the Rust inventory in PLAN.md. Rows overlap. A request
is for the missing operation or binding on top of existing K. Core must
vendor the provider implementation unchanged and exercise it against Rust.
The paths below are relative to the Exact3 root.

## game/store · `PreparedMap<K,V>`

Expose typed key and value banks with reservation, batch edit, abort and spare settlement behind index/prepared.lsrk. Keep both banks alive until settlement.

4,197 lines across the following rows.

- `game/core/src/looks.rs` (1,222)
- `game/core/src/present.rs` (785)
- `game/core/src/present/publish.rs` (401)
- `game/core/src/present/scopes.rs` (484)
- `game/core/src/tests/present_prepare.rs` (907)
- `game/core/src/tests/scope_turns.rs` (398)

## game/store · `Staged / Kind`

Extend save/staged.lsrk and save/column_codec.lsrk with detached typed row decode, single-value validation, rollback and installation. World already consumes the upcoming entity plan.

3,359 lines across the following rows.

- `game/core/src/registry.rs` (1,048)
- `game/core/src/save.rs` (957)
- `game/core/src/staged.rs` (109)
- `game/core/src/world.rs` (388)
- `game/core/tests/data.rs` (327)
- `game/core/tests/dense.rs` (530)

## game/store · `Fetch / Query / Holds`

Bind the query plan to live typed page loans with read-only scope, observer hooks and unwind-safe release. Preserve the dense visit order.

3,225 lines across the following rows.

- `game/core/src/engine.rs` (381)
- `game/core/src/present/driver.rs` (235)
- `game/core/src/read.rs` (426)
- `game/core/src/world.rs` (388)
- `game/core/tests/dense.rs` (530)
- `game/core/tests/dense/twins.rs` (173)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_fixes.rs` (498)

## game/store · `Marks / ChangedPages`

Expose effective marks including fallback and restored pages, sparse member intersection and the actual visit counters behind marks/words.lsrk.

2,648 lines across the following rows.

- `game/core/src/engine.rs` (381)
- `game/core/src/present/targets.rs` (219)
- `game/core/src/read.rs` (426)
- `game/core/tests/dense.rs` (530)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_fixes.rs` (498)

## game/store · `Capture / Column`

Retain typed pages, stream runs, compare live versions and restore a detached candidate. Preserve generation and copy accounting behind save/capture.lsrk.

3,532 lines across the following rows.

- `game/core/src/checkpoints.rs` (293)
- `game/core/src/save.rs` (957)
- `game/core/src/save/autosave.rs` (863)
- `game/core/tests/cow_paging_020.rs` (303)
- `game/core/tests/declarations.rs` (352)
- `game/core/tests/dense.rs` (530)
- `game/core/tests/miri.rs` (234)

## game/store · `Work / PresentWork`

Connect base/present_work.lsrk to per-store allocation, lookup, mark visit and copy counters. Retain all fault controls.

2,353 lines across the following rows.

- `game/core/src/present.rs` (785)
- `game/core/src/present/targets.rs` (219)
- `game/core/src/tests/instance_edits.rs` (191)
- `game/core/src/tests/present_table.rs` (133)
- `game/core/tests/cow_paging_020.rs` (303)
- `game/core/tests/gather.rs` (594)
- `game/core/tests/present_cost.rs` (128)

## game/data · `Shape / About / Wire`

Supply a retained shape graph and defaults with recursive migration, ordering and complete shape equality. Core already joins the reader, codec and traversal.

4,768 lines across the following rows.

- `game/core/src/authoring.rs` (660)
- `game/core/src/publish.rs` (509)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/save.rs` (957)
- `game/core/src/save/migration.rs` (915)
- `game/core/tests/data.rs` (327)
- `game/core/tests/declarations.rs` (352)

## game/data · `Data::encode / decode`

Expose registered typed encoders and decoders over the existing reader and writer, including custom decode failures and byte positions. Structural skipping alone loses effects.

4,230 lines across the following rows.

- `game/core/src/look_rows.rs` (313)
- `game/core/src/outbox.rs` (289)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/resources.rs` (433)
- `game/core/src/save.rs` (957)
- `game/core/src/save/autosave.rs` (863)
- `game/core/tests/data.rs` (327)

## game/data · `Fragment / DecodeError`

Expose owned diagnostics with original site, path and message, preserving details through scope and load errors. Reuse refusal.lsrk for supported forms.

1,526 lines across the following rows.

- `game/core/src/content.rs` (671)
- `game/core/src/look_read.rs` (113)
- `game/core/src/look_rows.rs` (313)
- `game/core/src/save/adopt.rs` (138)
- `game/core/src/sim/types.rs` (182)
- `game/core/src/staged.rs` (109)

## game/derive · `Data derive`

Generate fixed K game descriptors and operations for fields, tags, defaults, owned values and checked construction. Preserve type-specific implementations.

3,392 lines across the following rows.

- `game/core/src/authoring.rs` (660)
- `game/core/src/input.rs` (1,213)
- `game/core/src/outbox.rs` (289)
- `game/core/src/registry.rs` (1,048)
- `game/core/src/sim/types.rs` (182)

## game/durable · `Store`

Supply a K-callable durable store session for root and blob operations with ordering, failure and retry. Bind the existing store.lsrk protocol to the live provider.

1,361 lines across the following rows.

- `game/core/src/save/autosave.rs` (863)
- `game/core/src/save/autosave/format.rs` (498)

## game/math · `Lerp`

Use the stable game/math mix and vector functions for built-in track types. Publish the exact entry points and type graph for closed K track dispatch.

1,222 lines across the following rows.

- `game/core/src/looks.rs` (1,222)
