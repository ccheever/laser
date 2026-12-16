# Web mutation interface

This group has no externally public Rust API. The crate and parent module
call the functions below. The table describes the checked subset. See coverage.csv
for the scope of each claim. A successful byte writer transfers the prefix
to the caller. A negative length leaves its entire draft unpublished.
Inputs borrow the current plan, page, census and sibling results for one
call. The caller provides scratch capacity and releases it after the call.

| Rust item | K counterpart | State and responsibility |
|---|---|---|
| mutation::script | web_mutation_local, startup, layout, restore, label, slot_edit, slots, schedule, mount, release, route_hooks, tables, defaults, schema, assemble | K selects slot edits and request scheduling, serializes census tables and style defaults, assembles activation drafts and computes publication offsets. |
| request | web_mutation_request | Build method, URL substitutions, body and headers. Sources owns carried requests. |
| guarded | web_mutation_view_walk, web_mutation_guarded | Select ordinary, routed or explicit roots and follow code ranges in a private worklist. Recompute the predicate per generation. |
| can_cycle_gates | web_mutation_view_walk, web_mutation_can_cycle | Test resource input walks for resource operands. |
| guard_gates | web_mutation_guard_gates | Install bounded retry and page hooks in a private script. |
| resource_gate, keyed_gate | web_mutation_gate | Choose ordinary or family closure and reset on unmount. |
| unread_router | web_mutation_view_walk, web_mutation_unread_router | Check reads and writes in the router-excluded walk. |
| host::mutation_sends | web_mutation_actions | Read shared plan action rows, match exported names through web_view_str_is, find writes and preserve decode errors before mixed-action refusal. |
| host_runtime | web_mutation_site_host, web_mutation_host_emit, web_mutation_omitted | K scans site keys and selects development assets, stamp, selection, style, member and visit patches. |
| host_reply, reply_recovery | web_mutation_reply | Install reply observer or recovery and return the first anchor fault. |
| checkpoint | web_mutation_checkpoint | Select paired late and instance save/restore operations. |
| request_template | web_mutation_request_template | Select scheduled and writes alternatives in that order. |
| local_request_rows | web_mutation_first_request, web_mutation_local_rows | Resolve source and slot ids and refuse the first fetch, resource or mutation in that order. |
| DELIVERY_MARKERS, transaction_with_requests | web_mutation_wire | Validate marker counts, run web_draw_turn and web_route_requests_emit, then apply web_mutation_transaction. Preserve the first error. |
| inspector_sites | web_mutation_inspector | Emit inline JSON or a quoted JSON.parse call. |
| transaction_template, plan_transaction, full_transaction | test driver over request_template, reply, transaction | Test-only combinations of the same writers. |

The Rust tests and helpers remain the oracle. This includes saves::blocking,
plan, compiled, reply, trace and trace_with_plan, saves_product::Scenario
(all fields), PROGRAMS, NEW_CASES, CASES, product, candidates, app, source
and refusal. The runner owns reference scheduling and observations.

The test-only K counterparts check blocking, saved_reply, product,
refusal, digest and histories against Rust. They run alongside the
unchanged support modules in a separate Cargo target. The SHA-256
comparison checks all digest bytes before indexing. The shorter alias
tests compare complete byte strings. The original Rust runner owns
scenario generation, compilation, engine state and trace production.

## Ownership boundary

The K code imports web/shared/plan_view.lsrk and the active group's
handler and resource helpers. Each path selects its own rows in K.
A routed query checks all enclosing arms before visiting the parent.
An ordinary query visits the parent before following its baked arm.
K reads event overrides, ignores cold navigation handlers and includes
timer bodies on ordinary and cold paths. It indexes the first frame for
each component use, then joins its action range to target bodies and
curried arguments. The region-owner selection
still comes from Plan::route_arm. See NOTES.md for the missing fields.

The standalone harness
links that file into scratch as a sibling. Its Rust adapter uses the
lead’s view and code converters. The string pool and application exports
are separate arguments. Each plan id indexes the original pool.

K uses typed, per-call arenas for slot lookup, nested JSON containers,
code traversal and history interning. It matches action bodies against
the original code pool without concatenating them. A projection can
repeat a slot id. The first write wins. Visited code is deduplicated
by offset and length, including across root roles. The adapter no
longer caches whole-plan arithmetic. It converts the current projection
on each query. This may cost more than the original OnceCell.

Rust supplies borrowed page, census and plan data from sibling owners.
The conversion of a serde_json value carries its tag, numeric bits or
byte offsets and child count. K supplies punctuation, escaping and
numeric formatting. The style merge uses the ordered StyleId input
and the base JSON key sort. K stores the 256 immutable kernel defaults with their inheritance flags.
The harness verifies every name, flag, default and conditional property
id against the pinned style crate. The adapter only lends CSS descriptors,
transition state and binding ids.
The Rust bridge retains publication into private Edit and Page types,
route and baked ordinal queries, raw frame conversion, authorization
and the remaining script calls. See NOTES.md for the owner APIs needed.

