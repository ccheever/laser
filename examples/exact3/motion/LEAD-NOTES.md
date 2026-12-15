# Motion integration

## Group status

[GROUPS.tsv](GROUPS.tsv) is the fixed allocation. All twelve rows were already implemented by the lead and verified at rung 3 when the list was published. There are no open assignments or separate lane implementations to duplicate. The lead maintains the aggregated checks, evidence, declarations and documentation. Each group now has its own sources, check, ledger and evidence. The crate root builds the library in the order in [join](join).

## Shared types

Keep the names and layouts from [types.lsrk](types.lsrk). Compiler 2f0700f0 supports passing a flat integer record between two sibling modules. The [build recipe](PLAN.md#shared-record-build) produces schema.lsrk and imports only referenced names. Keep records with floating, Boolean or nested members and all sums in the joined part. The same declaration must never appear twice in one graph.

## Requests and decisions

The first merge of origin/port/exact3 brought no motion group directories and no requests under a group's “For the lead” heading. No changes to shared layouts were requested or made. Any future request belongs in the owning group's NOTES.md. Decisions and integration failures will be recorded here under the matching group name.

The follow-up merge of f871cbfb9 contains the published manifest and all motion work through b01b25d7d. The motion tree is identical on both commits. There were no separate group directories, failed group checks or requests for types. All twelve groups remain ready and done. The 14 files vendored from base 005 compare byte for byte with the same paths in snapshot 006.

## Group directories

The lead organized the twelve completed groups in dependency order. No published row changed. Each Rust path appears once, in its owning group’s table. Use the [group index](README.md#group-ledgers) to find the check and evidence. A standalone group invocation exercises the same combined library as the root invocation. The original lead files now refer to base snapshot 006.
