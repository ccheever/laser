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
clock callbacks and shared crash-marker mutex. The directory shim translates K request flags to rustix calls on Unix. Only the Unix paths were exercised.

[Evidence](evidence.json) separates portable module checks from a mixed
native integration. [Per-test calls](oracle/cases.tsv) show completed
K calls observed on named test threads. The tests and the dependent's
source stay unchanged.
A source row labeled partial means some required Rust code is still live.
The two rung 3 test rows cover evolution and faults. The signed Format-7
fixture has only a mixed native replay and remains at rung 1. See coverage.csv for file-level results. The whole crate remains partial.

## Interface and ownership

The table gives the target division of responsibilities. Read it alongside
the current boundary above and the per-file notes in coverage.csv. K names
omit the `del_` prefix unless qualified. Input packets come from typed Rust
values and are private. Their offsets and slice lengths must fit in u32.
K writes Format-7 refusal messages in chunks. The driver converts the
remaining Debug, Display, Error and trait values at the boundary.
Asset paths pass through path or successive path_window calls. A split
between the bytes of a control character preserves the pending prefix.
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
| VerifiedRoot, VerifiedOutcome, verify_root_chain, verify_release | vendor/trust/verify.lsrk, trust_dispatch modes 1 and 2. Persist the authenticated root prefix even if a later step fails. |
| validate_origin_url | trust_valid_origin_url with loopback enabled |
| DeliveryBootstrap::parse_and_validate_at, parse_for_launch, parse_and_validate, into_host_config | bootstrap, host_config. K selects the clock source, checks origin, root and identity, chooses the minimum schema and writes the bundle ID across windows. Rust projects paths and the typed fields. |
| PlanFormatContract, PlanTableRequirements, check_plan_format_contract | plan and plan_text. K checks two-word masks, merges ordered entries and renders each refusal, including Unicode escapes |
| VersionRange::new, is_valid, reads | paired u32 fields, range_valid, range_reads |
| CollectionEvolutionEntry, EvolutionManifest, OtaEvolutionVerdict, EvolutionRefusal, check_beta_ota_evolution, check_ga_ota_evolution | evolution. K validates ordered DelSurfaceRow slices, chooses recovery and names the first refused surface. The text packet holds only collection names for this entry. |
| RollbackEvent, RollbackReason, SafeModeRefusal::check_embedded | rollback payload, safe_mode. K checks readability and produces remediation. |
| ReleaseIdentity, FaultKind, FaultRecord, TelemetrySample | DelEvent. K stores fault tags, timestamps, numeric arguments and telemetry counters. Rust slots retain owned strings, offsets, rollback identities and reasons. |
| FaultSinkQueue::new, push, drain, len, is_empty, TelemetryRing::new, record, flush | queue. K owns capacity, eviction, numeric payload publication and FIFO removal. |
| validate_telemetry_tag_key | tag. K searches borrowed UTF-8 bytes with ASCII case folding. |
| SymbolLocation, SymbolArchive::ibex_key, SymbolicatedFault, SymbolicationError, symbolicate | ibex, identity, sites, summary, unknown. K selects a table with fault_request, matches digests and builds an arena of numeric or Ibex keys to resolve ordered locations. Rust retains the owned strings. |
| Delivery::open, open_and_begin_launch, open_and_begin_launch_with_termination, select_launch | open, binary, selection. K checks store identity, binary transition, bootstrap and floors under the transaction lease. |
| Delivery::stage_update, missing_blobs, stage_blob, import_embedded_blob | stage, inspect, stage_blob, import. K owns admission, temporary transfers, rechecks and publication. |
| Delivery::activate, activate_at, quarantined | activate, quarantine. K pins candidate and fallback, requests clock after verification and advances installed stage and activation. |
| Delivery::open_generation, Generation::open_asset, Asset::read and seek | generation, asset_open, asset_lookup, wide_lookup, snapshot, asset_window, asset_chunk, seek. Generation owns a shared pin. Asset owns verified snapshot and independent offset. |
| Delivery::prune_unreferenced | prune, temps, roots, retire, collect, union, sweep_page. K owns retained roots, traversal and per-batch revalidation. |
| BootId, Launch, PriorTermination (Default), Delivery::begin_launch, begin_launch_with_termination | begin. K checks attempt owner, acquires lease, classifies prior termination and writes selection before returning. |
| CrashMarker::mark, Delivery::crash_marker | stamp, marker, arm, mark_write. K selects the window, bytes and EINTR retry. The host holds the descriptor. |
| Delivery::mark_first_pixel, mark_abnormal_exit, mark_clean_exit, mark_backgrounded, mark_healthy, report_unhealthy | boot_change, report, demote. K owns stage, abnormal streak, recovery and quarantine order. |
| SuspendedLaunch, SuspendError, Delivery::suspend, abandon_launch, resume | suspend, abandon, resume. Failed suspension returns pinned generation. Resume rechecks owner, epoch, schema and lease. |
| host::prior_from_boot_id, BootstrapTrust::into_trust_state, HostConfig | prior, host_config. Zero means unknown. Rust projects the configured trust floors and initializes timestamp and digest fields. |
| host::METADATA_JSON_LIMIT, BUNDLE_JSON_LIMIT, SignedUpdateMetadata, SignedUpdateBundle | metadata_limit, bundle_limit, metadata and bundle views. K enforces size before decode. |
| host::CrashMarkerSlot (Default, Clone), mark, is_armed | slot. K requests try-lock or lock, poison recovery, marking and replacement. The host holds the mutex guard. |
| host::HostSession::launch, launch_json, launch_json_in, launch_bootstrap_assets_json | launch_input, launch_host. K selects the JSON source, relative path request, embedded schema and launch order. Session owns launch, pin, marker slot and suspension token. |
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

