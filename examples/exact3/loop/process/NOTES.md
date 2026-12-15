# Process group

The interface is in README.md. Shared definitions stay in types.lsrk.

## For the lead

No shared type change requested.

## Protocol

The driver retains a zeroed 48-word state, a private handle table per job
and initialized bytes. Never edit state between calls. Keep input stable.
Completion slots and generations echo the request. Zero with status 4
leaves the current request pending, including a stale completion. Action 2
queues cancellation until the outstanding reply arrives. Reusing a driver
requires a fresh private table. Access to a retired table is forbidden.

Operation 4 receives lifetime seconds, fractional nanos and the writer PID
as little-endian words followed by raw path bytes. Supply input length plus
4096 initialized bytes. Words 20–28 hold lifetime, PID, expiry, file, lock,
temporary file, holder, holder path size and serialized size. The holder path
starts at byte 192. The output prefix carries either JSON for the atomic write
or the busy diagnostic. Flags 40–47 create the parent, open without truncation,
try lock, read the clock, create a temp, write all, flush and persist.
54 reads the busy holder. Flag 49 with op zero is a live lease. Action 1
there requests check 48 and action 2 releases. Flags 50–53 remove the holder,
unlock, close and discard an unpublished temp. Errors use word 15. Values
40, 42, 48, 54 and 55 identify invalid parent, busy, expired, corrupt and
storage or read failure. Host errors use IDs from 100. Missing file is 2.
