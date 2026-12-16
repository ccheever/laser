# Apple tool port

The lead owns the shared files, catalogue, dialogs, forms and the earlier
navigation recorder in lead_navigation. The navigation writer owns navigation. Each
other writer works only in the directory named in [GROUPS.tsv](GROUPS.tsv).
It owns the implementation, oracle, adapter, coverage, evidence and notes
for those paths. Keep one coverage row across the whole tree per assigned
Rust file. Each landed group supplies its own coverage.csv. Controls
retains crate-relative K paths from the original table. All other
groups use paths relative to the group's directory. The generated
aggregate.csv is a read-only view of those assignments. The manifest is the
inventory until each group lands. The separate lead_navigation/inputs.csv
is retained for the earlier comparisons. The aggregate uses that result only
if the current group has a lower rung, and keeps a single row per path. The 274 files total 117,666 physical
lines. The unrelated nested fixture package in tests/canvas/resident/data
and the externally included transport, canvas and calls_wire sources do
not add rows.

## Frozen interface

[types.lsrk](types.lsrk) holds the original declarations. Update 6
adds new records in [shared/](shared/) under the same lead ownership.
[EXPORTS.md](EXPORTS.md) lists their stable layouts and operations.
The original shared file remains frozen.
Its SHA-256 is `fd66dad91ea222aba74a268de0f6be704ebb642e9779f2c43ee2dd9ca090baa4`.
Use a byte-identical sibling in scratch. Never copy and edit its definitions
or import the same declaration twice under different identities. A new
shared layout requires a lead change. Use private local records and checked
constructors for invariants. Public records describe the exchange format
and carry no authority to transfer a handle.

* Each public record has fixed-width integer fields. A Rust bool uses u8
  0 or 1. A logical sum uses tag and payload with zero-based tags listed
  above the record, in source order. A payload is a checked index into the
  corresponding variant store. Use 0xffffffff for absent indices, including
  fieldless payloads. Tag zero is a real variant. Optional zero-length
  text has a real span. Float fields carry raw u64 bits.
* A non-scalar field is a u32 handle into its named child store. Strings
  and paths use AtSpan rows into a job's byte arena. Validate UTF-8 on text
  entry and keep OS paths as bytes until a display conversion. A list
  handle names an AtSpan of ordered elements. Maps publish ordered key
  and value rows where Rust used BTreeMap. Preserve original insertion
  order elsewhere when observed. A range must fit by subtraction before
  indexing. Indices and lengths are u32, byte charges and offsets u64.
* Native and Wasm modules import these declarations by name. Functions
  can take an imported plain record across modules. Use scalar and slice
  signatures at the C boundary. For example a hook writer takes flags
  and an exclusive byte window, returns i64 written or negative required
  capacity, and never publishes on refusal. Job functions use the fields
  of AtJob, AtRequest and AtCompletion in declaration order as u64 cells,
  sign-extended for signed values. Status 0 means success. Other statuses
  name a refusal, with progress and credit preserved in AtResult.
* Join code that needs a dependency’s private definitions, including
  plan row readers and their private constructors. A plain shared record
  no longer needs a join. In scratch,
  place imports first, then one copy of each dependency's types and
  functions in its declared order, then these types if used directly,
  then group bodies in the order below, then tests. Omit an import only
  for a definition already included in the join. Normalize indentation
  only in scratch. Keep a group's source order in its directory. Prefix
  entry points with at_, types with At and private names with at_GROUP_.
  No join is needed for an imported AtControlHooks local or a slice call.

## Verified record imports and joined check

The cross-module test in oracle/records.py constructs all 97 records in
one module and checks all 646 fields in another, importing types.lsrk on
both sides. It passed all three native arms and the Wasm runtime. Import
plain records by name in any consumer and in any callee. Keep the file
unchanged in each sibling directory. Use the same declaration once in
the combined graph. No constructor or layout rewrite is needed. Do not
export a record through the scalar C ABI.

On 335a4d45 every one of the 97 records also supports a mutable
cross-module argument. Import the type directly in both files. Use
a public helper such as `pub fn advance(edit span: AtSpan) -> bool`
and pass a mutable local with `advance(edit span:)`. The updated check
reads every field, changes the first field in the sibling and checks
all 646 fields again in the caller. A false return may leave edits in
place. Validate before modifying published data or edit a private copy.
The plan reader and its row constructors are private. A root containing
only imports cannot expose all group functions. Both constraints on
the combined build were reproduced on this pin.

