# Timeline declarations

Run `./check.sh` with the lane environment or set the variables in
[PORTING.md](../../../PORTING.md). The [group contract](NOTES.md) gives
the exact word and byte layout shared by the parsers and serializers.
Only these three source files count here. The five tests inside timeline.rs
remain Rust.

## Public interface and ownership

The mode column selects `ks_time_read` and `ks_timeline_css`
for each Rust pair of parse and css methods. K owns tokenization, defaults,
validation, canonical output and the size required for retry. A style
snapshot owns accepted values and retained text. The Rust bridge transports
public strings and enum variants and releases its transient buffers.

| Rust item | K counterpart | Mode or lifetime |
|---|---|---|
| link, is_linked | ks_time_publish, ks_timeline_is_linked | OnceLock publishes the K grammar record across threads |
| CLOCK_FUNCTION | KS_TIME_CLOCK, KS_TIME_KIND | Constant byte strings |
| Axis X, Y | 0, 1 | Drag field, default Y |
| DragTimeline {name, axis}, parse, css | KsDragTimeline | 0 |
| AnimationTimeline.0, parse, css | KsAnimationTimeline | 1 |
| AnimationTimeline name, clock, anonymous | ks_animation_timeline_name, ks_animation_timeline_clock, ks_time_read | Borrow input, mode 6 for Anonymous |
| TimelineScope None, All, Names, parse, css | KsTimelineScope | 2 |
| TimelineScope scopes | ks_timeline_scope_scopes | Borrow canonical list |
| scroll::TimelineName.0, parse, css | KsTimelineName | 3 |
| scroll::ViewTimelineInset.0, parse, css, is_finite | KsViewTimelineInset, ks_timeline_finite | 5 |
| scroll::Scroller Nearest, Root, Itself | 0, 1, 2 | Anonymous field |
| scroll::Anonymous Scroll, View | KsAnonymous | 6 |
| scroll::reads_x | ks_timeline_reads_x | Scalar result |
| range::Offset Px, Percent, along | KsOffset, ks_offset_along | Value, raw binary32 payload |
| range::RangeName Cover, Contain, Entry, Exit, EntryCrossing, ExitCrossing | ks_range_key | Keys 1 through 6, 0 absent in packed form |
| RangeName name, offsets | ks_range_name_name, ks_time_offsets | K spelling, static Rust borrow and caller-owned pair |
| range::RangeEdge {name, offset}, START, END | KsRangeEdge, KS_TIME_START, KS_TIME_END | Snapshot edges |
| range::AnimationRange.0, parse, css, is_finite | KsAnimationRange, ks_timeline_finite | 4 |
| AnimationRange lengths, place | ks_animation_range_lengths, ks_range_request, ks_time_place, ks_time_measured | K requests each named interval in order. Host invokes the supplied closure |
| range, scroll and reexports | range.lsrk, scroll.lsrk and corresponding entries above | Defining module |
| exact_motion::NamedTimeline reexport | MotionNamedTimeline in motion/types.lsrk | Motion provider, no call here |

The shared animation module admits the six declarations. An anonymous
getter can still read an existing value before publication. The shared
arc_ranges module decodes four raw host zero results. For measured
views it consumes both measurement rows in K. For an arbitrary Rust
closure the host calls the supplied function in request order. K builds
the basis and presence flags and places the edges. No closure is stored.

The bridge uses the compact five-word representation for a single value.
[NOTES.md](NOTES.md) covers projection to the frozen records. No borrowed
slice survives return. A short output is unpublished scratch.
Each input and canonical result must fit a single u32-length slice.
The parser refuses a larger declaration or retry before narrowing or
allocating. A valid Rust string can be larger, so the three rows stay
partial for that case. Infallible formatting and scope queries on
oversized, manually constructed Rust values can still panic in the
test adapter. No Rust code supplies the missing grammar.

## Measurements

