## For the lead

The two inherited implementations already use the shared diagnostic batch
and statement walk. No shared type changes requested. This directory uses
physical lines per BRIEF.md. The aggregate inventory adds the final empty
segment in each file.

Include `collect` in the grants libraries and bindings. The group adapter
install script now lists it. The shared integration driver consumes that
list without a change. The account fixture uses the lead's existing
contract/syntax lexer and base snapshot. The user-visible CLI assertions
remain in the Rust tests.

The separate group run passed 1,953 cases in each of the three native
modes and Wasm. All 18 named grants, account and MIDI cases report ok
in both Cargo builds. The TypeScript case exits before the bundle
assertions on this host. Both final suites had the same 117 Contract failures, including
the preflight watcher error. Keep these rows at rung 2.


## Adopted operations for src/grants.rs

The 401-line source is complete at rung 2. All three entries in SEAMS.tsv
refer to this one row. No additional shared definition is needed.

| Entry | Implementation | Checks |
|---|---|---|
| CompileError | publish_warnings.lsrk imports the shared record and the diagnostics batch. K emits both the six-word record and message range. | Skip publication and change a returned ID. |
| grants::commands | walk_statements.lsrk owns the stack and authored order from breadth-first child ends. | Skip the walk and substitute breadth-first order. |
| grants::sources | files.lsrk selects host operations, commits the path store and IDs with cli_grant_path, then sorts and selects the inputs. collect.lsrk commits the literal ranges. | Skip or replace path insertion, sorting and collection independently. |

The binding list in oracle/adapter/link.rs exports cli_grant_path from
the existing files library. No extra library or change to the join is
required for that entry.
