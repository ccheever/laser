# Processor integration

Keep the numeric stage, vector file and primary evidence keys for the
linked, targeted and Wasm runners. Additional typed replays use a
separate stage. The current report from each run is written under
`$CARGO_TARGET_DIR/vulkan_processor/evidence.json`. The root runner
currently reads the committed group snapshot after invoking the check.

## For the lead

Both processor seams are in use in [record.lsrk](record.lsrk).
`GvProcessRecord` points into a K arena of capacities and full-width
held core IDs. Its `most` field indexes the arena so that an absent
core stays distinct from usize::MAX. `GvProcessorBlock` owns the
numeric rows used for block validation and the eight summary spreads.
The processor test helpers are private to the admission executable.
The Linux gpu-census overlay belongs to the root.

The published records suffice for these synchronous calls. For sharing
a complete block with another group after the call, please publish a
companion to `GvProcessorBlock` keyed by its row ID. It needs start and
end core IDs (u64 each), changes (u32), capacity and both endpoint
clocks (f64 each), threads (two u32), process and thread user and
system time (four u64) and a presence mask. The owner must also retain
the histogram length, two counter triples and switch pair addressed by
the existing offsets. The current consumer reads auxiliary measurements
from its loan and reconstructs the Rust fixture's return value. No
shared row or table index escapes the call.

At 2eb275736a the root `./check.sh build` exits 1 with

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

A separate probe of the combined builder used three in-memory path
corrections. Resolve WORKER_OWNER under workers/owner, read access/join.txt
alone (it already includes the owner units and access/owner/order.txt is
gone), and resolve windows/live.lsrk's surface_entry.lsrk to the shared
surface.lsrk as windows/oracle/run.py does. All 106 sources from 15 groups
with 32 shared modules then built on native64 and wasm32. Lean approved
5,238 of 8,148 sites on each. The root and other groups are unchanged.
