# Forma edits and history

This group covers the five private binary modules and their assigned integration cases.
The public history functions live in the binary too. The Rust library has no path into
them. The target interface below includes crate-visible items. See coverage.csv for
which parts exist and evidence.json for what ran. The table describes the
planned interface, including the shared records that await a full store pass.

| Rust module | Rust item | K counterpart | State and release |
|---|---|---|---|
| forma_contract | ContractOp, Named | cli_fe_freeze with CliContractOp (34), optional file and op tuple | Edit store owns variant cells and ordered targets until commit or refusal. |
| | owned, owned_kept | cli_fe_graph, cli_owned_kept | Session retains the last whole graph's file list. A scan owns directory requests and deduplication. |
| | split, string_literal | cli_split, cli_string_literal | Edit store owns disjoint op lists and literal bytes. |
| | inverse, restore, depth | cli_inverse, cli_restore, cli_depth | Edit owns original line ranges and newline flags. History retains a copied inverse. |
| | edit, file_of, files, plan | cli_edit, cli_file_of, cli_edit_files, cli_edit_plan | Edit owns pending overlays, ordered refusals, diff and inverses. Only publish changed files after compile approval or undo. |
| forma_param_lines | ParamLine, line_of | CliParamLine (38), cli_line_of, cli_param_line_add, cli_attribute_insert | Request owns strings and ordered attribute pairs. |
| | add, remove | cli_fe_add_line, cli_param_line_find, cli_param_change | Edit owns line selection and scratch until replacement succeeds. |
| forma_rows | AtRow, Refusal, From&lt;String&gt; | CliAtRow (41), CliRowRefusal (42), cli_row_refusal | Request owns row and digest. Refusal owns message and one-based location, default 1,1. |
| | paint_row, check, value_range | cli_paint_row, cli_row_check, cli_value_range | Borrow lowering IDs and syntax spans from pinned input. Return disposition and half-open replacement offsets. |
| | splice, style_row | cli_splice, cli_at_row_order, cli_style_row | Edit owns digest check, duplicate detection, descending order and replacement. |
| forma_ops | parse_ops, optional, required | cli_parse_ops, cli_optional, cli_required | Request owns decoded fields. Edit owns operation order, default path selection and first error. |
| | params, param_names, param_values | cli_edit_params, cli_param_names, cli_param_values | App index owns identity and vocab. Transaction owns per-file spelling, range checks and ordered diagnostics. |
| | seen_files, files_json | cli_seen_files, cli_files_json | Snapshot owns digests. Request owns sorted result. |
| forma_history | edit_json, compare, revert_plan | cli_edit_json, cli_history_read, cli_state_edits, cli_history_compare, cli_history_context, cli_revert_plan | History owns ordered pairs, key union, edits, moved files, conflicts and delayed unsets. It borrows current versions. |

## What runs

oracle/lookup.py joins lookup.lsrk and the ordered core in sources.txt.
It moves the base_map_bytes import beside the core imports. The first
core file imports the
text and SHA-256 providers from base snapshot 007 and cs_state_of from
Contract syntax. oracle/vendor.py stages the state API with its constant
and four helpers from unchanged syntax files. At the crate join, stage
the providers once and use the group's order after shared.lsrk.

* cli_fe_keys borrows bytes, ranges, opaque values and disjoint table
  backing. It clears the buckets, interns a prefix and resolves a suffix
  without inserting misses. OS paths use Unix component equality. An
  initial relative dot, the root and parent components remain distinct.
  Graph IDs and token keys compare raw bytes. A repeated snapshot path
  selects the last successfully parsed file. Within that file the first
  line for a token wins. Style declarations and current history files
  also use the first occurrence. The Rust loader still accepts a path
  map of the overlays selected by K.
