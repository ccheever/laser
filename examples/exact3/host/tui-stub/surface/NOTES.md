## For the lead

The generated TuiRegistry session now uses the published rows for
SurfaceJsContext, SurfaceListener, OwnedText, RootFrame, WakeCallback,
PropertyRequest, CapturedLogs and SurfaceBytes. The six-file joint
order remains unchanged. The installer builds the owner alongside
the joint archive using the same sibling definitions as the tests.
The parent's updated terminal providers match the group copies, so
the duplicates were removed.

* SurfaceBytes needs a terminal retain and release protocol keyed by
  owner and token. In particular, publishing to SurfaceStore can
  outlive the presenting call. Provide a completion after the last
  reader, including replacement and clear. The current row describes
  a loan. We copy the K snapshot into the terminal's Arc at handoff.
* WakeCallback has Pipe and Channel. The Rust API accepts any Arc
  closure. Channel here targets the single installed external wake
  closure. A distinct external hook and its lifetime contract would
  allow the worker to distinguish it from an actual channel send.
* CapturedLogs needs an append operation on the worker's shared sink
  that returns the assigned ordinal under the lock. The current row
  represents a single log entry. The external Mutex still orders
  entries across producers.
* RootFrame and PropertyRequest refer to numeric handles. Ibex needs
  to expose a rooted handle table with push, release, call, properties,
  recoverable exceptions and reentrant callbacks. The current VM
  still supplies the actual operations.
* Each bounded listener or frame page now uses a separate owner.
  A shared paged owner could also retain the page directory and
  cross-page offsets that the Rust adapter currently manages.

The wire adapter now uses SourceSignature, ValueTraversal, RootFrame,
PropertyRequest and OwnedText. Each native transaction builds the
signature and text tables or holds the typed traversal stack. The
private tui_wire_walk implementation is joined into that session.
Its raw 398-word scratch is now local to K. The original K replay
and mutation checks still call the same function. The Plan value
formatter and its numeric and Unicode providers now build in a
separate archive. The diagnostic entry keeps its public spelling. Darwin helpers use archive-specific names.

The worker still needs to associate each root index with a live
Ibex VM and its collecting heap. RootFrame exposes indices but has
no operation to perform that lookup or re-root after collection.
PropertyRequest needs a VM completion carrying the exception and
the roots that remain live after a failed coercion. The synchronous
bridge performs those operations locally. The source signature
projection still requires a Rust Plan table loan for each call.
A stable generation handle for Plan would let the worker share the
source table across repeated lookups and invalidate it on reload.
