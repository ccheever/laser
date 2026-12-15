# Game 3D group integration

## Shared interface

The 91 shared records and 502 fields remain frozen. All 91 import
unchanged. The read-only material and finish graph runs with native
optimized, sanitizers, Pilot and Wasm. See oracle/modules.py for staging
the files as siblings. Record calls with writable slices and float
record fields still require a join. See BLOCKERS.md for diagnostics.

The root check reads GROUPS.tsv in dependency order. Put production K
source paths relative to your directory in sources.order, one per line.
List only your implementation, without the root schema, vendor or test
suffix. Place helper declarations before use and prefix private symbols
with the group name. A group can provide providers.order listing any
additional K units it needs before its own sources. Keep a check.sh and
coverage.csv in your directory. The root check runs each available check
and verifies the joined sources. Send shared layout requests under
`## For the lead` in your NOTES.md. No requests were present at the first
integration after the handoff.

## Sun

The lead owns sun. Atlas, maps and producer can borrow G3Shadows from
types.lsrk. Call g3_cascade_room for guard texels. The sun README gives
the input and output spans for the live fit.
