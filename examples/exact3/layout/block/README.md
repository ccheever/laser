# exact-layout-block in Laser K

This is an experimental port of Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
[Aggregate coverage](aggregate.csv) tracks all 66 files. The parent
[ledger](coverage.csv) lists the seven geometry files. Each further group
keeps its own coverage table. The public index below is the
**target interface**. [PLAN.md](PLAN.md) assigns each file, defines tag encodings and
specifies how to link the frozen [exchange records](shared.lsrk).
The [flow group](flow/README.md) implements block justification, child
state transitions and float placement. It also routes relative offsets
through the vendored layout API. The [position group](position/README.md)
handles out-of-flow boxes, solver requests, forwarding and publication.
The [shaping group](shaping/README.md) maintains prepared-core recency,
batch requests, replies, failed-run reconstruction and metric lookup.
Shipping Rust remains in place. A name in this index alone earns no coverage.

The 12 groups cover all 66 assigned files. The ledger has 20 source
files and seven example files marked complete, 38 test files replayed
and one test file partial. Apple ld cannot run the GNU map assertion.
[Research](research.md) distinguishes the ordinary suite from the extra
failures reproduced on both builds.

**Current scope.** The bands group implements the entire private exclusion
index. K allocates and drops the small list and sparse tree. The generated
native session bridges Rust lifetimes. The handwritten adapter forwards
operations and converts units, options and the one-segment Vec. The [frame group](frame/README.md) schedules block phases,
requests children and accounts for each poll. Rust still holds the
borrowed style, tree, graph and callback objects.
The native bridge also drives the K margin-trim resolver. The [geometry group](geometry/README.md)
now also owns 21 pure operations across geometry.rs and logical.rs,
including the child constraint transform, margin and style predicates,
plus Metrics construction and 13 dimension and signed-margin operations.
The vertical pass maps descendants and computes scroll geometry.
K also advances intrinsic runs and computes empty-block answers, including
budget, length failures and the height proof. Rust passes borrowed tree
fields on request and stores successful answers in the caller's graph.
All five ratio-sizing, two length-math and two trim cases reached K.
The lines and inline groups manage line output, column edits, lookahead
and the paragraph pass. Alignment advances translations and calls the
vendored K scroll operations. [Reuse](reuse/README.md) handles resumed
flow, cold layout and patching previously retained lists. The
[controls group](controls/README.md) chooses the button's sizing passes
and permitted label contexts. It searches natural fragments for a line
limit and owns the table of temporary extents for the second pass. See the
geometry README for its per-operation protocols and excluded scaffolding.

The [products group](products/README.md) builds six solver registrations,
issues tree and poll requests, and checks native release linkage.
The [bounds group](bounds/README.md) compares call order and the
calibration of instruction readings. Its counter suite runs separately
on arm64 macOS after the ordinary checks have finished.

[EXPORTS.md](EXPORTS.md) lists the optional K consumers for layout/api
and layout/corpus. Stage the frozen schema with the shared factory,
block step and cold operation. The job keeps the concrete frame arena
and the provider checks each loan before advancing it. The lowered
in-flow tests run separately from the joined Rust adapter and add no
Rust rows to coverage.

The frame now carries the [shared alignment registration](EXPORTS.md).
The original table of three function pointers exists only in the
reference. [SEAMS.tsv](SEAMS.tsv) tracks the two consumers.
The sibling tests in shared/test.lsrk and shared/test.mjs add 46 lines
of test scaffolding excluded from coverage. The runner checks the
version 2 test report produced by compiler 3214567e.

## Public interface

Each row maps names in order. Methods retain their arguments in Rust order
after a receiver, with tables lent for one call. Layout types come from La,
text types from Te. Factory closures become registry choices. A return of
FrameStep is a LaStepResult. An expected error travels as a tagged value
with its diagnostic or name. No host callback implements a layout decision.

