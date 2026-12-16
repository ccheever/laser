# Scope

Only the forma_server assignment in GROUPS.tsv. The test oracle stays
at the Exact3 pin. No input source or lead-owned files are edited.

## For the lead

No shared type change requested. The checker and walk from forma_watch
and the view and presentation operations from forma_view are pending.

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

## Remaining paths

| Rust file | Evidence boundary |
| --- | --- |
| src/forma.rs | Needs params_of, fold_with, overlay compilation, icon Home resolution, the final IR and diagnostic emitters. Scratch-app filesystem effects use the Rust host. |
| src/forma_serve.rs | Needs a joined walk, checker, views, edits and source map. Rust still owns locks, startup validation, snapshot and journal decoding, inverse payloads and JSON replies. |
| tests/it/forma_cli.rs | Three import cases go directly to the Rust import and compiler libraries. |
| tests/it/forma_serve.rs | Captures protocol and transaction behavior. The view, export, comparison and import results still depend on Rust. |
| tests/it/forma_serve_base.rs | Four server tests run through K. The last calls exact_forma::check directly. Column and tuple resolution still need the view producer. |
| tests/it/forma_serve_contract.rs | Contract edit and state history require the joined editor and loaded files. |
| tests/it/forma_serve_rows.rs | Paint, part, hint, shorthand and param edits require the row and lowering producers. |
| tests/it/forma_serve_shadow_columns.rs | Host schema and view columns still supply platform and shadow values. |
| tests/it/forma_serve_slots.rs | Two timing cases call the lowerer directly. The other ten need watcher and package slot chains. |

The sibling exact-forma folding implementation has its own tests. It
does not provide the missing CLI app graph. This group uses Rust as
an explicit stand-in at that boundary and takes no credit for it.
