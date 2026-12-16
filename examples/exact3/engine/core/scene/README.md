# Scene: the persistent directories, the pending delta and publication

Run `./scene/check.sh` from the core directory with the environment in the
[crate README](../README.md). `./scene/check.sh vectors` stops after the
Rust harvest, `test` after the seeded mutations, `mutate` runs `kmutate`
over `radix.lsrk`, `compose.lsrk` and `host.lsrk`. Only a full run writes
`evidence.json`.

The group covers `src/scene_delta.rs`, `src/scene_delta_host.rs`,
`src/scene_names.rs`, `src/scene_names/navigation.rs` with its tests,
`tests/scene_delta.rs` and `tests/cost_controls.rs`.

## What K owns

`radix.lsrk` is the scene's persistent radix directory (`Tree` in
`scene_delta.rs`): a slot's row under four levels of sixteen-way pages,
each page counting the rows below it. Directories that share pages (a
reader and its clones, the pending delta and the next one) share one page
table, a `u64` table of 19 words a page after a four-word header. K owns:

- page allocation from the table's free list, the pool's limit of
  `SLOT_LIMIT` pages, reference counts, and the release of every page and
  row reference a dropped directory held last;
- the write (`Tree::write`): a page another directory holds is copied
  before it changes, a removal that empties a place takes no page, and a
  refusal part way down gives back what the write took and leaves the rows;
- lookup, rank and selection, the counts of levels visited and pages
  prepared, and the reset of an emptied pool (`give_back`);
- the directory's references to rows: a second table counts them by token,
  and a token whose last reference goes waits until the host takes its row.

`compose.lsrk` owns the pending delta's decisions and counts
(`Pending::compose`): whether a change is a creation, an update, a removal
or nothing, whether it is directed or promoted to the root list, its
extended byte, whether it keeps its original, its bytes, the delta's bytes
and the updates in place with the XOR of their slots; and the scene's
publication state (`Scene::take`, `ack`, `freeze_reader`, `has_revision`,
`splice_base`). `host.lsrk` owns `HostPublication`'s state and decisions.

| Rust | K |
|---|---|
| `Tree::write`, `set`, `set_handle` | `core_scene_need`, `core_scene_set` |
| `Tree::get`, `at`, `rank`, `select`, `len` | `core_scene_get`, `core_scene_rank`, `core_scene_select`, `core_scene_len` |
| `Tree` clone and drop, `drop_with_async` | `core_scene_retain`, `core_scene_release`, `core_scene_reap` |
| `Pool::put`, `give_back` of the page pool | `core_scene_value_put`, `core_scene_page_put`, `core_scene_give_back`, `core_scene_spare`, `core_scene_page_stat` |
| `Pending::compose`, `EditRecord::bytes`, `splice_edits` bytes | `core_scene_compose`, `core_scene_composed`, `core_scene_record_bytes`, `core_scene_resize` |
| `Scene::take` (originals), `ack`, `freeze_reader`, `has_revision`, `splice_base` | `core_scene_take`, `core_scene_release_originals`, `core_scene_ack`, `core_scene_freeze`, `core_scene_has_revision`, `core_scene_base` |
| `HostPublication` | `core_host_*` |

## What Rust or the host still owns

- The memory of both tables. The adapter grows the page table by doubling
  when K says a write needs more pages than are spare, and the token table
  by doubling when it is full. A test's refused page refuses the next
  growth, and K then refuses the write where the table runs out.
- The rows: `TextNode`, `EditRecord`, `PendingSplices` and `SlotId` values
  stay in Rust's `Pool`s, and the adapter keeps one handle per K token. The
  facts compose is told (whether the new row differs from the old, the
  extended state, the old row's parent, each row's encoded size) are Rust
  comparisons of Rust values.
- The wire encoder (`SceneDelta::encode`), the record iteration, the
  projections' other directories (`Directory` for orders, extended state and
  host numbers) and `pending_change`.
- `scene_names.rs` and `navigation.rs`: untouched. They index Rust strings
  (names, navigation keys) and Arc-shared host number pages.
- `drop_with_async` yields once per sixteen pages K gave back, after K has
  given them all back, where Rust yielded as it went.

## Evidence

- `oracle/probe.rs` is appended to a scratch copy of the unmodified sources
  as a child of `scene_delta`, so it drives the private `Tree<u32>`. The copy
  enables the pool's test hooks outside tests and adds two reads; nothing
  else changes. Seeded scripts set and clear rows across the slot range in
  up to four directories sharing one pool, clone them, drop them, refuse
  the pool's next page and give it back; bulk scripts fill a directory and a
  clone past what an emptied pool keeps and empty them so the pool resets.
  Every step records its status, counts, the pools' counts and a hash of
  every directory's lookups, ranks and selection (12,000 steps, 375 refused,
  6 resets). `oracle/script_tests.lsrk` replays them through K with the page
  table's length where Rust's pool keeps its pages.
- `oracle/compose_probe.rs` wraps the unmodified `compose` in a scratch copy
  while the crate's own tests run and records what K's compose is told and
  what Rust decided; `oracle/compose_tests.lsrk` replays each distinct
  decision (437 records over 45 decisions).
- `oracle/edge_tests.lsrk` covers bounds, malformed tables and tokens, a
  refusal part way down, a copy that leaves the other directory as it was,
  the pool's reset and limit, and the decisions, publication states and
  host states the crate's tests do not reach.
- The adapter in `oracle/adapter/`, adapted from the originals, replaces
  `scene_delta.rs` and `scene_delta_host.rs`. Its `scene_delta.rs` keeps
  the projections and the pending delta; two child modules hold the K page
  table and directory (`scene_delta_radix.rs`) and a revision's encoding
  (`scene_delta_wire.rs`). The unmodified exact-core, exact-sdui-host and
  exact-core-plan (`hello`) tests run against it. One unit test in
  `scene_delta.rs` filled the page pool with empty pages through
  `Pool::put`; it holds empty K pages instead, with the same steps and
  assertions.