| Rust item from the crate root | K counterpart | Owner and result |
|---|---|---|
| register_block | lb_register_block | Session installs the registry slot |
| block_factory | lb_block_factory, choice 1 | Job acquires a full block slot |
| block_factory_without_places | lb_block_factory, choice 2 | Job acquires a slot without lookahead |
| block_factory_without_inline | lb_block_factory, choice 3 | Job acquires a flow-only slot |
| block_factory_with_measured_leaves | lb_block_factory, choice 4 | Job acquires a measured slot |
| block_factory_with_measured_leaves_and_alignment | lb_block_factory, choice 5 | Job enables alignment |
| block_factory_with_measured_leaves_and_alignment_exporting_oof | lb_block_factory, choice 6 | Job enables alignment and forwards all out-of-flow children |
| BandResolver | LbBandRequest, lb_resolve_bands | Plan selects the exclusion service, caller owns segment output |
| BlockFrame | LbBlockFrame | Job checks generation and lends the flow slot |
| BlockFrame::new | lb_block_frame_new | Frame owns measured flow and text cursor |
| BlockFrame::without_places | lb_block_factory, choice 2 | Frame refuses an unlinked place |
| BlockFrame::without_inline | lb_block_factory, choice 3 | Frame refuses an unlinked paragraph |
| BlockFrame::with_paragraph_clamping | lb_block_frame_recycle, configuration 4 | Frame selects clamped entry |
| BlockFrame::with_font_services | lb_block_frame_recycle, configuration 4 | Frame retains the service slot |
| BlockFrame::omitting | lb_block_frame_recycle, configuration 4 | Development frame stores one rule |
| BlockFrame::with_block_alignment | lb_block_factory, choice 5 | Frame sets policy |
| BlockFrame::with_inline_policies | lb_block_frame_recycle, configuration 4 | Frame holds band and balance policies |
| BlockFrame as SolverFrame | lb_block_frame_recycle, lb_measured_step, lb_block_frame_step, lb_fr_reply, lb_fr_account, lb_fr_drop | Job lends one frame and budget, receives an action or a retained answer |
| BlockRule (Clone, Copy, Debug, PartialEq, Eq) | LbBlockRule(tag, place) | Copy active fields by value, compare and display by variant |
| sides | lb_sides | Caller receives resolved TRBL sides or a unit diagnostic |
| positioned, is_inline, solver, requests_alignment | lb_positioned, lb_is_inline, lb_solver, lb_requests_alignment | Read-only style queries |
| BlockMetrics (geometry::Metrics), Default, new | LbMetrics, lb_metrics_default, lb_metrics_new | Geometry initializes a complete frame-owned value |
| BlockMetrics.padding, start | padding_top/right/bottom/left, start_x/y | Physical sides and logical start |
| BlockMetrics.edges, size, definite, min, grows | edges_*, size_* with has_size_*, definite_*, min_*, grows_* | Inline and block components, max_* private to geometry |
| BlockMetrics::clamp, used, inner | lb_metrics_clamp, lb_metrics_used, lb_metrics_inner | Query the same bounds |
| BlockMetrics::inline_contribution_for, inline_contribution | lb_metrics_inline_contribution_for, lb_metrics_inline_contribution | Caller owns min/max sizes |
| BlockMetrics::can_collapse_end, empty | lb_metrics_can_collapse_end, lb_metrics_empty | Read-only predicates |
| BlockMarginTrim (Clone, Copy, Debug, PartialEq, Eq), Start, End, Both | u32 trim tag 0, 1, 2 | Copy, compare and display by tag |
| BlockMarginTrim::resolve | lb_block_margin_trim_resolve | Caller receives ordered LbTrimEdge rows or reason |
| positioned module, PositionedBox | position group, LbPositionedBox | Containing frame owns the checked stage |
| PositionedBox::new, new_with_clearance | lb_positioned_box_new, lb_positioned_box_new_with_clearance | Resolve a draft before installation |
| PositionedBox::step, PositionedStep::Ask, Place | lb_positioned_box_step, LbPositionedStep tags 0, 1 | Question or transfer of fragment and offset |
| lines module, line_boxes, line_inline_extents | lines group, lb_line_boxes, lb_line_inline_extents | Read published records into caller-owned pairs |
| lines::cut_lines, cut_lines_with_baselines | lb_cut_lines, lb_cut_lines_with_baselines | Caller owns copied lines and optional baseline pair via LbLineCut |
| configure_button_content, button_fits, check_button_contents | lb_configure_button_content, lb_button_fits, lb_check_button_contents | Tree commits style edit on success, other calls borrow |
| ButtonFrame, new, with_clamped_labels, SolverFrame::step | LbButtonFrame, lb_button_frame_new, lb_button_entry (6), lb_button_frame_step | Wrapper owns inner frame and widths |
| ClampSizes, Default, Clone | LbClampSizes, lb_clamp_need, lb_clamp_change, lb_clamp_move | Job owns the shared path table until last release |
| ClampFrame, new, with_line_limit, SolverFrame::step, Drop | LbClampFrame, lb_clamp_frame_new (both limits), lb_clamp_frame_step, lb_controls_call (21) | Wrapper owns natural hold, search and path edits |