The root check reads GROUPS.tsv in prerequisite order. Provide a local
order file with one production K source path per line when order matters
or dependencies are private. Otherwise the lead takes the group's
top-level K files in sorted order. Place fixtures under oracle. A group
can import a sibling by basename. Keep vendor files byte-identical.
The native join combines private group functions and dependencies
once, leaving shared records as imports. The plan owner’s private row
readers and types still require a source join. The combined native graph
includes them. With compiler update 4 the portable plan replay runs the
same private readers over both borrowed and materialized storage. Keep
the Arena inside the call and use only scalar and slice ABI parameters.

## Combined build contract

`./check.sh build` reads GROUPS.tsv in dependency order and builds one
joined library and one Wasm module with release optimization and Lean.
It launches no test, Rust build, or Wasm runtime. The two logs and
joined-build.json are under AT_WORK. `./check.sh targets` also exercises
the record imports, cross-module callers and Wasm exports. Without
arguments the runner dispatches the group checks in private workspaces
and runs the integration checks.

The independent navigation writer and the earlier lead recorder use
different signatures for extract, near and capture. The combined
scratch file prefixes just the lead copies with at_lead_navigation_.
Each recorder keeps the original ABI when tested separately. The
clipboard site is projected from the core-plan types after comparing it
with the standalone declaration supplied by capture. The frozen sibling
and the group order files stay unchanged.

## Catalogue input handoff

Catalogue can begin with the archive store, ordered recipe arguments,
private directory choice and host_artifacts. They take original bytes and
do not need a live snapshot. The catalogue owner passes exactly three
Cargo streams in examples, session, development order. On success it
publishes one AtHostInputs with the three path handles in that order.
If a stream is missing or invalid it keeps the first failure, discards
all candidate paths and publishes no partial record. catalogue_inputs
borrows the successful paths from the preparation job.

For Catalogue::load_recipes the catalogue owner supplies ordered recipe
argument spans and the sorted unique package and target spans. The
catalogue_inputs owner retains AtInputs and AtSnapshot. On success it
lends a handle to the inputs and the optional bypass reason. Its key
operation takes that handle, package, target and ordered argument spans
and returns one key span. Catalogue hashes those keys in recipe order.
Keep each read failure separate from a successful load with a bypass
reason. Archive verification takes the inputs handle, package and
target. Snapshot verification takes the snapshot handle. Each returns
success or the first failure message. Catalogue releases the inputs
only after its final verification or cancellation. Record provider
answers in fixtures until the corresponding K calls land. Do not count
those recorded answers as implemented input discovery or verification.

## Prebuilt resident handoff

Prebuilt can start with the registry, host recipe, Swift flag selection,
commit validation and builder lease. For ResidentKind::for_plan, pass
the original image to at_selection_wire_sources. Propagate its error
before using the name count. Draws and a nonempty result select tags
0 through 3 in the order Core, Calls, Canvas, CanvasCalls. The payload
is absent. An ordinary registry uses at_selection_wire_registry. For
an every-row host the prebuilt writer owns the list switch, paired
rows and final publisher. The two grid fragments are available from
at_selection_link_border_grid. Keep a staged source loan from seeds
alive until the recipe has consumed its bytes.

The preparation owns AtRecipe, AtIdentity and its private work and
pending directories. Catalogue owns AtReadFiles and AtDeviceWrapper.
Its resident compilation borrows the workspace, ordered Cargo arguments,
published wrapper, key, private work path and optional frozen Cargo
home. It returns an archive path, freshness bit and AtResidentInputs
handle on success. Catalogue keeps the configuration paths and lock
alive through the last verification. A failure returns a diagnostic
and no usable handle.

Before publishing a rebuilt host, check the recorded reads for changes,
check the Cargo configuration against the compile, recompute the key
and compare it byte for byte, then ask catalogue to verify and consume
AtResidentInputs. On an earlier failure release that handle without
writing the verified marker. Only a successful publish yields the new
AtPrepared with the archive and link steps in order. Keep acquired
host and input locks separate. Record real provider completions for
isolated tests until the corresponding exports are available.

## Core archive handoff

Core can test the product suffixes, archive admission, no-std selection,
ordered Cargo arguments and artifact selection independently. The recipe
takes a directory, AtCoreArchivePlan and an optional generated links path.
A present empty path differs from absence. Preserve the source order of
all arguments and configuration flags. The core job owns the argument
spans and any generated links file through command completion.

