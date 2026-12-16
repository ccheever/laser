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
* The generated owner checks slice lengths against i32::MAX. An
  incremental append and range-read protocol is needed for larger
  buffers and listener text projections.

For Plan mismatch diagnostics the next joint dependency set needs
plan/values/format.lsrk, its exact-num formatting dependencies and
Unicode helpers available in both the production and focused joins.
The adapter currently rebuilds a Plan value only on that error path.
