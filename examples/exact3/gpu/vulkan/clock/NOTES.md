# Joining the clock group

The eleven entries of join.txt use the existing core timing and workers join
providers. The test adapter imports the workers ThreadJoin adapter only in
scratch. No duplicate provider or schema is part of this group's join.
The original four exports retain the lead's mutation sites. New exports
and the exact storage order are documented in README.md.

## For the lead

No schema changes requested. The live integration needs the queue owner to
hold one closing device, an instance and its replies until reopen commits.
The presentation owner must supply the live chain directory, native timing
dispatch, and serial and loss observations. The clock group's mode wrapper
can drive one core FIFO per chain. The Android request protocol needs the
real NDK caller and generation-owned handle table.

Native execution here uses a disposable Darwin configuration. The game host
test deliberately selects its hostless code in the test translation unit.
Neither supplies evidence of Vulkan driver or Android execution.

The unmodified root `./check.sh build` rejects the inventory before it
reaches this group. The first error is
`workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']`.
Admission also has image, maps, property, select and stream outside its
manifest. Please classify the standalone owner sources explicitly in
oracle/combined.py or their owners' manifests. The group-only check uses
the declared providers. No shared record changes are needed.

The integration merge at 2eb275736a added standalone owner handling.
The three remaining staging issues are detailed below. The new group graph imports device_fault,
display_update, update_source, generation and worker_control. The native
session build stages those published bodies privately as in workers.
The ordinary joint build uses their actual sibling imports.

### Pacing requirements still open

GvGenerationState.pending is a generation number. A retry also needs a
tag for native versus released, a retained reopen-instance handle, and
the start and count of the ordered replies to transfer once. The local
gate stores the closing tag in context, leaving actual handles and replies
with the host. Please supply a separate shared closing-generation record
with generation, kind, instance, device, replies_start and replies_count
plus release and transfer operations tied to the queue owner.

GvQueuedFault.reason_start and reason_count are u32. The native owner ABI
rejects slices above i32::MAX and an input String can exceed either bound.
Please specify a segmented payload keyed by ordinal and a u64 byte offset
for oversized fault reasons, with commit and discard across segments.
The current owner stores one reason at a time. No truncation is allowed.
The generated binding enforces its own limit before the first write.

### Combined staging at 6af607bf61

The current root build still stops at workers. The complete inventory
requires three staging changes in the lead's oracle/combined.py.

* In group_files, yield folder / "owner" / (unit + ".lsrk") for WORKER_OWNER.
* Read access/owner/order.txt only if present. The current access/join.txt
  already lists all six units under owner/.
* Resolve the surface_entry.lsrk import in windows/live.lsrk to the published
  surface.lsrk, as the windows group's staging script does.

These are requests for the lead. The standalone clock runner imports no
aliases. The two clock owners are present in the root graph. Their native
session archives require the separate --owner invocations in our runner.