For an AtSelected input, packages lends AtPackages and its calls bit.
Request at_packages_local_views and at_packages_can_reuse from that
owner as needed, following packages/README.md. The selection owner lends
the ordered registry and control decisions. Core owns the choice of
archive options, including the separate stress-lab bit.

For a build, pass the workspace root, build directory and ordered
argument spans to catalogue for device Cargo setup. On success retain
the returned command handle and adjusted arguments until the result
has been read. Core supplies the optional Mac store and deployment
overrides. Catalogue executes the request once and returns the full
Cargo message bytes or the failure. Core keeps the first static library
from each matching compiler artifact and returns the last such match.
The command owner releases the handle on every terminal path. A recorded
command reply exercises artifact selection only.

## Swift hook handoff

Swift can start with scene_catalogue, optional feature arguments,
session construction, SDUI path selection and the row raster hooks.
at_scene_catalogue takes vectors, scene_admission, native_hints,
typography and images in that order. The output is a byte loan under
the hook writer convention. For archive arguments the caller lends
target, catalogue and piece spans plus the option bits. Publish argument
spans in invocation order, preserving repeated flags. The build owns
the argument bytes and the process completion.

For the composite emitter the job owns AtSwiftHooks and all child
stores. Resolve owner to one AtOwnerPolicy, image_events to one
AtImageEvents, route_splits to ordered four-word rows and route_detents
to (route ID, list of string spans) rows. Hold these loans through the
last append. Pass load and error separately to the sources emitter.
Windows takes the session flags and route lists described below.
Its owner and effect emitters borrow the hooks and owner policy.
Its app hook receives shared_delivery and ibex_carrier. Preserve
the order of calls within SwiftHooks::emit. In a standalone check the
caller may replay an absent provider's byte response at that position.
It cannot use that response to claim the provider's selection logic.

Use the existing controls writers with their start offset. Pass a
fresh destination window to each seed stub, whose first byte is at
zero. Swift decides the release and acceptance predicates before
calling these writers. Advance the output cursor by the written length
only on success. Record every unavailable cross-group call separately
and use the real provider when it lands. No shared layout changes.

## State and publication

| K owner | State, publication and release |
| --- | --- |
| Command | Own argv, environment snapshots, working directory, output buffers, elapsed time, diagnostics and envelope until one result is returned. Child jobs keep the first refusal. Release all captures after the caller takes the envelope. |
| Build | Own options, action, plan and manifest handles, scratch arenas, temporary products and a stack of leases. Lend read-only plan tables to selectors. Publish the product only after requested compile, link, audit, sign and identity checks. Unwind temporary paths and handles in reverse acquisition order. |
| Selection and admission | Borrow validated plan rows. Own each ordered flag set, capture descriptor, drawer set, refusal list and site set until the build adopts it. No partial link choice after rejection. |
| Swift and native package generation | The build owns headers, registry, source lists, module graph and Swift bytes. Each emitter has one exclusive append window. Compute sizes and reserve before each append. Publish only the written prefix, discard failed candidate buffers and release staging after compile. |
| Catalogue and prebuilt host | Each preparation owns its inputs, digests, directory watch, lock and candidate. Recheck inputs while holding the lock. Publish by rename, retain already visible state on later failure, release watches, unpublished paths and locks once. |
| Ordering and ledger | The validation job freezes bytes and ordered spans. A stage owns a distinct private path until release even after failure. A link-map job owns its names, address index and counters until the caller takes a checked ledger. |
| Resident and origin | A publication retains the data app, manifest, selected origin and build record under its output lock. Validate a replacement separately. Swap only on success and drop the old snapshot when readers finish. Close the lease on final release. |
| Simulator and interactive | The pool owns device leases. A simulator tracks only its created device, installed paths and adopted PIDs. An event stream owns its child and receive state. Drain or close on error and cancellation. Human selection borrows inventory and never adopts a pool device. |
| Launch and measurement | One reading owns the round, arm, timestamps, ordered marks and budgets. Omit the warmup only from statistics. Release children and pipes before final publication. Keep a rejected reading distinct from a slower successful reading. |
| Fixture runner | Each case owns a fresh job and observation log. Dispose its files, child and simulator leases. Retain the Rust assertions and describe the precise K inputs and outputs covered. |