Measure optimized parse, CSS and drop for mixed valid and invalid
declarations, and named range placement with a resolver. Compare every
output before timing. Use nine paired samples with warmup and a second
Rust run as a noise control, report median paired changes and spread,
and retain process peak resident memory. These shared-machine runs
support no replacement decision.

## Checks

With `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`,
`EXACT3_PIN`, `K_PIN`, `RUSTUP_TOOLCHAIN` and `RUST_TREE` set, run
`./check.sh`. Use absolute environment values for tool and output paths. The launcher
uses the disposable reference when available, otherwise EXACT3_BASE.
All Cargo builds are release, offline and locked. Running from an
archive needs no Git metadata. The checked executable supplies its
compiler commit in `laser --version`. Its commit must equal K_PIN.

The checked-in JSON files record the last audit. Current runs write
their reports under `$CARGO_TARGET_DIR/timelines-evidence/` and print
the directory on startup. The driver uses a temporary target if the
environment supplies none. Production and test sources remain untouched.

- The default command rebuilds [group evidence](evidence.json).
  It assembles the production style library in the lead's order,
  verifies both targets with Lean, and runs the focused timeline
  tests on native O3, ASan/UBSan, Pilot and Node Wasm. The generator
  compares one million inputs per entry against stock Rust. It checks
  errors, canonical bytes, offset bits including zero signs, raw getters
  and membership. It also compares the whitespace behavior of
  every Unicode scalar and pairs of exceptional geometry inputs.
  Both offset units, both interval ends and all five view measurements
  include subnormals, infinities, signed zeros and NaNs. The generator
  compares raw bits and records arithmetic NaN bit differences separately
  under R4. Both sides must yield NaN. Every other float compares bit for
  bit, including signed zeros. The same fixed answers must match on
  the overlay.
- The default command also runs the following three checks. Use
  `./check.sh boundaries` to verify the [sweep](oracle/sweep.json)
  and [private tests](boundaries.json). Changed K or fixed vectors trigger a
  new sampled sweep with at most 40 faults per implementation file.
  The receipt retains the original inputs and compiler identity for
  unchanged modules. The fast stage replays the same vectors on Wasm. Every survivor
  passes through the three native test arms before a private test
  or [equivalence explanation](mutation-survivors.tsv) is required.
  The boundary stage also checks simultaneous refusal and shortfall,
  the u32 ceiling and the [Rust retry routine](oracle/limits.rs).
- Use `./check.sh entries` after building the instrumented group
  to test [each public method](entries.json) separately. The
  probe enumerates the public methods of the adapter, compares
  each answer with the original, and requires that skipping its
  K call changes the answer or fails the probe.
- Use `./check.sh dependent` after the instrumented build to repeat
  [contract-lower](dependent.json). This consumer exercises a step
  range in a real declaration. Its separate binding injects a
  refusal on parser skip because the stock test only checks acceptance.
  A second run skips grammar publication. Both must fail on the range
  attribute. The SVG suite also runs, but never calls these bindings.
- Use `./check.sh build` for the [joined library](build.json) without Rust
  sources, `./check.sh slice` for a shorter [replay](slice.json),
  or `./check.sh bench` for [timing and memory](baseline.json).
  The shared driver currently expects twelve rows in the empty storage
  ledger. The group check projects exactly the assigned paths from
  the aggregate in a scratch copy and runs the normal join checks.
  The [initial failure](oracle/merge-failure.json) records the discrepancy.
  The optional `./check.sh combined` runs the lead's cross-group check
  on a scratch copy. That separate upstream command still requires
  a Git checkout to resolve its pin.
  The earlier StyleValue failure is [recorded separately](oracle/combined-failure.json).

The adapter Rust in oracle/time.rs, range.rs and scroll.rs totals 278
lines. The Rust example, shared reference and generator total 679 lines.
The size tests add 35 and the benchmark adds 95 Rust lines. None of this scaffolding counts as K.
The oracle projects a seven-package workspace with the lead's lockfile.
The additional dependent uses the pinned Forma lock projection. Only
scratch copies receive the overlay and generated Rust bindings.
