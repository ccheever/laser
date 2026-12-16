# Timeline declarations

Run `./check.sh` with the lane environment or set the variables in
[PORTING.md](../../../PORTING.md). The [group contract](NOTES.md) gives
the exact word and byte layout shared by the parsers and serializers.
Only these three source files count here. The five tests inside timeline.rs
remain Rust.

## Public interface and ownership

The mode column selects `ks_timeline_parse` and `ks_timeline_css`
for each Rust pair of parse and css methods. K owns tokenization, defaults,
validation, canonical output and the size required for retry. A style
snapshot owns accepted values and retained text. The Rust bridge transports
public strings and enum variants and releases its transient buffers.

| Rust item | K counterpart | Mode or lifetime |
|---|---|---|
| link, is_linked | ks_timeline_link, ks_timeline_is_linked | Style session publishes the K grammar word atomically |
| CLOCK_FUNCTION | KS_TIME_CLOCK, KS_TIME_KIND | Constant byte strings |
| Axis X, Y | 0, 1 | Drag field, default Y |
| DragTimeline {name, axis}, parse, css | KsDragTimeline | 0 |
| AnimationTimeline.0, parse, css | KsAnimationTimeline | 1 |
| AnimationTimeline name, clock, anonymous | ks_animation_timeline_name, ks_animation_timeline_clock, ks_timeline_parse | Borrow input, mode 6 for Anonymous |
| TimelineScope None, All, Names, parse, css | KsTimelineScope | 2 |
| TimelineScope scopes | ks_timeline_scope_scopes | Borrow canonical list |
| scroll::TimelineName.0, parse, css | KsTimelineName | 3 |
| scroll::ViewTimelineInset.0, parse, css, is_finite | KsViewTimelineInset, ks_timeline_finite | 5 |
| scroll::Scroller Nearest, Root, Itself | 0, 1, 2 | Anonymous field |
| scroll::Anonymous Scroll, View | KsAnonymous | 6 |
| scroll::reads_x | ks_timeline_reads_x | Scalar result |
| range::Offset Px, Percent, along | KsOffset, ks_offset_along | Value, raw binary32 payload |
| range::RangeName Cover, Contain, Entry, Exit, EntryCrossing, ExitCrossing | ks_range_key | Keys 1 through 6, 0 absent in packed form |
| RangeName name, offsets | ks_range_name_name, ks_range_name_offsets | K spelling, static Rust borrow and caller-owned pair |
| range::RangeEdge {name, offset}, START, END | KsRangeEdge, KS_TIME_START, KS_TIME_END | Snapshot edges |
| range::AnimationRange.0, parse, css, is_finite | KsAnimationRange, ks_timeline_finite | 4 |
| AnimationRange lengths, place | ks_animation_range_lengths, ks_animation_range_request, ks_animation_range_place | K requests each named interval in order. Host invokes the supplied closure |
| range, scroll and reexports | range.lsrk, scroll.lsrk and corresponding entries above | Defining module |
| exact_motion::NamedTimeline reexport | MotionNamedTimeline in motion/types.lsrk | Motion provider, no call here |

The bridge uses the compact five-word representation for a single value.
[NOTES.md](NOTES.md) covers projection to the frozen records. No borrowed
slice survives return. A short output is unpublished scratch.

## Measurements

Measure optimized parse, CSS and drop for mixed valid and invalid
declarations, and named range placement with a resolver. Compare every
output before timing. Use nine paired samples with warmup and a second
Rust run as a noise control, report median paired changes and spread,
and retain process peak resident memory. These shared-machine runs
support no replacement decision.