Follow the delivery and filesystem continuation convention. One pending
request holds generation, sequence, operation, handle, argument span,
offset, count and flags. Operation 0 terminates, 1 grows initialized storage
without executing an effect, 2–20 use filesystem operations where applicable.
Use 21 for spawn, 22 wait, 23 signal, 24 environment lookup, 25 time, 26
random bytes and 27 process limits. The shim executes the requested primitive
once. It returns the same identity, raw result, errno, acquired handle and
byte span. K checks identity before advancing a cursor or spending credit.
Retain bytes across suspension. K decides retries, short reads, deadlines,
cleanup and cancellation. A trap discards unpublished state with unknown
charge. Never repeat a committed host effect on restart.

### Admission and haptics

After the manifest read succeeds, the admission job lends the app path,
manifest bytes and validated plan to the haptics job. Only one answer
crosses back. A zero status means success and a one carries the UTF-8
error span. Haptics retains AtPatterns. Admission consumes only the
error, if any, and constructs the AtIosAdmissionRefusal with no nodes
or binding, the apple.haptics key and the original guidance. Continue
with the remaining checks in order. A failed manifest read returns its
own refusal before requesting haptics. This boundary lets the admission
writer replay both completions before the haptics body lands.

### Window policy, capture and origin

The windows writer can begin with route lists, session hooks, owner
policy and motion. The plan owner lends the plan and style columns for
one call. Return all AtOwnerPolicy flags in field order. The window
emitter borrows the window-host, ABI, styled, resident and split flags,
ordered split quadruples, and ordered pairs of route ID and detent word
spans. Append only to its own output. The effect emitter consumes the
scroll_edge, refresh and motion fields of AtSwiftHooks.

For the window and scroll fixtures, capture takes a plan plus clock,
scroll, companion and dialog booleans. The caller lends the window
decision as the scroll bit where the original test does so. Capture
publishes an optional AtCapturedInputs handle. Sharing borrows it and
AtCommands with reveal set from element_scroll. Capture retains the
descriptor until the last emitter finishes. For fixtures that also
call admission, pass the original directory and compile-only flag.
Return success or the ordered AtIosAdmissionRefusal list separately.
Until those writers publish their functions, record their completions
as fixtures. A recorded provider answer does not cover its body.

The origin writer can start with account selection, target dispatch
and product recipes. The compiler provider supplies either an ordinary
plan and map, or a collection plan, map and envelope. Preserve target
check failures before dispatch. Borrow the source path, map and
AtOriginTarget. A standalone payload holds the app directory and
compile-only bit. The resident and core tags have no payload.
Selection accepts the original envelope at at_selection_wire_origin
and at_selection_wire_origin_registry. On success origin owns AtOrigin
and its envelope, optional source range, AtOriginCollection and optional
account record. Keep those handles live through the link job. Return
the ordinary plan with no origin handle on the ordinary branch.
The account field fixture lends AtFieldEntries with the selected view
prefix to capture. Record provider completions separately until joined.

## Writer order and calls

Read each row with its exact source and test paths in GROUPS.tsv.
Prerequisites are implementation dependencies. Independent jobs can
start against the frozen records. Break cycles at command and build
requests. For example the command job returns the build request and
accepts its completion. A leaf can be tested with recorded inputs before
the outer product exists. Cross-crate ports are separate dependencies.
Vendor the functions used unchanged, including their single shared types
file. A missing dependency must be identified in the group's research.

