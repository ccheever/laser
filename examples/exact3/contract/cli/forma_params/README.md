# Forma parameter index

The table specifies the interface. See coverage.csv for the operations actually
implemented. The app lease pins the graph and checked designs.
An answer borrows this generation, owns its temporary indexes and releases them
on success or refusal. Callers discard unpublished output after a failed call.
The CLI's shared.lsrk defines the named records. Indices and byte offsets
within a lease are u32. Missing IDs are 0xffffffff.

| Rust item | K counterpart | Owner |
|---|---|---|
| `forma_levels::HOPS` | `CLI_HOPS` | Read-only |
| `forma_levels::Step { level, name }` | `CliStep` | Param index |
| `forma_levels::Designs { file, app, packages, app_params, roles, lines, names }` | `CliDesigns` | Param index |
| `forma_levels::Names` | `CliNames` | Param index |
| `forma_levels::Designs<'a>::read` | `cli_designs_read` | Param index |
| `forma_levels::Designs<'a>::parsed` | `cli_designs_parsed` | Param index |
| `forma_levels::Designs<'a>::set` | `cli_designs_set` | Param index |
| `forma_levels::Designs<'a>::role` | `cli_designs_role` | Param index |
| `forma_levels::Designs<'a>::reference` | `cli_designs_reference` | Param index |
| `forma_levels::Designs<'a>::walk` | `cli_designs_walk` | Param index |
| `forma_levels::Designs<'a>::levels` | `cli_designs_levels` | Param index |
| `forma_levels::Designs<'a>::annotate` | `cli_designs_annotate` | Param index |
| `forma_levels::Designs<'a>::reaches` | `cli_designs_reaches` | Param index |
| `forma_levels::bare` | `cli_bare` | Param index |
| `forma_params::edit_design_token` | `cli_edit_design_token` | Param index |
| `forma_params::AppParams { tokens, library, identities, files, paths, failed, packages, inline, package_roots, shown_index }` | `CliAppParams` | Param index |
| `forma_params::ShownIndex` | `CliShownIndex` | Param index |
| `forma_params::std::fmt::Debug for ShownIndex` | `cli_shown_index_fmt_debug` | Param index |
| `forma_params::AppParams::folds` | `cli_app_params_folds` | Param index |
| `forma_params::AppParams::shown` | `cli_app_params_shown` | Param index |
| `forma_params::params_of` | `cli_params_of` | Param index |
| `forma_params::relocate` | `cli_relocate` | Param index |
| `forma_params::located` | `cli_located` | Param index |
| `forma_params::laid` | `cli_laid` | Param index |
| `forma_params::fold_with` | `cli_fold_with` | Param index |
| `forma_params::joined_all` | `cli_joined_all` | Param index |
| `forma_params::hide` | `cli_hide` | Param index |
| `forma_params::library` | `cli_library` | Param index |
| `forma_params::components` | `cli_components` | Param index |
| `forma_uses::names` | `cli_names` | Param index |
| `forma_uses::sites` | `cli_sites` | Param index |
| `forma_uses::aliases` | `cli_aliases` | Param index |
| `forma_uses::motion_sites` | `cli_motion_sites` | Param index |
| `forma_uses::shown` | `cli_shown` | Param index |
| `forma_uses::relative_files` | `cli_relative_files` | Param index |
| `forma_uses::icon_sites` | `cli_icon_sites` | Param index |
| `forma_uses::motion_instances` | `cli_motion_instances` | Param index |
| `forma_params::params_of_in` | `cli_params_of_in` | Param index borrows compile context |
| `forma_params::edit_design_token_in` | `cli_edit_design_token_in` | Edit attempt borrows compile context |

## What runs

This is a partial port. The table above also names the intended join
points. Two entries still belong to the provider,
`cli_laid` and `cli_joined_all`. Other entries have
the boundaries below. A successful differential comparison applies to
only the K operations within each partial Rust file.

