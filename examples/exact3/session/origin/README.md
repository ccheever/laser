# Origin collections in the resident session

This group owns session/src/origin.rs and origin/observed.rs. Its 16 test
modules remain Rust. The interface below describes the intended ownership
boundary. See coverage.csv and evidence.json for the tested subset.

| Rust item | K entry or operation | Owner and lifetime |
| --- | --- | --- |
| NO_REMAKE, END, LAUNCH | ses_origin_message, ses_origin_wait | Immutable restart explanation and millisecond bounds. Door may shorten the end wait. |
| PreparedCollection, compile, compile_in, validate, PrepareLink | ses_origin_prepare, ses_origin_read, ses_origin_manifest, ses_origin_page, ses_origin_path, ses_origin_directory | One candidate holds compiled plan, authored flag, identity, directory and default flag. Release on refusal or transfer to launch. Contract owns the compiled object. |
| ProcessLink, start, start_with, ModuleLink, start_module | ses_origin_start | Session consumes one factory or discards it without app sources. Arm only after startup, publish ready once. |
| launch, launch_prepared, collection_directory | ses_origin_launch, ses_origin_pump | Session owns directory choice, deadline and inbox ordering. Store and engine providers own native directory, writer, epoch and schema. |
| Door, Posts, Worker implementation, post, pumped, close, observe_end, answers, wait, schema | ost_run, ses_origin_observe, ses_origin_wait | Each outstanding post retains one capability until delivery or return. The test door supplies its own answers and wake. |
| Posts AsyncClose, detach_on_drop, worker_ended, begin_close | ost_run, ost_writer | Worker handle lives until close completion or deliberate detach. |
| Opened, Deref, DerefMut, Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals, paged_worker | ost_launch, ost_run, ost_hand | Engine retains pending edits and served requests. Start selects paged or ordinary writer, consumes capabilities and accounts for refused deliveries. |
| rendered | ses_origin_message | K selects and emits the refusal into a caller loan. Borrow path display, error, declaration and manifest names for one call. |
| admitted, edit_admitted | ses_origin_record, ses_origin_field, ses_origin_range, ses_origin_host, ses_origin_admit | Rust's permits match selects tags for Op, Studio and Sync variants. K decodes the borrowed host record and checks the fixed flag and tags. For edit_admitted Rust supplies the constant call ses_origin_admit(true,35,0), which returns false. |
| Collected, Deref, DerefMut, collecting, Drop, end | ses_origin_end, ost_run | Started collection owns engine before door. Cancel served work, sample debts, drain, close once, observe before releasing. Drop repeats only the idempotent end. |
| Engine info, post, run, sync, deliver, take_work, take_cancelled, resize, acknowledge, refuse, take_revision, open, url, turns, next_turn_index, forget_turns | ses_origin_release, engine provider | Engine owns typed projections. Flush only releasing calls, even after refusal. |
| Carries take_calls, dispatch_type, replay_event, replay_clock_step, finish_journal_replay, deliver_recorded, collected, fixed | ses_origin_release, ses_origin_pump, ses_origin_admit | Session rejects replay, posts ordinary releases after admission, pumps on wake. |
| Resolved state, state_schema, screen, resolved, style_trace | ses_origin_release, development provider | Read current engine tables. Style trace may release work. |
| Provenance detail, declared, place, mounted, mounted_at, enclosing_callers, development_locations, plain_mounts, scene, selection_scene, located, excluded | ses_origin_release, engine and provenance providers | Borrow live engine. Only located can release work here. |
| observed::start_observed_module_collection, Observed Door | ses_origin_observed, ses_origin_bind, ses_origin_ready, ses_origin_observe | Require source then module. Bind one observer to its writer, take before reading the drained result and invoking it. |

This table names decisions within the operations. In the linked adapter
Rust dispatches the requests, calls the typed engine and writer, converts
typed errors to tags and builds Rust return values. K selects the next
request and the failure route. Rust retains the compiled collection,
executor, OS handles, channel endpoints, clocks, entropy and opaque
registered callback values. Never carry a slice across a wait. An unexpected
trap invalidates unpublished state and leaves its exact charge unknown.

Run ./check.sh with the compiler environment and RUST_TREE pointing to
Exact3. Run ./check.sh k for portable checks and ./check.sh bench for paired
optimized measurements. The benchmark compares the same clean and dirty
close observations, alternates order and reports elapsed nanoseconds for
each batch. The allocator probe counts requests during the decision loop. No shipping claim.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN and RUST_TREE from the pinned environment. Use rustc 1.100.1
and offline Cargo. The native checks use a private workspace in
CARGO_TARGET_DIR/ses_origin/tree. The driver preserves existing cached
browser and TypeScript tools and never downloads them. The Mac lane
runner restricts test writes to the lane and blocks IP networking.
The unfiltered suites use the parent-only --test-threads=1 option.
Nested libtest children with filtered tests have separate totals.