### Replacing a closed set of callbacks

In [boot.lsrk](boot.lsrk), del_boot_change dispatches five actions on
one DelAttempt row. The caller supplies raw owner and pending fields
when a launch begins. K chooses whether to reuse the owner. During a
transition K requests the transaction lock and the owned attempt. A
health report can require an additional crash-marker read. The driver
copies the edited row into a private boot record at the write command.
K orders release of the transaction lock before giving up the launch
owner on successful clean exit or backgrounding. A failed write leaves
the launch lease live for retry. The [driver](oracle/adapter/boot.rs)
maps requests to handle and file operations.

### Passing the repair list between modules

Declare the row once in [blob_rows.lsrk](blob_rows.lsrk). Both staging
and inspection import DelBlob. A digest occupies four little-endian words
and the final word holds the expected byte length. Lend the array to K
as an editable slice. The read cursor stays ahead of or level with the
write cursor. K can thus keep a row by moving it into the retained prefix
without overwriting a future input. Never filter the list again in the
driver. Staging keeps bad index entries for repair. Inspection returns
absent or invalid blobs and aborts on other read failures. See the
[real file cases](oracle/store.rs) and [generated comparisons](oracle/adapter/store_audit.rs).

K also writes the signed stage body, both checkpoint headers and
quarantine filenames. Rust still decodes checkpoints and encodes the
trust body. In the integration overlay a separate binding for each K
library projects the common row into digest bytes and a byte count.

After reading a boot record the driver projects its owner bytes and
saved floor. K checks the owner and edits the floor in one call. A
recovery comparison lends the active and healthy releases, followed by
their earlier values. Each DelRelease has two associated 32-byte digests.
K compares both rows and passes the two match flags to del_recovery.

### Lending queue pages

The queue keeps a 64-bit cursor. K computes a proposed slot in private
state, then requests a new page if the proposed slot is outside the
loan. The host can allocate storage and retry with that page. Only an
in-range operation commits the numeric payload and cursor. The same
absolute slot indexes the companion values that still need Rust ownership.
An optional u32 counter uses u64::MAX for absence. A present u32::MAX
therefore survives the round trip.

### Directory and collection

The directory driver holds a file or path slot for each handle. K specifies
the flags, result mapping and whether to read another entry. In a clear
frame, slot 1 is the entry index and slot 2 is the number of names. A
parent frame retains its child across the recursive request and removal.
For pruning, K first canonicalizes the three durable selections. Each
directory and blob batch is checked under its own lease. A missing root
invalidates a live checkpoint. K decides when to load a retained manifest,
set aside a leased release, unlink or sync. The adapter lends space for names,
indices and packed digest bytes. Each individual loan has a u32 length.
K checks successive retention pages until the digest is found or the list
ends. For an installed table too large to pack, K selects rows with a u64
cursor and compares names in windows of up to 16 MiB.
The Linux comparison includes handle close order. Retained digests are
heap-sorted and compacted in K, then queried by binary search. Installed
asset names are searched in the receipt’s original BTreeMap order. The
manifest uses a stable byte radix sort over borrowed row indices.

## Size and reproduction

Run `python3 -B oracle/size.py` from this directory. Physical counts exclude
generated bindings, non-K data and the original source compiled by the overlay.
The adapter Python count includes inline Rust snippets. The [study](research.md)
separates remaining stock source from the measured driver.