* `words`, `index`, `levels`, `answers` and `queries` implement the
  design reader over immutable parsed rows. K chooses valid package
  designs, maps roles and parameter names, follows conditional values,
  resolves hops and emits JSON. Rust parses documents, stores owned
  designs, packs the current lease and applies the answers to Value.
  `CliStep` is shared. The packet stands in for a live `CliDesigns`
  store and the typed walk uses the four offsets of `CliNames` to
  address the sorted rows in `name_rows`. The `steps` entry accepts u64
  tuple indices. It rebuilds its name table from the leased inputs.
  The JSON paths retain their first-match scans.
* `params`, `components`, `policy`, `projection` and `diagnostic` handle load status, revision
  invalidation, spelling, diagnostics, library inclusion, hiding, group
  order, short names, branch pinning, fold ordering and edit recovery.
  K builds and queries a per-call spelling index. It returns member
  order and folded token and icon indices in caller buffers. Graph, loader, checker,
  actual folding, edit application, file I/O, publication, component
  metadata and final IR objects are Rust. The admission and edit
  controllers expect synchronous completions from those owners.
* The K library reader consumes the anatomy and folding providers.
  It handles token and base-name reachability, duplicate suppression,
  and JSON emission for parts, variants and slot chains.
* `uses`, `reads`, `sites`, `spans`, `plan_reads`, `instances` and
  `visitors` select aliases, icon and motion reads, track bytecode
  provenance, close slot and derive reads, select state parts and
  instances, visit expression operands, compare digests and format
  paths. `flow_rows` and `node_ids` supply the typed arena rows.
  Rust supplies all operands in syntax order, resolves style roles and
  admissible rows, reads ancestor manifests, decodes the map, traverses
  nested JSON and materializes the selected sites.

## Joining and release

Include graph/sources.lsrk once for the edit path. Stage the CLI shared schema and the unchanged app parameter operations
beside the consumer. `oracle/providers.py` assembles lowerer operations
from the local copies. `oracle/check.py` gives the exact order. The
core-eval width constant comes before the group modules. Move all imports
to the top once. The provider copies are verified against the CLI's
lowerer, core-eval and base snapshot 007. See NOTES.md before linking
another group that also stages the same operations.

The internal byte packets borrow UTF-8 from typed inputs. Their little
endian u32 IDs are offsets within one packet. Strings and lists begin
with byte and element counts respectively. Ordered tuples contain only
their fields. The packer is the trusted constructor. Packets are private to this adapter. Standalone strings are checked at entry or
borrowed from typed strings. Keep input and output loans disjoint.
K owns temporary queues, propagation marks and the order of all emitted
IDs. The caller supplies fresh publication storage, discards it on
refusal and retries a short buffer against the same lease. Only the
returned prefix is published. Internal arenas die at return. The edit
host retains both the overlay and the preimage through rollback.

## Reproduction

Source the lane environment and run `./check.sh` here. Outside a lane
supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE. An archive without Git metadata also needs EXACT3_PIN. The
pinned Rust toolchain, Python 3, Node and the CLI sibling files are
required. Build products live under CARGO_TARGET_DIR. Cargo runs offline
and locked. The harness creates a marked scratch copy for the paired
run and never edits the given source tree.

* `./check.sh` rebuilds native and Wasm, checks fresh Rust answers against
  committed vectors, runs optimized, sanitizer, Pilot and Wasm tests,
  compares generated inputs and supplemental fixtures, exercises the
  adapter controls, verifies mutation records, runs both Cargo suites
  and traces each assigned case in isolation. See evidence.json and oracle/integration.json.
  The comparison gate rejects new named failures, missing assigned cases
  and missing calls in the design fixtures. A baseline failure still
  disqualifies rung 3. Check both recorded Cargo exits independently.
* `./check.sh build` produces the native K library with Lean checking.
  `./check.sh replay` runs the three native and interpreter arms from
  committed data without a Rust tree. `./check.sh verify` refreshes the
  differential evidence only. `./check.sh capture` refreshes the vectors.
* `./check.sh sweep` refreshes stale mutation records using kmutate.
  The verification key includes the compiler, the exact joined inputs
  and executable test bytes. For each of up to 40 faults per file, first
  compare on Wasm and use all three other arms on survivors. The
  equivalence ledger must match the surviving changes.
* `./check.sh bench` prints seven alternating paired samples and writes
  oracle/bench.json. The workload is whole-name and bare-name checks.

See REPORT.md for the code and scaffolding counts.
