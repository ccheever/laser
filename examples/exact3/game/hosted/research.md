# Hosted experiment

The first comparison uses the bounded timing log from tape_and_timing.
The reference sees an empty clear, records through 1024 and 1049, clears
and refills, then receives deterministic batches from seed 731. Lifetime
totals survive clear. Rust exposes a reference to VecDeque, so the ABI must
retain that typed view. K directs eviction and counts, with three u64s per
log. The private test starts next to saturation, unreachable by a practical
push trace. The first test link failed on the new Apple SDK's arm64e.x1
TAPI targets. Selecting the installed SDK 26 for Laser fixed all three arms.

The target Rust crate excludes wasm32 at the crate root. Native trials are
the integration target. The timing comparison alternates arms and checks
every retained sample and both counters. Storage is object size plus retained
capacity, excluding allocator metadata and ephemeral stack.

## Ownership at native integration

The adapter binds the Rust public types to numbered effects. It holds the
actual Session, InputQueue, user callbacks, OS handles, Replay History,
device commands and reusable storage. It dispatches K requests synchronously.
The directory example's growing owner cannot itself hold those foreign
objects. K instead keeps a private fixed-width world layout, makes staged
copies for restore and device changes, and controls admission, clock credit,
callback selection, timing, retention and publication. A queue refusal
retains the queue's own stamp and admission accounting.

The envelope reads sections in execution order. Earlier settings, queue,
post and record errors precede trailing-byte rejection. Only the last effect
publishes new slots and handles. The observer keeps binary search probes
separate from timing. Its saturating log remains visible as a borrowed
Rust VecDeque. The timing comparison in oracle/baseline.txt has columns
round, pushes, Rust ns, K ns, Rust retained bytes and K retained bytes.
Round zero warms both arms. The K path spends eight additional bytes per
log in this comparison. The order trend in the first pairs warrants a
separate controlled comparison before any performance conclusion.

K controls the field table, schema traversal with an explicit stack, canonical
numeric display, control escapes, waiting values, compaction, whole-record
sequence and raw snapshot scan. The adapter serializes foreign Shape nodes
without selecting display behavior and lends output buffers. K gets the
current Published value or withdrawal from the session. Caller-owned output
is installed only on successful serialization.

## Dependencies

The vendor tree mirrors the source paths under examples/exact3. Base snapshot
005 provides UTF-8, case properties, radix, codec, ordering, number display,
JSON unquoting and ignored-value scanning. Host provides view and scale,
origin and byte helpers. Device supplies the lifecycle, manifest supplies
SHA-256 and session provides the live clock and format gate. The full Rust
session, device, replay and render objects remain external effects, including
shader decoding, tape calls and actual GPU work. The replay history and
render-core declarations are reference snapshots, outside the joined code.
The join retains the original definitions and removes sibling import lines
and dependency export annotations. Private record calls still require the
single-module build. No frozen type was changed. No temporary implementation
of a missing dependency is linked.
