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

Operations 1 and 2 receive two little-endian words for merged and lossy.
The driver lends a prepared command. Registrations, logs, watcher, candidate
and command occupy slots 1 through 6. Host effects 32–35 clone a stream,
sleep milliseconds, rewind and subscribe. Flags 106/110/118 query expiry,
107/111/117/128 pending signal, 108/112/116/129 stop, 109 watcher startup,
114 test marker, 130 raw observation. Wait returns the optional exit code
(0xffffffff absent) and consumed microseconds. K rounds CPU up to ms.
Words 20–25 hold merge, stop and ownership, 26–29 timeout, code, CPU and
elapsed ms, 30 raw length, 31 command ownership, 32 lossy flag and 33 success.
The adapter invokes lo_process_lossy for lossy output after wait.

Operation 3 receives limit seconds and fractional nanos. The driver lists
the private group directory once at flag 60, with each name preceded by a
little-endian u32 length. Flag 61 reads one selected file. K snapshots all
metadata and requests start time at 62. Probe 63 uses signal zero. Operation
36 at flag 64 requests wide ps for the PGID in offset. Flags 65 and 68
return elapsed nanoseconds, 66 requests group termination, 67 unlinks and
69 sleeps. The adapter only runs with private test directories. A missing
leader retains the original's unknown-identity branch. Never supply an
untrusted directory. The deadline refusal starts at word 9's offset.

Operation 5 takes root length and home length followed by both byte strings.
The current projection accepts an absolute root and optional home. K walks
the ancestors and processes include frames. The driver answers stat 80,
canonicalize 81 (op 37), read 82 and nested SHA-256 callback 89. For 89
the adapter calls base_sha256 in an independent K library built unchanged
from vendor/base/digest.lsrk. Please stage this dependency separately
for the complete adapter. Its indentation differs from the group's source.
The 006 TOML and JSON files are already in order. K keeps bounded regions
for frames, seen paths, hash input and replies. Current adapter provisions
64 KiB each. Reader text is 8192 bytes with 8192 event words.
