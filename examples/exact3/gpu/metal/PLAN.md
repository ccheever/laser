# Metal ownership and lane interfaces

[GROUPS.tsv](GROUPS.tsv) partitions 62 Rust files and 25,119 lines. The
lead writes the crate root, reports/, shared/, oracle/ and vendor/.
The lead also holds archive, validation, native, pacing, resources and passes in the published
manifest. Their path assignments did not change. Every open group
has one writer under its named directory only, including its coverage.csv,
oracle, checks, evidence and research. The root table covers reports. Native keeps its own table.
A test row belongs to its listed group even if several groups feed it.
Leave the Rust tests intact. The lead combines adapter fragments in scratch
and runs the crate and exact-gpu-painter against the resulting library.

## Frozen schema

[shared.lsrk](shared.lsrk) holds the original frozen records and tagged sums.
New public records live in [shared/](shared/) and have one declaration
site per type as listed in [EXPORTS.md](EXPORTS.md). Stage it unchanged beside a consumer in scratch and use
`from "shared.lsrk" import GmCalibration`. The cross-module check constructs each of the 50 frozen records, sends
it by value through another module and verifies all 261 fields on return.
It passed with 2f0700f0 and 3214567e on all three builds. Direct imports are the normal
build. No record here needs to be redeclared or textually joined. Use
explicit edit arguments for mutations and requires for loan bounds.
Keep the host ABI on fixed-width values and call-local loans.

Stage handle.lsrk, shader_key.lsrk and command.lsrk from
vendor/device/shared as siblings for typed device consumers. Use the
device declarations directly. Only the full device wire replay and the
private digest compressor need their provider source joined in scratch.

List production paths in each group's join.txt in dependency order.
Stage unique module names, shared.lsrk once, and the necessary unchanged
vendor providers beside them. Use sibling imports for public records and
functions. Both caller and provider must import each shared type in
a function signature, including a type that occurs only as the result
of a call with inferred locals. A provider's import is private to it.
The group can expose a link.lsrk with a small public
`gm_GROUP_link() -> bool` that exercises its entry modules. The aggregate
entry imports these checks in GROUPS.tsv order. Build that graph with
`--release --lean --emit-abi` and one `--static-lib`. Link this archive in
the Rust test overlay. Check the list of reachable modules against the
manifest. Build the same entry for wasm32 with Lean. The build-only
mode checks both freshly emitted artifacts without executing tests or
invoking Rust. The full check also runs each landed group in order.

Archive links the existing [callback operations](shared/gm_callbacks.lsrk)
from the joined graph. The opening call lends one possible retained
object through gm_open_cached. A serialization reply carries its status,
the write probe result and the consumed-payload observation. gm_serialized
decides whether the archive may enter the existing refusal path. A refusal
still requires a missing backing payload before locked discard.

The lead installs the presentation history after both pacing and
surfaces have applied their overlays. Replace allocation, callback
publication and snapshot readback together. The host holds the same
lock while K selects a slot, copies the answer and advances the log.
Snapshots clone the slots in the order returned by K before unlocking.
See [the history contract](EXPORTS.md) and [the adapter](shared/adapter/history.rs).

