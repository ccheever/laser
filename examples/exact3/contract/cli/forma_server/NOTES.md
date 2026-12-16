# Scope

Only the forma_server assignment in GROUPS.tsv. The test oracle stays
at the Exact3 pin. No input source or lead-owned files are edited.

## For the lead

Please publish the walk result from cli_recheck as a CliLease with
store, generation and root tied to the loaded graph. The same lease
must identify the current app params, package roots, file revisions
and view inputs. Provide a projection to file path, source and digest
bytes in snapshot order, with stale and drop operations. The CLI needs
cli_params_of_in from forma_params and cli_describe from forma_view.
CliFsReceipt and CliFsPart stay private to this group across two
modules. No duplicate shared schema is needed.

## Joining the group

Stage the base imports first. Standalone order includes unchanged copies
of four emitter files. Omit the vendor/forma_emit entries when joining
after the real emitter. The server calls its packed-field functions and
cli_forma_marks_only directly. Group-private names start with cli_fs_.
cli_forma_run returns help, usage, server, import, emitter or local
verb tags. cli_forma_serve_run resumes one line. Its states are 0 more,
1 complete, 2 overlong, 3 EOF, 4 grow and retry, 5 invalid cursor.
The first three commit words are the session, generation and sequence.
The synchronous adapter scopes them to one invocation. It exposes no
asynchronous callback that can outlive a commit.

Build history.lsrk as the separate CliFsHistory owner with the sibling
receipts.lsrk type import. oracle/history.py stages the existing issue
queue helper privately in the owner. Release its 258-slot Session on
server close. Slot zero holds the directory. One extra slot permits
staging a new inverse before eviction. Reuse only after destroy.
Session methods are synchronous. The Rust Issued value is a transient
projection at the editor boundary.

## Remaining paths

| Rust file | Evidence boundary |
| --- | --- |
| src/forma.rs | Needs params_of, fold_with, overlay compilation, icon Home resolution, the final IR and diagnostic emitters. Scratch-app filesystem effects use the Rust host. |
| src/forma_serve.rs | Needs a joined walk, checker, views, edits and source map. Rust still owns locks, startup validation, snapshot and journal decoding and JSON replies. |
| tests/it/forma_cli.rs | Three import cases use K syntax in a separate replay. The importers and compiler remain Rust. |
| tests/it/forma_serve.rs | Captures protocol and transaction behavior. The view, export, comparison and import results still depend on Rust. |
| tests/it/forma_serve_base.rs | Four server tests run through K. The last now uses the K parser before stock check_design in a separate direct replay. Column and tuple resolution still need the view producer. |
| tests/it/forma_serve_contract.rs | Contract edit and state history require the joined editor and loaded files. |
| tests/it/forma_serve_rows.rs | Paint, part, hint, shorthand and param edits require the row and lowering producers. |
| tests/it/forma_serve_shadow_columns.rs | Host schema and view columns still supply platform and shadow values. |
| tests/it/forma_serve_slots.rs | Two timing cases now use the K chain index and selection. Rust checks the selected chains. Ten cases use the server. |

For the CLI stage presentation.lsrk and diagnostics.lsrk after order,
adding the base_digits import as in oracle/check.py. The vendored
Forma library builds separately. The test reader provides the Design
type expected by Rust. Direct parse calls in the binary and the local
design check use that reader. Package fold_with remains a provider call.
The new words and temporary-name helpers in the neighboring groups do
not load the graph or answer a retained watch.

The sibling exact-forma folding implementation has its own tests. It
does not provide the missing CLI app graph. This group uses Rust as
an explicit stand-in at that boundary and takes no credit for it.