The executable group check writes evidence.json. It keeps the stock
and linked failure output. The comparison requires matching failure
names and counts. Only clean suites earn the integrated flag.
The portable portion verifies both targets, compares the
checked-in Rust vectors under the three laser test builds and runs the
same exports in Wasm. A separate executable changes one generated
binding at a time to return a default value. The unmodified smoke
executable must pass first. Every binding must expose a changed
answer and fail that sensitivity check in a separate build that
substitutes the expected Rust answer after calling K. The live
observer also runs with manifest read, source guard, binding, ready
refusal and callback take omitted in turn. The directory refusal test
runs with its decision omitted.

The linked controls in oracle/adapter/substitution.py run after the
unmodified suites. One additional unit probe in a temporary session
build challenges every binding. A separate run of the original invalid
identity test changes the K result, then repeats with stock checked_app_id
returning after K. A real fallback masks the fault. The gate demands
that the K fault alone fail the test and that the fallback mask it.
The temporary modules are restored in a finally block.

Each implementation with functions gets 12 sampled kmutate faults.
Both the focused and complete replays must pass unchanged. The sweep
checks a receipt for each run. Only a completed laser test with named
failures counts. A staging or build error aborts the sweep. The compiler,
runner, staging, providers, implementation, focused replay and result
hashes are in oracle/mutation-pins.json. See mutation-survivors.tsv
for equivalent changes. The sample does not exhaust the candidate set.

## Storage and failure

The launch request lives in one Collected. Its resource number and
epoch are private to its inbox. An unmatched completion advances
nothing. A returned post belongs to the engine again. The engine
releases the next batch before waiting on another wake. The end
snapshots owed rollbacks and unshown refusals, spends one deadline,
and closes the store even after timeout. Observation succeeds only
with zero outstanding work, zero unsaved edits, zero unstored replies
and no store close failure. SesOriginObserver transfers the callback slot from
startup into the writer door. The door consumes the slot before
reading, so a second observation cannot call the closure. The
startup row separately consumes any outstanding refusal to Ready.

The manifest scanner reads UTF-8 and Unicode escapes using base 007.
For a file or compiled ID over 1 MiB the adapter uses SesOriginPage.
Rust reads the file as UTF-8 and keeps the string. K receives at most
1 MiB per call, holds the parser state and writes decoded ID fragments.
The adapter retains the stack, appends the fragments and supplies the
unconsumed suffix again. K reports byte positions with 64-bit counters.
Large conflicting IDs pass through as literal data between K message
fragments. The adapter still allocates the file, ID and output in memory.
The final app and id keys win. Empty or non-string IDs count as absent. A SesOriginHost selects fields and
checks the range of a borrowed JSON value. SesOriginWalk chooses
the next filesystem query. SesOriginRead returns a parsed identity
or the location and kind of failure. Path component walks
preserve raw Unix bytes. Diagnostic display text must be valid UTF-8.
Scratch buffers are caller loans. Discard them on failure or short
capacity. Measure message output with a zero-length loan first.

## Test-only replay

The compiled Rust probes reuse the closure and numeric arguments in
origin_tests/closed.rs. Both must match oracle/sentences.tsv. The K
helper in oracle/sentences.lsrk consumes each tuple and produces the
ordered messages. It stays outside the production library. The
comparison records this one case separately from native origin calls.

## Scope and evidence

The ten implementation files have 783 lines of K. Neither source
file is complete. The bridge uses the host's compiler, opaque engine,
store and callback payloads. It also retains path allocation, some
failure returns and Rust trait delegation. The launch, operation,
diagnostic, manifest and observer decisions have portable evidence.
The Rust suites and libtest child replays exercise the native ABI only.
[Research](research.md) describes the remaining ownership boundaries
and [blockers](BLOCKERS.md) preserves examples from the failing controls.

| Scaffolding, excluded from the port | Physical lines |
| --- | ---: |
| check.sh and top-level oracle Rust, Python, K and JavaScript | 1,495 |
| oracle/adapter Rust probes, ABI glue, instrumentation and Python harness | 1,143 |
| Unchanged engine/origin-start Rust bridge in vendor/ost/adapter | 1,152 |

These counts exclude the input vectors, generated bindings, logged
output and dependency K sources. The Rust code stays in the oracle
workspace. Only the group K files enter the joined session library.
Use the lead's session check with the joined argument for the full
session library. For standalone checks include ../types.lsrk,
../shared/root_choice.lsrk and ../../base/snapshot alongside this group.
The driver compares each sibling provider when present. The snapshot
with the greatest numeric directory name is authoritative.

The lead's combined.joined builds carriers, transport and origin in
that order. See oracle/joined.json. The 17-group attempt stops on the
checks group's vendored test_steps.lsrk. See oracle/joined-all.json.
