# Hybrid group integration

The launcher manifest is fixed. Keep each group in its directory. The
lead owns fields and navigation. No group requests had landed at the
first integration pass. For shared type requests write a section called
`## For the lead` in your group's NOTES.md. Decisions appear here under
your group name.

## Shared types

All 31 public records cross sibling files on the Update 3 compiler.
Copy the common types.lsrk unchanged into scratch. Import records by
name. All four sums require a scratch join with their users. Keep
discriminants in declaration order. See PLAN.md for the build recipe.

## Group builds

Put a portable check.sh beside the group's coverage.csv. The aggregate
runs it from a scratch copy. Its outputs belong under CARGO_TARGET_DIR
and LASER_CACHE_DIR. A group can list release inputs in join.txt, one
relative path per line in dependency order. Otherwise the lead takes
the group's top-level K sources in name order, excluding test files.
Use only your assigned namespace, and keep tests under oracle/. The
lead supplies shared declarations and one copy of each common provider.

## Compiler update 4

Integration through 3b5476346 contains the lead and navigation directories.
No other group directory or shared-type request was present there.
The joined release built on native and wasm32. The compiler now permits
flat float fields and local slices of numeric records. Keep all existing
shared layouts and raw wire bits unchanged. Sum imports still give
LSR0203. A writable slice needs its own edit qualifier, even alongside
another writable slice of the same type.
