# Apple tool Swift generation

Experimental Swift group under [the build plan](../PLAN.md). The table
maps the implemented calls. [Coverage](coverage.csv) lists the scope
and remaining provider dependencies. The shipping Rust build remains the reference.

| Rust in src/build | K | Ownership |
| --- | --- | --- |
| swift_hooks::scene_catalogue | at_scene_catalogue | Select the complete name into a caller loan. |
| optional_feature_archive_args | at_optional_feature_archive_args | K owns feature priority, spelling and ordered argument frames. |
| optional_feature_session_archive | at_swift_archive_result | K selects the last matching archive or emits the missing artifact diagnostic. The host runs Cargo. |
| DeliveryHooks, SwiftHooks and all fields | AtDeliveryHooks, AtSwiftHooks in types.lsrk | Build job holds the ordered child stores and lends one resolved record, image events and owner policy. |
| SwiftHooks::configure_window_hosts | at_swift_configure_window_hosts | Build lends plan presentations and keyboard decision. Windows owns ordered splits and detents. |
| SwiftHooks::has_acceptance, emit | at_swift_has_acceptance, at_swift_hooks_emit | K selects and orders fragments and owns the cursor through publication. |
| create_app_session, launch_hooks | at_create_app_session, at_launch_hooks | Build lends UTF-8 symbols and launch flags. |
| emit_image_loader_hooks, account_delivery_hooks | at_emit_image_loader_hooks, at_account_delivery_hooks | K owns the image fixture and a local copy of the immutable account fragment. |
| IBEX_CARRIER_C_HEADER, TIER2_TEXT_C_HEADER, TIER2_STRESS_LAB_C_HEADER | at_swift_header | Immutable source bytes in K. |
| Reexports of attach_development_sources, attach_navigation_hosts, owner_policy, needs_gesture_bridge, is_gesture_commit, plan_uses_gesture_commits and GESTURE_BRIDGE_C_HEADER | Windows, stamp and controls providers | Providers retain their own selection logic and borrowed plan. |
| row_raster::WORKER_ENGINE_C_HEADER, WORKER_ENGINE_HOOKS, ROW_RASTER_HOOKS | at_swift_header, at_emit_row_raster_hooks | K owns static fragments. |
| row_raster_enabled, worker_engine_enabled | at_row_raster_enabled, at_worker_engine_enabled | K owns eligibility and override precedence, host supplies raw environment and file replies. |
| attach_row_raster_sources, attach_optional_bridges | at_attach_optional_bridges | Build lends the root and file observations. K orders the header and paths. |
| emit_row_raster_hooks, emit_row_raster_list_links | at_emit_row_raster_hooks, at_emit_row_raster_list_links | K owns raster selection and assembly. |
| sdui::bridge_include, swift_source, tree_view_swift_source, attach | at_sdui_attach | K joins paths and emits a bridge and ordered source names. |
| build_archive, link_if_selected | at_sdui_command, at_sdui_result | K selects the target, argv, first matching archive, diagnostic and link tail. Host performs process I/O. |

## Caller contract

A job owns the input stores and an exclusive, unpublished candidate.
A writer returns its byte count. A negative count asks for at least
that much space on retry. A composite can stop at the first short
suffix, so it can take several retries. Discard all partial bytes.
The value `-4294967296` refuses invalid input or an impossible loan.
Completion writers mark a diagnostic with bit 32 of a nonnegative
result. The low 32 bits give the length. Publish only a successful
prefix and release all loans. Retain the process reply across retries.
Run each process once.

`at_swift_hooks_emit` takes 121 bytes. The first 105 are the fields
of AtSwiftHooks in order. Booleans must be zero or one. Delivery uses
None, View, Origin and Account in order, numbered from zero. Auth
and world_surface use presence bits. Required children use row zero
in their single-row stores. The next 14 bytes hold AtOwnerPolicy in
field order. The final two are image load and error bits. The separate
contact loan contains little-endian u32 byte lengths followed by UTF-8
bytes. Argument lists and source attachments use that same framing,
with raw OS bytes for paths. The first frame of an attachment is the
header. Disabled SDUI returns no frames.

Call `at_swift_window_flags` before collecting provider loans. Bits
0 through 4 report acceptance, shared delivery, app hook, touch scroll
and completion scroll. Invalid flags give 0xffffffff. A build lends
session, viewport, owner, app, auth, surface and contacts independently.
K selects the host features and orders their output. Rust still supplies
the missing windows writers, route split and detent lists, and the
keyboard query. The adapter marshals the original plan's presentation
tags. Controls, packages, seeds and world call their landed K writers.

The row and worker selectors return 0 or 1 when decided. Start at
stage 0. Return 2 requests the raw override at stage 1. Return 3
requests the manifest at stage 2. Return 4 rejects an unknown stage.
K selects the command, environment value, argv and link suffix for
SDUI. The host reports stdout, spawn error or failed exit using codes
0, 1 or 2. Keep text and scratch separate, with room for lossy UTF-8
expansion. Compile-time Rust constants alone use files emitted at
adapter build time. The callable bodies run K at run time.

## Reproduction

Use the lead's pinned environment with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, RUSTUP_TOOLCHAIN, EXACT3_PIN and
RUST_TREE. Use the pinned tree and a separate target directory per
checkout. The Apple integration needs Xcode, both SDKs and the
offline Cargo registry. Builds and the disposable workspace stay
under CARGO_TARGET_DIR. The source tree remains unchanged.

* `./check.sh build` joins the production graph and emits the native
  archive with Lean and generated bindings. It needs no Rust source.
* `./check.sh` also checks Rust answers against the committed vectors,
  compares the three native arms and Wasm, runs stock and linked tests,
  and writes [evidence](evidence.json). It returns failure when an
  integration check fails. Find full logs in CARGO_TARGET_DIR/swift.
* `./check.sh mutations` forces a fresh seed-31 sweep. The ordinary
  check retains each pin and report for unchanged files and tests.
  The sweep uses ten faults per file, two jobs and selected Wasm probes.
  The [survivor table](mutation-survivors.tsv) explains equivalent code.
* `./check.sh bench` prints raw scene catalogue samples and writes
  pairs.csv in scratch. [Baseline samples](oracle/pairs.csv) stay fixed.

The implementation totals 1,308 K lines excluding vendor. The adapter
directory has 269 lines including its installer. The 58 lines of
input.rs and interface.py serve both capture and installation. The
other oracle sources, K probes and benchmark have 982 lines. The
23-line launcher and all of this scaffolding are excluded from coverage.

The row tests run unmodified. A scratch xcrun launcher forwards the
build tools and blocks simctl. A request for a simulator fails the
check even if the test treats an unavailable device as a skip. The
library probe excludes the unrelated test that signals PID 1.
