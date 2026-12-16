# Resident actor

This group covers state.rs and four Rust test files. The interface below
is the implementation plan. See coverage.csv for what actually runs.
Types in ../types.lsrk are projections. All pool indices refer to one
actor and one generation. The caller keeps payloads alive until the
corresponding release. A ticket or generation of zero is valid.

| Rust surface | K interface | Owner and lifetime |
|---|---|---|
| CALL, Seen | ses_resident_is_call, SesResidentRelease | Books retains a work handle through replacement, even after cancellation. |
| Books, held, outstanding, retired, dispatched_calls, legacy_reoffered, legacy_offers, saved_calls | SesResidentIndex | K owns ticket order, membership and slot reuse. Rust drops typed values from the slots returned by K. |
| asked, cancelled | SesResidentIndex.append and drain | K retains duplicate tickets in arrival order. A failed batch restores the old prefix. |
| Asked, epoch, ticket, source, args, saved | SesAsked, ses_take_asked | The actor transfers the saved reply or first dispatch to the carrier once. |
| MountKey, new, record | SesMount, ses_resident_mount, ses_resident_site, ses_resident_use | The scene owns ordered keys. The journal holds the added and removed rows until truncation. |
| Mounts, delta | SesMounts, ses_resident_mount_delta, ses_resident_delta | The last turn in the request owns its two ordered differences. |
| State, new, turns | SesState, ses_state_new, ses_resident_turns | One writer owns the engine generation, journal, digest prefixes and revision snapshots. |
| board, board_generation, board_config | SesState.board and Studio loan | Selection owns configuration and board operations. Rebuild publishes the candidate. |
| engine, authored, app, design, kept | SesState.engine, SesState.sources, SesResidentFile | Retain opening and last written images until end. Editing lends a staged change. |
| between, mounts, journal_call | SesBetween, SesMounts, ses_resident_journal_call | The actor appends accepted calls and monotonically numbers edits, including after rewind. |
| checkpoint, checkpoint_at, checkpoint_parts, boards | ses_resident_checkpoint, ses_resident_locate | Fold journal, between and selection prefixes. Resets have no digest and the latest matching cursor wins. |
| handle, collected | ses_state_handle, ses_resident_absorb | Engine owns effects. The actor routes requests, records spent refusals and absorbs releases after a drain. |
| take_asked, calling, called | ses_take_asked, ses_resident_calling, ses_called | Dispatch belongs to the ticket. Keep the first late retired reply until replay or release. |
| enable_test_work, take_test_work, release_test_work, test_live | ses_resident_enable_test, ses_resident_take_work, ses_resident_release_test, ses_resident_live | Test interception redirects new work. Only an explicit release enters the ordinary queue. |
| check_saved_design, rebuild_with_session | ses_resident_file_check, ses_resident_rebuild | Validate preimages before writes, validate replay before swapping, retire suffix data after success. |
| check_state_schema, holds | ses_resident_schema, ses_holds | Cache schema per engine. A presented wait may drain only when the last revision was acknowledged. |
| before_replay, selection_work, seed_selection_rescan, seed (test only) | Rust test overlay | Fault injection stays outside the shipping graph. |

The history group owns record, why, between payloads and delivery. Selection
owns identity history and style changes. Waits owns predicate evaluation.
The carrier, engine and filesystem execute effects. No other group edits
the resident tables.

Run ./check.sh with RUST_TREE, LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The bench argument selects paired timings.

## What runs

The 1,006 lines listed in sources.order implement projected resident behavior.
K owns the sorted release rows, cancellation and drain decisions,
checkpoint arithmetic and prefix enumeration, mount packing and sorted
differences, presentation bookkeeping, ticket wait messages, viewport
checks and numeric style selectors. It tracks a pending request, rebuild
stamps, preimage checks, write and rollback order, replay decisions and
candidate publication over caller loans. A refused candidate stays
unpublished. A zero handle denotes absence where the shared API defines
an optional value. A ticket of zero remains valid.

The integrated scratch adapter uses 29 generated functions and 12
operations on a persistent K owner. Each ticket set and map has its
own owner. K sorts the live prefix, allocates and reuses stable payload
slots, intersects retained tickets and drains the ask and cancellation
queues. During a rebuild the old and candidate indices are separate.
The Rust host retains the values of E::Capability, Seen and Reply in
slot vectors and drops the slots returned by K. It keeps no second
ticket index. A test-only fault still merges calls in a Rust map.

Mount comparison takes the actual UTF-8 components of both scenes.
K validates the spans, orders by address and vector of strings, removes
duplicates and returns the sorted differences. The Rust bridge packs
spans and copies one representative per reported key. It keeps the
original MountKey strings for the engine and journal. Checkpoint
prefixes use the published SesCheckpoint layout directly.

Rust still owns the engine factory, typed Entry and Between values,
Debug formatting of digest inputs, file effects through std::fs,
channel I/O, the full Op match, source edits, selection, board, history,
nonresident waits and the replay driver. The tests on the projected
actor cannot establish full replay until those inputs reach the same
owner. See BLOCKERS.md and NOTES.md.

## Reproduce

Source the lane environment or set RUST_TREE, LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN, K_PIN and RUSTUP_TOOLCHAIN.
Give one workspace exclusive use of its Cargo target. The reference
workspace is copied under that target. Only the scratch copy gets the
extra oracle test or the generated library dependency. The program
restores the test source before either full run.

| Command | Work |
|---|---|
| `./check.sh` | Reharvest the pinned answers, verify and build both targets, replay all cases, reject the seeded mutations and bypasses, then compare stock and linked Cargo runs. Writes evidence.json and exits nonzero on an integration failure. |
| `./check.sh sample` | Run the K tests, owner bypass probes and reduced differential with 2,048 generated iterations. |
| `./check.sh proof` | Run the same proof through the binding probes, writing resident/proof.json under the target. |
| `./check.sh k-only` | Verify, build and replay frozen data without the Rust checkout. |
| `./check.sh replay` | Run optimized, sanitizer and Pilot tests against frozen data. |
| `./check.sh joined` | Link the published groups plus resident, verify both targets and replay the resident suite in the joined library. Write joined.json. |
| `./oracle/sweep.sh` | Run kmutate on each implementation and write the individual results in mutations/. Equivalent survivors are listed in mutation-survivors.tsv. |
| `./check.sh bench` | Print seven alternating pairs and save bench.json. |

The harness has 1,586 lines including 740 K test lines, plus 711
lines of adapter and probe code, 43 lines of binding inventory and a
15-line check.sh. These counts exclude frozen vectors, vendor files,
the separate 28-line reproducer runner, its reductions and generated bindings. No harness lines count
toward the port.

The full check compares one million generated inputs per listed entry.
The generator prints the failing iteration and input on a mismatch.
The fixed seed and loop bound in evidence.json reproduce the trace.
The wrapper tests return a default early from each entry in turn.
sites.json freezes the call sites so removing one cannot shrink the
set of probes. Cargo runs additionally mark each reached binding once
per process. Only the scratch package is instrumented. baseline.json
records the full check before the ownership change. sweeps.tsv records
the source hashes, compiler pins and results of the separate sweeps.
