## For the lead

No schema change requested. The group consumes GvConfiguration, GvRequest,
GvCompletion and GvViewLease. The owner issuing a window, chain or drawer
request needs its own sequenced ticket space, or a generation-wide allocator
before dispatch. See README.md for the word layout and opcode range.

The root build currently stops with

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

Please reconcile that manifest with the standalone owners. The Windows
link probe copies only explicitly listed sources to scratch and runs the
lead's combined.build there. Both targets passed. The official inventory
failure remains open. Adapter calls gv_workers_append and gv_workers_number,
so the core, adapter and windows subset alone does not link.

The lead's original checks, targeted mutation source and replay staging
are preserved. Extended reports are under evidence.json → extended.
