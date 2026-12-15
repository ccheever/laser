# Game core content

This is the content group's interface in the ordered game core join.
The table specifies target names. See coverage.csv for what is implemented.
Run ./check.sh with the environment in PORTING.md, including RUST_TREE.
Use ./check.sh bench for raw optimized paired samples.

## Ownership

* Source owns an append-only digest directory and immutable bytes shared by
  histories. Duplicate inserts check equality before publication. A session
  owns its active slots, resolved pending edits and counters. A new session
  stages them before world construction. Admission transfers resolved handles
  in stable tick order. Queue, save and history own their respective roots.
* Listing specializes the game's ordered types, shapes, keys and providers.
  Description owns interned nodes and ordered declaration bytes. Tool reads
  borrow the description and use private work space for validation and paths.
* A game's bake owns immutable rows. Session overrides own sorted rows and
  spellings. Frames retains the published root and consumes changed identities.
  Global and entity reads record dependencies. View reads borrow without recording.
  Part reads stage a detached table and release it on failure.
* All buffers are single-owner loans for the duration of a call. K checks
  capacity and determines live prefixes. A refusal preserves published roots.
  The caller discards an unpublished candidate on a trap.

## Interface by source

| Rust item | K counterpart | Owner | Definition |
|---|---|---|---|
| module `authoring` | `gc_authoring_*` | Description | src/authoring.rs#1 |
| trait `authoring::LookRow` | `GcAuthoringLookRow (specialize)` | Description | src/authoring.rs#16 |
| assoc const `authoring::LookRow::BAKE` | `gc_authoring_look_row_BAKE` | Description | src/authoring.rs#18 |
| trait `authoring::Authored` | `GcAuthoringAuthored (specialize)` | Description | src/authoring.rs#26 |
| function `authoring::Authored::list` | `gc_authoring_authored_list` | Description | src/authoring.rs#28 |
| assoc const `authoring::Authored::BAKE` | `gc_authoring_authored_BAKE` | Description | src/authoring.rs#30 |
| function `authoring::Authored::bake` | `gc_authoring_authored_bake` | Description | src/authoring.rs#32 |
| trait `authoring::Listing` | `GcAuthoringListing (specialize)` | Description | src/authoring.rs#38 |
| function `authoring::Listing::params` | `gc_authoring_listing_params` | Description | src/authoring.rs#43 |
| function `authoring::Listing::rows` | `gc_authoring_listing_rows` | Description | src/authoring.rs#45 |
| function `authoring::Listing::looks` | `gc_authoring_listing_looks` | Description | src/authoring.rs#47 |
| struct `authoring::Declared` (name, kind, code, path, facts, file, line) | `GcAuthoringDeclared` | Description | src/authoring.rs#61 |
| function `authoring::describe` | `gc_authoring_describe` | Description | src/authoring.rs#80 |
| constant `authoring::FORMAT` | `GC_AUTHORING_FORMAT` | Description | src/authoring.rs#97 |
| struct `authoring::Description` (format, hz, chance, lists, columns, tools, nodes, assets) | `GcAuthoringDescription` | Description | src/authoring.rs#104 |
| struct `authoring::Asset` (name, kind, code, path, facts, file, line) | `GcAuthoringAsset` | Description | src/authoring.rs#124 |
| struct `authoring::Listed` (id, path) | `GcAuthoringListed` | Description | src/authoring.rs#140 |
| struct `authoring::Column` (id, list, name, short, sort, node) | `GcAuthoringColumn` | Description | src/authoring.rs#150 |
| enum `authoring::Sort` &nbsp; Saved, SavedByEngine, Derived, DerivedByEngine, Look, Resource, Content | `GcAuthoringSort` | Description | src/authoring.rs#164 |
| struct `authoring::Tool` (role, node, path) | `GcAuthoringTool` | Description | src/authoring.rs#178 |
| enum `authoring::Role` &nbsp; Args, Input, Params, Row, Look, LookKey, Commands | `GcAuthoringRole` | Description | src/authoring.rs#186 |
| enum `authoring::Node` &nbsp; Leaf (0), Str (0), Seq (item, cap), Array (item, n), Option (0), Record (0, 1, 2, 3), Enum (0, 1, 2), Hint (node, extent, step, group, kind) | `GcAuthoringNode` | Description | src/authoring.rs#200 |
| enum `authoring::Form` &nbsp; Named, Positional, Unit | `GcAuthoringForm` | Description | src/authoring.rs#240 |
| struct `authoring::Member` (tag, name, node, defaulted, default, unit) | `GcAuthoringMember` | Description | src/authoring.rs#259 |
| function `authoring::Description::numeric_kind` | `gc_authoring_description_numeric_kind` | Description | src/authoring.rs#404 |
| function `authoring::Description::check_command_extents` | `gc_authoring_description_check_command_extents` | Description | src/authoring.rs#419 |
| function `authoring::Description::commands` | `gc_authoring_description_commands` | Description | src/authoring.rs#466 |
| function `authoring::Description::declare` | `gc_authoring_description_declare` | Description | src/authoring.rs#481 |
| function `authoring::Description::digest` | `gc_authoring_description_digest` | Description | src/authoring.rs#498 |
| function `authoring::Description::export` | `gc_authoring_description_export` | Description | src/authoring.rs#505 |
| function `authoring::Description::unchecked` | `gc_authoring_description_unchecked` | Description | src/authoring.rs#515 |
| function `authoring::Description::digest_without_names` | `gc_authoring_description_digest_without_names` | Description | src/authoring.rs#524 |
| function `authoring::Description::check_command_value` | `gc_authoring_description_check_command_value` | Description | src/authoring/command_value.rs#42 |
| struct `Content` | `GcContent` | Source or session | src/content.rs#11 |
| function `Content::seed_duplicate_resolutions` | `gc_content_seed_duplicate_resolutions` | Source or session | src/content.rs#36 |
| function `Content::world_constructions` | `gc_content_world_constructions` | Source or session | src/content.rs#42 |
| function `Content::add` | `gc_content_add` | Source or session | src/content.rs#46 |
| function `Content::each` | `gc_content_each` | Source or session | src/content.rs#53 |
| function `Content::add_seeded` | `gc_content_add_seeded` | Source or session | src/content.rs#71 |
| struct `ContentWork` (setups, makers, resolutions, decoded, hashed, encoded) | `GcContentWork` | Source or session | src/content.rs#79 |
| function `Registration::computed` | `gc_registration_computed` | Source or session | src/content.rs#270 |
| function `Registration::supplied` | `gc_registration_supplied` | Source or session | src/content.rs#285 |
| function `Registration::content_seeded` | `gc_registration_content_seeded` | Source or session | src/content.rs#367 |
| function `Sim::content` | `gc_sim_content` | Source or session | src/content.rs#522 |
| function `Sim::content_work` | `gc_sim_content_work` | Source or session | src/content.rs#592 |
| struct `authoring::LookBake` | `GcAuthoringLookBake` | Bake | src/look_read.rs#6 |
| function `authoring::LookBake::new` | `gc_authoring_look_bake_new` | Bake | src/look_read.rs#14 |
| function `authoring::LookBake::description` | `gc_authoring_look_bake_description` | Bake | src/look_read.rs#24 |
| function `authoring::look_bake` | `gc_authoring_look_bake` | Bake | src/look_read.rs#29 |
| function `GlobalOut::look_row` | `gc_global_out_look_row` | Bake | src/look_read.rs#80 |
| function `Out::look_row` | `gc_out_look_row` | Bake | src/look_read.rs#97 |
| function `ViewTick::look_row` | `gc_view_tick_look_row` | Bake | src/look_read.rs#103 |
| struct `LookRows` | `GcLookRows` | Session rows | src/look_rows.rs#11 |
| function `LookRows::work` | `gc_look_rows_work` | Session rows | src/look_rows.rs#27 |
| function `LookRows::set` | `gc_look_rows_set` | Session rows | src/look_rows.rs#32 |
| function `Sim::lend_look_rows` | `gc_sim_lend_look_rows` | Session rows | src/look_rows.rs#76 |
| struct `LookPart` | `GcLookPart` | Session rows | src/look_rows.rs#112 |
| function `LookPart::decode` | `gc_look_part_decode` | Session rows | src/look_rows.rs#169 |
| function `LookPart::digest` | `gc_look_part_digest` | Session rows | src/look_rows.rs#173 |
| function `LookPart::read` | `gc_look_part_read` | Session rows | src/look_rows.rs#181 |
| `authoring::LookKind` | `GcAuthoringLookKind` | Game data | src/authoring.rs |
| `authoring::Row` | `GcAuthoringRow` | Game data | src/authoring.rs |
| `authoring::TableKind` | `GcAuthoringTableKind` | Game data | src/authoring.rs |
| `authoring::TableRow` | `GcAuthoringTableRow` | Game data | src/authoring.rs |
