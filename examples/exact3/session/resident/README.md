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
