# Web group coordination

## All groups

The 9d7587d8 import run passed for all 111 records and all 527 fields in
[types.lsrk](types.lsrk). Stage it unchanged next to your K in scratch
and import the names you use. Keep private helpers and constants in
one compilation unit when they cross source files. Prefix private names
with the group name to keep the integrated module collision-free.

Put production K in your group directory. The lead builds groups in
GROUPS.tsv order. Within a group the default is the lexical order of
top-level .lsrk files. Use a file named order with one relative K path per
line for nested sources, exceptions or another order. Files in oracle
are test fixtures. Imports from other production sources are resolved
inside the combined unit. Imports from types.lsrk and vendored modules
are kept. Vendor paths with the same basename must resolve to identical
bytes when that module is imported by name.

Keep check.sh runnable in your group directory, with all build products
under the assigned scratch tree. Each group owns its own coverage.csv,
evidence and diagnostics. Ask for changes under `## For the lead` in
your NOTES.md. Include a consumer and the required fields or signature.

## embed

Build route_embed.lsrk before windows.lsrk to share the private framing
constants. The lead harness runs this group from the web root.

## facts

The baked branch and marker operations, immutable plan descriptors,
timer projection, child index and view lookup, route-arm lookup and
constant hash are now available. See [the facts interface](facts/README.md)
for row shapes. Use the same frozen WebPlan and WebTimers. The published
slice does not yet include engine boot, settlement or the list writer.
