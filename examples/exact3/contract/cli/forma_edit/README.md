# Forma edits and history

This group covers the five private binary modules and their assigned integration cases.
The public history functions live in the binary too. The Rust library has no path into
them. The target interface below includes crate-visible items. See coverage.csv for
which parts exist and evidence.json for what ran. The table describes the
planned interface, including the shared records that await a full store pass.

| Rust module | Rust item | K counterpart | State and release |
|---|---|---|---|
| forma_contract | ContractOp, Named | CliContractOp (34), optional file and op tuple | Edit store owns variant cells and ordered targets until commit or refusal. |
| | owned, owned_kept | cli_owned, cli_owned_kept | Session retains the last whole graph's file list. A scan owns directory requests and deduplication. |
| | split, string_literal | cli_split, cli_string_literal | Edit store owns disjoint op lists and literal bytes. |
| | inverse, restore, depth | cli_inverse, cli_restore, cli_depth | Edit owns original line ranges and newline flags. History retains a copied inverse. |
| | edit, file_of, files, plan | cli_edit, cli_file_of, cli_edit_files, cli_edit_plan | Edit owns pending overlays, ordered refusals, diff and inverses. Only publish changed files after compile approval or undo. |
| forma_param_lines | ParamLine, line_of | CliParamLine (38), cli_line_of | Request owns strings and ordered attribute pairs. |
| | add, remove | cli_param_change with adding true or false | Edit owns line selection and scratch until replacement succeeds. |
| forma_rows | AtRow, Refusal, From&lt;String&gt; | CliAtRow (41), CliRowRefusal (42), cli_row_refusal | Request owns row and digest. Refusal owns message and one-based location, default 1,1. |
| | paint_row, check, value_range | cli_paint_row, cli_row_check, cli_value_range | Borrow lowering IDs and syntax spans from pinned input. Return disposition and half-open replacement offsets. |
| | splice, style_row | cli_splice, cli_style_row | Edit owns digest check, duplicate detection, descending order and replacement. |
| forma_ops | parse_ops, optional, required | cli_parse_ops, cli_optional, cli_required | Request owns decoded fields. Edit owns operation order, default path selection and first error. |
| | params, param_names, param_values | cli_edit_params, cli_param_names, cli_param_values | App index owns identity and vocab. Transaction owns per-file spelling, range checks and ordered diagnostics. |
| | seen_files, files_json | cli_seen_files, cli_files_json | Snapshot owns digests. Request owns sorted result. |
| forma_history | edit_json, compare, revert_plan | cli_edit_json, cli_history_compare, cli_revert_plan | History owns ordered pairs, key union, edits, moved files, conflicts and delayed unsets. It borrows current versions. |

## What runs

The fifteen files in sources.txt form one K module. The first imports the
text and SHA-256 providers from base snapshot 006 and cs_state_of from
Contract syntax. oracle/vendor.py stages the state API with its constant
and four helpers from unchanged syntax files. At the crate join, stage
the providers once and use the group's order after shared.lsrk.

* K decodes the eleven design operations, splits Contract operations,
  preserves the order of field errors, selects files, orders digest maps
  and validates history pairs. The input is a decoded Value. The scratch
  adapter copies its nodes, tags and byte lengths without selecting ops.
* K computes literal escaping, replacement ranges, placement validation,
  duplicate detection, descending application order and state insertions,
  rewrites and removals. cli_edit is the single byte-range substitution.
  The outer edit dispatcher and transaction still run in Rust.
* K validates parameter lines and edits sections given component and
  parameter names and spans. K computes the inverse and the one-hunk diff,
  restores lines, scans comments, compares history keys and border order,
  checks comments before unsets and chooses a revert disposition.
* Rust retains parsing and formatting, graph and session effects, app
  parameter resolution and folding, the lowering and syntax lookups for
  rows, transaction approval and publication. It also projects history
  literals, computes current-version and overlap inputs to the disposition
  query, batches unsets and assembles JSON and some diagnostic text.

The current ABI uses the scalar queries and pure writers in PLAN.md.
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

Source the lane environment or provide LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN
and RUST_TREE. Use the pinned Rust tree and offline Cargo cache. The
harness works in a disposable copy under CARGO_TARGET_DIR. Rust tests
are unchanged. All normal comparisons use committed answers.

| Command | Scope |
|---|---|
| ./check.sh | Stock package and dependent, capture, group checks, linked suites, sampled mutation audit and evidence.json. Returns failure if either package run fails. |
| ./check.sh --group | Fresh capture, differential sweeps, Lean, three K builds, Node, targeted mutations and the 82 linked cases. |
| ./check.sh --k-only | Standalone production build and committed replays with Rust inputs removed. Writes oracle/standalone.json. |
| ./check.sh audit | Four seed-1 kmutate samples per production file, with the affected vectors and misuse checks. Writes oracle/mutations.tsv. |
| ./check.sh bench | Nine alternating optimized sample pairs and a separate paired-process memory measurement. |

The adapter is 448 lines of handwritten Rust. Other oracle code comprises
598 Rust lines, 747 Python lines, 8 JavaScript lines and 55 K guard lines.
The shell entry has 19 lines. These figures exclude generated bindings,
recorded answers and the 2,080 vendored K lines. The lead's cli_compare
name also denotes an agent comparison. See NOTES.md for the requested
history spelling and the remaining integration boundaries.
