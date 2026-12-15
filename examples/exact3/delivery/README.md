# Signed delivery in Laser K

This experiment targets Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
[Coverage](coverage.csv) records implemented scope. The interface below includes
planned entries. An entry alone supplies no evidence.

## Current boundary

**Experimental, partial.** K controls staging, verification, activation,
explicit rollback, launch inference, leased reads, temporary publication,
recovery selection, digest indexing and queue order. It uses borrowed
fixed-width slots, byte packets and caller-lent arrays. The implementation
does not yet replace the crate. The scratch overlay still uses Rust
carriers, JSON deserializers, serializers other than the K writers,
mapping of errors and operation-specific driver loops. It holds the
files, lease lifetimes, generation pins, embedded asset iterators,
clock callbacks and shared crash-marker mutex. The platform file primitives use
the original backend. Only the Unix paths were exercised.

[Evidence](evidence.json) separates portable module checks from a mixed
native integration. [Per-test calls](oracle/cases.tsv) show completed
K calls observed on named test threads. The tests and the dependent's
source stay unchanged.
A source row labeled partial means some required Rust code is still live.
The three rung 3 test rows concern the named admission, evolution and
fault operations only. No source file or crate is at rung 3.

## Interface and ownership

The table gives the target division of responsibilities. Read it alongside
the current boundary above and the per-file notes in coverage.csv. K names
omit the `del_` prefix unless qualified. Input packets come from typed Rust
values and are private. Their offsets and slice lengths must fit in u32.
The driver converts Debug, Display, Error and trait values at the boundary.
The original VersionRange predicates have const signatures. The overlay
uses runtime K calls, so downstream const uses are unsupported.
An unexpected trap discards the private working copy. A completed rename
remains visible and must be observed by reopening.

| Rust public item | K counterpart and intended owner |
| --- | --- |
| BlobDigest, encode_hex, decode_hex | digest bytes, hex, unhex. K checks lowercase and width, writes the result. |
| Result, Error (all variants) | status and variant data, K selects first failure and progress |
| BinaryEnvelope, BundleManifest, Schema, Schema::reads, Blob | envelope and manifest views, reads, insert. K checks ranges and digest length conflicts. |
| EmbeddedBundle, EmbeddedAssets::get and entries, BTreeMap implementation | embedded receipt, lazy lookup or enumeration request. Binary owns immutable source. |
| ReleaseId, ActiveRelease, QuarantinedRelease | sequence and digest, selection, quarantine. Boot record owns the visible epoch and quarantine count. |
| SignedUpdate, verify_head, verify_blob | signed views, envelope, transfer. K owns checks, stream offset, SHA state and bounded reads. |
| VerifiedRoot, VerifiedOutcome, verify_root_chain, verify_release | trust snapshots and trust verification stages. Persist the authenticated root prefix even if a later step fails. |
| validate_origin_url | trust_valid_origin_url with loopback enabled |
| DeliveryBootstrap::parse_and_validate_at, parse_for_launch, parse_and_validate, into_host_config | bootstrap, host_config (Rust projection). K selects issue time or wall clock and checks origin, root and identity. Rust still builds the config and sets defaults. |
| PlanFormatContract, PlanTableRequirements, check_plan_format_contract | plan, two-word masks, ordered digest entries and first mismatch |
| VersionRange::new, is_valid, reads | paired u32 fields, range_valid, range_reads |
| CollectionEvolutionEntry, EvolutionManifest, OtaEvolutionVerdict, EvolutionRefusal, check_beta_ota_evolution, check_ga_ota_evolution | evolution. K validates ordered views, chooses recovery and names the first refused surface. |
| RollbackEvent, RollbackReason, SafeModeRefusal::check_embedded | rollback payload, safe_mode. K checks readability and produces remediation. |
| ReleaseIdentity, FaultKind, FaultRecord, TelemetrySample | fault and sample fields. Rust slots retain the actual payloads. |
| FaultSinkQueue::new, push, drain, len, is_empty, TelemetryRing::new, record, flush | queue. K owns capacity, eviction, publication and removal in FIFO order. |
| validate_telemetry_tag_key | tag. K searches borrowed UTF-8 bytes with ASCII case folding. |
| SymbolLocation, SymbolArchive::ibex_key, SymbolicatedFault, SymbolicationError, symbolicate | ibex, identity, sites, summary, unknown. K matches digests and resolves ordered locations from an immutable archive. |
| Delivery::open, open_and_begin_launch, open_and_begin_launch_with_termination, select_launch | open, binary, selection. K checks store identity, binary transition, bootstrap and floors under the transaction lease. |
| Delivery::stage_update, missing_blobs, stage_blob, import_embedded_blob | stage, inspect, stage_blob, import. K owns admission, temporary transfers, rechecks and publication. |
| Delivery::activate, activate_at, quarantined | activate, quarantine. K pins candidate and fallback, requests clock after verification and advances installed stage and activation. |
| Delivery::open_generation, Generation::open_asset, Asset::read and seek | generation, snapshot, read_asset, seek. Generation owns a shared pin. Asset owns verified snapshot and independent offset. |
| Delivery::prune_unreferenced | collect. K owns retained roots, traversal and per-batch revalidation. |
| BootId, Launch, PriorTermination (Default), Delivery::begin_launch, begin_launch_with_termination | begin. K checks attempt owner, acquires lease, classifies prior termination and writes selection before returning. |
| CrashMarker::mark, Delivery::crash_marker | stamp, marker, arm. Host holds descriptor, K selects time window and bytes. Rust retries pwrite. |
| Delivery::mark_first_pixel, mark_abnormal_exit, mark_clean_exit, mark_backgrounded, mark_healthy, report_unhealthy | boot_change, report, demote. K owns stage, abnormal streak, recovery and quarantine order. |
| SuspendedLaunch, SuspendError, Delivery::suspend, abandon_launch, resume | suspend, abandon, resume. Failed suspension returns pinned generation. Resume rechecks owner, epoch, schema and lease. |
| host::prior_from_boot_id, BootstrapTrust::into_trust_state, HostConfig | prior, bootstrap_state, host_config. Zero means unknown. Session owns configured floors. |
| host::METADATA_JSON_LIMIT, BUNDLE_JSON_LIMIT, SignedUpdateMetadata, SignedUpdateBundle | metadata_limit, bundle_limit, metadata and bundle views. K enforces size before decode. |
| host::CrashMarkerSlot (Default, Clone), mark, is_armed | marker_slot. Host shares descriptor and mutex, K controls when to arm and clear. |
| host::HostSession::launch, launch_json, launch_json_in, launch_bootstrap_assets_json | launch_host. Session owns launch, pin, marker slot and suspension token. |
| HostSession::active_release, boot_id, crash_marker_slot, mark_crash_marker, open_asset | session queries, stamp, asset. Caller receives a copy or shared slot. |
| HostSession::mark_first_pixel, mark_healthy, mark_abnormal_exit, mark_clean_exit, report_unhealthy, suspend, resume, abandon | session. K updates session after durable operations and unwinds a refused resume. |
| HostSession::stage_metadata_json, stage_metadata_reply_json, stage_blob_reader, activate, stage_and_activate, stage_and_activate_json | host_input, missing_json, bundle. K owns declared and missing sets, embedded reuse and clock ordering. |
| HostSession::active_release_json, status_json | release_json with the status option. K writes the selected launch projection. |

