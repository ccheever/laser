# Development inspection

This group owns the three paths in [coverage.csv](coverage.csv). The public
surface below follows the [engine plan](../PLAN.md). The K archive owns the
engine part of the canonical byte image. Development remains partial. The
table distinguishes K decisions from live Rust services and retained values.

| Rust surface | K counterpart and current ownership |
| --- | --- |
| CanonicalCoreOptions, CanonicalCore, CoreEngine::canonical | CeCanonicalCoreOptions, CeCanonicalCore, ce_inspect_plan_options and ce_canonical. K selects the session request and writes all engine bytes, counts and diagnostic tags. The plan provider contributes its own fragment. The recipient owns the destination. |
| Place, Display::fmt, Declaration | CePlace, ce_place_fmt and CeDeclaration. K formats the place, validates and searches the publication. The compiler supplies immutable declarations. |
| Compiled, new, with_refusal, with_session, for_verification, verification_with_refusal | CeCompiled, ce_compiled_new and ce_inspect_directory. K selects compilation mode, diagnostic delivery, app directory and transfer. Rust holds the compiler, callback and filesystem operation. |
| Compiled::mapped, plan | ce_compiled_mapped orders the table transaction, including caller capture. cli_loc_table validates and indexes XST. Rust retains the directory, manifest, plan, component locations and borrowed return values. |
| CoreEngine::from_app, compiled, compiled_with_accounts, compiled_for_test | ce_compiled_new and ce_compiled. Rust supplies constructor flags, selected engine, clipboard writer and account links. K decides whether the test fallback applies. |
| read_development, walk, screen, state, state_schema | ce_read_development, ce_walk, ce_screen, ce_state, obs_encode and obs_schema. K gates reads, selects the stamp and text rows, renders the missing state error and codes observation data. Session lookup, scene projection, typed values and read closure remain Rust. |
| Detail, detail | CeDetail, ce_detail and ce_inspect_record/forget. K manages the sorted turn index, old-value matching, slot and handler selection, write positions and masking. Parallel Rust detail values live until eviction or engine drop. |
| declared, source_place, located, enclosing_callers, development_locations, check_contract_revision | ce_declared, ce_source_place, ce_inspect_relative, ce_inspect_intern, cli_loc_rank and ce_check_contract_revision. K selects the file index and byte column. Rust holds the files and lends the typed tables and caller iterator. |
| SelectionMount, take_development_visits, scene, selection_scene, mounted, mounted_at, plain_mounts | CeSelectionMount, ce_take_development_visits, ce_scene, ce_selection_scene, ce_mounted, cli_development_table_nodes_at and ce_plain_mounts. K fills the traversal stack, selects ancestry, filters sites and parses keys. Rust retains the session reader and assembles Mounted values. |
| Exclusion, excluded | CeExclusion, ce_excluded and ce_inspect_read/depth/paths. K classifies inactive arms, follows lexical depth, marks derives and sorts unique reads. Rust supplies resolved code, frames, live regions and pending traversal. |
| replace_design_plan, replay_design_token | ce_replace_design_plan, ce_replay_design_token and ce_compiled_mapped. K sequences staging and commit. Rust owns plan decoding, admission, live edits and the replacement session. |
| pending_more, failure_read, forget_input_stamp_for_test | ce_pending_more and ce_failure_read select from resource tails and decide projection retry. The session resolves slots and failures. The test stamp belongs to the Rust scene. |

See [NOTES](NOTES.md) for missing provider transfers, lifetimes and join
instructions. Values such as queued events, styles, plans, closures and
old slot strings stay with their owning Rust objects. The adapter is
experimental. It does not replace the entire engine.

## Reproduction

Run in this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set as in the lane environment. Cargo uses
the pinned Rust toolchain offline with its lock file. The scratch copy
lives below CARGO_TARGET_DIR. Reuse it only with the same Exact3 pin.
The Rust fixture tree stays unchanged. Node runs the WebAssembly replay.

* `./check.sh` builds and verifies the archive, replays the vectors and
  targeted faults, compares stock and adapted captures, checks bypass
  controls and runs integration. It writes [evidence.json](evidence.json)
  even on failure. The known stock failures make the full command exit
  nonzero. Its logs are under ce-inspect-check in the target directory.
* `./check.sh k` builds and replays committed inputs without the Rust tree.
* `./check.sh bench` measures Place formatting with fresh result strings.
  See [baseline.txt](baseline.txt) for raw paired times and process RSS.
* `oracle/mutate.sh place canonical development runtime publication selection compile`
  runs the seven independent kmutate sweeps. It leaves reports under
  ce-inspect in the target directory. See [survivors](mutation-survivors.tsv).
* `./check.sh record` regenerates vectors from the pin before the integrated
  comparison. Review changed vectors and rerun the ordinary check on any
  changed replay inputs.

The seven original K files contain 706 lines. Scaffolding is excluded.
There are 826 lines in oracle/adapter, 1,115 other non-vector lines in
oracle and eight in check.sh. The counts include the copied observation
and location mirrors. The generated ABI, archives, drivers and scratch
sources are build outputs. Production sources follow [join.list](join.list).
