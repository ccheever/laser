# Resident actor

This group covers state.rs and four Rust test files. The interface below
is the implementation plan. See coverage.csv for what actually runs.
Types in ../types.lsrk are projections. All pool indices refer to one
actor and one generation. The caller keeps payloads alive until the
corresponding release. A ticket or generation of zero is valid.

| Rust surface | K interface | Owner and lifetime |
|---|---|---|
| CALL, Seen | ses_resident_is_call, SesResidentRelease | Books retains a work handle through replacement, even after cancellation. |
| Asked, epoch, ticket, source, args, saved | SesAsked, ses_take_asked | The actor transfers the saved reply or first dispatch to the carrier once. |
| MountKey, new, record | SesMount, ses_resident_mount, ses_resident_site, ses_resident_use | The scene owns ordered keys. The journal holds the added and removed rows until truncation. |
| Mounts, delta | SesMounts, ses_resident_delta | The last turn in the request owns its two ordered differences. |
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

The 775 lines in sources.order implement projected resident behavior.
K owns the sorted release rows, cancellation and drain decisions,
checkpoint arithmetic and prefix enumeration, mount packing and sorted
differences, presentation bookkeeping, ticket wait messages, viewport
checks and numeric style selectors. It tracks a pending request, rebuild
stamps, preimage checks, write and rollback order, replay decisions and
candidate publication over caller loans. A refused candidate stays
unpublished. A zero handle denotes absence where the shared API defines
an optional value. A ticket of zero remains valid.

The integrated scratch adapter calls 28 generated entries. It replaces
selected Rust methods or decisions in state.rs. The adapter projects
Rust key vectors into ordered ranks and constructs checkpoint input
tapes from Debug bytes. Rust still owns the actual engine, BTreeMap and
BTreeSet storage, typed capabilities and replies, channel and file I/O,
the full Op match, source edits and history, board and selection state,
nonresident waits and the replay driver. The actor and requeue tables
have standalone K tests. They cannot replace those shared Rust fields
until the other owners bind to the same tables. See BLOCKERS.md.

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
| `./check.sh proof` | Run the same proof through the binding probes, writing resident/proof.json under the target. |
| `./check.sh k-only` | Verify, build and replay frozen data without the Rust checkout. |
| `./check.sh replay` | Run optimized, sanitizer and Pilot tests against frozen data. |
| `./check.sh joined` | Link the published groups plus resident, verify both targets and replay the resident suite in the joined library. Write joined.json. |
| `./oracle/sweep.sh` | Run kmutate on each implementation and write the individual results in mutations/. Equivalent survivors are listed in mutation-survivors.tsv. |
| `./check.sh bench` | Print seven alternating pairs and save bench.json. |

The harness has 1,185 lines including 590 K test lines, plus 453 lines
under oracle/adapter and a 15-line check.sh. This excludes frozen data,
vendored providers and generated bindings. None of the scaffolding
counts as ported Rust.
