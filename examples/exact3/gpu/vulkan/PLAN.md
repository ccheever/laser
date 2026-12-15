# Vulkan ownership and parallel work

The lead owns this directory's root files, shared.lsrk, vendor, core and the
combined oracle. Each other writer edits only its named subdirectory, including
its own coverage.csv, check.sh, evidence, research and adapter fragments.
[GROUPS.tsv](GROUPS.tsv) assigns 120 files (48,021 physical lines) once.
A row includes inline tests, macros and feature variants of its files.
The root coverage table covers core only. No group counts a dependency.
Test support and fixtures remain Rust. Test-only groups supply replay inputs
and adapters for the K owners, never a second implementation.

## Frozen interface

[shared.lsrk](shared.lsrk) is the sole declaration site for shared records and
tagged sums. Never fork it. Only plain integer records cross the schema import.
Stage it unchanged beside native consumers and use, for example,
`from "shared.lsrk" import GvPending`. Keep private invariants with their
checked constructors. Use Gv, gv_, GV_ and test_gv_ prefixes and include
the group name on private helpers. List production paths in join.txt in
dependency order, relative to the group. Keep test and vendor code separate.
Scalar and slice functions can use native sibling imports. Join only once
in scratch for record inputs/results, edits, arenas, owner builds and explicit
targets. Put required vendor providers first, then shared.lsrk, then groups
in table order, omitting their sibling import lines. Keep conflicting vendor
graphs separate (manifest includes its own shader snapshot). Pass validated
device wire tags or immutable bytes between them. No cross-module record ABI.
See [the import trial](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).

A table reference is a u32 row in the owner's arena, 0xffffffff absent.
Collections name span rows (start and count, half open) or private tables.
A byte total, timestamp, serial, borrowed native identity or submission uses
all 64 bits. Lifetimes follow generation and ticket, never a saved pointer.
Use device wire tags and Vulkan raw numbers. Flags are 0/1, floats raw bits.
Other sums use Rust declaration order from zero including gated variants.
Platform is optional (0 none, 1 headless, 2 Xlib, 3 Wayland, 4 Android).
Path is legacy 0, core 1, extension 2. Error.kind selects extent, transform,
Vulkan or refused text. Receipt.kind is absent 0, unreported 1, presented 2.
GvResult.status is done 0, request 1, refusal 2, capacity 3 or stale 4.
Count attempted work in progress and return remaining credit on normal refusal.
Discard unpublished work on trap and report unknown charge.

## Owners and dependency order

The needs column describes final links. Ready groups can start on frozen rows
and recorded inputs while providers are in flight. Keep those fixtures out of
production. Groups marked no need the live queue or corpus to replay. Each
row below owns its state, reserves storage before mutation and releases its
own allocations on refusal or close unless the transfer below has committed.

| Group | Lines | K entry points and transfers |
|---|---:|---|
| core | 816 | gv_profile_select consumes GvFeatures and publishes GvProfile or refusal. gv_supported_capabilities and gv_grant read that copy. gv_convert and usage functions translate device tags. gv_slot_get/set update one pass's bindings. gv_timing_step owns a ten-receipt FIFO per chain, publishes eviction, report, expiry or drain exactly once. |
| workers | 3,108 | gv_workers_step takes GvTask and a spawn/join/compile completion. Keep the worker and unfinished join until collection. gv_cache_read/seal and gv_cache_warm own the envelope, refusal and GvCacheReport, releasing rejected bytes. |
| access | 1,877 | gv_access_enter/flush stage GvAccess, GvScope and GvBarrier rows. gv_transfer_reserve/finish/abort own staging chunks and readbacks. gv_timestamp_begin/finish loan query pools through a flight. Publish layout changes and quotas only on acceptance. |
| admission | 2,744 | gv_preflight_begin/command bind GvFormat limits, descriptors, GvBound and minimums to a validation view. Stop at first failing command. Drop overlays without touching live resources. |
| adapter | 3,589 | gv_adapter_probe/choose/open and gv_submit_step consume properties, extensions, GvProfile and native results. Publish GvContext and a borrowed GvBinding only after grant. Roll back partially built devices in reverse order. Distinguish pre-submit from queue failure. Own native result classification and diagnostic text. |
| objects | 2,717 | gv_objects_stage/commit/abort and gv_pass_evict build GvObject, view, layout, pipeline and framebuffer tables. Retain dependent refs. Move displaced rows to GvRetired, drop at completion. Cache invalidation uses view identity. |
| commands | 2,958 | gv_classify and gv_record_step turn a command range and GvPicture rows into GvWork and GvRecording. Own encoder and pool until flight transfer. Abort private passes and transfers. Keep borrowed attachment views until drain, never destroy the lent image. |
| windows | 4,086 | gv_window_step and gv_chain_step consume platform, GvConfiguration, acquisition and present results. Retain the native window through chain destruction. Emit per-image GvImage and GvAcquireSlot, release temporary draw resources on completion. |
| clock | 4,876 | gv_source_step, gv_sink_publish and gv_executor_step own run, pending update, deadline, worker and closing generation. Accept only current requests, collect the stopped worker, retain timed-out joins. Drive core timing queues. |
| present | 4,097 | gv_surface_step, gv_acquire and gv_present_step own current and retired chains, ordered pictures and pending faults. An aborted recording retains acquisition for retry. Track image fences separately from submission completion. Release by evidence, closure or confirmed loss. |
| queue | 3,796 | gv_queue_open/submit/poll/recover/close own GvQueue and generation. Verify manifests before publishing shaders. Commit table, staged objects, hazards and GvFlight together on queue acceptance. Reap in serial order, deliver replies once. Retain uncertain flights through closure or loss. |
| walk | 3,064 | Replay presentation model prefixes, witnesses and driver events against gv_surface_step and gv_queue_recover. Compare order, retained handles and outstanding work after every call. |
| corpus | 3,100 | Feed baked fixtures, generated frames and lifecycle traces into gv_queue_submit/poll. Compare reply order, pixels, refusals and counters. Keep build.rs and baking as oracle support. |
| readings | 5,131 | Drive the integrated queue with probes. gv_reading_step owns example scheduling, sample rows and cache file requests. Replay admission, launch and frame-bar judges against those rows. |
| processor | 2,062 | Supply CPU observation traces and processor test vectors for GvSample consumers. OS counters and test parsers remain oracle inputs. |

## Host effects and integration

K emits one GvRequest carrying generation, fresh ticket, operation, target,
arguments and an optional span. Allocate operation ranges in table order
(group index starting at 1 times 256 plus local opcode 0..255). Document
each opcode locally. The shim performs that one effect and returns the same
generation and ticket, raw result, status, value and count. Consume it once.
Reject stale completions without republishing or retrying the operation.
Keep prior effects and the current owner across suspension. Cancellation
must schedule owned releases before forgetting the owner. Host calls include
Vulkan dispatch, mapping, window handles, clocks, files and worker primitives.
Do not hide ranking, allocation decisions, synchronization policy or retries
in the shim. Pure platform binding files may stay untouched under PORTING.md.

Run group checks independently, then link in the order above. The root oracle
owns the final overlay of unmodified tests and a real dependent (gpu-census
on Linux). The portable presentation sample is useful on macOS even though
the shipping library is gated off there. A gated-out test is no evidence.
