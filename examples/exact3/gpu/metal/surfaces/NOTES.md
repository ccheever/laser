# Integration

The lead's overlay loader invokes surfaces/oracle/overlay.py after native
and pacing. Run from the Metal directory. Stage all siblings listed by
join.txt and consume generated bindings only from the resulting archive.
The production overlay relies on native for Layer lifetime, pacing for the
shared update slot, and shared for layer indexing, visibility and retries.

## For the lead

No changes to frozen records requested. The parallel retain and the queue
retirement list are still shared with other groups. Keep the queue's
serial retirement in lib.rs. Transfer still reads MetalSurface.read directly,
pacing writes MetalSurface.source and MetalSurface.pacing directly, and the
executor holds ExecutorSlot across calls. A migration to K-only storage
requires their corresponding overlay edits together. In particular, a
GmSurface.read slot must store a full u64 ID including 0 and u64::MAX.

### surface.rs after the shared handoff

The overlay uses the lead's ordered Layers and GmSurfaceState directly,
and the resource and native providers for the live directory, texture
metadata and layer lifetime. GmObject candidates resolve staged first.
GmExecutorSlot and GmPending select the retained drawable, GmPaced
selects the stop entry, GmSignal owns one-shot delivery for recorded
presentations and GmPresentationLog decides when to retire the front.
GmSnapshotSink supplies enable and publication. The selector rollback
uses gm_restore_layer. These changes leave the following dependencies.

* The staged input to check_present_texture is a borrowed BTreeMap of
  descriptors from validation. The shared live Slots keys are private.
  Supply a staged descriptor directory and a live key loan from those
  owners for one gm_object_resolve over the original columns. Currently
  the adapter lends two lookup candidates and retains both descriptors.
* The GmPending, GmExecutorSlot, GmPaced, GmPacingSlot and GmPacingShared
  arenas cannot reach a retained update after the lock loan ends. The
  executor and link need a common take, return and retire API carrying
  a generation and the native retain. Their current fields are written
  directly. GmBinding needs to expose that same loan to the executor.
* GmTransferBatch and GmSnapshotRead need an operation to consume the
  queued readback ID and move its target and pixels into the sink under
  its mutex. Transfer currently reads the original fields directly.
  The public SnapshotSink exposes two writable atomics and the entire
  replaceable frame. An invocation-local sink arena cannot hide those
  writes. GmPresentationLog likewise needs the pacing reader and
  allocator to share its head and entries. The current loan starts at
  the front of the locked deque.
* GmDetachedLayer belongs to lib.rs. Its serial release must follow
  last_present. The ffi owner must apply gm_layer_claim to the actual
  monitor token, including releases from the orphaned pacing thread.
  ffi::on_presented chooses between the flag handler and command-buffer
  completion internally. Native must own tags 0 and 2 and expose their
  lifetime and completion. The surfaces callback can consume tag 1.
  A second local claim or completion owner would race those callbacks.

### window.rs after the shared handoff

GmWindowSize now carries the actual completion state through the weak
queue handoff. The OnceLock stores that completed row beside the
optional SDK error text. GmSession goes through the same K visibility
policy as the Rust fragment vectors. The shared arena operations cover
replacement within one invocation. A queued request outlives that
invocation. Please provide an owning weak ticket in the main-queue
provider, with cancellation on release, a retained layer slot and
a loan for error text. The GmWindowSize.completion integer alone
cannot keep the Rust target or the SDK layer alive. Likewise the
GmLayer.hosted flag is true for both pre-existing and newly installed
layers. A window owner needs a separate installed flag for removal.
The AppKit and CoreGraphics projections still belong to native.

### host.rs after the shared handoff

GmDeviceThread now owns admission and release. Its thread token is 1
within the current thread's TLS loan and zero after release. The single
TLS cell lends the device count and exclusivity together. The immutable
bool projection is still needed by lib.rs recovery. To remove it, have
recovery consume the shared host flag instead of reading thread.host.
HostLayer lends the GmLayer token for release on main. The host unit
fixture constructs HostLayer by its three Rust fields and mutates one
adapter identity word directly. GmLayer.adapter is a single token.
It needs a backed three-word identity loan and a retain table for both
the device and the installed view across Rc and clone/drop operations.
The public fields and the thread restriction still require native Rust.

### Update 7 consumer changes

The new GmSurfacesSettings and GmSurfacesWindow records are private to
this group in the joint graph. GmSurfacesWindow now supplies the installer
bit described above. The native token alone still cannot answer whether
to remove an existing layer. GmSurfacesReservations stores the entire
count and exclusive flag in a single TLS cell. Recovery still reads the
immutable host projection. No duplicate shared owner types were added.

The recording callback fills the lead's GmPresented row before invoking
the public ticket and handing the result to pacing. Please supply one
locked queue operation shared by recording, the pacing reader and its
allocator. The existing deque carries a Rust error string for a failed
presentation. A slot needs to retain that text through consumption, as
well as the submitted ID and timestamp bits. A second queue would leave
the other reader observing a different history. The other requests above
for staged descriptors, weak tickets and readback ownership still apply.

### After the independent audit

The group now exercises the existing shared gm_surface_resize and
gm_surface_fits contracts directly. Keep returning the pending match
when a held update exists, even when it differs from the stored extent.
The surfaces overlay consumes the pacing provider's Pending::matches.
The private held-update fixture uses the actual crate and a retained
drawable on both builds.

No group-local arena is needed for the two single-row projections.
gm_object_resolve still selects a staged or live key. A resolved live
row lends its data field directly, and the lock loan lends the pending
drawable flag directly. The retained objects and the jointly owned
queues described above still need the cross-group operations.
