# Development inspection

This group owns the three paths in [coverage.csv](coverage.csv). The public
surface below follows the [engine plan](../PLAN.md). The K archive owns the
engine part of the canonical byte image. Development remains partial. The
table distinguishes K decisions from live Rust services and retained values.

| Rust surface | K counterpart and current ownership |
| --- | --- |
| CanonicalCoreOptions, CanonicalCore, CoreEngine::canonical | CeCanonicalCoreOptions, CeCanonicalCore, CeInspectPart, ce_inspect_plan_options, ce_inspect_work_start, ce_canonical and ce_inspect_chunk. K selects the session request, gives the starting work count, writes every engine byte into a frame of at most 75 bytes, lays the whole image out as five parts with u64 lengths, returns the work count and diagnostic tags, and copies every part into the recipient's Vec. The URL and the plan fragment stay in their owners' buffers and reach K in pieces of 16 MiB, so an image of 2^32 bytes or more is built as Rust builds it. The plan provider contributes its own fragment and counts its own work on K's start in the host's usize. |
| Place, Display::fmt, Declaration | CePlace, ce_place_fmt and CeDeclaration. K formats the place, validates and searches the publication. The compiler supplies immutable declarations. |
| Compiled, new, with_refusal, with_session, for_verification, verification_with_refusal | CeCompiled, ce_compiled_new and ce_inspect_directory. K selects compilation mode, diagnostic delivery, app directory and transfer. Rust holds the compiler, callback and filesystem operation. |
| Compiled::mapped, plan | ce_compiled_mapped orders the table transaction, including caller capture. cli_loc_table validates and indexes XST. Rust retains the directory, manifest, plan, component locations and borrowed return values. |
| CoreEngine::from_app, compiled, compiled_with_accounts, compiled_for_test | ce_compiled_new and ce_compiled. Rust supplies constructor flags, selected engine, clipboard writer and account links. K decides whether the test fallback applies. |
| read_development, walk, screen, state, state_schema | CeEngine, ce_inspect_directory_loan, ce_inspect_projection, ce_screen, ce_state, obs_encode and obs_schema. K follows shell open and detach, selects the directory, counts projected items and selects the stamp and text rows, renders the missing state error and codes observation data. Session lookup, scene projection, typed values and read closure remain Rust. |
| dev_site | ce_inspect_site and ce_inspect_tokens. K publishes a read of CeDevStyleSnapshot, maps the node through the shared pair table and orders matching name and text spans. Rust supplies the live style reader, caller and source loans. |
| Detail, detail | CeTurnStore, ce_inspect_turn, CeInspectLedger, CeInspectEntry, CeDetail, ce_detail and ce_inspect_assign/patch/drop. K locates retained turns using the absolute u64 index and owns rank, grant reuse, UTF-8 bytes, optional cells, first-match old values and masking. The adapter retains the Rust representation required by the borrowed result. |
| declared, source_place, located, enclosing_callers, development_locations, check_contract_revision | ce_declared, ce_source_place, CeInspectFiles, ce_inspect_file_add/get, ce_inspect_relative, cli_loc_rank, ce_check_contract_revision and ce_inspect_revision_error. K interns raw paths, selects the byte column and renders the revision error. Rust calls std::fs::read and lends public table and iterator objects. |
| SelectionMount, take_development_visits, scene, selection_scene, mounted, mounted_at, plain_mounts | CeInspectWalk, ce_inspect_step, ce_take_development_visits, cli_development_table_nodes_at and ce_plain_mounts. K pushes and pops the stack, tracks generation, ancestry and visits and filters sites. Rust supplies reader loans and converts emitted Mounted values. |
| Exclusion, excluded | CeInspectScope, CeInspectJob, CeActiveRegion and ce_inspect_exclusion. K builds the shared active-region set, selects the first inactive arm, validates each instruction stream, follows derives and resolves lexical frames to sorted unique reads. Rust supplies resolved plan and snapshot rows and maps the reason tag to public literals. |
| replace_design_plan, replay_design_token | ce_replace_design_plan, ce_replay_design_token and ce_compiled_mapped. K sequences staging and commit. Rust owns plan decoding, admission, live edits and the replacement session. |
| pending_more, failure_read, forget_input_stamp_for_test | ce_pending_more and ce_failure_read select from resource tails and decide projection retry. The session resolves slots and failures. The test stamp belongs to the Rust scene. |

See [NOTES](NOTES.md) for missing provider transfers, lifetimes and join
instructions. Values such as queued events, styles, plans, closures and
public borrow targets stay with their owning Rust objects. The adapter is
experimental. It does not replace the entire engine.

## Reproduction

Run in this directory from any checkout with `~/k-port/env.sh` (or a lane
environment) sourced: LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and
CARGO_TARGET_DIR, and the Exact3 tree at the pin in RUST_TREE (default
EXACT3_BASE). No script names a lane or an absolute path. Cargo uses the
pinned toolchain offline with its lock file, and the scratch copy of the
tree lives below CARGO_TARGET_DIR. The committed K builds with no Rust tree
present (`./check.sh k`). Node runs the WebAssembly replay.

* `./check.sh` builds and verifies the archive, verifies the recorded
  mutation sweeps against their inputs, replays the vectors and targeted
  faults, compares stock and adapted captures and generated inputs, runs
  the R9 controls, the near-2^32 images and the work-count wrap, and runs
  the rung 3 suites. It exits 0 only when every stage passes. A rung 3
  suite that fails is run again on the stock tree and accepted only when
  every test and every compile error has the same outcome there; rung 3
  is claimed only when every suite is clean (`rung3_clean`). Evidence goes
  to `$CARGO_TARGET_DIR/ce-inspect-check/evidence.json`, or to the file
  `CE_EVIDENCE` names; the committed [evidence.json](evidence.json) is the
  last full run, written with `CE_EVIDENCE=evidence.json`.
* `./check.sh k` builds and replays committed inputs without the Rust tree.
* `./check.sh bench` measures Place formatting with fresh result strings.
  See [baseline.txt](baseline.txt) for raw paired times and process RSS.
* `oracle/mutate.sh STEM...` sweeps each named K file with `kmutate`
  (`--max 40 --jobs 2`; for canonical a `--fast` stage of its own vectors
  and the whole stage with the 96 captured images). `python3 -B
  oracle/sweeps.py --record STEM` records a finished sweep in
  [mutation-pins](oracle/mutation-pins.tsv): the compiler, the file's
  sha256 and `inputs`, a digest of the exact K program and tests each
  stage ran (types, vendored and sibling K, vectors), the wasm runner and
  the commands. `python3 -B oracle/sweeps.py` (also run by the check)
  recomputes them and fails on a stale row. See
  [survivors](mutation-survivors.tsv).
* `./check.sh record` regenerates vectors from the pin before the integrated
  comparison. Review changed vectors and rerun the ordinary check on any
  changed replay inputs.

Every result is compared bit for bit; `canonical` carries float fields as
their `to_bits` and never compares a NaN by value.

The thirteen local production K files contain 1,229 lines, excluding
suppliers and support excerpts. Production sources follow [join.list](join.list).
The isolated driver also imports the shared shell, journal, projection and view modules and
the same plan instruction decoder as the lead assembly.
