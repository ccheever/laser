# Signed delivery in Laser K

This experiment targets Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
[Coverage](coverage.csv) records implemented scope. The interface below includes
planned entries. An entry alone supplies no evidence.

## Interface and ownership

Names in the right column use the `del_` prefix unless qualified. For public
data carriers the K representation includes the fields of the Rust item,
including enum payloads. The adapter borrows input until return. It owns Rust
ABI projections (including Debug, Display, Error and trait conversions).
K owns decisions on validity, order, refusal and publication. Only the handle
owner may release a lease. An unexpected trap discards the private working
copy. Durable renames already completed must be observed by reopening.

| Rust public item | K counterpart and intended owner |
| --- | --- |
| BlobDigest, encode_hex, decode_hex | digest bytes, hex, unhex. K checks lowercase and width, writes the result. |
| Result, Error (all variants) | status and variant data, K selects first failure and progress |
| BinaryEnvelope, BundleManifest, Schema, Schema::reads, Blob | envelope and manifest views, schema_reads, blob index. K checks ranges and digest length conflicts. |
| EmbeddedBundle, EmbeddedAssets::get and entries, BTreeMap implementation | embedded receipt, lazy lookup or enumeration request. Binary owns immutable source. |
| ReleaseId, ActiveRelease, QuarantinedRelease | sequence and digest, selection, quarantine. Boot record owns the visible epoch and quarantine count. |
| SignedUpdate, verify_head, verify_blob | signed views, head, transfer. K owns checks, stream offset, SHA state and bounded reads. |
| VerifiedRoot, VerifiedOutcome, verify_root_chain, verify_release | trust snapshots and trust verification stages. Persist the authenticated root prefix even if a later step fails. |
| validate_origin_url | trust_valid_origin_url with loopback enabled |
| DeliveryBootstrap::parse_and_validate_at, parse_for_launch, parse_and_validate, into_host_config | bootstrap, host_config. K selects issue time or wall clock, validates origin, root and identity, sets defaults. |
| PlanFormatContract, PlanTableRequirements, check_plan_format_contract | plan, two-word masks, ordered digest entries and first mismatch |
| VersionRange::new, is_valid, reads | paired u32 fields, range_valid, range_reads |
| CollectionEvolutionEntry, EvolutionManifest, OtaEvolutionVerdict, EvolutionRefusal, check_beta_ota_evolution, check_ga_ota_evolution | evolution. K validates ordered views, chooses recovery and names the first refused surface. |
| RollbackEvent, RollbackReason, SafeModeRefusal::check_embedded | rollback payload, safe_mode. K checks readability and produces remediation. |
| ReleaseIdentity, FaultKind, FaultRecord, TelemetrySample | fault and sample bytes. Queue owns retained payloads. |
| FaultSinkQueue::new, push, drain, len, is_empty, TelemetryRing::new, record, flush | ring. K owns capacity, eviction, publication and removal in FIFO order. |
| validate_telemetry_tag_key | tag. K searches borrowed UTF-8 bytes with ASCII case folding. |
| SymbolLocation, SymbolArchive::ibex_key, SymbolicatedFault, SymbolicationError, symbolicate | ibex_key, symbolicate. K matches digests and resolves ordered locations from an immutable archive. |
| Delivery::open, open_and_begin_launch, open_and_begin_launch_with_termination, select_launch | open, selection. K checks store identity, binary transition, bootstrap and floors under the transaction lease. |
| Delivery::stage_update, missing_blobs, stage_blob, import_embedded_blob | stage, inspect, stage_blob, import. K owns admission, temporary transfers, rechecks and publication. |
| Delivery::activate, activate_at, quarantined | activate, quarantine. K pins candidate and fallback, requests clock after verification and advances installed stage and activation. |
| Delivery::open_generation, Generation::open_asset, Asset::read and seek | generation, asset, cursor. Generation owns a shared pin. Asset owns verified snapshot and independent offset. |
| Delivery::prune_unreferenced | collect. K owns retained roots, traversal and per-batch revalidation. |
| BootId, Launch, PriorTermination (Default), Delivery::begin_launch, begin_launch_with_termination | begin. K checks attempt owner, acquires lease, classifies prior termination and writes selection before returning. |
| CrashMarker::mark, Delivery::crash_marker | stamp, marker. Host holds descriptor, K selects time window, bytes and retry. |
| Delivery::mark_first_pixel, mark_abnormal_exit, mark_clean_exit, mark_backgrounded, mark_healthy, report_unhealthy | boot_change, demote. K owns stage, abnormal streak, recovery and quarantine order. |
| SuspendedLaunch, SuspendError, Delivery::suspend, abandon_launch, resume | suspend, abandon, resume. Failed suspension returns pinned generation. Resume rechecks owner, epoch, schema and lease. |
| host::prior_from_boot_id, BootstrapTrust::into_trust_state, HostConfig | prior, bootstrap_state, host_config. Zero means unknown. Session owns configured floors. |
| host::METADATA_JSON_LIMIT, BUNDLE_JSON_LIMIT, SignedUpdateMetadata, SignedUpdateBundle | metadata_limit, bundle_limit, metadata and bundle views. K enforces size before decode. |
| host::CrashMarkerSlot (Default, Clone), mark, is_armed | marker_slot. Host shares descriptor and mutex, K controls when to arm and clear. |
| host::HostSession::launch, launch_json, launch_json_in, launch_bootstrap_assets_json | launch. Session owns launch, pin, marker slot and suspension token. |
| HostSession::active_release, boot_id, crash_marker_slot, mark_crash_marker, open_asset | session queries, stamp, asset. Caller receives a copy or shared slot. |
| HostSession::mark_first_pixel, mark_healthy, mark_abnormal_exit, mark_clean_exit, report_unhealthy, suspend, resume, abandon | session_change. K updates session after durable operations and unwinds a refused resume. |
| HostSession::stage_metadata_json, stage_metadata_reply_json, stage_blob_reader, activate, stage_and_activate, stage_and_activate_json | session_stage. K owns declared and missing sets, embedded reuse and clock ordering. |
| HostSession::active_release_json, status_json | release_json, status_json. K writes the selected launch projection. |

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

## Running

Source the lane's lane-env.sh and run `./check.sh` here. `./check.sh bench`
is the timing entry. Build artifacts belong in the lane's scratch directory.
