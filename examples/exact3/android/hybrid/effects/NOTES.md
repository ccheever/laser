# Effects handoff

The lead's group supplied the starting oracle, shared declarations and
release manifest. The group still uses that driver. The nine release
files join in [manifest order](join.txt) with the clipboard and schema
providers, base 007 and the lead's diagnostics. The current checks use the
published types unchanged. The launch, loader, plan decoder and value library have
separate symbol prefixes. Their build inputs live under vendor/loader.

The group check builds the release with flight and session for the
capability-door cases. Standalone replay needs only the effects inputs.
The joined adapter installation is enabled only in the group's own
verification process. The lead can still install effects in the full
crate once and supply every other adapter in group order.

Only the original tests count as upstream passes. An extra Ibex
probe uses the scanner declarations without the platform scanner.
It completes concurrent requests in reverse order. No JVM or device
test counts toward K replay of Kotlin. No Rust workspace consumer
exists for the second half of rung 3.

The timing workload alternates 100,000 decodes of three identical
header pairs in Rust and K. The report excludes one warmup pair and
uses the median of nine paired ratios. The owned allocation estimate
and the additional scratch bytes are separate.

## For the lead

The five local-call APIs are in the release manifest. The active
directory stores K ranks, opaque capabilities and script objects
follow those ranks, and the engine supplies admission and verdicts.
The pending API returns u64::MAX if either the word or byte bank
exceeds u32::MAX. This includes a legal Rust queue made from two
individually representable frames. To cover that case, please expose
a segmented pending store with u64 logical offsets, a per-segment
u32 reserve and an output cursor for revocations followed by admitted
frames in ticket order. The existing five-word header and eight-word
slots need an explicit way to address the next segment. Keep admission
and a consumed continuation stable between segment reads.

The shared packet store now backs the started queue and the shared
abort and exchange APIs drive dispatch. A single AhPacketBank caps
aggregate waiting payloads at u32::MAX bytes. To represent larger
Rust queues, please expose segmented packet ranges, incremental append
and read, and a retirement cursor keyed by the original ID.
ID zero is now legal. K issues an explicit replacement result and
retains a superseded start until dispatch or cancellation. The
adapter releases the previous loan at that request. No additional
slot-table API is needed for rollover.

The two size witnesses in [repro](repro/) exercise the actual shared
entries without allocating GiB of memory. Run `python3 repro/check.py`
from this directory with the pinned lane environment.