After the pacing, surface and executor overlays, install the
[pending display update contract](EXPORTS.md#pending-display-updates)
in the same step for all three. The callback, a bound frame and a
direct presentation can have different owners at the same time.
Use one GmPacingCell per owner. Take from the callback under its lock,
then transfer through gm_pacing_exchange into the frame or the direct
source. Keep the surface slot alive through binding drop. Never hold
both locks during a transfer. The binding's live flag, native retain
and synchronization stay with the host.

The current compiler supports mutable records and arenas across sibling
calls. Lend a mutable numeric row array directly as an edit argument.
Local arrays of nested rows have a combined 4,096-byte limit per function.
Keep larger loans caller-provided. Private sums and captured state stay
inside their owner. Keep the two vendor graphs separate if they would define
the same provider. Use Gm, gm_, GM_ and test_gm_ prefixes and put the group
name in private symbols. Use tabs and keep each source under 1,501 lines.

Rows reference a private table by u32 index, with 0xffffffff absent.
A span covers count rows beginning at start. Actual IDs retain their full
domain, including zero. A surface's optional read references a row with
a u64 readback ID. Native u64 tokens are opaque, zero for nil. The registry
retains only on explicit request. Flags are 0/1. Use device wire tags for
kinds, commands, replies and presentation outcomes (shown 0, skipped 1,
unreported 2). A pending receipt has answer 3. Other variants are numbered
from zero in Rust source order, including gated variants. Keep raw float
bits, u64 byte totals and ns, and validate UTF-8 at ingress. A GmError
points at owned exact diagnostic text. GmResult.status is 0 done, 1 request,
2 refused, 3 needs capacity or 4 stale. Charge attempted work, preserve
progress and remaining credit on ordinary return. On trap abandon unpublished
changes and report unknown charge. Never retry an already committed effect.

## Link order and transfers

Needs describes final links. All groups can start against frozen rows and
recorded host or upstream inputs. Keep doubles in the oracle. The interface
names below designate operations, with private storage supplied by the
owning group. Each step takes its current state, immutable inputs and an
optional completion. It publishes a result or one request. Output lists
are ordered spans in storage owned by the writer until accepted.

| Group | Lines | K operations, ownership and release |
|---|---:|---|
| reports | 1,351 | gm_feedback_ticket, callback, cancel, commit and collect manage GmReceipt rows. Only commit associates a submission. Collect releases each answered or expired row once. gm_timestamp_begin, attach and finish loan GmSample pairs to flights, emit GmPassTime then recycle buffers. gm_memory returns a GmMemory copy from size completions. |
| archive | 1,884 | gm_archive_install, extend, registration_changed and save own GmArchive, seals, origins and unique GmArchiveEntry descriptors. Publish only committed entries and locked staged files. Release stale entries and scratch on failure. gm_archive_fixture drives the three example inputs. |
| validation | 2,142 | gm_validation_begin and gm_validation_command read device views, GmLimits and GmVariant. Own command-local bindings, cache invalidation, minimum tables and first refusal. Publish GmMinimum spans to staging on success. Discard all overlays on abort. |
| native | 2,297 | gm_native_step, gm_encoding_open and gm_encoding_close own request sequencing, exception classification and GmEncoding lifetime. Close failed encoders before command buffers. Preserve failed pairs through loss. Platform bindings and SDK compilation may stay host-only. |
| pacing | 2,695 | gm_link_step, gm_link_deliver, gm_link_take and gm_link_retire own GmLink, GmUpdate and one GmPending per run. Release superseded drawables and stale callbacks. Hold claim through invalidation and join, report failed detach. Publish GmPacing and optional GmPresented records. |
| surfaces | 3,749 | gm_surface_attach, resize, acquire, submitted and detach own GmLayer claim, GmSurfaceConfig and GmSurface. Host retains its view. Snapshot sink replaces complete GmCapturedFrame values. Return drawables before layer release, defer retained layers until serial completion. |
| resources | 2,092 | gm_resources_stage, commit and abort own GmObject, GmBound, GmPipeline and GmView tables. Stage descriptors beside objects. Hold destroyed resources through GmRetired. gm_indirect_acquire and recycle lend GmIndirect scratch to a flight until completion. |
| passes | 2,387 | gm_compute_prepare, gm_compute and gm_render take GmPass, staged-first resource lookups and sample indices. Own pass bindings, dirty masks, sizes and encoder state. End each encoder before its parent closes. Return failure and retained pair if close fails. |
| transfers | 2,221 | gm_transfer_encode, submitted, abort and finish own GmChunk, GmReadback, discard overlays and GmTransfers. Preserve command-position snapshots. Commit transfers chunks and reports to a flight. Abort cancels tickets and private changes. Finish publishes reads in order before reuse. |
| queue | 2,388 | gm_device_new, submit, poll, lose_device and recover_device own GmDevice, limits, GmCounters, GmFrameRecord, shader registry, GmScan, flight and retirement queues. Publish table, resources, serial and GmReply only at acceptance. Drain completed prefix before fault, close receipts on loss and release each retained generation exactly once. |
| executor | 1,913 | gm_executor_wait, updates, bind_surface, unbind and recover own GmExecutor, forecasts, deadlines, retiring links and single GmBinding. Binding release drops its unused update. Wait for old sources before reattachment. Preserve a failed invalidation. |

## Host effects

Use GmRequest.operation = 256 times the one-based group number plus
a local opcode from 0 to 255. Document opcodes with each provider.
The owner reserves capacity and records its generation and fresh ticket
before yielding. The shim executes that effect once and returns GmCompletion
with matching identity, raw status, value and count. Reject stale completions,
release unclaimed results and retain the first fault through cleanup.
A lock or weak reference may guard a synchronous transition. No host pointer
or borrowed bytes survive it. K determines allocation sizes, native operation
order, error policy, retry, cancellation and release. Host primitives include
Objective-C calls, clock reads, synchronization, file operations and thread
handoff. Report pure platform files as untouched per PORTING.md.
