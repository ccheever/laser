# exact-tui-stub ownership and build order

[GROUPS.tsv](GROUPS.tsv) assigns the 19 files at fa6a2bcc once each.
The lead records reload in the root coverage table and serve in
serve/coverage.csv. The surface lane owns surface/ and its coverage
table. The lead's separate controllers/coverage.csv records the same
two Rust paths against the alternate adapter. Count the strongest
verified result once per path. Kernel, build, worker and driver are ready
for staffing. Each group has an independent check and evidence. The
root run verifies the complete coverage partition and exercises the
joint archive in the scratch Cargo package. The ownership descriptions
below specify the target implementation. See README.md for the implemented
subset and BLOCKERS.md for the missing providers.

## Shared contract

[types.lsrk](types.lsrk) holds the frozen numeric descriptors. The
additional shared rows and their owners are in [shared](shared/README.md).
Follow [EXPORTS.md](EXPORTS.md) when importing them. Keep published
names and layouts fixed. Changes require a new record. Use Tui names,
tui_ functions, TUI_ constants and test_tui_ tests. Tagged alternatives
have explicit integer codes there. Keep private invariants inside each
owner. Copy the file unchanged beside consumers in scratch and import
by name, for example `from "types.lsrk" import TuiStatus`. Fixed integer
record declarations and calls can use native sibling imports on compiler
updates 3 through 7. All 20 records passed a real sibling function round trip including every
field, under all three K test arms and Wasm. The root check regenerates
this probe. Import a name from its defining sibling, including for
the joint archive. Update 6 supports borrowed rows, edits across calls
and functions passed to a named operation. The joint test links the
published storage modules and invokes every row test on both targets. Use scalar and slice exports at the Rust ABI.
Update 7 supports imported nested rows in local arrays. Keep private helpers
and callers together in the scratch archive.
Include unchanged dependency sources once in dependency order, then the needed groups in TSV order, then the entry. The root keeps
imports from types.lsrk and removes redundant imports of joined bodies.
Run each landed group's check.sh in TSV order. Each group can supply
order with one relative production source per line, including dependencies.
The default is its top-level K sources in name order. The original replay
combines reload and surface. Each also tests its additional controllers.
Stage five num modules and Plan’s num_text in oracle/surface_units.py
order for shortest decimal formatting. Include the shared siblings from
that manifest. Include surface/storage/{registry,transport,messages}.lsrk, the
group's Plan debug and formatting providers and the eight controllers
listed in oracle/surface_units.py. Check the duplicate numeric modules
against the shared provider. The latter appends NumAction. In scratch,
give the group's private walk, debug and kind functions distinct names
to preserve the exported controller ABI. Include the 14 storage cases
in the joint test. The five further probes run separately. Add the serve
controllers from oracle/serve_units.py and stage their six sibling files
before building the joined archive. Use the same entry for the three K
arms and Wasm, including the ten additional serve cases.
The joined library supplies the runtime bindings to the scratch package. Never edit a vendored type or reproduce it locally.
Private implementation records stay with their owning module.

The fleet command `./check.sh build` uses that production graph without
any probe, test vector or Rust source. It reads GROUPS.tsv in dependency
order and includes each group's order entries and additional top-level
K controllers. The build also requires every declared runtime helper,
controller source and surface storage module. Missing directories or
modules fail the build. The driver also inventories the crate root,
vendor/ and each directory with a group or shared check.sh. A K file
omitted by the manifests fails staging with its path. Keep fixtures
under oracle/ or tests/ and compiler examples under repro/. Maintain
the shared catalog when adding a sibling. The build retains live imports and joins the
bodies of catalog modules that lack a consumer, keeping their arena
functions private in the generated entry. See BLOCKERS.md for the two
compiler diagnostics. Both release targets use the same staged entry.
Run `./check.sh build` from the default check and `record` before the
Rust oracle. The adapter links only the modules with live consumers,
and its Wasm test entry includes fixtures. Neither validates both
release outputs on the complete production graph.

Handles are session-local u32 indices into K-managed slot tables. Absent
optional handles are 0xffffffff. Flags are 0 or 1. A span indexes an
accompanying initialized slice. Check UTF-8 before accepting text.
Keep total bytes, generations, sequence numbers and tickets u64. ABI
projections of a descriptor use one u64 per field in declaration order,
with i32 represented by its low word. No native struct layout dependence.
Pass a descriptor by value for observation and by edit for one writer.