BlockRule uses these tag values in declaration order. Only Place carries the
text engine's PlaceRule tag.

| Tags | Rust variants in order |
|---|---|
| 0–4 | RightToLeftPlacement, RightToLeftOverflow, AlignedBlockMargins, InlineStaticPosition, PlaceholderPhantomLine |
| 5–9 | BlockStaticPositionOnLine, BoxBeforeBlockPlace, SpaceBeforePlaceTrails, InlineFollowsContents, InlineBeforePlaceKeepsIt |
| 10–14 | PlaceOpensItsRun, InlineInsideContents, ContentsMakesNoPlace, LastPlaceOpensItsRun, PlaceAlignedAboutItsPoint |
| 15–19 | Place, SafeStartHeld, CentredSpaceInContainingBlock, StaticRectangleFromItsStart, StaticPositionInContainingBlock |

## Internal ownership

| State | Publication and release |
|---|---|
| LbBands for a frame or a paragraph | K owns the small buffer, promoted interval tree and ordered bottoms. Add commits a complete index change. Queries borrow, scope exit or owner destruction releases storage. |
| Flow, positioning, alignment, reuse | The active frame lends its draft exclusively. Extras own temporary holds and work queues. Release or cancellation transfers remaining holds to layout retirement. |
| Paragraph, shaping, cache, lines | A paragraph owns pending input, cursors, atomics and line drafts. Delivery consumes a validated ticket once. Cache evicts held cores. Line publication transfers one interned hold. Retirement consumes leftovers. |
| Budget, graph and root | Layout jobs charge before work and accept finished roots. Refusal preserves earlier publication. A trap discards drafts and leaves charge unknown. |

The Wasm owner test runs the native K implementation inside one batch.
The ABI passes the input byte slice and a Boolean result. A second Wasm
test supplies bounded stores to check exact capacity and short buffers.

## Reproduction

From this directory with the lane environment sourced, run `./check.sh`
to regenerate [evidence](evidence.json). Outside the lane set LASER and LASER_LEAN_CHECK to the compiler and
checker, K_PIN or LASER_PIN to the compiler commit, and RUST_TREE to the
pinned source tree. The defaults use EXACT3_BASE for the source and a
temporary directory for build output. Set LASER_CACHE_DIR and
CARGO_TARGET_DIR to reuse build directories. Set BLOCK_TARGET_DIR to
isolate simultaneous runs in different checkouts. A full check hashes
the input sources, fixtures, assignment and coverage files at startup
and again before writing evidence. A merge changing them during that
run requires another check. Use a
warm Cargo registry. The runner uses offline locked workspaces, Python 3,
Rust, Clang, ar and Node. The native measurements use /usr/bin/time and report RSS in bytes.

