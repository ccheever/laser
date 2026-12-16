# Projection integration

## For the lead

Use join.list for production. For the native bridge, build with
`--owner CeProjectionSizes --lean --release --emit-abi` and the static
library option, leaving the native target implicit. The Rust binding
needs ce_bindings::host::Session as well as the scalar exports.
Call oracle/adapter/install.py install(src) after the other group
bridges in scratch. The bridge replaces the image_intrinsics BTreeMap
declaration in state.rs. Check any rewritten state initializers too.

At e8e8008207 the 185-input assembly passed laser check with zero
diagnostics. Routes, publish and shared/projection_store.lsrk have
landed. Their current interfaces cover selections, publication steps
and the developer style snapshot. The following live storage and
session interfaces are still needed. Projection uses temporary loans
and group-private records meanwhile. See BLOCKERS.md for the separate
contract fixture failure.

### Requested scene owner interface

Please expose session-scoped operations on CeStaged.items and
CeProjection.tables for allocating, reading, installing and releasing
rows and their child and side-table storage. For the absent owner the
needed row carries node, generation, kind, flags, x_bits, y_bits,
width_bits, height_bits, children_offset and children_count (all u32)
and one checked handle to its child pool. Other groups should borrow
by handle until revision acknowledgement. The local candidate uses
indices and stores the frame bits in a private CeProjectionEdit.

For structural acceptance we also need an atomic consume operation on
the same table owner. Given the previous generation, handles for moved
items and fresh side stores and the repair plan, install once or leave
the previous generation live on refusal. Releasing an unaccepted
candidate must preserve all borrowed items.

### Requested session interface

Please expose a checked session handle and a reader loan mapping a
node and generation to its mounted slot, resolved source bytes, scene
revision and current frame. Provide a batch operation on that session
equivalent to CoreSession.set_intrinsic_sizes, taking slot IDs, width
and height bits and a clear flag. Refusal must leave the prior layout
live. Only acceptance advances the retained dimensions and observation.
The group owns CeProjectionSizes and its typed dimension arena.