* K decodes the eleven design operations and Contract requests, orders
  digest maps, selects files and checks history pairs. It uses file and
  token keys to resolve the spelling left by earlier operations. A set
  or conditional unset may respell a library parameter. A whole unset
  preserves its spelling. The lead’s lowerer modules resolve declarations and select fold inputs.
  The spelling index supplies substitutions from the vendored lowerer.
  Rust supplies the loaded token and component metadata.
* cli_at_row_add freezes a selected coordinate and cli_at_row_find
  checks the payload index. cli_at_row_order admits the whole batch
  and returns the descending permutation. No payload moves. K uses
  cli_param_word and cli_param_line_add for new declarations. The
  attribute list uses the eight Contract syntax ordinals. The adapter
  carries the encoded line until add. Remove looks up a borrowed
  declaration by name with cli_param_line_find.
* K selects written attributes, expands physical style IDs with
  cl_cli_row_styles, combines expression tags,
  orders row edits, validates digests and finds replacement ranges. It
  rewrites state blocks and parameter sections over parsed declarations.
  Rust still supplies Contract parsing, formatting, the layout predicate, traversal
  order, expression tags, JSON decoding, numeric display, some diagnostic text and the outer transaction.
* cli_edit_plan builds an arena of typed rows over borrowed path bytes.
  It chooses Contract files, schedules placed rows before named edits and
  restores, then reports the first absent operation target. Rust supplies
  payloads, applies each command and submits changed files for approval.
  For path tables above 64 KiB, the adapter interns paths using bounded
  raw byte comparisons in K. Only the key and the checked suffix enter
  the table. The original path remains available for every output.
  A long diff path occupies two marker slots in the K-generated header
  until the host expands them. The body can contain embedded NULs.
* A CliHistoryRead range holds each version’s literal and spread
  membership. K compares rest IDs and uses cli_state_edits for the
  first literal per key. cli_state_order adds changes to the common
  border order. The caller decodes a single edit at a time. K finds
  current and overlapping rows with cli_state_find and cli_history_find,
  checks comments before unsets, chooses revert dispositions, and computes
  inverses, restored bytes and unified diffs. The combined adapter uses
  the Forma group's K design parser and design history. Rust still reads
  Contract literals, batches unsets and assembles the final JSON.
* cli_owned_kept accepts a split between current and retained paths. A
  complete graph replaces the retained list. An incomplete one requests
  metadata in earlier path order and sorts and deduplicates the result.
  Request 21 is a local is_file query. The host retains the byte backing
  and app directory handle until completion. Each nine-cell reply must
  match the session, generation and sequence. The session keeps the last
  whole list. cli_fe_graph filters the loaded
  source table against app and package roots. Rust discovers the paths
  and compiles edited overlays. cli_fe_diagnostics orders the returned
  errors and selects parameter hints from their exact names.
* The group-only adapter uses Rust's exact_forma designs as a control.
  The combined adapter replaces those calls too. oracle/design.py stages
  the four exports and their dependencies from 19 unchanged Forma files,
  making non-exported helpers private in scratch to avoid duplicate base
  symbols. The remaining external interfaces are listed in repro/README.md.

The ABI uses scalar queries, pure writers and a synchronous request log.
It does not publish a CliStoreRow root. The private packets have a u8 tag,
a little-endian u32 payload length and payload. Keys and returned strings
use u32 byte lengths. An absent optional string has length 0xffffffff.
Projection indices address only the current borrow. K owns transient
arena order, duplicate selection, private counters and result construction.
The caller lends initialized disjoint backing and drops it after decoding.
A writer returns the published length or a negative status. Short storage
is -1, malformed input -2, and overflow -3. Further negative codes identify
domain refusals for the typed adapter. A failed write publishes no prefix.
Packet results start with zero for success or one for an error message.

## Reproduction

Provide LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and RUSTUP_TOOLCHAIN.
RUST_TREE selects the Rust checkout and defaults to EXACT3_BASE.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to reuse warm caches.
Otherwise the check creates scratch directories. Use the pinned Rust tree and offline Cargo cache. The
harness works in a disposable copy under CARGO_TARGET_DIR. Rust tests
are unchanged. All normal comparisons use committed answers.