| Component | Lines |
| --- | ---: |
| Local K | 3,090 |
| Generated K data | 1 constant containing 1,831 range boundaries |
| Unchanged vendor K | 1,790 |
| Driver Rust | 3,817 |
| Driver Python | 714 |
| Integration and timing helpers | 1,227 Rust and 592 Python |
| Remaining oracle and runner | 1,409 Rust, 2,501 K, 602 Python, 11 JavaScript and 9 shell |

## Running

Run from the delivery directory. Set `RUST_TREE` to the Exact3 checkout.
Supply `LASER`, `LASER_LEAN_CHECK`, `K_PIN`, `EXACT3_PIN`, `CARGO_TARGET_DIR`,
`LASER_CACHE_DIR` and the reference toolchain through the port environment.
Keep the target and cache directories outside the source checkout. Use Python
3.9 or later. The registry must
be populated for locked offline Cargo. The checks use Node, nm
and, on Linux, strace with syscall injection. Timing uses the child process resource usage from wait4.

```bash
./check.sh
./check.sh bench
unset RUST_TREE
./check.sh k
./check.sh replay
```

The full run harvests Rust vectors, checks joined libraries with Lean,
runs native optimized, sanitizer and Pilot tests, seeds mutations, builds
Wasm and executes its exported tests. It runs both Cargo suites, including
the Apple dependent, then compares signed journeys. A negative control
substitutes the stock run for the adapter and must fail the call audit.
The audit also drops each expected symbol from the observed set in turn
and requires each omission to fail. The runner exercises six targeted
reply inversions and twelve additional probes after the ordinary suites.
It also challenges every compiled adapter call listed in
[consumers.tsv](oracle/adapter/consumers.tsv). Each row names the caller,
the K function, the test and the change to make after K returns. The test
must pass normally and fail when just that call returns a changed answer
or writes a cleared output. In a third process Rust substitutes the
recorded scalar and edited buffers at that site. The missing call must
be detected even if the test passes. A timeout earns no credit. See [the audit response](AUDIT-RESPONSE.md) for what this establishes.
Captured libtest output is checked against its summary counts.
On macOS the Swift mutation subprocess driver runs and is recorded
separately because it does not call K on its Rust test thread.
The seeded native probe compares one million cases per operation with
Rust across 39 operations, including windowed paths, prefix lookups and
multi-batch unions. A separate million seeks go through Asset::seek itself. It prints the first mismatch. See oracle/adapter/generated.rs and oracle/adapter/audit.rs for
the generators and research.md for their reference boundaries.
The native check also compares both case mappings and the exact Format-7
error for every Unicode scalar, and verifies growing indexes against Rust.
The full run rebuilds the escape table with the pinned Rust compiler and
checks the bytes against [the committed data](tables/debug_ranges.lsrk). The runner checks snapshot
identity before joining the K modules. To run a relocated crate copy,
point LASER_STD at the matching Laser checkout’s std directory. Linux-only injection
is marked unrun on other platforms. On macOS the original directory
filter still sees byte 0xff in memory. The disk round-trip is marked
unrun because APFS requires UTF-8 filenames.

Generated files stay under `$CARGO_TARGET_DIR/delivery-audit`. The full
run compares freshly generated vectors byte for byte with the committed
answers. It writes cases.tsv and, on Linux, journey.jsonl there. A
successful run writes evidence.json there last. `./check.sh resume` can repeat integration following
a completed module run after checking input, library and tool fingerprints.
For a clean audit use the full command.

`./check.sh k` builds native libraries and release Wasm, then exercises
the committed answers with Node and the three Laser test arms. It needs no
Exact3 tree. `./check.sh replay` runs the three arms without building
separate libraries. Supply module names to limit either run.

[Mutation records](oracle/mutation-runs.tsv) identify the compiler and source
hash for each file. The sample fingerprint includes the joined sources,
replay tests, vectors, compiler, vendor inventory and mutation log. The
full run checks retained samples separately from the fresh seeded tests. For mutation sampling, set `LASER_STD` to the checkout's std directory
before copying the crate. The `sample` command joins files from that copy
and runs the committed answers and private checks on Lean-checked Wasm
with the development build profile. Use the filename stem as suite name
except for `directory.lsrk` (collection) and `wire.lsrk` (host).
The 13 unchanged K files in vendor belong to their dependency ports.
The sample inventory covers the 17 executable delivery files in this directory. The two clients include
the declaration-only blob_rows.lsrk in their input fingerprints.

```bash
export LASER_STD="$PWD/../../../std"
kmutate directory.lsrk --root . --max 40 --jobs 2 --fast './check.sh sample collection' --run './check.sh k collection'
```
