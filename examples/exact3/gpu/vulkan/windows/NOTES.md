## For the lead

No schema change requested. The group consumes GvConfiguration, GvRequest,
GvCompletion, GvImage, GvAcquireSlot, GvSurfaceEntry and GvViewLease. The owner issuing a window, chain or drawer
request needs its own sequenced ticket space, or a generation-wide allocator
before dispatch. See ABI.md for the word layout and opcode range.

The root build currently stops with

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

Please reconcile that manifest with the standalone owners. The Windows
link probe copies only explicitly listed sources to scratch and runs the
lead's combined.build there. Both targets passed. The official inventory
failure remains open. Adapter calls gv_workers_append and gv_workers_number,
so the core, adapter and windows subset alone does not link.

The lead's original checks, targeted mutation source and replay staging
are preserved. Extended reports are under evidence.json → extended.

The queue dispatcher must route checkout and recycle (50 and 65) to
gv_windows_sets. Pass the selected pool to gv_windows_flight, preserve
its rows until release and pass the returned handles to draw cleanup.
The group now consumes GvEncoderLease, GvNativeOutcome, GvContextLease,
GvChainAcquisition and GvFormatSnapshot in addition to the original
imports. The surrounding owners still provide presentation pictures,
display updates and native dispatch. The group borrows their selected
fields. The standalone driver supplies those fields directly.

The private GvWindowsPast holds the five fields of one Google timing
record. If the clock group needs to exchange this type directly, publish
a sibling record with id u32 and desired, actual, earliest and margin
u64 in this order. The current ABI publishes five words per record.
No schema edit is needed for this version. The joined archive passed
36 harness cases, 24 bypass controls and four independent Rust result
substitutions. No live device overlay is installed.