| Command | Scope |
|---|---|
| `./check.sh build` | Check assignments and all 34 cross-module record round trips on native and Wasm, build the combined native library and both arena and bounded Wasm replays without Rust source |
| `./check.sh` | Run the stock suite, collect and replay traces, mutate, verify, run Wasm and exercise the block, columns, flex and parity suites through the adapter |
| `./bounds/check.sh readings` | Run the 17 ignored release instruction tests alone in stock and integrated builds on arm64 macOS |
| `./check.sh bench` | Run the paired band-index sweep and write raw samples |
| `./check.sh paragraph` | Reproduce two known paragraph corpus failures on both implementations. Returns nonzero. |
| `./check.sh corpus` | Run the additional full corpus comparison, including the same failures. Returns nonzero. |

The table counts physical lines in each oracle directory. Adapter
counts cover handwritten Rust in adapter/. Harness counts include
the recorder, builders, tests and injection scripts, including any
injected snippets. Generated bindings, data, vendor code and all
scaffolding are excluded from coverage.

| Directory | Adapter | Harness |
|---|---:|---:|
| oracle | 89 | 1,943 |
| geometry/oracle | 439 | 2,836 |
| flow/oracle | 918 | 773 |
| position/oracle | 313 | 456 |
| shaping/oracle | 414 | 733 |
| lines/oracle | 427 | 680 |
| inline/oracle | 700 | 961 |
| alignment/oracle | 94 | 238 |
| reuse/oracle | 634 | 669 |
| frame/oracle | 638 | 557 |
| controls/oracle | 460 | 626 |
| products/oracle | 84 | 371 |
| bounds/oracle | 8 | 533 |

See [research](research.md) for results, limits and the separate corpus failure.

After the unmodified suites the root check tests each native adapter
route against stock Rust. A scratch-only switch skips one call at a time.
The check rejects an unchanged answer when a call was skipped, or any
normal answer that differs from Rust. The 14 controls include promotion,
empty-block credit, both vertical passes and the two calls to the frame
entry. See [the probe](oracle/bypass.rs) and [the injector](oracle/bypass.py).

For the independent fault sweep, run the following per implementation
file in bands/SOURCES, bands/wasm.lsrk and geometry/SOURCES. Use the
path relative to this directory for `file`. Set TMPDIR under the build
output first. The command reads only committed vectors.

```sh
kmutate "$file" --root . --run "python3 -B oracle/mutant.py $file" \
    --max 40 --jobs 1 --timeout 75 --out "$TMPDIR/$(basename "$file").tsv"
```

[Equivalent mutations](mutation-survivors.tsv) lists each surviving
edit that preserves the computation. Tests for any other survivor
belong with the implementation.

The root check compares each vendored base input with the published
versions in `../../base/snapshot`. When testing an isolated copy of the
crate, point `EXACT3_SNAPSHOTS` to a copy of that directory from the
same checkout. The check rejects both local edits and older versions.

For groups following geometry, the group check
reconstructs the Rust fixture before replay and builds the combined
library for integration. The full root check runs all group checks.
Use the group's mutate mode with each file listed in its SOURCES
for a local fault sweep. For example, with a separate temporary
output directory per worker, run

```sh
kmutate lines/pending.lsrk --root . --run "./lines/check.sh mutate" \
    --max 40 --jobs 1 --timeout 45 --out "$TMPDIR/pending.tsv"
```

The group evidence distinguishes test crossings from distinct
input and reply pairs. A test may have only metric crossings when the
frame bypasses a phase. For the lines group the check captures those
cases separately and checks their recorded arguments and results
against the geometry fixture.

The root check runs each group against a disposable copy with separate
build output. It publishes the verified group reports together with
the aggregate after confirming that sources, compiler pin, fixtures and
coverage stayed fixed. Set `BLOCK_CHECK_JOBS` from 1 to 4 to schedule
independent group checks concurrently. The default is one.
