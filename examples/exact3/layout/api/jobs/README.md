# Layout jobs

This group implements the jobs contract in [PLAN](../PLAN.md). The table is the interface plan. The [ledger](coverage.csv) distinguishes implementation from design. All handles are session relative. A synchronous loan ends at return. Session backing arrays survive suspension and may grow between calls. A trap discards the unpublished job and its tickets, including the unknown charge of the trapping call.

| Rust item or method | K counterpart | Owner and transfer |
|---|---|---|
| Budget, new, charge, FlexPathCounts, LayoutWork | LaBudget, la_budget_new, la_budget_charge, LaFlexPathCounts, LaLayoutWork, LaDebugBudget | Core owns charging. The running poll holds the only mutable budget. |
| LayoutCheckpoints, default, poll, charge, run_to_completion | LaLayoutCheckpoints, la_layout_checkpoints_{default,poll,charge,run_to_completion} | Task owns the continuation. K withholds and restores credit. |
| AcceptedLayout, Poll | LaAcceptedLayout, LaPoll and LaPollResult | Job exchanges the previous root only after diff and final writes. Caller takes receipt. |
| QuestionKind, Question, FrameAnswer, FrameStep | LaQuestionKind, LaQuestion, LaFrameAnswer and LaAnswer, LaFrameStep and LaStepResult | Stack owns normalized space and pending answer hold. Intrinsic answers are values. |
| LayoutRefusal, From<UnitDiagnostic> for LayoutRefusal and FrameStep | LaLayoutRefusal and LaRefusal, la_job_invalid_length and Refuse step | Refusal carries a diagnostic or immutable name span. |
| Solver, SolverFactory, SolverRegistry, new, factory, with_configured_factory, with_guarded_configured_factory, register_measured_leaves | LA_SOLVER_*, factory handle, LaSolverRegistry, la_solver_registry_* | Registry owns factory IDs. Solver implementation supplies configured answer or declines. |
| SolverFrame, finished_children, resume, prepare_for_pool, recycle, try_answer_inline, allows_cold_inline_dispatch, try_answer_cold_inline, step | LaJobFrame, la_job_frame_* requests and responses | Solver owns its cursor, jobs owns the stack and three four-entry pools. Observation provider lends saved children. |
| StepContext | LaStepContext | Frame borrows tree, graph, prior answers, proof, provisional revision and shaping results for one step. |
| ShapeFailure, ShapeResult, Stale | LA_SHAPE_FAILURE_*, LaShapeResult, false delivery | A checked reply transfers to a live frame once. A stale reply may still supply metrics. |
| LayoutJob, arena, tree, accepted_root, consecutive_cancellations, queued_writes | LaLayoutJob, corresponding fields | Session owns the arena, tree, accepted hold and write FIFO. Accessors borrow. |
| Job for &mut LayoutJob, start, step, cancel, drain_releases | la_layout_job_{start,step,cancel,drain_releases} | Job owns live work. Cancellation transfers work to retirement, retaining publication. |
| write, WriteDisposition | la_layout_job_write, LA_WRITE_DISPOSITION_* | Caller transfers edit handle. Only tree executes it. Jobs controls turns, batch size and FIFO order. |
| set_shaper, with_lines, deliver_shaping | la_layout_job_{set_shaper,with_lines,deliver_shaping} | Job owns pending and checking queues and FIFO metric cache. Text owns immutable paragraphs and line loans. |
| ColdObs, ColdContext, leaf_memos, prev | LaColdObs, LaColdContext, leaf memo and previous fragment handles | Cold attempt borrows previous publication and stages observation rows before draining. |
| bookmark_dirty, bookmark_overlays, patched_fragment, has_patched, prev_serial, lookup_cached | la_cold_context_* | Observe lends bookmarks. Graph grants one fragment hold on lookup. |
| recording_obs, obs_mark, truncate_obs, alloc_serial, set_last_serial, last_serial, record_obs, record_bookmark | la_cold_context_* | Sink owns speculative prefixes. Truncation preserves serial allocation. |
| is_declined, mark_declined, mark_transient_decline, take_transient_decline, has_builtin, has_builtin_leaf, try_answer | la_cold_context_* | Work owns generation-keyed declines and pool. Transient decline is scoped to a call. |
| LayoutReleases, default, job, into_job, step, Drop | LaLayoutReleases, la_layout_releases_* | Release owner queues job handles, drains active before waiting and closes synchronously at last drop. |
| LiveJob, Deref, DerefMut, releases, Drop, LayoutSession, retire | LaLiveJob, checked job/owner handles, la_live_job_access, la_live_job_close, la_layout_releases_poll | Borrowed or owned session transfers exactly once. The Rust boundary enforces borrowing and invokes drop. |
| tests/support/pair.rs Pair, new, chain, leaf, reads, LayoutTree | immutable Pair fixture and oracle trace projections | Rust oracle owns test setup. The tree supplies style, text, membership and refusal projections. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md) and RUST_TREE set to the reference. Use `./check.sh build` for K alone or `./check.sh bench` for paired samples. The benchmark workload polls a sequence of one-credit checkpoints. Compare elapsed nanoseconds per equal batch and peak process RSS, alternate order, verify the checksum and retain raw pairs. No production speed claim.

