# Motion integration

## Group status

[GROUPS.tsv](GROUPS.tsv) is the fixed allocation. All twelve rows were already implemented by the lead and verified at rung 3 when the list was published. There are no open assignments or separate lane implementations to duplicate. The lead maintains the aggregated checks, evidence, declarations and documentation. The motion library remains available at the crate root in the order in [join](join).

## Shared types

Keep the names and layouts from [types.lsrk](types.lsrk). Compiler 2f0700f0 supports passing a flat integer record between two sibling modules. The [build recipe](PLAN.md#shared-record-build) produces schema.lsrk and imports only referenced names. Keep records with floating, Boolean or nested members and all sums in the joined part. The same declaration must never appear twice in one graph.

## Requests and decisions

The first merge of origin/port/exact3 brought no motion group directories and no requests under a group's “For the lead” heading. No changes to shared layouts were requested or made. Any future request belongs in the owning group's NOTES.md. Decisions and integration failures will be recorded here under the matching group name.