## Pattern for host crates

Hold progress across calls in a private per-operation state block. Return one
request at a time with the operation, handle, byte range and required flags.
The host performs it once and returns the count, error or acquired handle.
Keep policy such as retrying interruption, rejecting a short read, deciding
when to recheck a lease, and ordering rename and directory sync in K.
Preserve the first failure through cleanup. A canceled operation can still
need cleanup. A crash drops transient state without running cleanup. Reopen
from the actual visible files, including changes visible after rename and
before successful directory sync. Keep tests for these two paths separate.

### Following a request

Start with `del_stage` in store.lsrk and its driver in
oracle/adapter/stage.rs. The first job word is the outstanding operation.
Subsequent words track the existing release, repairs, cursor, chosen epoch
and prior selection. An authenticated prefix can require its own write
after verification fails. `del_replace` remembers whether rename succeeded
before the directory sync failed. `del_begin` reconstructs policy from the
durable boot record. A stale completion must never update a newer epoch.

The pilot exposed three costs. The continuation and the driver must agree
on every command number. Lease drop order can change the trace even when
the return value is right. Finally, an operation such as “read trust”
can conceal more decisions in Rust. Follow such requests through to the
nested controllers in files.lsrk, handoff.lsrk and startup.lsrk before
assigning ownership. Some commands still terminate in Rust helpers.

## Size and reproduction

`python3 -B oracle/size.py` counts physical source lines. The local port
has 2,052 K lines. The unchanged vendor copies add 1,180 K lines including
unused tests and native-only helpers. The adapter has 2,351 Rust lines
and 570 Python lines including injected Rust fragments. Integration and
measurement add 19 Rust and 149 Python lines in the adapter directory.
The rest of the harness has 900 Rust, 562 K, 350 Python, 11 JavaScript
and 6 shell lines. These totals exclude generated bindings, data and
the original implementation still compiled in the overlay. See
[the study](research.md) for that last cost and the evidence limits.

## Running

Run from this directory on the pinned Linux lane. The scratch directory
must be writable and the Cargo registry already populated. The runner
requires the lane's compiler and Lean checker, Rust, Python 3, Node, nm
and strace with syscall injection. The paired run also uses GNU time.

```bash
source /home/ccheever/k-port/lanes/delivery-pilot/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/delivery"
./check.sh
./check.sh bench
```

The first command rebuilds vectors from stock Rust, joins each module in
the order in oracle/check.py, checks Lean, native optimized, forced-check
sanitizers and Pilot, refuses mutations, and builds and executes Wasm.
It runs paired Cargo tests for exact-delivery and exact-apple-delivery,
then compares the syscall and disk histories. Only a successful full
run rewrites evidence.json. Narrow module runs and `./check.sh integrate`
are for diagnosis and share scratch output. Run them sequentially.
The benchmark separately builds optimized executables, checks for linked
K symbols and prints raw pairs. All generated libraries, wrappers, builds,
fixtures and store trees stay under the lane's scratch directory.
