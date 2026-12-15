# Web mutation interface

This group has no externally public Rust API. The crate and parent module
call the functions below. The table describes the checked subset. See coverage.csv
for the scope of each claim. A successful byte writer transfers the prefix
to the caller. A negative length leaves its entire draft unpublished.
Inputs borrow the current plan, page, census and sibling results for one
call. The caller provides scratch capacity and releases it after the call.

| Rust item | K counterpart | State and responsibility |
|---|---|---|
| mutation::script | web_mutation_local, web_mutation_startup, web_mutation_declare, web_mutation_slots, web_mutation_runtime, web_mutation_route_turn, web_mutation_route_hooks, web_mutation_release, web_mutation_emit | Choose local and startup paths, write JS slots, patch scripts and frame the bytes and offsets. Rust orchestrates the page and census. |
| request | web_mutation_request | Build method, URL substitutions, body and headers. Sources owns carried requests. |
| guarded | web_mutation_walk, web_mutation_guarded | Scan active instructions for arithmetic. Plan facts retain the whole-plan answer. |
| can_cycle_gates | web_mutation_walk, web_mutation_can_cycle | Test resource input walks for resource operands. |
| guard_gates | web_mutation_guard_gates | Install bounded retry and page hooks in a private script. |
| resource_gate, keyed_gate | web_mutation_gate | Choose ordinary or family closure and reset on unmount. |
| unread_router | web_mutation_walk, web_mutation_unread_router | Check reads and writes in the router-excluded walk. |
| host::mutation_sends | web_mutation_actions, web_mutation_sends | Classify sends, reject mixed assignments in the same action. |
| host_runtime | web_mutation_host_emit, web_mutation_omitted | Select development assets, stamp, selection, style, member and visit patches. |
| host_reply, reply_recovery | web_mutation_reply | Install reply observer or recovery and return the first anchor fault. |
| checkpoint | web_mutation_checkpoint | Select paired late and instance save/restore operations. |
| request_template | web_mutation_request_template | Select scheduled and writes alternatives in that order. |
| local_request_rows | web_mutation_local_rows | Refuse the first fetch, resource or mutation in that order. |
| DELIVERY_MARKERS, transaction_with_requests | web_mutation_delivery, web_mutation_transaction | Check marker counts before drawing and transport, then remove local gate end and choose delivery. |
| inspector_sites | web_mutation_inspector | Emit inline JSON or a quoted JSON.parse call. |
| transaction_template, plan_transaction, full_transaction | test driver over request_template, reply, transaction | Test-only combinations of the same writers. |

The Rust tests and helpers remain the oracle. This includes saves::blocking,
plan, compiled, reply, trace and trace_with_plan, saves_product::Scenario
(all fields), PROGRAMS, NEW_CASES, CASES, product, candidates, app, source
and refusal. The runner owns reference scheduling and observations.

## Ownership boundary

The group emits JavaScript data. It has no host effects. It issues no
browser request and retains no pointer into a caller after return. Rust
loans the UTF-8 fields and the current plan's bytecode. The K walk uses
a private stack and a mark byte per descriptor. A row carries a role,
an owner index and a start and length in the bytecode. Controls, active,
regions and the selected view still supply which rows exist. Plan facts
caches the whole-plan guard decision. Repeated ranges are safe because
the predicates only ask whether a matching instruction exists.

For actions the adapter lends action extents and the mutation slot and
module source IDs. K decodes each instruction and decides whether the
action is legal. A decode failure writes a private diagnostic of length
n and returns -100-n. The generic writers return -1 for capacity, -2 for
bad UTF-8, -3 for invalid choices and domain codes translated by
web_mutation_error. All extents and indices are u32. Draft bytes have no
meaning on refusal. The caller provisions buffers, discards failed drafts
and retries only capacity. The successful view offsets travel with the
bytes. UINT32_MAX denotes absence.

The scratch bridge runs K on each call. It still uses Rust for drawing,
transport, request carriers, source selection, active inputs, page edits,
controller state, authorization, census and much of script construction.
These ownership gaps prevent any complete-source or integrated claim.
The production Rust tree stays untouched.

## Running

Use the lane environment or supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, K_PIN and EXACT3_PIN with the pinned Rust
toolchain selected. Run from this directory. All builds use scratch
directories. K builds consume the order file, the checked-in browser
bytes and the two shared inline-script helpers from sanitize.

* `./check.sh k` runs the three-arm replay and both Lean builds without Rust.
* `./check.sh focused` regenerates and checks the oracle, replays all
  vectors, builds native and wasm, runs the native matrix, wasm replay,
  altered-result controls and linked mutation, collection and saves tests.
* `./check.sh mutate` samples five faults per implementation file with
  seed 1. The assets file is constant data. `./check.sh negative` tests
  one changed result per exported function against the same controls.
* `./check.sh bench` measures 100,000 gate strings per batch, writes
  baseline.json and reports seven alternating pairs plus a Rust repeat.
* `./check.sh` includes all correctness checks, the full web and dependent
  suites, comparison of failed targets, the ignored engine publication
  product on both sides and the lead's join. It writes evidence.json and
  returns failure on the known integration failures. The command can take
  a long time. The failure baseline uses a separate untouched Rust workspace.
  The six-group artifact builds with Lean for both targets. Two private
  tests exercise ordering and activation with sibling outputs.
* `./check.sh resume` is specific to the recorded split run. It uses
  preserved Cargo and mutation logs in the scratch tree, requires the
  same assembled K for the focused binary and reruns the direct checks.

The adapter is 106 lines of Rust and 219 lines of Python. The remaining
oracle harness and tests are 1,407 lines, excluding data, generated
bindings and the shell launcher. None of this is ported implementation.