| Command | Scope |
|---|---|
| ./check.sh | Run the standalone replay, group checks and sampled mutations, then the combined provider checks and integration suites. Both phases report failures. See evidence.json and oracle/trace.json. |
| ./check.sh --group | Fresh capture, differential sweeps, Lean, three K builds, Node, targeted mutations and the 82 linked cases. |
| ./check.sh --k-only | Build both libraries without Rust, replay all group cases and the selected provider vectors across four targets. Writes oracle/standalone.json. |
| python3 -B oracle/diff_progress.py && ./check.sh audit | Up to 40 seed-6 kmutate samples per changed production file, two jobs, with the affected vectors and misuse checks. Writes oracle/mutations.tsv. |
| python3 -B oracle/lookup.py | Verify or regenerate the separate 40-fault lookup ledger with its table dependency and fixed replay. |
| ./check.sh audit --retry | Retest files with survivors in the last audit using the same seed, retain the initial evidence and record the new results. |
| ./check.sh trace | Link the additional K design provider, compare generated designs, run bypass checks and record per-test K calls. Add --suites for the combined broad Forma and package runs. |
| python3 -B repro/providers.py | Build the dependency manifest and reproduce missing imports. |
| ./check.sh bench | Nine alternating optimized sample pairs and a separate paired-process memory measurement. |

The comparison exits 0 when stock and both adapters agree. Exit 1
indicates a discrepancy or harness error. Exit 2 indicates an unpaired
failure. A matching stock failure still blocks rung 3. The Cargo exits,
failed test names, status differences and target failures are recorded.
See AUDIT-RESPONSE.md and mutation-survivors.tsv. The K-only run needs no Rust checkout. It imports the lead modules listed
in oracle/shared.txt from the parent CLI tree. The scratch build stages
them as hard links and never writes through those links. The
published base digests live in oracle/base.json. Inside the repository
the check also compares the latest snapshot byte for byte.

The shared module list lives in oracle/shared.txt. The scratch library calls the compiler-generated FFI through an isolated
local fe-abi crate. The original library keeps its unsafe-code prohibition.
The comparison checks every binding with a skipped call and also replaces
the result of every binding after the call. See
oracle/runtime.py. The sampled mutation ledger records the compiler pin
for each file. The cache key covers the joined sources, shared and
vendored files, scripts, vectors and generated replay programs.
A focused Wasm replay runs first. Accepted changes receive the complete
join with additional guards. The directed cache stores hashes of both
the original and mutated joins. A directed refusal requires a failing
vector after a successful baseline and two successful builds.

The lookup trials use only lookup.lsrk and the published table module.
The core trials continue to run their original join. The production
replay and both adapters use the combined sources. The lookup ledger
records the input, command and result hashes. The linked native oracle
compares batches against Rust BTreeMap for a million raw and a million
Unix path inputs, with both keep-first and replace policies.

The default whole check runs the two additional focused probes before
the general ledger. The diff probe checks backward progress before
entering the suffix loop. The line probe reruns the current helper with
a one-byte arena, so a failed append must return the exact status.
The two *-progress.json files record the extra commands and test hashes.
For a manual sweep with a changed diff or line loan, run the paired
command in the table. Running only the general stage on a new diff
can time out before reaching the helper test.

## Source counts

Only the first row is group implementation code. The other rows are
scaffolding or dependencies. Counts exclude vectors, generated bindings
and build output.

| Source | Lines |
|---|---:|
| Production K in sources.txt and lookup.lsrk | 2,434 |
| Rust adapters | 1,394 |
| Other Rust oracle code | 1,088 |
| Python harness | 1,900 |
| K guards and tests | 1,085 |
| Node harness | 8 |
| Shell entry | 39 |
| Provider probes | 97 |
| Vendored base | 563 |
| Vendored syntax | 1,590 |
| Vendored forma | 3,906 |
| Vendored lower | 1,856 |
