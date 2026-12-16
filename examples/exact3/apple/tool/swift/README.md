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
| SwiftHooks::configure_window_hosts | at_swift_plan | K selects keyboard and modal flags, converts split ids and builds ordered, trimmed detent rows. |
| SwiftHooks::has_acceptance, emit | at_swift_window_flags, at_swift_job | K selects and orders fragments and owns both staging and publication cursors. |
| create_app_session, launch_hooks | at_create_app_session, at_launch_hooks | Build lends UTF-8 symbols and launch flags. |
| emit_image_loader_hooks, account_delivery_hooks | at_swift_job mode 2, at_account_delivery_hooks | K owns the image fixture and a local copy of the immutable account fragment. |
| IBEX_CARRIER_C_HEADER, TIER2_TEXT_C_HEADER, TIER2_STRESS_LAB_C_HEADER | at_swift_header | Immutable source bytes in K. |
| Reexports of attach_development_sources, attach_navigation_hosts, owner_policy, needs_gesture_bridge, is_gesture_commit, plan_uses_gesture_commits and GESTURE_BRIDGE_C_HEADER | Windows, stamp and controls providers | Providers retain their own selection logic and borrowed plan. |
| row_raster::WORKER_ENGINE_C_HEADER, WORKER_ENGINE_HOOKS, ROW_RASTER_HOOKS | at_swift_header, at_emit_row_raster_hooks | K owns static fragments. |
| row_raster_enabled, worker_engine_enabled | at_row_raster_enabled, at_worker_engine_enabled | K owns eligibility and override precedence, host supplies raw environment and file replies. |
| attach_row_raster_sources, attach_optional_bridges | at_swift_host_key, at_swift_row_job | K requests OS observations and selects both status bits, the header and ordered paths. |
| emit_row_raster_hooks, emit_row_raster_list_links | at_emit_row_raster_hooks, at_swift_job modes 3 and 4 | K owns raster selection and assembly. |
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

`at_swift_job` takes 121 bytes. The first 105 are the fields
of AtSwiftHooks in order. Booleans must be zero or one. Delivery uses
None, View, Origin and Account in order, numbered from zero. Auth
and world_surface use presence bits. Required children use row zero
in their single-row stores. The next 14 bytes hold AtOwnerPolicy in
field order. The final two are image load and error bits. The separate
contact loan contains little-endian u32 byte lengths followed by UTF-8
bytes. Argument lists and source attachments use that same framing,
with raw OS bytes for paths. The first frame of an attachment is the
header. Disabled SDUI returns no frames.

The job receives two private output loans. K stages session, viewport,
owner and app fragments in scratch, then combines their ranges into the
destination. Modes 0 and 1 select a full extension or host hooks. The
standalone image, list and raster-list fixtures use modes 2, 3 and 4.
The original fragment interface remains available to the combined build
and the earlier differential probes. The join includes controls, seeds,
packages, selection and world.

Plan inputs are event and presentation bytes, split quadruples and a
length-prefixed detent string per route. K returns seven flags, a count
and quadruples, then nonempty rows of route id, word count and framed
words. The low bit of flag seven is the acceptance value. Bit one signals
a split id that wraps on conversion to one-based numbering. The adapter
publishes the first six flags, then follows rustc's overflow setting at
the same point as Rust. On panic it preserves both old tables and the
old final flag. With checks disabled K returns the wrapped zero id.
The plan loan and returned Rust fields exist for the crate interface.
K constructs the tables and owns their interpretation. Split writers
consume batches of 16 shared AtRouteSplit records.

The row and worker selectors return 0 or 1 when decided. Start at
stage 0. Return 2 requests the raw override at stage 1. Return 3
requests the manifest at stage 2. Return 4 rejects an unknown stage.
For an attachment, `at_swift_row_job` returns the request byte alone
or a terminal status byte and framed attachment. Terminal bit zero
selects raster and bit two is the carrier file observation. The host
performs var_os, file reads, is_file and process I/O.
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
  and writes [evidence](evidence.json). Each suite must run, report its
  expected summaries and match the stock totals and failed test names.
  Identical failures are visible and still prevent an integrated claim.
  Logs and per-stage progress are in CARGO_TARGET_DIR/swift.
* `./check.sh mutations` is the explicit fresh sweep for a freeze. The
  ordinary check validates recorded inputs and reuses unchanged results.
  New sweeps use seed 31, up to 40 faults, two jobs, fixed Wasm answers
  first and native arms only for survivors. The twelve earlier results
  keep their original ten faults and pin. See the
  [explanations](mutation-survivors.tsv) and [hashes](oracle/mutations.json).
* `./check.sh bench` measures catalogue construction. From this directory
  with TMPDIR set to the group's working directory and RUST_TREE set to
  the pinned checkout, `python3 -B oracle/section.py` benchmarks the
  session writer. See [research](research.md) for timings and memory.

The per-entry probes compile the actual adapter bodies next to the
original private Rust methods. The check verifies that installation
uses those bodies, compares typed results, observes the binding and
perturbs its output. Skipping K and discarding its result must both
fail for every entry. Test-only Cargo doubles return raw status and
stdout. Test-only manifest and environment completions replace only
the host reads in the reference. The generated run uses seed
`0x75e39c2f` and reports the first input on disagreement. The
[case index](oracle/case-index.json) links each original hook test to
the SHA-256 hashes of its observed Rust vectors.

The implementation totals 1,798 K lines excluding vendor. The adapter
directory has 319 lines including the installer. The 65 shared lines
in input.rs and interface.py serve capture and installation. The other
oracle programs, probes and benchmarks have 2,396 lines. The 23-line
launcher and all scaffolding are excluded from coverage.

The row tests run unmodified. A scratch xcrun launcher forwards the
build tools and blocks simctl. A request for a simulator fails the
check even if the test treats an unavailable device as a skip. The
library probe excludes the unrelated test that signals PID 1.

## Size and integration limits

The ABI uses u32 lengths. Growth saturates at u32::MAX, but a field,
manifest, decoded process stream or assembled result larger than one
loan does not yet have a segmented path. Coverage keeps all three
source rows partial, including SDUI after this stricter check. The
simulator's generator input is replayed independently of UIKit.
The standalone shelf and painter test remains outside K coverage.
