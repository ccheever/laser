# exact-game-store

Experimental port of Exact3 game/store. The [plan](PLAN.md) fixes group ownership and the [group ledgers](#group-checks) identify the evidence for each file. The interface below includes planned operations. A declaration alone earns no coverage. Until replaced in the ledger, Rust still owns the behavior and integration, including generic values, lifetimes, panic unwinding and destruction.

From the lane root source `lane-env.sh`, then run `./check.sh` in this directory. Use `./check.sh bench` for paired samples. The first workload compares a stream of rounded numeric keys with optimized Rust, counting the call boundary, alternating order and checking equal outputs. Record raw elapsed nanoseconds, median paired change, a Rust repeat and process peak memory. It is a baseline only. The root and group oracle directories contain 16,073 lines of Rust, Python, JS and K. This includes 3,040 Python and Rust lines in the adapter directories and adapter.py files. Generated bindings and vectors are excluded.

Run `./check.sh build` for the K-only build. With the pinned Laser and Lean environment loaded, this works in a clean checkout without a Rust workspace. It joins the eight groups, their shared declarations and providers, the seven K owners and the vendored dependencies into one program. The driver checks that all seven owners are present before compiling and names any that are missing. It builds that program twice with Lean, once as a native64 archive and once as a wasm32 module. It reports output sizes, proof counts and remaining runtime checks, then removes the temporary files. Either build can fail the command. This mode runs no tests, generates no Rust bindings and leaves the evidence files unchanged.

## Public interface

Read a method cell as the given K prefix followed by each Rust method name. An explicit arrow overrides the rule. Grouped fields retain their spelling unless shown otherwise. Handles and spans index the owning arenas in [types.lsrk](types.lsrk). Trivial copies and comparisons use value semantics. Destructors become explicit release operations. Host trait witnesses become a closed list of checked component and key operations. Locations are caller tokens. Only the adapter reconstructs Rust panic text, locations and typed loans.

| Rust public item | K counterpart | Owner |
|---|---|---|
| Entity { index, generation }, Default, Ord, Hash, Display, Data { encode, decode, shape }, SavedField::INLINE | GsEntity, gs_entity_default, gs_entity_compare, gs_entity_hash, gs_entity_display, gs_entity_encode, gs_entity_decode, gs_entity_shape, gs_entity_schema, inline true | Allocator issues pairs, borrower owns encoded window |
| ListId.0, Class { Saved, Derived, Look }, Listed::by_the_list_macro, Component { ID, LIST, INDEX, CLASS, LISTED }, Stored | u64, GS_CLASS_*, [GsListed, GsListedQuery, gs_listed_register, gs_listed_query](shared/listed.lsrk) with separate look and column spaces. Rust retains TypeId and the Stored trait | Registration |
| listed_slot | gs_listed_slot_mode via gs_listed_lookup | Registration borrows bases and follows the overflow flag |
| Revision.0, Store, Bundle::insert, ReadOnly::drop | u64, GsStore, gs_bundle_insert, gs_read_only_drop | Store publishes allocator and freeze flag |
| Store { new, set_fallback, fallback, own_has, own_has_slot, own_pages, poisoned, columns, clear, slot, len, is_empty, alive, at, spawn, despawn, insert, remove, has, get, get_mut, require, require_mut, pages, query, observed_query, read_only, frozen, work, pages_copied, column_stats, reset_column_counters } | gs_store_ | Store, each returned guard owns a release token |
| Kind { saved, saved_owned, derived, derived_owned, id, name, class, shape, page_bytes }, Drop | GsKind, gs_kind_ including drop | Kind pool owns slabs and schema |
| Rows::new, Rows and RowsOwned { saved, derived } | gs_rows_new, gs_rows_ and gs_rows_owned_ | Kind constructor selects copy or clone |
| Column { kind, pages, page_rows, page_word, root, encode, encode_span, stats, rewrite_saved }, Drop | GsColumn, gs_column_ including drop | Column owns table and metadata |
| ColumnStats { id, name, class, row_bytes, page_rows, live_rows, allocated_pages, page_slots, pages_copied, bytes_copied, rows_written, copied_subpages_64 } and { occupancy, copy_amplification, projected_64_row_bytes } | GsColumnStats and gs_column_stats_ | Value snapshot, name borrowed from kind |
| Capture, DirtyPages { columns, generations, alive }, Replaced { pages }, Drop | GsCapture, GsDirtyPages, GsReplaced, gs_replaced_drop | Retained tables, release after replacement |
| Store { open, capture, install, restore, allocator_root, encode_allocator, allocator_len, allocator_pages, encode_generations_span, encode_alive_span, dirty_saved_pages, decode_allocator, decode_column } | gs_store_ | Capture builder then store |
| Staged::entity, Drop, Store { upcoming, staging, stage, commit } | GsStaged, gs_staged_entity, gs_staged_drop, gs_store_ | Batch owns unmoved rows |
| Column { any_marked, row_marked, marked, marked_words, marked_pages, dirty_page_indices } | gs_column_ | Column side tables |
| Store { close_marks, revision, column_any_marked, column_row_marked, column_marked, column_marked_pages, changed, marked, marked_presence, marked_entities, life_marked, changed_pages, mark, derive_marked, derive_pages } | gs_store_ | Store revision and watermark, destination column writes |
| At, Ref and Mut { Deref, Debug, Drop }, Mut { DerefMut, set_if_neq } | u32, GsGuard, gs_guard_read/debug/drop, gs_guard_write, gs_mut_set_if_neq | Standalone guard or query holds |
| Pages { rows, len, is_empty, changed, get, page }, Page { rows, word, for_each_run, get } | GsCursor under whole-column hold, gs_pages_ and gs_page_ | Pages holds all backing columns |
| OtherRows { get, iter }, Store::for_each_with | GsCursor with excluded row, gs_other_rows_, gs_store_for_each_with | Lending traversal |
| Term { Item, Component, MUTABLE, REQUIRED, item }, Fetch { Item, plan, item }, Reads, ReadObserver::column | GsTerm, GsGuard, GsPlan, gs_term_item, gs_fetch_plan/item, read-only validation, gs_read_observer_column | Plan checks sealed term tuples |
| Query { with, without, for_each, for_each_entity, iter, one }, Drop, IntoIterator, Iter::next | GsPlan, gs_query_ including drop and iter, GsCursor, gs_iter_next | Query holds through final iteration or refinement |
| Run { Slice, slice }, Dense { Slices, slices }, Query::for_each_run | GsRun, gs_run_slice, GsSpan of runs, gs_dense_slices, gs_query_for_each_run | Dense traversal holds and publishes writes |
| Rounded::new, Ord, Hash, Query { min_by_key, max_by_key, nearest } | gs_rounded signed order bits, gs_best with direction, gs_distance and gs_best | Reduction owns winner and tie, query owns yielded items |
| How { Changed, Inserted, Removed, Despawned, Restored }, Wrote { component, index, how, before, after, at } | GS_HOW_*, GsWrote | Watch log owns encoded spans |
| Column { watch_as, watch, unwatch, encoded }, Store { wrote, column_encoded } | gs_column_, gs_store_ | Column membership, store drains log |
| Work { add, counters, reset, fault, note_tie, ties, permute, copy_mode, inject, inject_unsound }, Default, Clone, Tie | gs_work_ on counter storage, GsMode and GsTie queue, shared handle | Session charges, caller drains ties |
| Count, Counters::COUNTED, Counters::default and getters below, Fault | GS_COUNT_*, development flag, zero snapshot, gs_counters_get by index, GS_FAULT_* | Work publishes immutable reading |
| PresentFault and PresentWork { gathered, comparisons, visited, copied, allocated, membership, scope_slots, user_steps, page_probes, row_probes, full_slots, watermarks, lookups, judgments, replayed }, Default | GS_PRESENT_FAULT_*, GsPresentWork, gs_present_work_default | Presentation owns value |
| PagedVec { new, keyed, len, is_empty, get, get_mut, push, erase, swap_remove, swap_remove_pair, iter, digest, changes, differing_rows, first_difference, work, inject, inject_unsound, read_page, write_page }, Clone, PartialEq, Default, FromIterator, Data, SavedField | GsPagedVec, gs_paged_vec_ including clone, eq, default, from_iter, encode, decode, shape, inline | Persistent directory owns root and serial |
| PagedFault { CopyAll, HashAll, KeepHash, ScanGrowth, WalkAll, SkipCopy, IdentityEq, MarkChanges }, PagedMut and PagedPage { Deref, DerefMut } | GS_PAGED_FAULT_*, GsGuard and GsRun, gs_paged_mut_read/write and gs_paged_page_read/write | Page guard under directory |
| PagedDifference { field, a, b }, vector, keyed, paged_text | GsPagedDifference, gs_paged_difference_vector/keyed, gs_paged_text | Difference owns diagnostic bytes |
| Sparse { pages, get, entry, reserve_removals, resize, compact, retained_bytes }, Default, Clone | GsSparse, gs_sparse_ including default and clone | Sparse owns directory and reserve |
| contract, Staging { acquire, reserve_releases, release, retire, clear, compact, ordered, retained_bytes, recycle_order }, Deref, DerefMut, Clone, Default | gs_contract, GsStaging, gs_staging_ including read, write, clone and default | Batch owns rows and order until transferred |
| PreparedMap { settle, take_replayed, planned, stage_insert, finish_inserts, insert, remove, planned_len, commit, contract, peak, compact, set_fault }, Default, Deref, Clone | GsPreparedMap, gs_prepared_map_ including default, read and clone | Prepared map owns published and spare indices |
| Key::write, Indexed { new, partitioned, locate, searches, probe, at, at_mut, get, prepare, prepare_insert, dense_arrival, locate_arrivals, prepare_remove, publish_insert, publish_remove, settle, committed_band_visits, take_replayed, publish, iter, lower_bound, keys, len, is_empty, clear }, Default, Clone | gs_key_write, GsIndexed, gs_indexed_ including default and clone | Index owns bands, values and free slots |

## Counter and fault names

The spelling in the last column is the suffix of the corresponding GS_COUNT_, GS_FAULT_ or GS_PRESENT_FAULT_ constant. A counter getter reads that exact index.

| Rust variant | Getter | K suffix |
|---|---|---|
| Count::AllocatorProbes | allocator_probes | ALLOCATOR_PROBES |
| Count::PresenceProbes | presence_probes | PRESENCE_PROBES |
| Count::RowLayoutReads | row_layout_reads | ROW_LAYOUT_READS |
| Count::HoldsTaken | holds_taken | HOLDS_TAKEN |
| Count::DerivedBytesWritten | derived_bytes_written | DERIVED_BYTES_WRITTEN |
| Count::DerivedPresenceWrites | derived_presence_writes | DERIVED_PRESENCE_WRITES |
| Count::PagedRetired | paged_retired | PAGED_RETIRED |
| Count::PagedHashes | paged_hashes | PAGED_HASHES |
| Count::PagedSpine | paged_spine | PAGED_SPINE |
| Count::ScratchClears | scratch_clears | SCRATCH_CLEARS |
| Count::RowsWritten | rows_written | ROWS_WRITTEN |
| Count::RowsMarked | rows_marked | ROWS_MARKED |
| Count::PagesPrepared | pages_prepared | PAGES_PREPARED |
| Count::WordsInspected | words_inspected | WORDS_INSPECTED |
| Count::RowsInspected | rows_inspected | ROWS_INSPECTED |
| Count::MarkPagesProbed | mark_pages_probed | MARK_PAGES_PROBED |
| Count::RowMarksProbed | row_marks_probed | ROW_MARKS_PROBED |
| Count::RowsPropagated | rows_propagated | ROWS_PROPAGATED |
| Count::PagesCopied | pages_copied | PAGES_COPIED |
| Count::BytesCopied | bytes_copied | BYTES_COPIED |
| Count::PagesAllocated | pages_allocated | PAGES_ALLOCATED |
| Count::BytesHashed | bytes_hashed | BYTES_HASHED |
| Count::ScopesRerun | scopes_rerun | SCOPES_RERUN |
| Count::ScopesAlways | scopes_always | SCOPES_ALWAYS |
| Count::LookRowsWritten | look_rows_written | LOOK_ROWS_WRITTEN |
| Count::LookRowsPublished | look_rows_published | LOOK_ROWS_PUBLISHED |
| Count::Messages | messages | MESSAGES |
| Count::Cues | cues | CUES |
| Count::CueSteps | cue_steps | CUE_STEPS |
| Count::ChangesRecorded | changes_recorded | CHANGES_RECORDED |
| Count::RowsEncoded | rows_encoded | ROWS_ENCODED |
| Count::WatchMaskTests | watch_mask_tests | WATCH_MASK_TESTS |
| Count::WatchMembershipTests | watch_membership_tests | WATCH_MEMBERSHIP_TESTS |
| Count::SortComparisons | sort_comparisons | SORT_COMPARISONS |
| Count::GuardsMade | guards_made | GUARDS_MADE |
| Count::FloorsSet | floors_set | FLOORS_SET |
| Count::MarkPasses | mark_passes | MARK_PASSES |
| Count::StagedCells | staged_cells | STAGED_CELLS |
| Count::QueryPagesProbed | query_pages_probed | QUERY_PAGES_PROBED |
| Fault::PageSpanWhole | — | PAGE_SPAN_WHOLE |
| Fault::ProbeEveryMark | — | PROBE_EVERY_MARK |
| Fault::CountEveryCue | — | COUNT_EVERY_CUE |
| Fault::SearchCueHistory | — | SEARCH_CUE_HISTORY |
| Fault::RollAtWorldTick | — | ROLL_AT_WORLD_TICK |
| Fault::PageRunsSkipFirst | — | PAGE_RUNS_SKIP_FIRST |
| Fault::DynamicRowLayout | — | DYNAMIC_ROW_LAYOUT |
| Fault::RewriteDerivedPresence | — | REWRITE_DERIVED_PRESENCE |
| Fault::ReadCurrentRow | — | READ_CURRENT_ROW |
| Fault::FreshScratch | — | FRESH_SCRATCH |
| Fault::RepeatedScratchClear | — | REPEATED_SCRATCH_CLEAR |
| Fault::SkipEntityDeaths | — | SKIP_ENTITY_DEATHS |
| Fault::ExcessMarkScan | — | EXCESS_MARK_SCAN |
| Fault::MarkOnBorrow | — | MARK_ON_BORROW |
| Fault::CopyOnCapture | — | COPY_ON_CAPTURE |
| Fault::HashInStep | — | HASH_IN_STEP |
| Fault::RerunEveryScope | — | RERUN_EVERY_SCOPE |
| Fault::DeliverUnconfirmed | — | DELIVER_UNCONFIRMED |
| Fault::SaveDropsInput | — | SAVE_DROPS_INPUT |
| Fault::ForkDelivers | — | FORK_DELIVERS |
| Fault::ForkTakes | — | FORK_TAKES |
| Fault::KeepQueuedArguments | — | KEEP_QUEUED_ARGUMENTS |
| Fault::HashCoversOutbox | — | HASH_COVERS_OUTBOX |
| Fault::HashPageNumber | — | HASH_PAGE_NUMBER |
| Fault::SaveRunsByPage | — | SAVE_RUNS_BY_PAGE |
| Fault::PrepareEveryWrite | — | PREPARE_EVERY_WRITE |
| Fault::HashKeepsPrepared | — | HASH_KEEPS_PREPARED |
| Fault::InspectEveryRow | — | INSPECT_EVERY_ROW |
| Fault::LogKeptLooks | — | LOG_KEPT_LOOKS |
| Fault::PropagateEveryPose | — | PROPAGATE_EVERY_POSE |
| Fault::CameraForgetsBefore | — | CAMERA_FORGETS_BEFORE |
| Fault::ReadAfterLastPresent | — | READ_AFTER_LAST_PRESENT |
| Fault::NoHoldCheck | — | NO_HOLD_CHECK |
| Fault::KeepPartialHolds | — | KEEP_PARTIAL_HOLDS |
| Fault::KeepGeneration | — | KEEP_GENERATION |
| Fault::FoldRowWords | — | FOLD_ROW_WORDS |
| Fault::ForgetPoison | — | FORGET_POISON |
| Fault::NoFilterHold | — | NO_FILTER_HOLD |
| Fault::DropResourceFirst | — | DROP_RESOURCE_FIRST |
| Fault::ReleaseBeforeState | — | RELEASE_BEFORE_STATE |
| Fault::AcceptAnyArguments | — | ACCEPT_ANY_ARGUMENTS |
| Fault::PresentKeepsLooks | — | PRESENT_KEEPS_LOOKS |
| Fault::PresentSkipsDerived | — | PRESENT_SKIPS_DERIVED |
| Fault::RefineKeepsHolds | — | REFINE_KEEPS_HOLDS |
| Fault::KeepGivenArguments | — | KEEP_GIVEN_ARGUMENTS |
| Fault::ViewKeepsLooks | — | VIEW_KEEPS_LOOKS |
| Fault::ReturnClearsPoison | — | RETURN_CLEARS_POISON |
| Fault::TieByOrder | — | TIE_BY_ORDER |
| Fault::WatchEveryRow | — | WATCH_EVERY_ROW |
| Fault::WatchForgetsRestore | — | WATCH_FORGETS_RESTORE |
| Fault::AwakeSkipsMarks | — | AWAKE_SKIPS_MARKS |
| Fault::AwakeWalksWorld | — | AWAKE_WALKS_WORLD |
| Fault::SortExtraWork | — | SORT_EXTRA_WORK |
| Fault::WatchExtraWork | — | WATCH_EXTRA_WORK |
| Fault::WatchReadsPoison | — | WATCH_READS_POISON |
| Fault::NearestUnchecked | — | NEAREST_UNCHECKED |
| Fault::WatchOtherHistory | — | WATCH_OTHER_HISTORY |
| Fault::OrderSkipsEmitted | — | ORDER_SKIPS_EMITTED |
| Fault::LookSkipsUntil | — | LOOK_SKIPS_UNTIL |
| Fault::AwakeBeforePresent | — | AWAKE_BEFORE_PRESENT |
| Fault::DenseShapeHold | — | DENSE_SHAPE_HOLD |
| Fault::DenseRevisionFirst | — | DENSE_REVISION_FIRST |
| Fault::DenseSkipLastRow | — | DENSE_SKIP_LAST_ROW |
| Fault::DenseHashAfter | — | DENSE_HASH_AFTER |
| Fault::DenseLendShared | — | DENSE_LEND_SHARED |
| Fault::DenseMarkEachRow | — | DENSE_MARK_EACH_ROW |
| Fault::DenseKeepsOrder | — | DENSE_KEEPS_ORDER |
| Fault::DenseUnwatched | — | DENSE_UNWATCHED |
| Fault::DenseShortRun | — | DENSE_SHORT_RUN |
| Fault::MatchDropsRow | — | MATCH_DROPS_ROW |
| Fault::DerivePageUnchecked | — | DERIVE_PAGE_UNCHECKED |
| Fault::DerivePresenceFirst | — | DERIVE_PRESENCE_FIRST |
| Fault::UpcomingSkipsFree | — | UPCOMING_SKIPS_FREE |
| Fault::StagedByIndex | — | STAGED_BY_INDEX |
| Fault::CommitPanics | — | COMMIT_PANICS |
| Fault::QueryScanFromZero | — | QUERY_SCAN_FROM_ZERO |
| Fault::NoQueryHoldCheck | — | NO_QUERY_HOLD_CHECK |
| PresentFault::GatherUnscoped | — | GATHER_UNSCOPED |
| PresentFault::GatherBySort | — | GATHER_BY_SORT |
| PresentFault::GatherUnrelated | — | GATHER_UNRELATED |
| PresentFault::AllocateScratch | — | ALLOCATE_SCRATCH |
| PresentFault::AllocateDeclarations | — | ALLOCATE_DECLARATIONS |
| PresentFault::AllocateResourceWalk | — | ALLOCATE_RESOURCE_WALK |
| PresentFault::DenseScopes | — | DENSE_SCOPES |
| PresentFault::ScanResourceUsers | — | SCAN_RESOURCE_USERS |
| PresentFault::AllocateSort | — | ALLOCATE_SORT |
| PresentFault::ReinsertScope | — | REINSERT_SCOPE |
| PresentFault::MissRow | — | MISS_ROW |
| PresentFault::MissColumn | — | MISS_COLUMN |
| PresentFault::MissResource | — | MISS_RESOURCE |
| PresentFault::MissLife | — | MISS_LIFE |
| PresentFault::MissTick | — | MISS_TICK |
| PresentFault::MissRevision | — | MISS_REVISION |
| PresentFault::MissEpoch | — | MISS_EPOCH |
| PresentFault::AnyOwnerMark | — | ANY_OWNER_MARK |
| PresentFault::WalkUnread | — | WALK_UNREAD |
| PresentFault::RebuildMembers | — | REBUILD_MEMBERS |
| PresentFault::MissMembership | — | MISS_MEMBERSHIP |
| PresentFault::MissSettings | — | MISS_SETTINGS |
| PresentFault::MissReset | — | MISS_RESET |
| PresentFault::CatchClearsAbort | — | CATCH_CLEARS_ABORT |
| PresentFault::AllowDuplicate | — | ALLOW_DUPLICATE |
| PresentFault::RetainStorage | — | RETAIN_STORAGE |
| PresentFault::PublishEarly | — | PUBLISH_EARLY |
| PresentFault::JudgeEarly | — | JUDGE_EARLY |
| PresentFault::SecondLookup | — | SECOND_LOOKUP |
| PresentFault::FreshRun | — | FRESH_RUN |
| PresentFault::CloneDuringPublish | — | CLONE_DURING_PUBLISH |
| PresentFault::ClearOutsideReads | — | CLEAR_OUTSIDE_READS |
| PresentFault::RepackProof | — | REPACK_PROOF |
| PresentFault::RetainDeclarations | — | RETAIN_DECLARATIONS |
| PresentFault::ScanHandoff | — | SCAN_HANDOFF |
| PresentFault::CheckedCounters | — | CHECKED_COUNTERS |
| PresentFault::StaleLookSlot | — | STALE_LOOK_SLOT |
| PresentFault::SearchRetainedSlot | — | SEARCH_RETAINED_SLOT |
| PresentFault::PublicationSerialBirth | — | PUBLICATION_SERIAL_BIRTH |
| PresentFault::CheckedLookups | — | CHECKED_LOOKUPS |
| PresentFault::CheckedPageProbes | — | CHECKED_PAGE_PROBES |
| PresentFault::CheckedRowProbes | — | CHECKED_ROW_PROBES |
| PresentFault::SpareAtNextEdit | — | SPARE_AT_NEXT_EDIT |

## Outside the lane

Keep the repository’s published base snapshots alongside the crate. With the shared port environment sourced, run `./check.sh` in this directory. The driver stages a temporary copy beside a read-only reference to the pinned Rust tree selected by `EXACT3_BASE`. It builds the Cargo oracle by path and writes only the resulting evidence back here. It records `K_PIN` or `LASER_PIN`, `EXACT3_PIN` and the actual `rustc --version`. The same K sources run in both layouts. The benchmark normalizes the host time command's peak RSS to bytes. NaN inputs to Rounded are rejected by class. Ratios and finite distance keys are compared by bits including zero.

## Dependency copies

The [data modules](vendor/data) are types, text, digest, codec and refusal from game/data at 51cdc1130d. The [base files](vendor/base/006) are fields, number and text from snapshot 006. [Dependency selection](oracle/dependencies.py) takes the complete base_find, base_scalar, base_validate and base_digits definitions from those sources for private use. The separate GsWork owner takes the validator, its scalar reader and gd_utf8. The files remain unchanged. The build needs no adjacent checkout of these K crates.

## Group checks

| Group ledger | Group command | Group evidence | Joined evidence |
|---|---|---|---|
| [base](base/coverage.csv) | [base/check.sh](base/check.sh) | [base/evidence.json](base/evidence.json) | [Joined base](oracle/joined/base.json) |
| [index](index/coverage.csv) | [index/check.sh](index/check.sh) | [index/evidence.json](index/evidence.json) | [Joined index](oracle/joined/index.json) |
| [holds](holds/coverage.csv) | [holds/check.sh](holds/check.sh) | [holds/evidence.json](holds/evidence.json) | [Joined holds](oracle/joined/holds.json) |
| [store](store/coverage.csv) | [store/check.sh](store/check.sh) | [store/evidence.json](store/evidence.json) | [Joined store](oracle/joined/store.json) |
| [save](save/coverage.csv) | [save/check.sh](save/check.sh) | [save/evidence.json](save/evidence.json) | [Joined save](oracle/joined/save.json) |
| [marks](marks/coverage.csv) | [marks/check.sh](marks/check.sh) | [marks/evidence.json](marks/evidence.json) | [Joined marks](oracle/joined/marks.json) |
| [query](query/coverage.csv) | [query/check.sh](query/check.sh) | [query/evidence.json](query/evidence.json) | [Joined query](oracle/joined/query.json) |
| [paged](paged/coverage.csv) | [paged/check.sh](paged/check.sh) | [paged/evidence.json](paged/evidence.json) | [Joined paged](oracle/joined/paged.json) |

Each group maintains its ledger and independent evidence. Run the root `./check.sh` for a fresh workspace build and the eight joined checks. The lead runs these in scratch and publishes the combined results under [oracle/joined](oracle/joined), leaving the group reports intact. See [holds delivery](holds/oracle/delivery/evidence.json), [store Miri](store/miri.json), [store cases](store/cases.json) and [byte storage](store/byte-evidence.json) for the additional group runs. The root coverage.csv is header only. The [root report](evidence.json) aggregates the group ledgers.

## Operations exercised by the expanded groups

| Rust entry or operation | K entry or file | Retained host work |
|---|---|---|
| Sparse lookup, staging, band commit, indexed edit epochs, arrival and settlement gates, slot reservations and prepared map epochs | [Index transitions](index/coverage.csv) | Typed keys, ordering, returned references and callbacks |
| Mut dereference and drop | gs_guard_action | Row addresses and watch hooks |
| Shared component changes and fallback registration | gs_change, gs_advance, gs_bind | Pointer identity, layout metadata, typed callbacks and unwinding |
| Store::install and Column::encode_span | gs_capture_match, gs_restore_charge, gs_span_header | Retaining, replacing and dropping typed tables, row encoding |
| Page::get and mixed Page::for_each_run | gs_page_origin, gs_backed_run | Borrowed slices and visitor |
| derive_pages, watch_run and observe | gs_derive_whole, gs_derive_rows, gs_derive_insert, gs_watch_batch, gs_watch_close | Typed computation, registration and encoded before and after values |
| Plan terms, filters, writer conflicts and OtherRows reads | gs_plan_add, gs_plan_clash, gs_lend_read | Column identities and generational liveness under a hold, user callbacks |
| PagedVec::differing_rows and native PagedDifference display | gs_paged_visit, gs_paged_different, gs_paged_display | Persistent nodes, encoding, shape rendering and string ownership |

The check compares every copy under vendor/base with the published snapshots. It prints the matching versions and rejects a file that differs from the newest one.

## Consumer checks

The [game/core exports](EXPORTS.md#interfaces-for-gamecore) are standalone K modules. Copy the indicated providers into one directory with their dependencies. The scripted client joins the tests and imports the unchanged provider files. Run `./check.sh providers` to regenerate [consumer evidence](shared/core/evidence.json), including fresh Rust answers from oracle/clients.rs and a cross-module restore and read. The normal check runs this first. The [audit](shared/core/mutations.json) records the original seeded changes and subsequent targeted retests. Use `./check.sh audit shared/core/banks.lsrk` for a fresh single-provider sweep.

## Shared operations

[SEAMS.tsv](SEAMS.tsv) counts full Rust file lengths per interface. Store rows use the original inventory. The downstream counts use each requesting crate's latest NEEDS.md at the merge. Different interfaces can block the same file. Published means that a downstream K module can use the tested operation. Adopted means that a production group consumes it and the integration probes cover the change. See [EXPORTS.md](EXPORTS.md) for the public contracts and [NEEDS.md](NEEDS.md) for requests to the data crate.

The store now passes GsShared and GsSide to the [metadata transitions](store/state.lsrk). GsSchema keeps the ordered GsBase rows and fallback edges. GsHistory owns the stamps and GsRecent windows. Holds consumes GsShape and GsConflict for the stack, GsAt for [notice formatting](holds/notice.lsrk) and the GsWatching mask for the [guard decision](holds/guard.lsrk). These seven adopted interfaces cover only the operations traced in the [combined report](evidence.json). The host still owns typed page lifetimes, the static location, watch registrations and delivery.

The [listed provider](shared/listed.lsrk) binds a concrete declaration to its schema. The Rust store adapter uses its base lookup while retaining the typed check. The [Place observer](oracle/listed.rs) verifies the macro constants used by the K client.

The paged cursor uses GsRowLoan in [shared/loan.lsrk](shared/loan.lsrk) through the [cursor entry points](paged/cursor.lsrk). gs_paged_contains guards the leaf lookup, gs_paged_loan validates the mask and range, gs_paged_write selects a private backing or reuse, and gs_paged_publish stamps the span. The ABI projects the resulting range under a Rust borrow. The test runner skips each binding separately, then independently replaces each returned answer while retaining the original call.

## Base integration

The [tools case map](base/oracle/tools.tsv) pairs each stock test with the K bindings it must exercise. The [case runner](base/oracle/tools_cases.py) compares the original and adapted test source byte for byte. It requires the stock Rust successes and the complete list of adapted tests to match the map. It then runs each adapted case by itself, traces completed K calls, and omits each selected call independently. See [tools evidence](base/tools-evidence.json). This checks every case at the Rust boundary. User callbacks, concrete typed values and host source locations retain the limits described in the source ledgers.

The wrapper runs the original Rust harness with the lockfile in oracle and compares the output byte for byte with committed CSV before generating K tests. Every numeric vector field occupies one little-endian u32. Wide fields take two words, low first. Walks pack two visited row indices per word. The host never computes expected answers from K. For integration the driver builds a static library and patches only method bodies and backing fields in a scratch workspace. Rust owns generic callbacks, the row allocations, Rc handles, static location references and private witness types. A K session holds settings and counter values. Counters handed out to a reader are independent snapshots. The unsafe injection entry remains behind Rust's existing unsafe API. Use the [evidence](evidence.json) for the executed calls and counts. Rung 3 on a partial file applies only to the K operations listed in the ledger.

K returns the default entity, compares both unsigned words lexicographically and provides the two hash input words in declaration order. The adapter forwards the pair to the requested Rust Hasher. Entity encoding, display, the shape id, names, field tags, wire kinds and absence of defaults and retired tags run in K. The host interns the name buffer in static storage for the Rust Data interface and keeps the type system for registration. List lookup takes consecutive loans of up to 32 entries. K returns the first match, an overflow or a request for more entries. The loan size places no limit on the registration count.

## Native owners

For each kind, GsSlab owns a growing array of counts and free links. Rust holds the actual aligned blocks, including initialized masks and the addresses for cached blocks. K quarantines the final release until destruction finishes. A Rust panic can leave a quarantined slot. K selects the next cached block or a fresh slot and drains cached blocks on kind teardown. The reference count is authoritative in K. To take a snapshot, the adapter lends the ids to gs_retain_table. The K owner skips absent slots and rolls back the acquired prefix on a bad id or a saturated count.

Each table now uses its own GsSlots session for the directory. It stores a slab id or GS_NONE per page. The table can grow, shed empty trailing slots, report occupancy and export a snapshot. The destination installs the snapshot privately before the slab acquires all references. A refusal discards the private directory. Rust still maps live and pooled ids to aligned block addresses. K never sees a row pointer.

GsHolds owns the nested borrow records and term spans in a separate native owner. It asks for presence by recorded slot and row and resumes the conflict test on each answer. The adapter retains Rust locations and column addresses, evaluates those probes and unwinds the hold when a guard drops. Freestanding Wasm checks cover both caller buffers and dynamic arenas within an invocation. See [research](research.md).

K selects the stride-aligned page head and payload size, checks each incoming run, counts distinct pages across run boundaries and caps slot and page bytes together. K reads eight-byte headers in the immutable input twice, checking order and backing masks first and then issuing spans that end at each page boundary. It checks the row offset against the allocated layout, scans presence words and publishes bits after initialized writes. Rust supplies fresh word snapshots and performs typed decode, payload copies, clone and destruction.

GsWork owns the 39 counters, fault limbs, permutation mode, ordered diagnostics and exact UTF-8 key bytes. K allocates the counter bank on first charge and cancels a partial allocation. It rolls back a partial append and clears both diagnostic arenas after the caller reconstructs the output. The adapter supplies location tokens, retains the static Location references and constructs the returned strings. See [native imports](PLAN.md#native-record-imports) for using the fixed record subset.

## Column statistics

The per-store GsWork session owns an arena of GsColumnCounters. Each column has one u32 slot. A not-yet-assigned slot reads as four zeros. It counts writes on each edit and charges each 64-row range at most once in the epoch that copied its page. Single-row and dense edits share the same mask. Rust keeps the slot in a Cell, lends the page epoch and mask, and supplies the registered name for the returned span. K supplies the field labels and ordering to the Debug formatter. The host projects the twelve typed fields so the caller retains formatting and escaping control. Store row and slot counts fit u32. An independently constructed public snapshot may have larger fields. K compares all eleven numeric fields and the UTF-8 name and checks the full product against the host usize ceiling before rounding.

## Indexed edits

The adapter stores the four words of gs_index_edits for epoch, added slots, attempted removals and preparation status. K starts the next edit before any band receives the epoch. A missed removal still closes the arrival gate. Rust invokes the typed callbacks and delivers their final insertion count only after all have succeeded. K requests the additional space with the original saturating headroom. On publication the host commits typed bands before K clears the preparation flag. This keeps the pending phase intact across an unwinding commit. See [the contract and tests](index/NOTES.md).

## Allocator and mark loans

The store keeps the generated GsAllocator as its counter state and lends a word of alive bits for each search. K checks handle generations, advances or retires them, and partitions upcoming requests before any reservation. The snapshot, live bit storage, typed row initialization and destination Vec stay with Rust. Each gs_marked_word call borrows exactly 64 initialized stamps for reading and returns the probe count separately. K owns the word, span and row decisions. Each ready page has a GsHistory session that owns its stamps and both recent windows. Rust borrows that session for one operation and copies out the requested words. It retains the typed backing, page cursor and callback lifetime. GsSchema owns the ordered bases and fallback graph across captures.

## Query and dense traversal

K intersects required terms and filters, unions fallback masks, checks whether an alternate page is needed, counts inspected words and rows and compares permuted keys. K identifies runs across word boundaries and splits them at changes of backing page. Rust supplies the page addresses and callbacks, builds the plan, schedules page reads, runs the comparison sort and maintains the lifetimes of the returned typed slices. The [query oracle](oracle/query) compares full masks, run fingerprints and work on data from the pinned tests.

## Canonical rows and diagnostics

K hashes the u64 entity index followed by the canonical encoding of a stored row. The column root combines a nonzero sum with its component id. A paged vector uses a length prefix and a u32 index. Its keyed form omits that index. K also computes tree height changes and the ordered sequence of child slots and checks dense reads for gaps. The host owns each tree node and initialized payload, invokes Data, caches sums and lends the resulting slices.

K selects the six fallback refusal codes, renders advice into a caller buffer and encodes the six arguments for delivery with the unchanged game/data writer. The host supplies the two locations and raises the native panic. Receipt comparison covers the bytes passed to the delivery channel. No delivery host is linked.

## Reading the evidence

The [report](REPORT.md) separates operations from file completion. The [blockers](BLOCKERS.md) give reproductions and the affected files. The native test runs use an adapted scratch copy of the game workspace. The Rust oracle always links the original. The driver compares every committed vector, requires each selected mutation to compile and fail replay, checks the joined symbols, and records the bounds that Lean leaves checked at runtime. The combined driver checks store and core with release settings and runs the test suites in the test profile. The coverage section records the source ledgers, status counts and physical Rust input lines by rung. The native and bounded suites share cases. Their counts should be read separately.

When a K implementation or its vectors change, name that source in the sweep, for example `./check.sh audit shared/groups/callbacks.lsrk`. Reserve `./check.sh audit --all` for a coordinated full sweep. The fast stage runs the fixed Wasm vectors for the selected module or checks the native owner before running its session. The remaining tests run only on surviving edits. The sweep uses two jobs. The audit starts with a clean control for each source. It samples up to 40 changes with seed 1 and writes results under the lane's scratch/store-mutations. It fails on any timeout or unexplained survivor. Each [equivalent change](mutation-survivors.tsv) has a reason. The refusal count includes compiler errors. The hand-written mutations in the main check must each compile before failing a replay.

The combined check verifies earlier runs of identical targeted faults against [their generated input hashes](oracle/verified-faults.json). It runs a changed input again and updates the ledger only after the group checks succeed. The callback audit is checked separately against the compiler pin, vendor sources, test, oracle, runner and provider hashes. See [publication and adoption](EXPORTS.md#remaining-store-callbacks) for the supported callback projections.

## Generated decoder and adapter checks

The paged comparison exercises a million pairs using the original Walk predicate over two canonical Writer buffers. The native adapter compares them in 32 KiB loans. Presence flags distinguish missing and present zero-byte values. Diagnostic text for a supplied key or value still comes from the Rust shape renderer. K assembles the literal bytes and operand order.

The generated Rust comparison compiles the original private Table implementation and the actual adapted page module together. It compares one million entity reads and one million table reads from a seeded stream. The comparison checks accepted values, every initialized row and its index, exact errors and the final reader positions. It reports the input and generator state on a mismatch. The table cases use byte, boolean, u32 and zero-sized marker values. A second stream compares one million row hashes, one million fallback messages and one million receipts, including UTF-8 refusal cases.

The [binding controls](oracle/adapter/probes.tsv) map Rust adapter calls to the test that checks each. The driver adds trace and early-return branches only to the scratch debug bindings. The ordinary tests run first with both branches disabled. In dedicated reruns the driver requires a marker after the actual native call, then skips that call once and requires a failing test. Public boundary calls are also compared with an executable linked to the original Rust crate. These checks count separately from K source mutations. An early failure proves the test depends on reaching the binding. The K mutations and value comparisons check the result.

The final [consumer check](oracle/adapter/consumers.py) verifies the emitted Rust on both sides of every change against [the reviewed sources](oracle/adapter/consumers.tsv). A fallback returning the original Rust value can pass a test even after a K call. The recorded hashes cover the entire caller, including code after the call and helper functions. After intentionally changing an adapter, inspect the diff between the original and generated Rust under game/store/src. Use `python3 oracle/adapter/consumers.py --show` to print the new pairs after the build and update the reviewed entries. The source check complements the runtime controls and cannot establish that an unchanged implementation was correct to begin with.

The GsWork binding validates the diagnostic key with the same game/data UTF-8 decoder as the portable refusal functions. The session test compares one million byte slices against Rust str validation and checks the stored bytes after acceptance and the queue length after refusal. A key is limited to i32::MAX bytes by the generated owner binding. The queue stores u32 offsets. See BLOCKERS.md for the length check and reproducer.

## Checking group inputs

The default `./check.sh` rebuilds and compares the whole crate. The [case runner](oracle/cases.py) finds the original Cargo executables from the build output and the adapted ones from the integration log. Each group with an oracle/cases.tsv plan checks the source bytes and compares the full test name list for its binary or unit-test module. Every case runs by itself against both crates with ignored tests enabled. Each planned call must appear after executing K. A repeat with that call omitted must fail the test, change a recorded shape verdict, or change the observed panic site or message in a law that catches panics. A dash is reserved for a Rust-only control which reaches no K binding and earns no case credit.

For unchanged binaries after a ledger or case-plan change, `./check.sh groups` reuses a successful local full build. The [checkpoint](oracle/checkpoint.py) validates the host, pins, tool binaries, Rust version, K and Rust sources, vendors, replay vectors, mutations, binding probes, scripts, integration log and suite executables. It rechecks the 61-path partition, reruns the new or changed case plans and writes updated evidence. Reuse of an earlier case run also requires the identical plan and coverage ledger. The ordinary command ignores this cache. Changed build inputs require the full command. A clean checkout has no checkpoint and runs the full command.