All extents use u32. UINT32_MAX represents absence. The writer returns
-1 for short capacity, -2 for invalid UTF-8 and -3 for invalid descriptors.
Status -46 denotes a write-index allocation failure and never requests
a larger output buffer. The slot and code indices cap their bucket counts
at UINT32_MAX so they can still represent more than 2^31 entries.
Named domain errors go through web_mutation_error. A code at or below
-100 encodes a diagnostic of length -100 minus the code. Only successful
drafts transfer their prefix. The caller owns the buffers and retries
capacity errors. No reference into a caller escapes the call.

## Running

Use the lane environment or supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, K_PIN and EXACT3_PIN with the pinned Rust
toolchain selected. Run from this directory. All builds use scratch
directories. K builds consume the order file, the checked-in browser
bytes and the shared inline-script functions from sanitize and the source owner's
mount and splice functions. Projection, controls, request carriers and
publication outside these functions still enter the upstream Rust owners.

* `./check.sh k` runs the three-arm replay and both Lean builds without Rust.
* `./check.sh focused` regenerates and checks the oracle, replays all
  vectors, builds native and wasm, runs the native matrix, wasm replay,
  altered-result controls and linked mutation, collection and saves tests.
* `./check.sh mutate` checks the sample of five faults per implementation
  file, seed 1. The assets file holds only data. The per-file manifest in
  oracle/sweeps.json contains the commands’ results and hashes of the
  implementation, selected cases, mutation scripts, shared and vendor
  code, tool and pins. The runner selects fixed vectors reaching each
  file, including indirect callers. It tries compact cases first, then
  all cases for the file on an accepted fault. Invalidated or timed-out
  trials invalidate the sample. A changed input reruns that sample.
* `./check.sh negative` tests an altered result at each exported entry,
  the two audit boundary mutations and a forced index refusal.
* `./check.sh bench` measures 100,000 gate strings per batch, writes
  baseline.json and reports seven alternating pairs plus a Rust repeat.
* `./check.sh` and `./check.sh differential` run the full web and dependent
  suites on both builds. They require matching test counts and failure
  names, ordered hourly reports, computed histories and successful joins.
  The focused tests must pass outright. Only a successful comparison
  replaces evidence.json. A failed comparison writes failed-evidence.json
  and integration-output.txt under CARGO_TARGET_DIR/webmutation.
  The combined artifact builds with Lean for both targets. The joined
  test checks every declared test by name. Run
  `python3 -B oracle/differential.py` to check recorded results alone.
* `./check.sh strict` also requires every raw integrated suite and both
  ignored save assertions to pass. Matching upstream failures remain
  failures in the evidence and prevent promotion.
* `./check.sh substitution` restores each changed original Rust function
  in an isolated build. It also restores both gate functions together.
* `./check.sh resume` reuses a completed stock history run only when the
  pin, fixture, test sources, log, aliases and range digests agree. The
  default runs both history tests fresh.

The linked manifest tracks completed ABI calls by entry and test.
The bypass check reruns one linked test per observed entry and requires
that exact test to fail before the selected FFI call. A missing return
also fails the manifest comparison, including an otherwise passing
Rust-only answer. In a separate control build each original Rust body
is restored individually. The case must pass while its call trace must
fail verification. A further control discards each generated return
after K ran and requires the affected case to fail.
The alternate test target and the adapter are
scaffolding and do not contribute ported lines.

Run `python3 -B oracle/repeats.py` with the lane environment and
TMPDIR set to the check directory after both Cargo suites to compare
the two intermittent assertions. This uses both original test binaries
and alternates execution order. The repeats in oracle/repeats.json
supplement the original integration result.

## Scaffolding and test scope

The adapter has 498 physical source lines in 10 files, including 270
lines of Python for scratch instrumentation. The rest of oracle has
4,327 source lines across 64 Rust, Python, JavaScript and K files.
These counts exclude fixture data, output, the shell launcher and
generated bindings. The 18 production K files in this group contain
1,478 lines excluding vendor. No harness, adapter or vendor lines
contribute to the reference file sizes in coverage.csv.

The mount vectors preserve all four altered templates and use
web_sources_request_mount through the mutation error translation.
The extra Cargo target checks the entire candidate stream independently
of the fixture's selected product. The original ignored history test
compares the computed ranges to a fixed table after K and Rust compare
digests and representatives. A fixture mismatch fails the strict run.
The hostless schedule test also keeps its original assertions. The
check writes counts and diagnostics even when these comparisons fail.
