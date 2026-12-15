# History port study

## Empty Scene

The first slice specializes an inert game. The only reachable tick
effect is an increment. A u32 input always fits the u64 clock. K hashes
the resulting tick and every part of the empty registration through
the shared base digest implementation. The three zero allocator words
and length-prefixed empty input come from the store and pending-input
formats. No Rust-derived table or heap is needed. The first Lean probe
reported "history.gc_physics_baseline failed certify no_trap" through
gd_hash_bytes. Two fixed sequences of whole words make the lengths
explicit and keep the claim. See evidence.json and oracle/vectors.txt.

Measure batches of 128 fresh runs cycling tick counts 0 to 63. Compare
elapsed nanoseconds, alternating order after warmup and checking outputs.
Count allocation traffic in the same workload. This includes construction
and hashing and says little about a game with nonempty hooks.

Nine pairs in oracle/baseline.csv range from 1.08 to 5.60 ms in Rust
and 2.74 to 4.32 microseconds in K. The second Rust measurement ranges
from 1.03 to 5.11 ms. The counting Rust allocator received 1,005,056 bytes
per Rust batch and zero for the K call path. The K function also verifies
no_alloc. This is allocation traffic, not peak memory. The Rust clock
loop constructs a generic simulation with the full schema. Constant
specialization removes that loop and all its allocation in K. This noisy
control does not establish parity for the engine.

## Control and diagnostics

The unmodified reference supplied 108 observations including all
three restore refusals, empty advances, the confirmation frontier,
and UTF-8 diagnostic text. K checks the recording generation with
Queue's landed guard. The control projection uses scalar and small
record results. The native adapter leaves the original game functions,
schema and payloads in Rust. For the control-only join Lean kept 78
runtime checks. The stateful owner is a separate experiment.

## Owned capture and advance

A session lends a u64 slot table to K. Each entry packs a generation
and a reference count. Checkpoint retention walks the complete root set,
including aliased arguments. On overflow or stale generation it backs
out the acquired prefix in reverse. The release cursor holds the final
reference across each provider completion. An interruption invalidates
the job and preserves its remaining references. The initial local trace
pair representation was removed after Queue landed its packed log.
Queue now validates and advances the window. Delivery computes the order
and transfers the prefixes before the delivery cursor commits. Standalone
checks select whole transitively used declarations in the same order as
the crate. The public prelude still comes from the lead.

The private owner passed the three-arm tests for rollback, poisoning,
trace sharing, retry, fork and rig order. The first large-record Wasm
build reported "undefined symbol: memmove" five times. Constructing a
fresh capture field by field avoided the freestanding link failure.
During a merge a shortened mutation join lost gc_events_pending_reserved
and GC_QUEUE_INVALID. Mutations now run the same join and tests as
the positive cases. No failing build counts as a seeded refusal.