| Group | Lines | Needs | K interface |
| --- | ---: | --- | --- |
| controls | 1,140 | - | at_is_gesture_commit(event), at_plan_uses_gesture_commits(events), at_emit_pan, at_emit_textarea_type and at_emit_control_hooks append Swift from flags. at_gesture_bridge_c_header writes the declarations. |
| diagnostics | 1,229 | - | at_failure_class, at_failure_outcome_of and at_envelope_of write ordered diagnostics and receipt. at_run and at_sdk_tool drive command requests. Dispatch build and test via continuations. |
| symbols | 1,326 | - | at_ledger_of_link_map, at_ledger_forbidden and at_ledger_check produce component bytes and ordered findings from object and symbol rows. |
| ordering | 806 | - | at_validated_order_file_parse_bytes, at_stage_optional, at_append_link_tail and at_verify_link_map_order freeze symbols, stage a private file and check live addresses. |
| selection | 4,635 | - | at_selection_required_inputs, at_selection_swift, at_selection_style_refusals and typed plan predicates publish link flags and refusal sites. |
| seeds | 2,940 | - | at_registry, at_seed_registry_apply_to_source and at_stage_development_sources validate anchors and stage private patched copies. |
| catalogue_inputs | 4,015 | - | at_catalogue_target, at_catalogue_snapshot and at_catalogue_recipe capture ordered source state, flags, environment and archive recipes. |
| world | 2,780 | - | at_build_target_world_archive and at_world_audit select renderer, bake policy and checked target archive. |
| packages | 4,092 | - | at_discover_swift_sources, at_macos, at_packages_attach, at_sign_frameworks and at_host_object produce the package graph, inputs and bindings. |
| haptics | 1,005 | - | at_ahap_validate and at_haptics_select parse patterns and stage the selected playback sources. |
| devices | 5,096 | - | at_select_simulator, at_simulator_pin_validate, at_simulator_start and at_events_next own inventory order, leases, PID sets and deadlines. |
| canvas | 2,931 | selection | at_recorded_canvas_commands, at_recorded_canvas_check_plan and at_canvas_product lower lists and select drawer archives. |
| admission | 4,207 | selection,haptics | at_admit_ios_plan, at_check_ios_plan and at_ios_admission_refusal_sites return ordered key, guidance and node or operand rows. |
| catalogue | 3,901 | catalogue_inputs | at_prebuild_host and at_catalogue_prepare validate snapshots, claim the cache lock and publish matching archives. |
| sources | 4,527 | selection | at_plan_uses_image_load, at_scene_headers and at_vectors_emit select assets, callbacks, vector inputs and scene declarations. |
| capture | 2,921 | selection,controls | at_captured_inputs_for_plan, at_captured_inputs_emit, at_sharing_emit and at_clipboard_attach emit capture and drain bindings in input order. |
| windows | 5,253 | selection,capture | at_owner_policy, at_emit_session_hooks and at_emit_owner_hooks expose route detents, clearance, motion, viewport and effect hooks. |
| swift | 5,201 | windows,controls,sources,seeds | at_swift_hooks_emit and at_emit_row_raster_list_links assemble Links.swift, bridge headers and optional source lists. |
| distribution | 1,683 | diagnostics | at_delivery_prepare, at_delivery_record and at_delivery_target_archive validate release inputs and attach sign-in and delivery code. |
| prebuilt | 3,183 | catalogue,seeds | at_prebuilt_key, at_prebuilt_prepare and at_pack_dev_sim own identity, builder lease and cached host. |
| origin | 4,337 | selection,admission | at_selected, at_admit_ios_collection and at_build_target_origin_archive select account inputs and origin product bindings. |
| core | 2,492 | catalogue,packages,selection | at_core_archive_recipe and at_build_target_core_archive return target flags, linked archive and product request. |
| link | 2,292 | ordering,swift,packages,core | at_catalogue_archive, at_fold_sdk_source and at_swift_link assemble SDK paths and link arguments and verify the result. |
| publication | 4,120 | symbols,prebuilt,admission | at_resident_preflight, at_resident_launch, at_publication_replace_in and at_outcome publish signed products under the output lock. |
| products | 4,148 | link,publication,world,canvas,distribution,origin,capture | at_build, at_build_app_from, at_compile_app_from and at_build_resident_from own the outer compile, link and stamp jobs. |
| measure | 3,798 | symbols,products,devices | at_schedule, at_statistics, at_not_slower, at_ratchets_check and at_ratchets_check_product own launch pairs, size budgets and evidence. |
| access | 4,764 | admission,products,devices | Use at_check_ios_plan and at_simulator_tree for accessibility, status, alert and identifier cases. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| appearance | 3,095 | swift,products,devices | Use at_swift_hooks_emit and at_simulator_screenshot for typography, paint and video fixtures. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| typography | 2,735 | selection,products,devices | Use at_selection_typography and at_simulator_tree for paragraph, spacing, ink and recycling checks. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| fields | 5,199 | controls,products,devices | Use at_simulator_launch and at_simulator_tree for field turns, keyboard bounds and product schema. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| lists | 5,007 | swift,products,devices | Use at_simulator_tree and at_events_next for lists, paging, folds and refresh. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| navigation | 5,223 | windows,products,devices | Use at_owner_policy and at_simulator_launch for route transitions and painted backing. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| forms | 5,250 | capture,products,devices | Use at_captured_inputs_emit and at_simulator_tree for navigation form lifetimes, commands and bar identity. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
| dialogs | 2,335 | admission,windows,products,devices | Use at_check_ios_plan and at_simulator_launch for dialog anchors, access and animation. Replay the Rust fixtures through the named owners and compare failures and observations in order. |