## Protocol

A K owner takes the next input or TuiCompletion, updates its private
continuation and returns TuiRequest. Op zero ends the call. For a
nonzero op the shim performs the named operation once on the selected
handle and span. Echo op, epoch and ticket, return code zero with count
or handle in value on success, otherwise the operation error. Local
synchronous calls may use the outstanding call itself as identity.
Validate asynchronous identity before mutation. The host retains only
resources required by the platform and lends storage. K selects sizes,
retry, cleanup order, queue charge and commit. Reserve before publication,
return errors with progress and remaining room, and release canceled
work even after a failure. A trap discards private work and leaves charge
unknown. Do not retry an already published effect.

## Writers and interfaces

* **reload** (1,369 lines). TuiStatus, TuiResult, TuiDiagnostic and
  TuiEvent carry visible state. tui_phase and tui_overlay parse UTF-8.
  tui_ring selects the slot for push, inspect or rollback. The ring
  retains immutable plan and IBC pairs and releases evictions. Hot state
  holds staged callbacks, timer roots, listener indices and request IDs.
  Commit publishes generation before hooks. Abort cancels timers and
  removes staged roots. Metrics entries own times and faults. tui_wake
  orders pipe setup, signal, drain and close. The module facade preserves
  the Unix, builder, dev and net feature boundaries.
* **surface** (1,042). tui_signature reads a plan and name and returns
  TuiSignature. tui_args decodes the first Plan value, checks arity and
  publishes sibling ranges. The wire_batch and wire_walk commands choose
  the next value, root and field. K formats diagnostic paths and reply
  bytes. Rust holds transient roots until their release request. The
  surface_boot and surface_route commands install the session and drive
  native methods. The event cursor captures the upper bound before the
  first callback. Reentrant registration cannot extend that bound.
  The surface owner retains subscription indices through generation
  disposal. Terminal owns committed pixels, geometry and acknowledgments.
* **serve** (2,977). tui_serve_step accepts TuiServe and completions,
  publishes request and socket events and disposes generation resources.
  Own the listener, pending response, deferred upgrade, credit, byte
  budget and latest binary slot. Return charges on consumption, failure,
  replacement and close. The default profile uses tui_serve_stub and
  tui_serve_stub_text. The net profile supplies a locked slot and atomic
  completions to tui_serve_credit. Use tui_serve_outbound to decide
  outbound sends and closes. Charge accepted data before enqueue.
  A disconnected receiver leaves that charge in place, as in Rust.
  Apply a complete tui_serve_retire
  plan in order before dispatching any further JS work.
* **kernel** (1,648). tui_kernel_stage consumes IBC and fills TuiKernelStage.
  tui_raster takes a kernel handle, terminal parameters and byte loans.
  The actor owns the VM and reusable buffers. Publish output on success,
  trip once on failure, issue a metric update and wake, retire roots and
  join on drop. Test fault fallback through the driver when available.
* **build** (2,452). tui_encode_msg and tui_decode_frame translate
  TuiControl and byte packets. tui_socket_step owns queued bytes, partial
  writes and EOF. tui_supervise consumes TuiSupervisor and sends frames.
  Supervisor owns import closure, digest cache, changed sets, debounce,
  compiler diagnostics, child and ACK sequence. tui_build owns CLI,
  trailer and temporary outputs through rename or cleanup.
* **worker** (1,855). tui_spawn takes TuiWorkerConfig. tui_worker_step
  consumes TuiCommand and publishes TuiReply or TuiEvent. Own the VM,
  namespace, promises, registration, mutation priority, dirty sets,
  ticket mapping, queued wakes and join. Invalidate once per settled
  source. Retire canceled tickets and shut down all installed contexts.
* **driver** (2,746). tui_boot takes TuiBoot and returns exit status.
  tui_driver_step consumes TuiControl, TuiEvent, TuiKernelStage and host
  completions. Own one pending swap, probation, coalesced requests, undo
  order, overlays and deadlines. Publish status and settle through worker.
  A structural failure can roll back during probation. A rejected async
  request alone cannot. Drain the socket and retire handles on exit.

Use the README for public method names. Each group vendors only the
dependencies it calls. Record missing providers and any temporary local
implementation in research. A test file belongs to its assigned group
even if other groups run it. There is no reverse Cargo dependency at the
pin. Keep integrated results separate from rung 3 until that gate is met.