## What runs

All seven implementation files join in [SOURCES](SOURCES) order. K owns the poll decision and credit window, edit ring positions, frame metadata and fixed pools, speculative observation prefixes and serials, ticket hash chains, metric replacement, checked text and glyph chunks, release links and the retirement cursor. The session supplies disjoint backing loans. A growth reply leaves the old loan live. A successful call publishes the new slot or transfers the requested hold.

The adapter links a focused K library. The Rust API and columns tests call it at runtime. K controls admission, factory selection, frame positions, turn boundaries, release scheduling, the shaping pipeline and cold solver requests. Rust stores opaque payloads, invokes named services, and enforces the public lifetime and drop contracts. The wider job and cold drivers still coordinate the live arena, observation installation and receipt publication in Rust.

The release controller consumes a handle once, drains active work before new jobs, and refills credit only for the last owner. The shaping controller issues one action at a time, so it can suspend a comparison without retaining a slice. Posting, reply checking and release use different cursors. The K post cursor allocates run indices and counts hits and invalid inputs. The host keeps typed immutable payloads until K asks for their transfer or retirement.

The combined build also includes [dispatch](dispatch.lsrk) and [handoff](handoff.lsrk). Its private tests use the actual tree, list, graph, scene, leaf, observation and transaction interfaces. They cover generation checks, charged and deferred leaf work, retained cache hits, stale answers, failed reservations, cold record effects, saved children and an escalated isolated answer. These two files have direct K tests. The Rust runtime substitutions are listed separately in [coverage.csv](coverage.csv). The shaping and retirement rows claim whole-file replacement. The main job and cold rows claim only the listed projections.

## Reproduction

Use the pinned toolchain and environment from the lane. A separate checkout can set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE, RUSTUP_TOOLCHAIN and the LASER_PIN and EXACT3_PIN revisions. Keep the lead's API directory and peer manifests together.

* `./check.sh` rebuilds the oracle, compares its vectors, runs all three native test arms, verifies and builds both targets, runs Wasm in Node, compares ordered test traces and rejects seeded faults. It runs the original API and columns suites with ignored tests enabled and replaces [evidence.json](evidence.json) on success.
* `./check.sh build` checks the K sources and both test joins without reading Rust. `./check.sh test` runs the focused native job suite. `./check.sh linked` runs the producer tests and the solver-name vectors.
* `./oracle/mutate.sh` runs 40 deterministic faults per production file. Pass one filename to narrow it. The script checks raw TSV rows against [reviewed equivalents](mutation-survivors.tsv) and writes [the audit](oracle/mutations.json) after a full run. Direct K fixtures and committed oracle rows are used in the focused runs. The producer audit compiles the declarations reachable from those fixtures. The ordinary gate also compiles the unpruned join.

There are 1,336 production K lines. The harness contains 1,839 code lines under oracle/ plus the 13-line launcher. The adapter has 1,419 lines under oracle/adapter/, including projection and scratch workspace code. The two intentionally rejected examples under oracle/repro/ add 11 lines outside those counts. Vectors, evidence, samples, generated bindings and other groups are excluded.

The lead's inventory counts 4,190 lines, including one trailing empty line for each of the seven assigned files. The original assignment counts 4,183 newline-terminated lines. Jobs validates exact ownership and counts against the lead inventory. See [the integration notes](NOTES.md) for the separate peer-ledger failure.
