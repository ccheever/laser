# Apple Canvas

The group covers five files at rung 2. Commands and minimum-content
measurement are complete for the pinned interfaces. Both Rust test files
run unchanged. The live session remains partial. The full Canvas library
and inputs wake profile fail on the unmodified pin and through the adapter.
See [coverage](coverage.csv), [evidence](evidence.json) and
[the integration handoff](NOTES.md).

## Reproduction

Use the pinned environment with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR and RUST_TREE.
The lane environment defaults RUST_TREE to its Rust checkout. Build
outputs live under CARGO_TARGET_DIR/apple-unit-canvas. Cargo uses the
locked workspace offline. No tests in the original checkout are edited.

| Command | Scope |
|---|---|
| `./check.sh` | Rebuild stock vectors, run all portable and native comparisons, verify mutation ledgers, compare the Cargo profiles and run negative controls. Writes evidence.json and feature-evidence.json. |
| `./check.sh build` | Build the portable and worker archives with Lean and generated bindings. Uses no Rust sources. |
| `./check.sh quick` | Replay the extended committed cases on O3, ASan/UBSan, Pilot and Wasm. |
| `./check.sh mutate` | Resample only changed mutation inputs and verify all recorded tables. The normal check also injects eight named faults. |
| `./check.sh bench` | Alternate the bitmap admission workload over seven measured pairs after warmup. |

The default exit checks differential agreement, known stock failures
and positive controls. A false `rung3` in the evidence means integration
is still blocked. The unfiltered library, focused Canvas cases, default
library, tool fixture and inputs wake profile have separate Cargo exits.
The two simulator tests retain their upstream ignore attributes.
The validator uses rustc's target vendor for the Apple-only settings
test. Width results compare NaNs by class and all other values by bits,
including signed zero. The K refusal sentinel has a separate exact-bit
test. See [the audit response](AUDIT-RESPONSE.md) for the new probes.

## Ownership

The list decoder validates structurally before validating operands
within each list. It publishes offsets for borrowed records or K-owned
commands with exact bit payloads. The frame publisher constructs one
ordered command arena, row views and surface-qualified errors. A bad row
rolls back only its own commands. A detached K owner retains
the revision loan, metadata and ranges after session teardown. Rust
keeps the C command and diagnostic buffers and typed scene pinned. The tool's private
Record view reads only operands at K-published offsets.

The width planner copies each validated run from the same slab that
apple/src/text.rs gives the shaper. It selects Unicode breaks, projects
style indices and subranges, selects and tracks each request, appends the hyphen
when requested and computes the final f32 result. Rust lends the actual
style records and executes platform measurements.

K selects the Canvas rows in the plan and requests only their surface
names in order. The host resolves each borrowed name against the typed
plan. A first refusal stops the walk. DrawCarrier passes a sealed batch
to K for validation before delivery. The same structural and operand
checks serve validation and frame publication.

The persistent K worker owns session registration, the pump, the recorder
queue, the pending publication key and five counters. Each detached
frame holds command, diagnostic and row arenas. K also writes verdict
messages and selects each effect through a ticketed request. K validates roster strings and registration, manages
wake holds and decides how to handle each posted event and turn verdict.
The adapter keeps the live loader, plan projection, engine, typed events,
carrier, scoped acknowledgements, displayed identity and scene objects.
It still dispatches requests, handles some session errors and releases
physical holds. A second native driver tests the detached owner independently of Cargo. See [research](research.md).

Local scaffolding has 2,160 lines directly under oracle/ (Python, Rust
and K, including generation and measurement) and 515 in oracle/adapter/.
Counts exclude vectors, generated bindings, shared Apple scripts and
the shell entry point. No scaffolding counts as ported code.

## Public interface and ownership

Names below are targets. The ledger distinguishes exercised work from open
provider connections. K functions use the prefix `apple_canvas_`. The Rust
session exports use `exact_canvas_`. A borrowed range expires when its
owner changes or is freed. The host converts pointers at the call boundary.

| Rust item | K counterpart after prefix | State and lifetime |
|---|---|---|
| commands::REPLAY, validate | supported, validate | Immutable opcode set and ordered refusal over a record loan |
| commands::records | records | Structural scan owns offsets for one sealed list |
| commands::Command { op, operands }, lower | AppleDrawCommand, lower | A row owns all six bit patterns per command. Discard on failure |
| min_content::advance, width | advance, width | Measurement owns text, boundaries, style indices, parts and maximum. Platform lends one shape result at a time |
| Interim, SessionDrawing, create | AppleSession, AppleDrawing, surfaces, preflight, AppleCanvasWorker.open and pump | K drives receive, delivery, retirement and draw posting. DrawCarrier and CoreDrawing retain physical capabilities |
| RowInfo, take | AppleRowInfo, take, publish, AppleCanvasWorker.lend and store | One publication transfers a scene and ordered rows to the frame |
| scene, row, row_error, free | AppleCanvasWorker.scene, read, project, text, release | Frame owns commands and error bytes until release |
| settle | AppleCanvasWorker.check and settle | Drawing keeps both acknowledgements until an exact accepted settlement |
| appearance, test_node | appearance, test_node | Engine owns theme and lookup. Session owns error |
| work, apply_drawing | AppleCanvasWorker.work, apply_drawing | Drawing owns five counters. Snapshot owns the displayed scene |
| backing_limit | backing | Pure charge and extent decision |
| waiting_on_mount, image_sizes | waiting_on_mount, image_sizes | Engine owns mount and size state. Borrow the displayed revision and source bytes |
| shown_identity, shown_identity_same, shown_identity_release | host, shown_identity_same, host | Caller holds a displayed identity until one release. Engine issues the token |
| post_press, post_text, post_submit, post_native, post_text_with_capture | post | Engine owns the displayed input queue. Borrow target, identity and input during dispatch |
| run_native, field_edit_queued | run_native, field_edit_queued | Engine owns queued edits. Session records failures and settles turns |
| native_input_installers! | session installer provider | Engine owns field, submit, key, hover and gesture receivers |

## Baseline rule

Measure the optimized bitmap admission path with identical argument tuples
and checksum, alternating order after warmup. Keep raw elapsed nanoseconds
and process peak resident bytes. These samples include the native boundary
and do not establish shipping performance.
