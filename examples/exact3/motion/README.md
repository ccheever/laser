# exact-motion in Laser K

This experimental library targets the Exact3 motion crate. [PLAN.md](PLAN.md) assigns source and test ownership, publication, cancellation and cleanup. The [group ledgers](#group-ledgers) list each Rust path once. The [evidence](evidence.json) supports all 39 source files and 27 replayed test files at rung 3. The [original run](research.md#combined-check-on-3214567e) on 3214567e generated all 656 permanent mutation reports. The [latest run](research.md#joined-build-without-a-rust-workspace) verifies them against the same inputs. The [earlier findings](research.md#final-evidence-on-the-pinned-compiler) include the remaining integration limits and platform differences.

Run `./check.sh build` for the [joined K build](research.md#joined-build-without-a-rust-workspace). It compiles the native64
static library and wasm32 module with Lean, checks both outputs and
prints their sizes, verification counts and source hashes as JSON.
It needs the pinned Laser tools and no Rust workspace. The temporary
outputs are discarded. This command runs no tests and leaves the
combined evidence unchanged.

From this directory run `./check.sh` for differential, Lean, wasm32 and integrated checks. In a separate checkout, supply the pinned tool environment and set `RUST_TREE` to the Rust workspace. Run `./check.sh bench` for paired timing. Build products stay in the lane scratch directory. Scaffolding includes 13235 lines of harness and 7172 lines of adapter, excluding vector data and generated bindings. The shared animation, engine and gesture row codecs are counted once in the harness. Neither earns port credit.

[join](join) is the crate root. It includes unchanged number and color dependencies from the starting Laser tree. [Base snapshot 007](vendor/base/INDEX.md) supplies text and all twelve shared libm files. K uses the raw binary64 functions for motion's profile, gesture powers, distances, angles and pan thresholds. The clock uses base_rem_euclid to preserve signed zero. The checker compares all 14 files with the published snapshots in ../base/snapshot, requires the newest version, verifies their SHA-256 digests and reports platform differences separately from the pinned Rust libm comparison.

The [build recipe](PLAN.md#shared-record-build) reads these files once in order. It publishes all 188 frozen records in one generated sibling and imports 34 referenced records. The 58 sums stay in the entry module. The [storage APIs](EXPORTS.md) are imported from separate K siblings. The [audit](SEAMS.tsv) tracks adoption. The [group manifest](GROUPS.tsv) covers all 66 Rust paths. The combined checker validates the manifest and runs landed group checks before the library. The [lead notes](LEAD-NOTES.md) track integration decisions. The checker compares the public re-export list with the aliases in this document and the symbols in the joined sources. Rust retains only the module declarations and re-export paths at the root.

The [style value parser](EXPORTS.md#style-values-for-contractlower)
and [animation role helpers](EXPORTS.md#animation-roles-for-contractsyntax)
can be vendored without the full library. The combined check verifies
the checked-in K dependencies and exercises these imports in an isolated
directory. It compares results to the original parser captures and
[additional slot observations](oracle/contract_slots.rs) made against
stock Rust. For a local check using the saved vectors, run
`python3 -B oracle/public_parser.py --quick`. This command tests the
copied files directly, including when used by kmutate.

## Group ledgers

Each directory owns its K files and coverage rows. The root CSV is header-only. The paths in each ledger are relative to this crate root. Start a group check directly, for example with `./engine/check.sh`. Tests cross group boundaries, so each standalone invocation builds the full dependency set and reruns the combined check. Running `./check.sh` once at the root validates the groups in order and shares the expensive build and test runs across all twelve. The group reports list owned Rust files, K source digests, the associated captures and refused mutations. The root report contains the full command logs and shared counts. Do not sum shared counts across groups.

| Group | Source files | Test files | Rust lines | Results |
| --- | ---: | ---: | ---: | --- |
| [foundation](foundation/coverage.csv) | 4 | 2 | 1,638 | [Evidence](foundation/evidence.json) |
| [springs](springs/coverage.csv) | 2 | 2 | 1,677 | [Evidence](springs/evidence.json) |
| [paint](paint/coverage.csv) | 4 | 2 | 1,571 | [Evidence](paint/evidence.json) |
| [transitions](transitions/coverage.csv) | 2 | 1 | 1,272 | [Evidence](transitions/evidence.json) |
| [animation](animation/coverage.csv) | 3 | 2 | 2,972 | [Evidence](animation/evidence.json) |
| [engine](engine/coverage.csv) | 3 | 3 | 2,333 | [Evidence](engine/evidence.json) |
| [playback](playback/coverage.csv) | 7 | 6 | 3,119 | [Evidence](playback/evidence.json) |
| [holds](holds/coverage.csv) | 1 | 2 | 1,880 | [Evidence](holds/evidence.json) |
| [programs](programs/coverage.csv) | 5 | 3 | 4,505 | [Evidence](programs/evidence.json) |
| [arena](arena/coverage.csv) | 3 | 1 | 3,812 | [Evidence](arena/evidence.json) |
| [reorder](reorder/coverage.csv) | 3 | 2 | 3,645 | [Evidence](reorder/evidence.json) |
| [runtime](runtime/coverage.csv) | 2 | 1 | 1,588 | [Evidence](runtime/evidence.json) |

## Replay

Laser test reports must be version 2. Each named entry must be complete
and contain tests. [The report check](oracle/test_report.py) checks
the path list, statuses and totals, including for negative controls.
The native executables have a one-hour timeout.

The default check reruns the clean controls for [the permanent
suite](oracle/mutations.tsv) and checks the [saved negative
reports](oracle/refusals.json.gz). Each focused source contains the
declarations and reached functions in their original order. The
[report keys](oracle/refusals.py) cover the clean and changed source
including the tests and vectors, the original K file, the substitution,
the compiler and Rust pins, host, tool binaries, command, selection
scripts and shared and vendored K. Each report must be complete and
show a real test failure. Missing results run on the focused K source
in batches of at most 40 with two workers. The report lists every reused
key. Both `./check.sh` and `./check.sh resume` can reuse matching results
after interruption. The joined replay, wasm32 and integrated tests
always run again.

The separate [sampled audit](research.md#additional-mutation-audit)
uses kmutate only when the implementation or its vectors change.
Use `--fast 'python3 -B oracle/quick.py engine'` for the engine, or
`--fast 'python3 -B oracle/public_parser.py --quick'` for the parser
imports. Use `--root .` and give `--run` the relevant broader checks
using paths in that copy. For example, a shared engine change can run
the engine replay and then the playback replay with
`--run 'python3 -B oracle/quick.py engine && python3 -B oracle/quick.py engine_animate'`.
Limit each file to `--max 40 --jobs 2` and use separate scratch space
for each copy.
The [update 7 sample](oracle/kmutate-3214567e.tsv) covers the four standalone parser files. The [update 6 sample](oracle/kmutate-335a4d45.tsv) covers the four changed implementation files. The [original sample](oracle/kmutate.tsv) retains the measurements for unchanged files on 2f0700f0.

The timeline and clock tests live beside their implementations in [shared](shared/). Run `laser test shared/test_timeline_rows.lsrk` and `laser test shared/test_clock_rows.lsrk` to test their standalone imports. The joined check runs the same test bodies on three native modes and Node wasm32. An additional [contract check](oracle/contracts.py) verifies that invalid comparator bounds and an empty direct advance call fail at their preconditions on all four modes.

The checker recreates a four-package workspace with the original source trees, package metadata, release profile and pinned libm checksum. Cargo uses `--offline --locked`. The full workspace attempted to fetch an unrelated Git dependency offline. The test runner links the checked K library through generated bindings in the integrated workspace only. The original workspace and stock oracle stay unchanged.

The Rust grammar generator compares 21 public text operations on one million inputs each with both crates linked in the same process. Public result and error representations include signed zeros and round-trip floating point values. The vector codecs canonicalize computed NaNs and compare other numeric bits exactly. Invalid UTF-8 cannot enter a Rust `&str`. A separate K test sends all 128 high bytes followed by a space to seven parsers.

The omission check inserts an early failure in a scratch copy of the generated bindings. It runs the motion suite once with all calls enabled, then disables one module at a time and requires the suite to report that specific failure. It traces the calls made by the original motion tests, then [replays 14 public harnesses](oracle/adapter_probes.py) through the intercepted bindings against the committed answers. A separate [edge probe](oracle/adapter_edges.rs) runs on copies of the original and integrated sources so it can call crate-private methods. The checker rejects missing calls against both [the measured inventory](oracle/required-bindings.txt) and references in the integrated Rust source. It disables every reached binding separately. For the new storage calls it also substitutes wrong answers after K has run and records which original tests detect each change.

The velocity recorder compiles the original engine integration module with a forwarding tracker. It records new, reset, push and estimate in sequence and asks stock Rust for the slope after every operation. The adapter carries a private inline K value across calls. The same library now includes number and time grammar, easing, the math profile, physical springs, UIKit resolution, absolute paths, property values, color, transition shorthand, running transitions, keyframe sampling, step scheduling CSS animation grammar, sparse engine slots, links engine transactions, first-frame releases, animation clocks, timelines and playback. The compiler cannot export Rust const functions. Value::scalar, new and four are runtime calls in the adapter. PlatformFeel constructors and TouchAction methods likewise use runtime bindings. Gesture validation, touch-action masks, CSS, diagnostics and swipe displacement now use K. The host provides atomic storage for the process link flags and calls the user's name or rule lookup on request. K assigns each kept and dropped rule its destination. The spring and UIKit recorders observe public calls from a separate scratch copy of the original cases. The integrated build runs the original tests unchanged. Large vector files use gzip over little-endian records. The checker regenerates and compares the bytes before replay. [Evidence](evidence.json) lists bypassed bodies and the exact commands. Only those bodies have integration evidence.

The three timeline tables have independent opaque word buffers. K stores the full row and retains declaration order through replacement and removal. Named clock origins use sorted key bytes and one pending flag per origin. K moves the name suffix and its associated rows together, then publishes the new count. No allocation request publishes an edit. The adapter retries after extending the backing buffers.

K decides sparse slot expansion, index growth, node removal, changes, frame publication and retirement. The adapter supplies backing memory, applies K edit requests and keeps borrowed Rust views for the Rust API. An ordered index can shift later entries on each insertion. See [research](research.md) for limits and failure logs.

K owns the gesture arena, streams of pointer samples, DSL parser, program validation, reorder session, overlay and displacement requests. Reorder stores its active strings in an owned byte region and copies the live subset when publishing a new layout. The host reserves space, encodes typed inputs, invokes requested viewport callbacks in K order and services engine requests. A dropped Rust facade releases the backing allocation. The portable ABI addresses at most 32 bits of elements per slice. A Rust allocator failure is fatal.

The runtime owns an ordered K binding table. It stages a registration at the unpublished tail, keeps active hold serials and captures with the binding, and compacts on unregister. The arena and reorder session remain separate K owners. The facade lends direct references to those two backing stores and presents the results of engine requests. K decides activation, updates, per-token release, cancellation, lifecycle and commit order. The named records in the frozen design describe logical state. The joined runtime, arena, script and reorder implementations encode that state as words and slices.

## Host boundary

The adapter presents the stock Rust names, typed payloads and borrowed views. K chooses storage requirements, active ranges, edits, publication and retirement. Rust allocates backing buffers, retains shared snapshots, executes requested viewport callbacks and performs atomic link and hold-serial operations. Allocation failure can abort the host. The nine Rust const functions on Value, PlatformFeel and TouchAction are runtime calls through the foreign interface. A Rust caller that evaluates one of them in a const context would need a separate compile-time interface. See [research](research.md) for scope and timings.

## Interface contract

The table follows the pinned crate’s declarations, including inherent methods from separate impl modules. The Rust file is relative to motion/src. Namespaces correspond to source groups. An alias points to the same K operation or type as its source. A field or variant has the same spelling in the K declaration unless shown otherwise. A tuple uses item0, item1 and so on. Variant fields live in the corresponding VariantData record. See [types.lsrk](types.lsrk) for the complete layouts. Owner means the publisher and final releaser. A borrowed view ends at return. Inline results transfer by value. Derived copies, comparisons, hashes and debug views belong to the value holder. User-written trait methods appear with their type. Opaque records stay behind checked construction and lookup.

For a method pass the receiver first. Pass text as validated UTF-8 slices and sequences as checked spans into the named owner. Scalar getters and predicates return the corresponding scalar. Use a status and result for fallible calls. For user callbacks, K requests each argument in source order and consumes one answer at a time. A Rust callback may compute that answer only. Foreign time and process-wide atomic operations cross the same explicit boundary. K decides whether to request, accept, retry or publish.

| Rust source | Public declaration | K counterpart | Owner |
|---|---|---|---|
| animation.rs | `animation` | `animation/animation.lsrk` | static |
| animation.rs | `easing_css ← parse::easing_css` | `motion_animation_parse_easing_css` | rule holder |
| animation.rs | `is_easing ← parse::is_easing` | `motion_animation_parse_is_easing` | rule holder |
| animation.rs | `link ← parse::link` | `motion_animation_parse_link` | rule holder |
| animation.rs | `value_css ← parse::value_css` | `motion_animation_parse_value_css` | rule holder |
| animation.rs | `Role ← parse::Role` | `MotionRole` | rule holder |
| animation.rs | `Slots ← parse::Slots` | `MotionSlots` | rule holder |
| animation.rs | `LONGHANDS ← parse::LONGHANDS` | `MOTION_ANIMATION_PARSE_LONGHANDS` | static |
| animation.rs | `MAX_ANIMATIONS` | `MOTION_ANIMATION_MAX_ANIMATIONS` | static |
| animation.rs | `MAX_KEYFRAMES` | `MOTION_ANIMATION_MAX_KEYFRAMES` | static |
| animation.rs | `MAX_VALUES` | `MOTION_ANIMATION_MAX_VALUES` | static |
| animation.rs | `Direction` | `MotionDirection` | rule holder |
| animation.rs | `Direction::Normal` | `MotionDirection.Normal` | rule holder |
| animation.rs | `Direction::Reverse` | `MotionDirection.Reverse` | rule holder |
| animation.rs | `Direction::Alternate` | `MotionDirection.Alternate` | rule holder |
| animation.rs | `Direction::AlternateReverse` | `MotionDirection.AlternateReverse` | rule holder |
| animation.rs | `FillMode` | `MotionFillMode` | rule holder |
| animation.rs | `FillMode::None` | `MotionFillMode.None` | rule holder |
| animation.rs | `FillMode::Forwards` | `MotionFillMode.Forwards` | rule holder |
| animation.rs | `FillMode::Backwards` | `MotionFillMode.Backwards` | rule holder |
| animation.rs | `FillMode::Both` | `MotionFillMode.Both` | rule holder |
| animation.rs | `Direction::name` | `motion_direction_name` | rule holder |
| animation.rs | `Direction::from_wire` | `motion_direction_from_wire` | rule holder |
| animation.rs | `FillMode::name` | `motion_fill_mode_name` | rule holder |
| animation.rs | `FillMode::from_wire` | `motion_fill_mode_from_wire` | rule holder |
| animation.rs | `Keyframe` | `MotionAnimationKeyframe` | rule holder |
| animation.rs | `Keyframe.{offset, easing, values, dark}` | `MotionAnimationKeyframe.{offset, easing, values, dark}` | rule holder |
| animation.rs | `Keyframe::axis_tags` | `motion_animation_keyframe_axis_tags` | rule holder |
| animation.rs | `Keyframes` | `MotionKeyframes` | rule holder |
| animation.rs | `Keyframes.{0}` | `MotionKeyframes.{item0}` | rule holder |
| animation.rs | `Animation` | `MotionAnimation` | rule holder |
| animation.rs | `Animation.{name, duration, delay, easing, iterations, direction, fill, paused, keyframes}` | `MotionAnimation.{name, duration, delay, easing, iterations, direction, fill, paused, keyframes}` | rule holder |
| animation.rs | `Animations` | `MotionAnimations` | rule holder |
| animation.rs | `Animations.{0}` | `MotionAnimations.{item0}` | rule holder |
| animation.rs | `AnimationError` | `MotionAnimationError` | rule holder |
| animation.rs | `AnimationError::TooMany` | `MotionAnimationError.TooMany` | rule holder |
| animation.rs | `AnimationError::TooManyKeyframes` | `MotionAnimationError.TooManyKeyframes` | rule holder |
| animation.rs | `AnimationError::TooManyValues` | `MotionAnimationError.TooManyValues` | rule holder |
| animation.rs | `AnimationError::Repeated(0)` | `MotionAnimationError.Repeated + MotionAnimationErrorRepeatedData` | rule holder |
| animation.rs | `AnimationError::NonFinite(0)` | `MotionAnimationError.NonFinite + MotionAnimationErrorNonFiniteData` | rule holder |
| animation.rs | `AnimationError::NegativeDuration` | `MotionAnimationError.NegativeDuration` | rule holder |
| animation.rs | `AnimationError::NegativeCount` | `MotionAnimationError.NegativeCount` | rule holder |
| animation.rs | `AnimationError::OffsetOutOfRange` | `MotionAnimationError.OffsetOutOfRange` | rule holder |
| animation.rs | `AnimationError::Unordered` | `MotionAnimationError.Unordered` | rule holder |
| animation.rs | `AnimationError::ValueShape` | `MotionAnimationError.ValueShape` | rule holder |
| animation.rs | `AnimationError::Easing(0)` | `MotionAnimationError.Easing + MotionAnimationErrorEasingData` | rule holder |
| animation.rs | `AnimationError::HalfShadow` | `MotionAnimationError.HalfShadow` | rule holder |
| animation.rs | `AnimationError::DarkWithoutLight(0)` | `MotionAnimationError.DarkWithoutLight + MotionAnimationErrorDarkWithoutLightData` | rule holder |
| animation.rs | `AnimationError::AxesDiffer` | `MotionAnimationError.AxesDiffer` | rule holder |
| animation.rs | `AnimationError::Endless` | `MotionAnimationError.Endless` | rule holder |
| animation.rs | `AnimationError::Display::fmt` | `motion_animation_error_fmt` | rule holder |
| animation.rs | `Animation::Default::default` | `motion_animation_default` | rule holder |
| animation.rs | `Phase` | `MotionPhase` | rule holder |
| animation.rs | `Phase::Before` | `MotionPhase.Before` | rule holder |
| animation.rs | `Phase::Active` | `MotionPhase.Active` | rule holder |
| animation.rs | `Phase::After` | `MotionPhase.After` | rule holder |
| animation.rs | `Keyframes::properties` | `motion_keyframes_properties` | rule holder |
| animation.rs | `Keyframes::validate` | `motion_keyframes_validate` | rule holder |
| animation.rs | `Keyframes::track` | `motion_keyframes_track` | rule holder |
| animation.rs | `Animation::validate` | `motion_animation_validate` | rule holder |
| animation.rs | `Animation::is_finite` | `motion_animation_is_finite` | rule holder |
| animation.rs | `Animation::active_duration` | `motion_animation_active_duration` | rule holder |
| animation.rs | `Animation::end_time` | `motion_animation_end_time` | rule holder |
| animation.rs | `Animation::phase` | `motion_animation_phase` | rule holder |
| animation.rs | `Animation::directed_progress` | `motion_animation_directed_progress` | rule holder |
| animation.rs | `Animation::sample` | `motion_animation_sample` | rule holder |
| animation.rs | `Animation::sample_in` | `motion_animation_sample_in` | rule holder |
| animation.rs | `Animation::value_at` | `motion_animation_value_at` | rule holder |
| animation.rs | `Animations::NONE` | `MOTION_ANIMATIONS_NONE` | static |
| animation.rs | `Animations::validate` | `motion_animations_validate` | rule holder |
| animation.rs | `Animations::is_finite` | `motion_animations_is_finite` | rule holder |
| animation.rs | `Animations::end_time` | `motion_animations_end_time` | rule holder |
| animation.rs | `Animations::validate_ending` | `motion_animations_validate_ending` | rule holder |
| animation.rs | `Animations::properties` | `motion_animations_properties` | rule holder |
| animation/parse.rs | `link` | `motion_animation_parse_link` | rule holder |
| animation/parse.rs | `Animations::parse` | `motion_animations_parse` | rule holder |
| animation/parse.rs | `Animations::resolve` | `motion_animations_resolve` | rule holder |
| animation/parse.rs | `Animations::css` | `motion_animations_css` | rule holder |
| animation/parse.rs | `Animations::css_named` | `motion_animations_css_named` | rule holder |
| animation/parse.rs | `LONGHANDS` | `MOTION_ANIMATION_PARSE_LONGHANDS` | static |
| animation/parse.rs | `Animation::set_longhand` | `motion_animation_set_longhand` | rule holder |
| animation/parse.rs | `Keyframes::parse` | `motion_keyframes_parse` | rule holder |
| animation/parse.rs | `Keyframes::css` | `motion_keyframes_css` | rule holder |
| animation/parse.rs | `value_css` | `motion_animation_parse_value_css` | rule holder |
| animation/parse.rs | `easing_css` | `motion_animation_parse_easing_css` | rule holder |
| animation/parse.rs | `Role` | `MotionRole` | rule holder |
| animation/parse.rs | `Role::Time` | `MotionRole.Time` | rule holder |
| animation/parse.rs | `Role::Easing` | `MotionRole.Easing` | rule holder |
| animation/parse.rs | `Role::Count` | `MotionRole.Count` | rule holder |
| animation/parse.rs | `Role::Direction` | `MotionRole.Direction` | rule holder |
| animation/parse.rs | `Role::Fill` | `MotionRole.Fill` | rule holder |
| animation/parse.rs | `Role::Play` | `MotionRole.Play` | rule holder |
| animation/parse.rs | `Role::Name` | `MotionRole.Name` | rule holder |
| animation/parse.rs | `Slots` | `MotionSlots` | rule holder |
| animation/parse.rs | `Slots::take` | `motion_slots_take` | rule holder |
| animation/parse.rs | `Slots::fill` | `motion_slots_fill` | rule holder |
| animation/parse.rs | `is_easing` | `motion_animation_parse_is_easing` | rule holder |
| animation/parse.rs | `MAX_AXES` | `MOTION_ANIMATION_PARSE_MAX_AXES` | static |
| animation/schedule.rs | `Animation::next_change` | `motion_animation_next_change` | rule holder |
| color.rs | `color` | `paint/color.lsrk` | static |
| color.rs | `parse` | `motion_color_parse` | value holder |
| color.rs | `css` | `motion_color_css` | value holder |
| color/css.rs | `css` | `motion_color_css` | static |
| color/css.rs | `Rgba` | `MotionRgba` | value holder |
| color/css.rs | `Rgba.{r, g, b, a}` | `MotionRgba.{r, g, b, a}` | value holder |
| color/css.rs | `Rgba::BLACK` | `motion_rgba_black` | static |
| color/css.rs | `Rgba::operands` | `motion_rgba_operands` | value holder |
| color/css.rs | `Rgba::serialize` | `motion_rgba_serialize` | value holder |
| color/css.rs | `alpha_text` | `motion_color_css_alpha_text` | value holder |
| color/css.rs | `Parsed` | `MotionParsed` | value holder |
| color/css.rs | `Parsed::Color(0)` | `MotionParsed.Color + MotionParsedColorData` | value holder |
| color/css.rs | `Parsed::Wide(0, 1)` | `MotionParsed.Wide + MotionParsedWideData` | value holder |
| color/css.rs | `Parsed::Current` | `MotionParsed.Current` | value holder |
| color/css.rs | `parse` | `motion_color_css_parse` | value holder |
| color/css.rs | `parse_exact` | `motion_color_css_parse_exact` | value holder |
| color/css.rs | `link_wide` | `motion_color_css_link_wide` | value holder |
| easing.rs | `easing` | `foundation/easing.lsrk` | static |
| easing.rs | `StepPosition` | `MotionStepPosition` | curve holder |
| easing.rs | `StepPosition::JumpStart` | `MotionStepPosition.JumpStart` | curve holder |
| easing.rs | `StepPosition::JumpEnd` | `MotionStepPosition.JumpEnd` | curve holder |
| easing.rs | `StepPosition::JumpNone` | `MotionStepPosition.JumpNone` | curve holder |
| easing.rs | `StepPosition::JumpBoth` | `MotionStepPosition.JumpBoth` | curve holder |
| easing.rs | `StepPosition::ALL` | `MOTION_STEP_POSITION_ALL` | static |
| easing.rs | `StepPosition::from_wire` | `motion_step_position_from_wire` | curve holder |
| easing.rs | `StepPosition::name` | `motion_step_position_name` | curve holder |
| easing.rs | `LinearStop` | `MotionLinearStop` | curve holder |
| easing.rs | `LinearStop.{input, output}` | `MotionLinearStop.{input, output}` | curve holder |
| easing.rs | `MAX_LINEAR_STOPS` | `MOTION_EASING_MAX_LINEAR_STOPS` | static |
| easing.rs | `Easing` | `MotionEasing` | curve holder |
| easing.rs | `Easing::Linear` | `MotionEasing.Linear` | curve holder |
| easing.rs | `Easing::Ease` | `MotionEasing.Ease` | curve holder |
| easing.rs | `Easing::EaseIn` | `MotionEasing.EaseIn` | curve holder |
| easing.rs | `Easing::EaseOut` | `MotionEasing.EaseOut` | curve holder |
| easing.rs | `Easing::EaseInOut` | `MotionEasing.EaseInOut` | curve holder |
| easing.rs | `Easing::CubicBezier(x1, y1, x2, y2)` | `MotionEasing.CubicBezier + MotionEasingCubicBezierData` | curve holder |
| easing.rs | `Easing::Steps(count, position)` | `MotionEasing.Steps + MotionEasingStepsData` | curve holder |
| easing.rs | `Easing::PiecewiseLinear(0)` | `MotionEasing.PiecewiseLinear + MotionEasingPiecewiseLinearData` | curve holder |
| easing.rs | `EasingError` | `MotionEasingError` | curve holder |
| easing.rs | `EasingError::NonFinite` | `MotionEasingError.NonFinite` | curve holder |
| easing.rs | `EasingError::ControlPointOutOfRange` | `MotionEasingError.ControlPointOutOfRange` | curve holder |
| easing.rs | `EasingError::ZeroSteps` | `MotionEasingError.ZeroSteps` | curve holder |
| easing.rs | `EasingError::JumpNoneNeedsTwoSteps` | `MotionEasingError.JumpNoneNeedsTwoSteps` | curve holder |
| easing.rs | `EasingError::TooFewStops` | `MotionEasingError.TooFewStops` | curve holder |
| easing.rs | `EasingError::StopsNotSorted` | `MotionEasingError.StopsNotSorted` | curve holder |
| easing.rs | `EasingError::StopOutOfRange` | `MotionEasingError.StopOutOfRange` | curve holder |
| easing.rs | `EasingError::TooManyStops` | `MotionEasingError.TooManyStops` | curve holder |
| easing.rs | `EasingError::Display::fmt` | `motion_easing_error_fmt` | curve holder |
| easing.rs | `Easing::validate` | `motion_easing_validate` | curve holder |
| easing.rs | `Easing::is_finite` | `motion_easing_is_finite` | curve holder |
| easing.rs | `Easing::css` | `motion_easing_css` | curve holder |
| easing.rs | `Easing::progress` | `motion_easing_progress` | curve holder |
| easing.rs | `Easing::progress_from` | `motion_easing_progress_from` | curve holder |
| engine.rs | `engine` | `engine/engine.lsrk` | static |
| engine.rs | `EngineLinks ← links::EngineLinks` | `MotionEngineLinks` | engine |
| engine.rs | `PlayedCurve ← played::PlayedCurve` | `MotionPlayedCurve` | engine |
| engine.rs | `PlayedTransition ← played::PlayedTransition` | `MotionPlayedTransition` | engine |
| engine.rs | `TransitionEnds ← played::TransitionEnds` | `MotionTransitionEnds` | engine |
| engine.rs | `AnimationPlay ← animate::AnimationPlay` | `MotionAnimationPlay` | engine |
| engine.rs | `HoldEnd ← hold::HoldEnd` | `MotionHoldEnd` | engine |
| engine.rs | `HoldStart ← hold::HoldStart` | `MotionHoldStart` | engine |
| engine.rs | `HoldToken ← hold::HoldToken` | `MotionHoldToken` | engine |
| engine.rs | `TransformHold ← hold::TransformHold` | `MotionTransformHold` | engine |
| engine.rs | `NamedTimeline ← timeline::NamedTimeline` | `MotionNamedTimeline` | engine |
| engine.rs | `LayoutCause` | `MotionLayoutCause` | engine |
| engine.rs | `LayoutCause::Application` | `MotionLayoutCause.Application` | engine |
| engine.rs | `LayoutCause::Environment` | `MotionLayoutCause.Environment` | engine |
| engine.rs | `Change` | `MotionChange` | engine |
| engine.rs | `Change.{node, property, value, velocity}` | `MotionChange.{node, property, value, velocity}` | engine |
| engine.rs | `Presentation` | `MotionPresentation` | engine |
| engine.rs | `Presentation.{node, property, value}` | `MotionPresentation.{node, property, value}` | engine |
| engine.rs | `EngineError` | `MotionEngineError` | engine |
| engine.rs | `EngineError::ClockWentBackwards` | `MotionEngineError.ClockWentBackwards` | engine |
| engine.rs | `EngineError::NonFinite` | `MotionEngineError.NonFinite` | engine |
| engine.rs | `EngineError::InvalidValueShape` | `MotionEngineError.InvalidValueShape` | engine |
| engine.rs | `EngineError::HoldSerialExhausted` | `MotionEngineError.HoldSerialExhausted` | engine |
| engine.rs | `EngineError::Transition(0)` | `MotionEngineError.Transition + MotionEngineErrorTransitionData` | engine |
| engine.rs | `EngineError::InvalidAnimation` | `MotionEngineError.InvalidAnimation` | engine |
| engine.rs | `SpringDescriptor` | `MotionSpringDescriptor` | engine |
| engine.rs | `SpringDescriptor.{start, from, target, velocity, config}` | `MotionSpringDescriptor.{start, origin, target, velocity, config}` | engine |
| engine.rs | `SpringFrames` | `MotionSpringFrames` | engine |
| engine.rs | `SpringFrames.{node, property, start, duration, values}` | `MotionSpringFrames.{node, property, start, duration, values}` | engine |
| engine.rs | `Engine` | `MotionEngine` | engine |
| engine.rs | `Engine::new` | `motion_engine_new` | engine |
| engine.rs | `Engine::now` | `motion_engine_now` | engine |
| engine.rs | `Engine::trim` | `motion_engine_trim` | engine |
| engine.rs | `Engine::has_spring_transition` | `motion_engine_has_spring_transition` | engine |
| engine.rs | `Engine::set_transitions` | `motion_engine_set_transitions` | engine |
| engine.rs | `Engine::set_layout_transition` | `motion_engine_set_layout_transition` | engine |
| engine.rs | `Engine::at_rest` | `motion_engine_at_rest` | engine |
| engine.rs | `Engine::remove` | `motion_engine_remove` | engine |
| engine.rs | `Engine::remove_property` | `motion_engine_remove_property` | engine |
| engine.rs | `Engine::is_active` | `motion_engine_is_active` | engine |
| engine.rs | `Engine::set_still` | `motion_engine_set_still` | engine |
| engine.rs | `Engine::is_still` | `motion_engine_is_still` | engine |
| engine.rs | `Engine::set_visible` | `motion_engine_set_visible` | engine |
| engine.rs | `Engine::is_visible` | `motion_engine_is_visible` | engine |
| engine.rs | `Engine::observe` | `motion_engine_observe` | engine |
| engine.rs | `Engine::observe_with_cause` | `motion_engine_observe_with_cause` | engine |
| engine.rs | `Engine::observe_settled` | `motion_engine_observe_settled` | engine |
| engine.rs | `Engine::snap` | `motion_engine_snap` | engine |
| engine.rs | `Engine::advance` | `motion_engine_advance` | engine |
| engine.rs | `Engine::frame` | `motion_engine_frame` | engine |
| engine.rs | `Engine::spring_descriptor` | `motion_engine_spring_descriptor` | engine |
| engine.rs | `Engine::spring_frames` | `motion_engine_spring_frames` | engine |
| engine.rs | `Engine::value` | `motion_engine_value` | engine |
| engine.rs | `Engine::sampled_value` | `motion_engine_sampled_value` | engine |
| engine.rs | `Engine::target` | `motion_engine_target` | engine |
| engine.rs | `Engine::quiescent` | `motion_engine_quiescent` | engine |
| engine.rs | `Engine::spatial` | `motion_engine_spatial` | engine |
| engine.rs | `Engine::settle_time` | `motion_engine_settle_time` | engine |
| engine/animate.rs | `AnimationPlay` | `MotionAnimationPlay` | engine |
| engine/animate.rs | `AnimationPlay.{animation, start, hold, dark, pending}` | `MotionAnimationPlay.{animation, start, hold, dark, pending}` | engine |
| engine/animate.rs | `AnimationPlay::local` | `motion_animation_play_local` | engine |
| engine/animate.rs | `AnimationPlay::end_at` | `motion_animation_play_end_at` | engine |
| engine/animate.rs | `Engine::set_animations` | `motion_engine_set_animations` | engine |
| engine/animate.rs | `Engine::animation_plays` | `motion_engine_animation_plays` | engine |
| engine/animate.rs | `Engine::animated_nodes` | `motion_engine_animated_nodes` | engine |
| engine/animate.rs | `Engine::set_lowered` | `motion_engine_set_lowered` | engine |
| engine/animate.rs | `Engine::set_lowered_properties` | `motion_engine_set_lowered_properties` | engine |
| engine/animate.rs | `Engine::is_lowered` | `motion_engine_is_lowered` | engine |
| engine/animate.rs | `Engine::node_sampled` | `motion_engine_node_sampled` | engine |
| engine/animate.rs | `Engine::lowered_for` | `motion_engine_lowered_for` | engine |
| engine/animate.rs | `Engine::set_node_sampled` | `motion_engine_set_node_sampled` | engine |
| engine/animate.rs | `Engine::animated` | `motion_engine_animated` | engine |
| engine/animate.rs | `Engine::play_exit` | `motion_engine_play_exit` | engine |
| engine/animate.rs | `Engine::set_dark` | `motion_engine_set_dark` | engine |
| engine/animate.rs | `Engine::set_node_dark` | `motion_engine_set_node_dark` | engine |
| engine/clock.rs | `Engine::set_animation_clock` | `motion_engine_set_animation_clock` | engine |
| engine/clock.rs | `Engine::animation_clock` | `motion_engine_animation_clock` | engine |
| engine/clock.rs | `Engine::hold_clock_joins` | `motion_engine_hold_clock_joins` | engine |
| engine/clock.rs | `Engine::join_clocks` | `motion_engine_join_clocks` | engine |
| engine/first_frame.rs | `Engine::sample_time` | `motion_engine_sample_time` | engine |
| engine/first_frame.rs | `Engine::starts_on_frame` | `motion_engine_starts_on_frame` | engine |
| engine/first_frame.rs | `Engine::set_start_on_frame` | `motion_engine_set_start_on_frame` | engine |
| engine/first_frame.rs | `Engine::present_frame` | `motion_engine_present_frame` | engine |
| engine/first_frame.rs | `Engine::curve_start` | `motion_engine_curve_start` | engine |
| engine/first_frame.rs | `Engine::exit_end` | `motion_engine_exit_end` | engine |
| engine/hold.rs | `HoldToken` | `MotionHoldToken` | engine |
| engine/hold.rs | `HoldToken::node` | `motion_hold_token_node` | engine |
| engine/hold.rs | `HoldToken::property` | `motion_hold_token_property` | engine |
| engine/hold.rs | `HoldToken::serial` | `motion_hold_token_serial` | engine |
| engine/hold.rs | `HoldStart` | `MotionHoldStart` | engine |
| engine/hold.rs | `HoldStart.{token, value}` | `MotionHoldStart.{token, value}` | engine |
| engine/hold.rs | `TransformHold` | `MotionTransformHold` | engine |
| engine/hold.rs | `TransformHold::translate` | `motion_transform_hold_translate` | engine |
| engine/hold.rs | `TransformHold::scale` | `motion_transform_hold_scale` | engine |
| engine/hold.rs | `HoldEnd` | `MotionHoldEnd` | engine |
| engine/hold.rs | `HoldEnd::Release(velocity)` | `MotionHoldEnd.Release + MotionHoldEndReleaseData` | engine |
| engine/hold.rs | `HoldEnd::Cancel` | `MotionHoldEnd.Cancel` | engine |
| engine/hold.rs | `Engine::begin_transform_hold` | `motion_engine_begin_transform_hold` | engine |
| engine/hold.rs | `Engine::update_transform_hold` | `motion_engine_update_transform_hold` | engine |
| engine/hold.rs | `Engine::begin_hold` | `motion_engine_begin_hold` | engine |
| engine/hold.rs | `Engine::has_hold` | `motion_engine_has_hold` | engine |
| engine/hold.rs | `Engine::owns_return` | `motion_engine_owns_return` | engine |
| engine/hold.rs | `Engine::is_held` | `motion_engine_is_held` | engine |
| engine/hold.rs | `Engine::update_hold` | `motion_engine_update_hold` | engine |
| engine/hold.rs | `Engine::hold_velocity` | `motion_engine_hold_velocity` | engine |
| engine/hold.rs | `Engine::track_hold` | `motion_engine_track_hold` | engine |
| engine/hold.rs | `Engine::end_hold` | `motion_engine_end_hold` | engine |
| engine/hold.rs | `Engine::end_hold_with_fallback` | `motion_engine_end_hold_with_fallback` | engine |
| engine/links.rs | `EngineLinks` | `MotionEngineLinks` | engine |
| engine/links.rs | `EngineLinks::ALL` | `MOTION_ENGINE_LINKS_ALL` | static |
| engine/links.rs | `EngineLinks::SETTLE` | `MOTION_ENGINE_LINKS_SETTLE` | static |
| engine/links.rs | `EngineLinks::Debug::fmt` | `motion_engine_links_fmt` | engine |
| engine/links.rs | `Engine::linked` | `motion_engine_linked` | engine |
| engine/links.rs | `Engine::Default::default` | `motion_engine_default` | engine |
| engine/path.rs | `Engine::observe_path` | `motion_engine_observe_path` | engine |
| engine/path.rs | `Engine::path_ends` | `motion_engine_path_ends` | engine |
| engine/path.rs | `Engine::presented_path` | `motion_engine_presented_path` | engine |
| engine/played.rs | `PlayedTransition` | `MotionPlayedTransition` | engine |
| engine/played.rs | `PlayedTransition.{from, to, start, curve}` | `MotionPlayedTransition.{origin, to, start, curve}` | engine |
| engine/played.rs | `TransitionEnds` | `MotionTransitionEnds` | engine |
| engine/played.rs | `TransitionEnds.{from, to, start, waits}` | `MotionTransitionEnds.{origin, to, start, waits}` | engine |
| engine/played.rs | `PlayedCurve` | `MotionPlayedCurve` | engine |
| engine/played.rs | `PlayedCurve::Easing(easing, duration)` | `MotionPlayedCurve.Easing + MotionPlayedCurveEasingData` | engine |
| engine/played.rs | `PlayedCurve::Frames(duration, values)` | `MotionPlayedCurve.Frames + MotionPlayedCurveFramesData` | engine |
| engine/played.rs | `Engine::is_played` | `motion_engine_is_played` | engine |
| engine/played.rs | `Engine::running_transitions` | `motion_engine_running_transitions` | engine |
| engine/played.rs | `Engine::played_transitions` | `motion_engine_played_transitions` | engine |
| engine/played.rs | `Engine::reclaim_transition` | `motion_engine_reclaim_transition` | engine |
| engine/played.rs | `Engine::transition_ends` | `motion_engine_transition_ends` | engine |
| engine/played.rs | `Engine::transition` | `motion_engine_transition` | engine |
| engine/played.rs | `Engine::play_transition` | `motion_engine_play_transition` | engine |
| engine/played.rs | `Engine::reclaim_played` | `motion_engine_reclaim_played` | engine |
| engine/played.rs | `Engine::played_path` | `motion_engine_played_path` | engine |
| engine/schedule.rs | `Engine::next_change` | `motion_engine_next_change` | engine |
| engine/timeline.rs | `NamedTimeline` | `MotionNamedTimeline` | engine |
| engine/timeline.rs | `NamedTimeline::Source(0)` | `MotionNamedTimeline.Source + MotionNamedTimelineSourceData` | engine |
| engine/timeline.rs | `NamedTimeline::Scroll(scroller, x)` | `MotionNamedTimeline.Scroll + MotionNamedTimelineScrollData` | engine |
| engine/timeline.rs | `NamedTimeline::Inactive` | `MotionNamedTimeline.Inactive` | engine |
| engine/timeline.rs | `NamedTimeline::Missing` | `MotionNamedTimeline.Missing` | engine |
| engine/timeline.rs | `Engine::set_drag_timeline` | `motion_engine_set_drag_timeline` | engine |
| engine/timeline.rs | `Engine::set_scroll_offset` | `motion_engine_set_scroll_offset` | engine |
| engine/timeline.rs | `Engine::set_animation_timeline` | `motion_engine_set_animation_timeline` | engine |
| engine/timeline.rs | `Engine::timeline_bound` | `motion_engine_timeline_bound` | engine |
| gesture/arena/mod.rs | `arena` | `arena/gesture_arena_mod.lsrk` | static |
| gesture/arena/mod.rs | `GestureArena` | `MotionGestureArena` | arena |
| gesture/arena/mod.rs | `GestureArena::new` | `motion_gesture_arena_new` | arena |
| gesture/arena/mod.rs | `GestureArena::register` | `motion_gesture_arena_register` | arena |
| gesture/arena/mod.rs | `GestureArena::unregister` | `motion_gesture_arena_unregister` | arena |
| gesture/arena/mod.rs | `GestureArena::add_relation` | `motion_gesture_arena_add_relation` | arena |
| gesture/arena/mod.rs | `GestureArena::active_contact_count` | `motion_gesture_arena_active_contact_count` | arena |
| gesture/arena/mod.rs | `GestureArena::is_active` | `motion_gesture_arena_is_active` | arena |
| gesture/arena/mod.rs | `GestureArena::now` | `motion_gesture_arena_now` | arena |
| gesture/arena/mod.rs | `GestureArena::next_deadline` | `motion_gesture_arena_next_deadline` | arena |
| gesture/arena/mod.rs | `GestureArena::scroll_arbitration` | `motion_gesture_arena_scroll_arbitration` | arena |
| gesture/arena/mod.rs | `GestureArena::touch_action_for_node` | `motion_gesture_arena_touch_action_for_node` | arena |
| gesture/arena/mod.rs | `GestureArena::set_node_enabled` | `motion_gesture_arena_set_node_enabled` | arena |
| gesture/arena/mod.rs | `GestureArena::detach_node` | `motion_gesture_arena_detach_node` | arena |
| gesture/arena/mod.rs | `GestureArena::interrupt_all` | `motion_gesture_arena_interrupt_all` | arena |
| gesture/arena/mod.rs | `GestureArena::advance` | `motion_gesture_arena_advance` | arena |
| gesture/arena/step.rs | `GestureArena::step_down` | `motion_gesture_arena_step_down` | arena |
| gesture/arena/step.rs | `GestureArena::step` | `motion_gesture_arena_step` | arena |
| gesture/commit.rs | `commit` | `programs/gesture_commit.lsrk` | static |
| gesture/commit.rs | `COMMIT_WIRE_SWIPE_RIGHT` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_SWIPE_RIGHT` | static |
| gesture/commit.rs | `COMMIT_WIRE_SWIPE_LEFT` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_SWIPE_LEFT` | static |
| gesture/commit.rs | `COMMIT_WIRE_DETENT_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_DETENT_RELEASE` | static |
| gesture/commit.rs | `COMMIT_WIRE_HEIGHT_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_HEIGHT_RELEASE` | static |
| gesture/commit.rs | `COMMIT_WIRE_TRANSFORM_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_TRANSFORM_RELEASE` | static |
| gesture/commit.rs | `COMMIT_WIRE_DOUBLE_TAP` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_DOUBLE_TAP` | static |
| gesture/commit.rs | `COMMIT_WIRE_LONG_PRESS` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_LONG_PRESS` | static |
| gesture/commit.rs | `COMMIT_WIRE_PAN_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_PAN_RELEASE` | static |
| gesture/commit.rs | `COMMIT_WIRE_REORDER_DROP` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_REORDER_DROP` | static |
| gesture/commit.rs | `REORDER_DROP_MAX_PAYLOAD_BYTES` | `MOTION_GESTURE_COMMIT_REORDER_DROP_MAX_PAYLOAD_BYTES` | static |
| gesture/commit.rs | `ReorderDropCommit` | `MotionReorderDropCommit` | program holder |
| gesture/commit.rs | `ReorderDropCommit.{item_key, before_key, from_list_id, to_list_id}` | `MotionReorderDropCommit.{item_key, before_key, from_list_id, to_list_id}` | program holder |
| gesture/commit.rs | `GestureCommitKind` | `MotionGestureCommitKind` | program holder |
| gesture/commit.rs | `GestureCommitKind::SwipeRight` | `MotionGestureCommitKind.SwipeRight` | program holder |
| gesture/commit.rs | `GestureCommitKind::SwipeLeft` | `MotionGestureCommitKind.SwipeLeft` | program holder |
| gesture/commit.rs | `GestureCommitKind::DetentRelease(target, velocity)` | `MotionGestureCommitKind.DetentRelease + MotionGestureCommitKindDetentReleaseData` | program holder |
| gesture/commit.rs | `GestureCommitKind::HeightRelease(height, velocity)` | `MotionGestureCommitKind.HeightRelease + MotionGestureCommitKindHeightReleaseData` | program holder |
| gesture/commit.rs | `GestureCommitKind::TransformRelease(x, y, scale, vx, vy, vscale)` | `MotionGestureCommitKind.TransformRelease + MotionGestureCommitKindTransformReleaseData` | program holder |
| gesture/commit.rs | `GestureCommitKind::DoubleTap` | `MotionGestureCommitKind.DoubleTap` | program holder |
| gesture/commit.rs | `GestureCommitKind::LongPress` | `MotionGestureCommitKind.LongPress` | program holder |
| gesture/commit.rs | `GestureCommitKind::PanRelease(vx, vy)` | `MotionGestureCommitKind.PanRelease + MotionGestureCommitKindPanReleaseData` | program holder |
| gesture/commit.rs | `GestureCommitKind::ReorderDrop(0)` | `MotionGestureCommitKind.ReorderDrop + MotionGestureCommitKindReorderDropData` | program holder |
| gesture/commit.rs | `GestureCommit` | `MotionGestureCommit` | program holder |
| gesture/commit.rs | `GestureCommit.{node, kind}` | `MotionGestureCommit.{node, kind}` | program holder |
| gesture/commit.rs | `GestureCommit::wire_id` | `motion_gesture_commit_wire_id` | program holder |
| gesture/commit.rs | `GestureCommit::format_payload` | `motion_gesture_commit_format_payload` | program holder |
| gesture/commit.rs | `GestureCommit::is_valid` | `motion_gesture_commit_is_valid` | program holder |
| gesture/commit.rs | `GestureCommitKind::wire_id` | `motion_gesture_commit_kind_wire_id` | program holder |
| gesture/commit.rs | `GestureCommitKind::format_payload` | `motion_gesture_commit_kind_format_payload` | program holder |
| gesture/commit.rs | `GestureCommitKind::is_valid` | `motion_gesture_commit_kind_is_valid` | program holder |
| gesture/commit.rs | `format_reorder_drop_payload` | `motion_gesture_commit_format_reorder_drop_payload` | program holder |
| gesture/dsl.rs | `dsl` | `programs/gesture_dsl.lsrk` | static |
| gesture/dsl.rs | `GestureClause` | `MotionGestureClause` | program holder |
| gesture/dsl.rs | `GestureClause::Program(0)` | `MotionGestureClause.Program + MotionGestureClauseProgramData` | program holder |
| gesture/dsl.rs | `GestureClause::Recognizer(spec, scroll)` | `MotionGestureClause.Recognizer + MotionGestureClauseRecognizerData` | program holder |
| gesture/dsl.rs | `DslRelation` | `MotionDslRelation` | program holder |
| gesture/dsl.rs | `DslRelation::Simultaneous(0, 1)` | `MotionDslRelation.Simultaneous + MotionDslRelationSimultaneousData` | program holder |
| gesture/dsl.rs | `DslRelation::Exclusive(winner, loser)` | `MotionDslRelation.Exclusive + MotionDslRelationExclusiveData` | program holder |
| gesture/dsl.rs | `DslRelation::Sequence(first, second, mode)` | `MotionDslRelation.Sequence + MotionDslRelationSequenceData` | program holder |
| gesture/dsl.rs | `DslRelation::RequireFailure(waiter, dependency)` | `MotionDslRelation.RequireFailure + MotionDslRelationRequireFailureData` | program holder |
| gesture/dsl.rs | `GestureDsl` | `MotionGestureDsl` | program holder |
| gesture/dsl.rs | `GestureDsl.{clauses, relations}` | `MotionGestureDsl.{clauses, relations}` | program holder |
| gesture/dsl.rs | `parse_gesture_dsl` | `motion_gesture_dsl_parse_gesture_dsl` | program holder |
| gesture/mod.rs | `gesture` | `programs/gesture_mod.lsrk` | static |
| gesture/mod.rs | `GestureArena ← arena::GestureArena` | `MotionGestureArena` | arena |
| gesture/mod.rs | `format_reorder_drop_payload ← commit::format_reorder_drop_payload` | `motion_gesture_commit_format_reorder_drop_payload` | program holder |
| gesture/mod.rs | `GestureCommit ← commit::GestureCommit` | `MotionGestureCommit` | program holder |
| gesture/mod.rs | `GestureCommitKind ← commit::GestureCommitKind` | `MotionGestureCommitKind` | program holder |
| gesture/mod.rs | `ReorderDropCommit ← commit::ReorderDropCommit` | `MotionReorderDropCommit` | program holder |
| gesture/mod.rs | `COMMIT_WIRE_DETENT_RELEASE ← commit::COMMIT_WIRE_DETENT_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_DETENT_RELEASE` | static |
| gesture/mod.rs | `COMMIT_WIRE_DOUBLE_TAP ← commit::COMMIT_WIRE_DOUBLE_TAP` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_DOUBLE_TAP` | static |
| gesture/mod.rs | `COMMIT_WIRE_HEIGHT_RELEASE ← commit::COMMIT_WIRE_HEIGHT_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_HEIGHT_RELEASE` | static |
| gesture/mod.rs | `COMMIT_WIRE_LONG_PRESS ← commit::COMMIT_WIRE_LONG_PRESS` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_LONG_PRESS` | static |
| gesture/mod.rs | `COMMIT_WIRE_PAN_RELEASE ← commit::COMMIT_WIRE_PAN_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_PAN_RELEASE` | static |
| gesture/mod.rs | `COMMIT_WIRE_REORDER_DROP ← commit::COMMIT_WIRE_REORDER_DROP` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_REORDER_DROP` | static |
| gesture/mod.rs | `COMMIT_WIRE_SWIPE_LEFT ← commit::COMMIT_WIRE_SWIPE_LEFT` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_SWIPE_LEFT` | static |
| gesture/mod.rs | `COMMIT_WIRE_SWIPE_RIGHT ← commit::COMMIT_WIRE_SWIPE_RIGHT` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_SWIPE_RIGHT` | static |
| gesture/mod.rs | `COMMIT_WIRE_TRANSFORM_RELEASE ← commit::COMMIT_WIRE_TRANSFORM_RELEASE` | `MOTION_GESTURE_COMMIT_COMMIT_WIRE_TRANSFORM_RELEASE` | static |
| gesture/mod.rs | `REORDER_DROP_MAX_PAYLOAD_BYTES ← commit::REORDER_DROP_MAX_PAYLOAD_BYTES` | `MOTION_GESTURE_COMMIT_REORDER_DROP_MAX_PAYLOAD_BYTES` | static |
| gesture/mod.rs | `parse_gesture_dsl ← dsl::parse_gesture_dsl` | `motion_gesture_dsl_parse_gesture_dsl` | program holder |
| gesture/mod.rs | `DslRelation ← dsl::DslRelation` | `MotionDslRelation` | program holder |
| gesture/mod.rs | `GestureClause ← dsl::GestureClause` | `MotionGestureClause` | program holder |
| gesture/mod.rs | `GestureDsl ← dsl::GestureDsl` | `MotionGestureDsl` | program holder |
| gesture/mod.rs | `rubber_band ← program::rubber_band` | `motion_gesture_program_rubber_band` | program holder |
| gesture/mod.rs | `rubber_band_inv ← program::rubber_band_inv` | `motion_gesture_program_rubber_band_inv` | program holder |
| gesture/mod.rs | `scale_rubber_band ← program::scale_rubber_band` | `motion_gesture_program_scale_rubber_band` | program holder |
| gesture/mod.rs | `scale_rubber_band_inv ← program::scale_rubber_band_inv` | `motion_gesture_program_scale_rubber_band_inv` | program holder |
| gesture/mod.rs | `CommitDirection ← program::CommitDirection` | `MotionCommitDirection` | program holder |
| gesture/mod.rs | `CompanionBinding ← program::CompanionBinding` | `MotionCompanionBinding` | program holder |
| gesture/mod.rs | `CrossingDirection ← program::CrossingDirection` | `MotionCrossingDirection` | program holder |
| gesture/mod.rs | `GestureProgram ← program::GestureProgram` | `MotionGestureProgram` | program holder |
| gesture/mod.rs | `GestureProgramEvent ← program::GestureProgramEvent` | `MotionGestureProgramEvent` | program holder |
| gesture/mod.rs | `HapticCue ← program::HapticCue` | `MotionHapticCue` | program holder |
| gesture/mod.rs | `HapticKind ← program::HapticKind` | `MotionHapticKind` | program holder |
| gesture/mod.rs | `HapticThreshold ← program::HapticThreshold` | `MotionHapticThreshold` | program holder |
| gesture/mod.rs | `InputChannel ← program::InputChannel` | `MotionInputChannel` | program holder |
| gesture/mod.rs | `RangeMap ← program::RangeMap` | `MotionRangeMap` | program holder |
| gesture/mod.rs | `ReleaseRule ← program::ReleaseRule` | `MotionReleaseRule` | program holder |
| gesture/mod.rs | `SingleProgram ← program::SingleProgram` | `MotionSingleProgram` | program holder |
| gesture/mod.rs | `TransferBounds ← program::TransferBounds` | `MotionTransferBounds` | program holder |
| gesture/mod.rs | `TransformProgram ← program::TransformProgram` | `MotionTransformProgram` | program holder |
| gesture/mod.rs | `AutoScrollHint ← reorder::AutoScrollHint` | `MotionAutoScrollHint` | reorder session |
| gesture/mod.rs | `LiftedVisual ← reorder::LiftedVisual` | `MotionLiftedVisual` | reorder session |
| gesture/mod.rs | `ReorderAvailableActions ← reorder::ReorderAvailableActions` | `MotionReorderAvailableActions` | reorder session |
| gesture/mod.rs | `ReorderHandleDesc ← reorder::ReorderHandleDesc` | `MotionReorderHandleDesc` | reorder session |
| gesture/mod.rs | `ReorderKeyDir ← reorder::ReorderKeyDir` | `MotionReorderKeyDir` | reorder session |
| gesture/mod.rs | `ReorderListDesc ← reorder::ReorderListDesc` | `MotionReorderListDesc` | reorder session |
| gesture/mod.rs | `ReorderPhase ← reorder::ReorderPhase` | `MotionReorderPhase` | reorder session |
| gesture/mod.rs | `ReorderSession ← reorder::ReorderSession` | `MotionReorderSession` | reorder session |
| gesture/mod.rs | `ReorderSlot ← reorder::ReorderSlot` | `MotionReorderSlot` | reorder session |
| gesture/mod.rs | `ReorderStepAction ← reorder::ReorderStepAction` | `MotionReorderStepAction` | reorder session |
| gesture/mod.rs | `REORDER_AUTOSCROLL_BAND ← reorder::REORDER_AUTOSCROLL_BAND` | `MOTION_GESTURE_REORDER_REORDER_AUTOSCROLL_BAND` | static |
| gesture/mod.rs | `REORDER_AUTOSCROLL_MAX_DT ← reorder::REORDER_AUTOSCROLL_MAX_DT` | `MOTION_GESTURE_REORDER_REORDER_AUTOSCROLL_MAX_DT` | static |
| gesture/mod.rs | `REORDER_AUTOSCROLL_SPEED ← reorder::REORDER_AUTOSCROLL_SPEED` | `MOTION_GESTURE_REORDER_REORDER_AUTOSCROLL_SPEED` | static |
| gesture/mod.rs | `REORDER_HEIGHT_NOISE ← reorder::REORDER_HEIGHT_NOISE` | `MOTION_GESTURE_REORDER_REORDER_HEIGHT_NOISE` | static |
| gesture/mod.rs | `REORDER_HOLD_TIMEOUT_S ← reorder::REORDER_HOLD_TIMEOUT_S` | `MOTION_GESTURE_REORDER_REORDER_HOLD_TIMEOUT_S` | static |
| gesture/mod.rs | `REORDER_LIFT_SCALE ← reorder::REORDER_LIFT_SCALE` | `MOTION_GESTURE_REORDER_REORDER_LIFT_SCALE` | static |
| gesture/mod.rs | `REORDER_OFFSET_NODE_BIT ← reorder::REORDER_OFFSET_NODE_BIT` | `MOTION_GESTURE_REORDER_REORDER_OFFSET_NODE_BIT` | static |
| gesture/mod.rs | `REORDER_OVERLAY_NODE ← reorder::REORDER_OVERLAY_NODE` | `MOTION_GESTURE_REORDER_REORDER_OVERLAY_NODE` | static |
| gesture/mod.rs | `REORDER_SLOP_MIN ← reorder::REORDER_SLOP_MIN` | `MOTION_GESTURE_REORDER_REORDER_SLOP_MIN` | static |
| gesture/mod.rs | `GestureRuntime ← runtime::GestureRuntime` | `MotionGestureRuntime` | runtime |
| gesture/mod.rs | `GestureScript ← script::GestureScript` | `MotionGestureScript` | arena |
| gesture/mod.rs | `ScriptAction ← script::ScriptAction` | `MotionScriptAction` | arena |
| gesture/mod.rs | `EdgeDistances ← types::EdgeDistances` | `MotionEdgeDistances` | program holder |
| gesture/mod.rs | `EdgeYield ← types::EdgeYield` | `MotionEdgeYield` | program holder |
| gesture/mod.rs | `GestureError ← types::GestureError` | `MotionGestureError` | program holder |
| gesture/mod.rs | `GestureEvent ← types::GestureEvent` | `MotionGestureEvent` | program holder |
| gesture/mod.rs | `GestureEventKind ← types::GestureEventKind` | `MotionGestureEventKind` | program holder |
| gesture/mod.rs | `GestureId ← types::GestureId` | `MotionGestureId` | program holder |
| gesture/mod.rs | `GesturePayload ← types::GesturePayload` | `MotionGesturePayload` | program holder |
| gesture/mod.rs | `GestureSpec ← types::GestureSpec` | `MotionGestureSpec` | program holder |
| gesture/mod.rs | `PanAxes ← types::PanAxes` | `MotionPanAxes` | program holder |
| gesture/mod.rs | `PlatformFeel ← types::PlatformFeel` | `MotionPlatformFeel` | program holder |
| gesture/mod.rs | `PointerPhase ← types::PointerPhase` | `MotionPointerPhase` | program holder |
| gesture/mod.rs | `PointerSample ← types::PointerSample` | `MotionPointerSample` | program holder |
| gesture/mod.rs | `ProgramId ← types::ProgramId` | `MotionProgramId` | program holder |
| gesture/mod.rs | `Relation ← types::Relation` | `MotionRelation` | program holder |
| gesture/mod.rs | `ScrollAxes ← types::ScrollAxes` | `MotionScrollAxes` | program holder |
| gesture/mod.rs | `ScrollDecision ← types::ScrollDecision` | `MotionScrollDecision` | program holder |
| gesture/mod.rs | `ScrollPolicy ← types::ScrollPolicy` | `MotionScrollPolicy` | program holder |
| gesture/mod.rs | `SequenceMode ← types::SequenceMode` | `MotionSequenceMode` | program holder |
| gesture/mod.rs | `TouchAction ← types::TouchAction` | `MotionTouchAction` | program holder |
| gesture/mod.rs | `MAX_COMBINATOR_DEPTH ← types::MAX_COMBINATOR_DEPTH` | `MOTION_GESTURE_TYPES_MAX_COMBINATOR_DEPTH` | static |
| gesture/mod.rs | `MAX_COMPANIONS ← types::MAX_COMPANIONS` | `MOTION_GESTURE_TYPES_MAX_COMPANIONS` | static |
| gesture/mod.rs | `MAX_CONTACTS ← types::MAX_CONTACTS` | `MOTION_GESTURE_TYPES_MAX_CONTACTS` | static |
| gesture/mod.rs | `MAX_DETENTS ← types::MAX_DETENTS` | `MOTION_GESTURE_TYPES_MAX_DETENTS` | static |
| gesture/mod.rs | `MAX_HAPTIC_THRESHOLDS ← types::MAX_HAPTIC_THRESHOLDS` | `MOTION_GESTURE_TYPES_MAX_HAPTIC_THRESHOLDS` | static |
| gesture/mod.rs | `MAX_RECOGNIZERS ← types::MAX_RECOGNIZERS` | `MOTION_GESTURE_TYPES_MAX_RECOGNIZERS` | static |
| gesture/mod.rs | `MAX_RELEASE_VELOCITY ← types::MAX_RELEASE_VELOCITY` | `MOTION_GESTURE_TYPES_MAX_RELEASE_VELOCITY` | static |
| gesture/mod.rs | `MIN_PINCH_SPAN ← types::MIN_PINCH_SPAN` | `MOTION_GESTURE_TYPES_MIN_PINCH_SPAN` | static |
| gesture/mod.rs | `MIN_RESISTANCE ← types::MIN_RESISTANCE` | `MOTION_GESTURE_TYPES_MIN_RESISTANCE` | static |
| gesture/mod.rs | `SWIPE_KNEE` | `MOTION_GESTURE_SWIPE_KNEE` | static |
| gesture/mod.rs | `SWIPE_RESISTANCE` | `MOTION_GESTURE_SWIPE_RESISTANCE` | static |
| gesture/mod.rs | `SWIPE_EDGE` | `MOTION_GESTURE_SWIPE_EDGE` | static |
| gesture/mod.rs | `SLOP` | `MOTION_GESTURE_SLOP` | static |
| gesture/mod.rs | `CONSTANTS` | `motion_gesture_constants` | static |
| gesture/mod.rs | `swipe_displacement` | `motion_gesture_swipe_displacement` | program holder |
| gesture/program.rs | `program` | `programs/gesture_program.lsrk` | static |
| gesture/program.rs | `rubber_band` | `motion_gesture_program_rubber_band` | program holder |
| gesture/program.rs | `rubber_band_inv` | `motion_gesture_program_rubber_band_inv` | program holder |
| gesture/program.rs | `scale_rubber_band` | `motion_gesture_program_scale_rubber_band` | program holder |
| gesture/program.rs | `scale_rubber_band_inv` | `motion_gesture_program_scale_rubber_band_inv` | program holder |
| gesture/program.rs | `InputChannel` | `MotionInputChannel` | program holder |
| gesture/program.rs | `InputChannel::PanX` | `MotionInputChannel.PanX` | program holder |
| gesture/program.rs | `InputChannel::PanY` | `MotionInputChannel.PanY` | program holder |
| gesture/program.rs | `InputChannel::PanXY` | `MotionInputChannel.PanXY` | program holder |
| gesture/program.rs | `InputChannel::PinchScale` | `MotionInputChannel.PinchScale` | program holder |
| gesture/program.rs | `InputChannel::RotateRadians` | `MotionInputChannel.RotateRadians` | program holder |
| gesture/program.rs | `TransferBounds` | `MotionTransferBounds` | program holder |
| gesture/program.rs | `TransferBounds::Unbounded` | `MotionTransferBounds.Unbounded` | program holder |
| gesture/program.rs | `TransferBounds::Clamp(min, max)` | `MotionTransferBounds.Clamp + MotionTransferBoundsClampData` | program holder |
| gesture/program.rs | `TransferBounds::RubberBand(min, max, resistance, hard_min, hard_max)` | `MotionTransferBounds.RubberBand + MotionTransferBoundsRubberBandData` | program holder |
| gesture/program.rs | `RangeMap` | `MotionRangeMap` | program holder |
| gesture/program.rs | `RangeMap.{in_min, in_max, out_min, out_max, clamp}` | `MotionRangeMap.{in_min, in_max, out_min, out_max, clamp}` | program holder |
| gesture/program.rs | `RangeMap::eval` | `motion_range_map_eval` | program holder |
| gesture/program.rs | `CompanionBinding` | `MotionCompanionBinding` | program holder |
| gesture/program.rs | `CompanionBinding.{node, property, map}` | `MotionCompanionBinding.{node, property, map}` | program holder |
| gesture/program.rs | `CommitDirection` | `MotionCommitDirection` | program holder |
| gesture/program.rs | `CommitDirection::Positive` | `MotionCommitDirection.Positive` | program holder |
| gesture/program.rs | `CommitDirection::Negative` | `MotionCommitDirection.Negative` | program holder |
| gesture/program.rs | `CommitDirection::Either` | `MotionCommitDirection.Either` | program holder |
| gesture/program.rs | `ReleaseRule` | `MotionReleaseRule` | program holder |
| gesture/program.rs | `ReleaseRule::ReturnToRest` | `MotionReleaseRule.ReturnToRest` | program holder |
| gesture/program.rs | `ReleaseRule::SnapDetents(detents, projection_tau_s)` | `MotionReleaseRule.SnapDetents + MotionReleaseRuleSnapDetentsData` | program holder |
| gesture/program.rs | `ReleaseRule::CommitThreshold(threshold, direction, projection_tau_s, committed_target, rest_target)` | `MotionReleaseRule.CommitThreshold + MotionReleaseRuleCommitThresholdData` | program holder |
| gesture/program.rs | `CrossingDirection` | `MotionCrossingDirection` | program holder |
| gesture/program.rs | `CrossingDirection::Rising` | `MotionCrossingDirection.Rising` | program holder |
| gesture/program.rs | `CrossingDirection::Falling` | `MotionCrossingDirection.Falling` | program holder |
| gesture/program.rs | `CrossingDirection::Both` | `MotionCrossingDirection.Both` | program holder |
| gesture/program.rs | `HapticKind` | `MotionHapticKind` | program holder |
| gesture/program.rs | `HapticKind::Selection` | `MotionHapticKind.Selection` | program holder |
| gesture/program.rs | `HapticKind::ImpactLight` | `MotionHapticKind.ImpactLight` | program holder |
| gesture/program.rs | `HapticKind::ImpactMedium` | `MotionHapticKind.ImpactMedium` | program holder |
| gesture/program.rs | `HapticKind::Commit` | `MotionHapticKind.Commit` | program holder |
| gesture/program.rs | `HapticThreshold` | `MotionHapticThreshold` | program holder |
| gesture/program.rs | `HapticThreshold.{value, kind, hysteresis, direction}` | `MotionHapticThreshold.{value, kind, hysteresis, direction}` | program holder |
| gesture/program.rs | `HapticCue` | `MotionHapticCue` | program holder |
| gesture/program.rs | `HapticCue.{node, kind}` | `MotionHapticCue.{node, kind}` | program holder |
| gesture/program.rs | `SingleProgram` | `MotionSingleProgram` | program holder |
| gesture/program.rs | `SingleProgram.{node, property, channel, input_scale, bounds, release, spring, haptics, companions, initial_value, scroll}` | `MotionSingleProgram.{node, property, channel, input_scale, bounds, release, spring, haptics, companions, initial_value, scroll}` | program holder |
| gesture/program.rs | `TransformProgram` | `MotionTransformProgram` | program holder |
| gesture/program.rs | `TransformProgram.{node, center, min_scale, max_scale, scale_resistance, pan_bounds, spring, scroll}` | `MotionTransformProgram.{node, center, min_scale, max_scale, scale_resistance, pan_bounds, spring, scroll}` | program holder |
| gesture/program.rs | `GestureProgram` | `MotionGestureProgram` | program holder |
| gesture/program.rs | `GestureProgram::Single(0)` | `MotionGestureProgram.Single + MotionGestureProgramSingleData` | program holder |
| gesture/program.rs | `GestureProgram::TransformPair(0)` | `MotionGestureProgram.TransformPair + MotionGestureProgramTransformPairData` | program holder |
| gesture/program.rs | `GestureProgram::node` | `motion_gesture_program_node` | program holder |
| gesture/program.rs | `GestureProgram::with_node` | `motion_gesture_program_with_node` | program holder |
| gesture/program.rs | `GestureProgram::swipe` | `motion_gesture_program_swipe` | program holder |
| gesture/program.rs | `GestureProgram::default_swipe` | `motion_gesture_program_default_swipe` | program holder |
| gesture/program.rs | `GestureProgram::sheet_detents` | `motion_gesture_program_sheet_detents` | program holder |
| gesture/program.rs | `GestureProgram::height_drag` | `motion_gesture_program_height_drag` | program holder |
| gesture/program.rs | `GestureProgram::photo_transform` | `motion_gesture_program_photo_transform` | program holder |
| gesture/program.rs | `GestureProgram::validate` | `motion_gesture_program_validate` | program holder |
| gesture/program.rs | `GestureProgramEvent` | `MotionGestureProgramEvent` | program holder |
| gesture/program.rs | `GestureProgramEvent::Lifecycle(program_id, node, property, kind, committed_target, committed, velocity)` | `MotionGestureProgramEvent.Lifecycle + MotionGestureProgramEventLifecycleData` | program holder |
| gesture/program.rs | `GestureProgramEvent::Present(program_id, node, property, value)` | `MotionGestureProgramEvent.Present + MotionGestureProgramEventPresentData` | program holder |
| gesture/program.rs | `GestureProgramEvent::Haptic(0)` | `MotionGestureProgramEvent.Haptic + MotionGestureProgramEventHapticData` | program holder |
| gesture/program.rs | `GestureProgramEvent::Commit(0)` | `MotionGestureProgramEvent.Commit + MotionGestureProgramEventCommitData` | program holder |
| gesture/reorder/a11y.rs | `ReorderSession::key_begin` | `motion_reorder_session_apply (11) → motion_reorder_begin` | reorder session |
| gesture/reorder/a11y.rs | `ReorderSession::key_step` | `motion_reorder_session_key_step` | reorder session |
| gesture/reorder/a11y.rs | `ReorderSession::key_drop` | `motion_reorder_session_key_drop` | reorder session |
| gesture/reorder/a11y.rs | `ReorderSession::key_cancel` | `motion_reorder_session_apply (14)` | reorder session |
| gesture/reorder/a11y.rs | `ReorderSession::available_actions` | `motion_reorder_session_available_actions` | reorder session |
| gesture/reorder/a11y.rs | `ReorderSession::step_action` | `motion_reorder_session_step_action` | reorder session |
| gesture/reorder/mod.rs | `reorder` | `reorder/gesture_reorder_mod.lsrk` | static |
| gesture/reorder/mod.rs | `REORDER_OFFSET_NODE_BIT` | `MOTION_GESTURE_REORDER_REORDER_OFFSET_NODE_BIT` | static |
| gesture/reorder/mod.rs | `REORDER_OVERLAY_NODE` | `MOTION_GESTURE_REORDER_REORDER_OVERLAY_NODE` | static |
| gesture/reorder/mod.rs | `REORDER_SLOP_MIN` | `MOTION_GESTURE_REORDER_REORDER_SLOP_MIN` | static |
| gesture/reorder/mod.rs | `REORDER_LIFT_SCALE` | `MOTION_GESTURE_REORDER_REORDER_LIFT_SCALE` | static |
| gesture/reorder/mod.rs | `REORDER_AUTOSCROLL_BAND` | `MOTION_GESTURE_REORDER_REORDER_AUTOSCROLL_BAND` | static |
| gesture/reorder/mod.rs | `REORDER_AUTOSCROLL_SPEED` | `MOTION_GESTURE_REORDER_REORDER_AUTOSCROLL_SPEED` | static |
| gesture/reorder/mod.rs | `REORDER_AUTOSCROLL_MAX_DT` | `MOTION_GESTURE_REORDER_REORDER_AUTOSCROLL_MAX_DT` | static |
| gesture/reorder/mod.rs | `REORDER_HOLD_TIMEOUT_S` | `MOTION_GESTURE_REORDER_REORDER_HOLD_TIMEOUT_S` | static |
| gesture/reorder/mod.rs | `REORDER_HEIGHT_NOISE` | `MOTION_GESTURE_REORDER_REORDER_HEIGHT_NOISE` | static |
| gesture/reorder/mod.rs | `ReorderViewport` | `MotionReorderViewport` | reorder session |
| gesture/reorder/mod.rs | `ReorderViewport.{document_x, top_clip, origin, size, offset, maximum, extent}` | `MotionReorderViewport.{document_x, top_clip, origin, size, offset, maximum, extent}` | reorder session |
| gesture/reorder/mod.rs | `ReorderListDesc` | `MotionReorderListDesc` | reorder session |
| gesture/reorder/mod.rs | `ReorderListDesc.{list_node, list_id, group, document_x, top_clip, viewport_origin, viewport_size, scroll_y, max_scroll_y, content_extent, total_count, first_y, slots}` | `MotionReorderListDesc.{list_node, list_id, group, document_x, top_clip, viewport_origin, viewport_size, scroll_y, max_scroll_y, content_extent, total_count, first_y, slots}` | reorder session |
| gesture/reorder/mod.rs | `ReorderSlot` | `MotionReorderSlot` | reorder session |
| gesture/reorder/mod.rs | `ReorderSlot.{row_node, logical_index, key, y, height}` | `MotionReorderSlot.{row_node, logical_index, key, y, height}` | reorder session |
| gesture/reorder/mod.rs | `ReorderHandleDesc` | `MotionReorderHandleDesc` | reorder session |
| gesture/reorder/mod.rs | `ReorderHandleDesc.{handle_node, row_node, list_node, disabled}` | `MotionReorderHandleDesc.{handle_node, row_node, list_node, disabled}` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase` | `MotionReorderPhase` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase::Idle` | `MotionReorderPhase.Idle` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase::Armed` | `MotionReorderPhase.Armed` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase::Dragging` | `MotionReorderPhase.Dragging` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase::Holding` | `MotionReorderPhase.Holding` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase::Settling` | `MotionReorderPhase.Settling` | reorder session |
| gesture/reorder/mod.rs | `ReorderPhase::KeyActive` | `MotionReorderPhase.KeyActive` | reorder session |
| gesture/reorder/mod.rs | `LiftedVisual` | `MotionLiftedVisual` | reorder session |
| gesture/reorder/mod.rs | `LiftedVisual.{origin_row_node, origin_list_node, item_key, origin_rect, dx, dy, scale, elevation, opacity, hidden_row_node, target_list_node, target_before_key, settling}` | `MotionLiftedVisual.{origin_row_node, origin_list_node, item_key, origin_rect, dx, dy, scale, elevation, opacity, hidden_row_node, target_list_node, target_before_key, settling}` | reorder session |
| gesture/reorder/mod.rs | `AutoScrollHint` | `MotionAutoScrollHint` | reorder session |
| gesture/reorder/mod.rs | `AutoScrollHint.{list_node, axis, velocity_dp_s}` | `MotionAutoScrollHint.{list_node, axis, velocity_dp_s}` | reorder session |
| gesture/reorder/mod.rs | `ReorderKeyDir` | `MotionReorderKeyDir` | reorder session |
| gesture/reorder/mod.rs | `ReorderKeyDir::Up` | `MotionReorderKeyDir.Up` | reorder session |
| gesture/reorder/mod.rs | `ReorderKeyDir::Down` | `MotionReorderKeyDir.Down` | reorder session |
| gesture/reorder/mod.rs | `ReorderKeyDir::PrevList` | `MotionReorderKeyDir.PrevList` | reorder session |
| gesture/reorder/mod.rs | `ReorderKeyDir::NextList` | `MotionReorderKeyDir.NextList` | reorder session |
| gesture/reorder/mod.rs | `ReorderStepAction` | `MotionReorderStepAction` | reorder session |
| gesture/reorder/mod.rs | `ReorderStepAction::MoveUp` | `MotionReorderStepAction.MoveUp` | reorder session |
| gesture/reorder/mod.rs | `ReorderStepAction::MoveDown` | `MotionReorderStepAction.MoveDown` | reorder session |
| gesture/reorder/mod.rs | `ReorderStepAction::MoveToList(0)` | `MotionReorderStepAction.MoveToList + MotionReorderStepActionMoveToListData` | reorder session |
| gesture/reorder/mod.rs | `ReorderAvailableActions` | `MotionReorderAvailableActions` | reorder session |
| gesture/reorder/mod.rs | `ReorderAvailableActions.{can_move_up, can_move_down, target_lists}` | `MotionReorderAvailableActions.{can_move_up, can_move_down, target_lists}` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession` | `MotionReorderSession` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::new` | `motion_reorder_session_new` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::phase` | `motion_reorder_session_phase` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::is_active` | `motion_reorder_session_is_active` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::has_lists` | `motion_reorder_session_has_lists` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::next_deadline` | `motion_reorder_session_next_deadline` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::sync_lists` | `motion_reorder_session_sync_lists` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::step_pointer_root` | `motion_reorder_session_step_pointer_root` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::advance` | `motion_reorder_session_advance` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::autoscroll_hint` | `motion_reorder_session_autoscroll_hint` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::refresh_viewports` | `motion_reorder_session_refresh_viewports` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::measure_armed_row` | `motion_reorder_session_measure_armed_row` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::step_scroll` | `motion_reorder_session_step_scroll` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::reject_hold` | `motion_reorder_session_apply (9)` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::cancel` | `motion_reorder_session_cancel` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::lifted_visual` | `motion_reorder_session_lifted_visual` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::sibling_offset` | `motion_reorder_session_sibling_offset` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::active_sibling_nodes` | `motion_reorder_session_view (25 onward)` | reorder session |
| gesture/reorder/mod.rs | `ReorderSession::is_row_hidden` | `motion_reorder_session_is_row_hidden` | reorder session |
| gesture/runtime.rs | `runtime` | `runtime/gesture_runtime.lsrk` | static |
| gesture/runtime.rs | `GestureRuntime` | `MotionGestureRuntime` | runtime |
| gesture/runtime.rs | `GestureRuntime::new` | `motion_gesture_runtime_new` | runtime |
| gesture/runtime.rs | `GestureRuntime::set_platform_feel` | `motion_gesture_runtime_set_platform_feel` | runtime |
| gesture/runtime.rs | `GestureRuntime::platform_feel` | `motion_gesture_runtime_platform_feel` | runtime |
| gesture/runtime.rs | `GestureRuntime::primary_gesture_id` | `motion_gesture_runtime_primary_gesture_id` | runtime |
| gesture/runtime.rs | `GestureRuntime::handoff_detent_bounds` | `motion_gesture_runtime_handoff_detent_bounds` | runtime |
| gesture/runtime.rs | `GestureRuntime::arena` | `MotionGestureArena` borrow | runtime |
| gesture/runtime.rs | `GestureRuntime::arena_mut` | `MotionGestureArena` mutable borrow | runtime |
| gesture/runtime.rs | `GestureRuntime::register_dsl` | `motion_gesture_runtime_register_dsl` | runtime |
| gesture/runtime.rs | `GestureRuntime::register` | `motion_gesture_runtime_register` | runtime |
| gesture/runtime.rs | `GestureRuntime::register_photo_drag` | `motion_gesture_runtime_register_photo_drag` | runtime |
| gesture/runtime.rs | `GestureRuntime::unregister` | `motion_gesture_runtime_unregister` | runtime |
| gesture/runtime.rs | `GestureRuntime::detach_node` | `motion_gesture_runtime_detach_node` | runtime |
| gesture/runtime.rs | `GestureRuntime::cancel_node` | `motion_gesture_runtime_cancel_node` | runtime |
| gesture/runtime.rs | `GestureRuntime::touch_action_for_node` | `motion_gesture_arena_touch_action_for_node` | runtime |
| gesture/runtime.rs | `GestureRuntime::reorder` | `MotionReorderSession` borrow | runtime |
| gesture/runtime.rs | `GestureRuntime::reorder_mut` | `MotionReorderSession` mutable borrow | runtime |
| gesture/runtime.rs | `GestureRuntime::next_deadline` | `motion_gesture_runtime_next_deadline` | runtime |
| gesture/runtime.rs | `GestureRuntime::step_down` | `motion_gesture_runtime_step_down` | runtime |
| gesture/runtime.rs | `GestureRuntime::step` | `motion_gesture_runtime_step` | runtime |
| gesture/runtime.rs | `GestureRuntime::advance` | `motion_gesture_runtime_advance` | runtime |
| gesture/runtime.rs | `GestureRuntime::height_program_nodes` | `motion_gesture_runtime_height_program_nodes` | runtime |
| gesture/script.rs | `script` | `arena/gesture_script.lsrk` | static |
| gesture/script.rs | `ScriptAction` | `MotionScriptAction` | arena |
| gesture/script.rs | `ScriptAction::Down(sample, hit_chain)` | `MotionScriptAction.Down + MotionScriptActionDownData` | arena |
| gesture/script.rs | `ScriptAction::Sample(0)` | `MotionScriptAction.Sample + MotionScriptActionSampleData` | arena |
| gesture/script.rs | `ScriptAction::Advance(0)` | `MotionScriptAction.Advance + MotionScriptActionAdvanceData` | arena |
| gesture/script.rs | `ScriptAction::DetachNode(0)` | `MotionScriptAction.DetachNode + MotionScriptActionDetachNodeData` | arena |
| gesture/script.rs | `ScriptAction::SetNodeEnabled(node, enabled)` | `MotionScriptAction.SetNodeEnabled + MotionScriptActionSetNodeEnabledData` | arena |
| gesture/script.rs | `ScriptAction::InterruptAll(0)` | `MotionScriptAction.InterruptAll + MotionScriptActionInterruptAllData` | arena |
| gesture/script.rs | `GestureScript` | `MotionGestureScript` | arena |
| gesture/script.rs | `GestureScript::new` | `motion_gesture_script_new` | arena |
| gesture/script.rs | `GestureScript::push` | `motion_gesture_script_push` | arena |
| gesture/script.rs | `GestureScript::drag` | `motion_gesture_script_drag` | arena |
| gesture/script.rs | `GestureScript::down_at_edge` | `motion_gesture_script_down_at_edge` | arena |
| gesture/script.rs | `GestureScript::two_finger` | `motion_gesture_script_two_finger` | arena |
| gesture/script.rs | `GestureScript::run_arena` | `motion_gesture_script_run_arena` | arena |
| gesture/script.rs | `GestureScript::run_runtime` | `motion_gesture_script_run_runtime` | arena |
| gesture/types.rs | `types` | `programs/gesture_types.lsrk` | static |
| gesture/types.rs | `MAX_CONTACTS` | `MOTION_GESTURE_TYPES_MAX_CONTACTS` | static |
| gesture/types.rs | `MAX_RECOGNIZERS` | `MOTION_GESTURE_TYPES_MAX_RECOGNIZERS` | static |
| gesture/types.rs | `MAX_COMBINATOR_DEPTH` | `MOTION_GESTURE_TYPES_MAX_COMBINATOR_DEPTH` | static |
| gesture/types.rs | `MIN_PINCH_SPAN` | `MOTION_GESTURE_TYPES_MIN_PINCH_SPAN` | static |
| gesture/types.rs | `MIN_RESISTANCE` | `MOTION_GESTURE_TYPES_MIN_RESISTANCE` | static |
| gesture/types.rs | `MAX_DETENTS` | `MOTION_GESTURE_TYPES_MAX_DETENTS` | static |
| gesture/types.rs | `MAX_HAPTIC_THRESHOLDS` | `MOTION_GESTURE_TYPES_MAX_HAPTIC_THRESHOLDS` | static |
| gesture/types.rs | `MAX_COMPANIONS` | `MOTION_GESTURE_TYPES_MAX_COMPANIONS` | static |
| gesture/types.rs | `MAX_RELEASE_VELOCITY` | `MOTION_GESTURE_TYPES_MAX_RELEASE_VELOCITY` | static |
| gesture/types.rs | `GestureId` | `MotionGestureId` | program holder |
| gesture/types.rs | `GestureId.{0}` | `MotionGestureId.{item0}` | program holder |
| gesture/types.rs | `ProgramId` | `MotionProgramId` | program holder |
| gesture/types.rs | `ProgramId.{0}` | `MotionProgramId.{item0}` | program holder |
| gesture/types.rs | `GestureError` | `MotionGestureError` | program holder |
| gesture/types.rs | `GestureError::InvalidSample(0)` | `MotionGestureError.InvalidSample + MotionGestureErrorInvalidSampleData` | program holder |
| gesture/types.rs | `GestureError::InvalidSpec(0)` | `MotionGestureError.InvalidSpec + MotionGestureErrorInvalidSpecData` | program holder |
| gesture/types.rs | `GestureError::ContactLimitExceeded` | `MotionGestureError.ContactLimitExceeded` | program holder |
| gesture/types.rs | `GestureError::RecognizerLimitExceeded` | `MotionGestureError.RecognizerLimitExceeded` | program holder |
| gesture/types.rs | `GestureError::UnknownGesture` | `MotionGestureError.UnknownGesture` | program holder |
| gesture/types.rs | `GestureError::ConflictingRelation(0)` | `MotionGestureError.ConflictingRelation + MotionGestureErrorConflictingRelationData` | program holder |
| gesture/types.rs | `GestureError::CyclicRelation` | `MotionGestureError.CyclicRelation` | program holder |
| gesture/types.rs | `GestureError::DepthExceeded` | `MotionGestureError.DepthExceeded` | program holder |
| gesture/types.rs | `GestureError::UnobservedSlot(node, property)` | `MotionGestureError.UnobservedSlot + MotionGestureErrorUnobservedSlotData` | program holder |
| gesture/types.rs | `GestureError::EngineRefused(0)` | `MotionGestureError.EngineRefused + MotionGestureErrorEngineRefusedData` | program holder |
| gesture/types.rs | `GestureError::Display::fmt` | `motion_gesture_error_fmt` | program holder |
| gesture/types.rs | `GestureError::Error` | `MotionGestureError` | program holder |
| gesture/types.rs | `GestureError::From::from` | `motion_gesture_error_from` | program holder |
| gesture/types.rs | `PointerPhase` | `MotionPointerPhase` | program holder |
| gesture/types.rs | `PointerPhase::Down` | `MotionPointerPhase.Down` | program holder |
| gesture/types.rs | `PointerPhase::Move` | `MotionPointerPhase.Move` | program holder |
| gesture/types.rs | `PointerPhase::Up` | `MotionPointerPhase.Up` | program holder |
| gesture/types.rs | `PointerPhase::Cancel` | `MotionPointerPhase.Cancel` | program holder |
| gesture/types.rs | `PointerPhase::LostCapture` | `MotionPointerPhase.LostCapture` | program holder |
| gesture/types.rs | `EdgeDistances` | `MotionEdgeDistances` | program holder |
| gesture/types.rs | `EdgeDistances.{leading, trailing}` | `MotionEdgeDistances.{leading, trailing}` | program holder |
| gesture/types.rs | `EdgeDistances::Default::default` | `motion_edge_distances_default` | program holder |
| gesture/types.rs | `PointerSample` | `MotionPointerSample` | program holder |
| gesture/types.rs | `PointerSample.{pointer_id, phase, x, y, time_s, edge}` | `MotionPointerSample.{pointer_id, phase, x, y, time_s, edge}` | program holder |
| gesture/types.rs | `PointerSample::new` | `motion_pointer_sample_new` | program holder |
| gesture/types.rs | `PanAxes` | `MotionPanAxes` | program holder |
| gesture/types.rs | `PanAxes::Horizontal` | `MotionPanAxes.Horizontal` | program holder |
| gesture/types.rs | `PanAxes::Vertical` | `MotionPanAxes.Vertical` | program holder |
| gesture/types.rs | `PanAxes::Any` | `MotionPanAxes.Any` | program holder |
| gesture/types.rs | `EdgeYield` | `MotionEdgeYield` | program holder |
| gesture/types.rs | `EdgeYield::None` | `MotionEdgeYield.None` | program holder |
| gesture/types.rs | `EdgeYield::Leading(inset)` | `MotionEdgeYield.Leading + MotionEdgeYieldLeadingData` | program holder |
| gesture/types.rs | `EdgeYield::BothEdges(leading_inset, trailing_inset)` | `MotionEdgeYield.BothEdges + MotionEdgeYieldBothEdgesData` | program holder |
| gesture/types.rs | `EdgeYield::Default::default` | `motion_edge_yield_default` | program holder |
| gesture/types.rs | `ScrollPolicy` | `MotionScrollPolicy` | program holder |
| gesture/types.rs | `ScrollPolicy::YieldToScroll` | `MotionScrollPolicy.YieldToScroll` | program holder |
| gesture/types.rs | `ScrollPolicy::BlockScroll` | `MotionScrollPolicy.BlockScroll` | program holder |
| gesture/types.rs | `ScrollPolicy::SimultaneousWithScroll` | `MotionScrollPolicy.SimultaneousWithScroll` | program holder |
| gesture/types.rs | `ScrollPolicy::DirectionalLock` | `MotionScrollPolicy.DirectionalLock` | program holder |
| gesture/types.rs | `ScrollPolicy::HandoffScroll` | `MotionScrollPolicy.HandoffScroll` | program holder |
| gesture/types.rs | `PlatformFeel` | `MotionPlatformFeel` | program holder |
| gesture/types.rs | `PlatformFeel.{slop, deceleration_tau_s, spring}` | `MotionPlatformFeel.{slop, deceleration_tau_s, spring}` | program holder |
| gesture/types.rs | `PlatformFeel::ios` | `motion_platform_feel_ios` | program holder |
| gesture/types.rs | `PlatformFeel::android` | `motion_platform_feel_android` | program holder |
| gesture/types.rs | `PlatformFeel::web` | `motion_platform_feel_web` | program holder |
| gesture/types.rs | `ScrollAxes` | `MotionScrollAxes` | program holder |
| gesture/types.rs | `ScrollAxes::None` | `MotionScrollAxes.None` | program holder |
| gesture/types.rs | `ScrollAxes::Horizontal` | `MotionScrollAxes.Horizontal` | program holder |
| gesture/types.rs | `ScrollAxes::Vertical` | `MotionScrollAxes.Vertical` | program holder |
| gesture/types.rs | `ScrollAxes::Both` | `MotionScrollAxes.Both` | program holder |
| gesture/types.rs | `ScrollDecision` | `MotionScrollDecision` | program holder |
| gesture/types.rs | `ScrollDecision.{allow_simultaneous, require_scroll_failure, block_scroll_intercept}` | `MotionScrollDecision.{allow_simultaneous, require_scroll_failure, block_scroll_intercept}` | program holder |
| gesture/types.rs | `TouchAction` | `MotionTouchAction` | program holder |
| gesture/types.rs | `TouchAction::PAN_LEFT` | `MOTION_TOUCH_ACTION_PAN_LEFT` | static |
| gesture/types.rs | `TouchAction::PAN_RIGHT` | `MOTION_TOUCH_ACTION_PAN_RIGHT` | static |
| gesture/types.rs | `TouchAction::PAN_UP` | `MOTION_TOUCH_ACTION_PAN_UP` | static |
| gesture/types.rs | `TouchAction::PAN_DOWN` | `MOTION_TOUCH_ACTION_PAN_DOWN` | static |
| gesture/types.rs | `TouchAction::PINCH_ZOOM` | `MOTION_TOUCH_ACTION_PINCH_ZOOM` | static |
| gesture/types.rs | `TouchAction::DOUBLE_TAP_ZOOM` | `MOTION_TOUCH_ACTION_DOUBLE_TAP_ZOOM` | static |
| gesture/types.rs | `TouchAction::PAN_X` | `MOTION_TOUCH_ACTION_PAN_X` | static |
| gesture/types.rs | `TouchAction::PAN_Y` | `MOTION_TOUCH_ACTION_PAN_Y` | static |
| gesture/types.rs | `TouchAction::AUTO` | `MOTION_TOUCH_ACTION_AUTO` | static |
| gesture/types.rs | `TouchAction::NONE` | `MOTION_TOUCH_ACTION_NONE` | static |
| gesture/types.rs | `TouchAction::MANIPULATION` | `MOTION_TOUCH_ACTION_MANIPULATION` | static |
| gesture/types.rs | `TouchAction::from_bits` | `motion_touch_action_from_bits` | program holder |
| gesture/types.rs | `TouchAction::bits` | `motion_touch_action_bits` | program holder |
| gesture/types.rs | `TouchAction::intersect` | `motion_touch_action_intersect` | program holder |
| gesture/types.rs | `TouchAction::as_css` | `motion_touch_action_as_css` | program holder |
| gesture/types.rs | `GestureSpec` | `MotionGestureSpec` | program holder |
| gesture/types.rs | `GestureSpec::Tap(max_slop, max_duration_s, required_taps, max_tap_gap_s, max_tap_distance)` | `MotionGestureSpec.Tap + MotionGestureSpecTapData` | program holder |
| gesture/types.rs | `GestureSpec::LongPress(min_duration_s, max_slop)` | `MotionGestureSpec.LongPress + MotionGestureSpecLongPressData` | program holder |
| gesture/types.rs | `GestureSpec::Pan(axes, min_distance, min_pointers, max_pointers, lock_angle_rad, edge_yield)` | `MotionGestureSpec.Pan + MotionGestureSpecPanData` | program holder |
| gesture/types.rs | `GestureSpec::Pinch(min_scale_delta)` | `MotionGestureSpec.Pinch + MotionGestureSpecPinchData` | program holder |
| gesture/types.rs | `GestureSpec::Rotate(min_angle_rad)` | `MotionGestureSpec.Rotate + MotionGestureSpecRotateData` | program holder |
| gesture/types.rs | `GestureSpec::tap` | `motion_gesture_spec_tap` | program holder |
| gesture/types.rs | `GestureSpec::multi_tap` | `motion_gesture_spec_multi_tap` | program holder |
| gesture/types.rs | `GestureSpec::long_press` | `motion_gesture_spec_long_press` | program holder |
| gesture/types.rs | `GestureSpec::pan` | `motion_gesture_spec_pan` | program holder |
| gesture/types.rs | `GestureSpec::pinch` | `motion_gesture_spec_pinch` | program holder |
| gesture/types.rs | `GestureSpec::rotate` | `motion_gesture_spec_rotate` | program holder |
| gesture/types.rs | `GestureSpec::validate` | `motion_gesture_spec_validate` | program holder |
| gesture/types.rs | `SequenceMode` | `MotionSequenceMode` | program holder |
| gesture/types.rs | `SequenceMode::OnFirstBegan` | `MotionSequenceMode.OnFirstBegan` | program holder |
| gesture/types.rs | `SequenceMode::OnFirstEnded(max_gap_s)` | `MotionSequenceMode.OnFirstEnded + MotionSequenceModeOnFirstEndedData` | program holder |
| gesture/types.rs | `Relation` | `MotionRelation` | program holder |
| gesture/types.rs | `Relation::Simultaneous(0, 1)` | `MotionRelation.Simultaneous + MotionRelationSimultaneousData` | program holder |
| gesture/types.rs | `Relation::Exclusive(winner, loser)` | `MotionRelation.Exclusive + MotionRelationExclusiveData` | program holder |
| gesture/types.rs | `Relation::Sequence(first, second, mode)` | `MotionRelation.Sequence + MotionRelationSequenceData` | program holder |
| gesture/types.rs | `Relation::RequireFailure(waiter, dependency)` | `MotionRelation.RequireFailure + MotionRelationRequireFailureData` | program holder |
| gesture/types.rs | `GestureEventKind` | `MotionGestureEventKind` | program holder |
| gesture/types.rs | `GestureEventKind::Began` | `MotionGestureEventKind.Began` | program holder |
| gesture/types.rs | `GestureEventKind::Changed` | `MotionGestureEventKind.Changed` | program holder |
| gesture/types.rs | `GestureEventKind::Ended` | `MotionGestureEventKind.Ended` | program holder |
| gesture/types.rs | `GestureEventKind::Cancelled` | `MotionGestureEventKind.Cancelled` | program holder |
| gesture/types.rs | `GesturePayload` | `MotionGesturePayload` | program holder |
| gesture/types.rs | `GesturePayload::Tap(x, y, taps)` | `MotionGesturePayload.Tap + MotionGesturePayloadTapData` | program holder |
| gesture/types.rs | `GesturePayload::LongPress(x, y, duration_s)` | `MotionGesturePayload.LongPress + MotionGesturePayloadLongPressData` | program holder |
| gesture/types.rs | `GesturePayload::Pan(x, y, translation, velocity, pointers)` | `MotionGesturePayload.Pan + MotionGesturePayloadPanData` | program holder |
| gesture/types.rs | `GesturePayload::Pinch(focal, scale, scale_velocity)` | `MotionGesturePayload.Pinch + MotionGesturePayloadPinchData` | program holder |
| gesture/types.rs | `GesturePayload::Rotate(focal, rotation_rad, angular_velocity_rad_s)` | `MotionGesturePayload.Rotate + MotionGesturePayloadRotateData` | program holder |
| gesture/types.rs | `GestureEvent` | `MotionGestureEvent` | program holder |
| gesture/types.rs | `GestureEvent.{gesture_id, node, kind, time_s, payload}` | `MotionGestureEvent.{gesture_id, node, kind, time_s, payload}` | program holder |
| lib.rs | `exact_motion` | `join` | static |
| lib.rs | `link_animations ← animation::link` | `motion_animation_parse_link` | rule holder |
| lib.rs | `Animation ← animation::Animation` | `MotionAnimation` | rule holder |
| lib.rs | `AnimationError ← animation::AnimationError` | `MotionAnimationError` | rule holder |
| lib.rs | `Animations ← animation::Animations` | `MotionAnimations` | rule holder |
| lib.rs | `Direction ← animation::Direction` | `MotionDirection` | rule holder |
| lib.rs | `FillMode ← animation::FillMode` | `MotionFillMode` | rule holder |
| lib.rs | `Keyframes ← animation::Keyframes` | `MotionKeyframes` | rule holder |
| lib.rs | `Phase ← animation::Phase` | `MotionPhase` | rule holder |
| lib.rs | `MAX_ANIMATIONS ← animation::MAX_ANIMATIONS` | `MOTION_ANIMATION_MAX_ANIMATIONS` | static |
| lib.rs | `MAX_KEYFRAMES ← animation::MAX_KEYFRAMES` | `MOTION_ANIMATION_MAX_KEYFRAMES` | static |
| lib.rs | `MAX_VALUES ← animation::MAX_VALUES` | `MOTION_ANIMATION_MAX_VALUES` | static |
| lib.rs | `Easing ← easing::Easing` | `MotionEasing` | curve holder |
| lib.rs | `EasingError ← easing::EasingError` | `MotionEasingError` | curve holder |
| lib.rs | `LinearStop ← easing::LinearStop` | `MotionLinearStop` | curve holder |
| lib.rs | `StepPosition ← easing::StepPosition` | `MotionStepPosition` | curve holder |
| lib.rs | `AnimationPlay ← engine::AnimationPlay` | `MotionAnimationPlay` | engine |
| lib.rs | `Change ← engine::Change` | `MotionChange` | engine |
| lib.rs | `Engine ← engine::Engine` | `MotionEngine` | engine |
| lib.rs | `EngineError ← engine::EngineError` | `MotionEngineError` | engine |
| lib.rs | `EngineLinks ← engine::EngineLinks` | `MotionEngineLinks` | engine |
| lib.rs | `HoldEnd ← engine::HoldEnd` | `MotionHoldEnd` | engine |
| lib.rs | `HoldStart ← engine::HoldStart` | `MotionHoldStart` | engine |
| lib.rs | `HoldToken ← engine::HoldToken` | `MotionHoldToken` | engine |
| lib.rs | `LayoutCause ← engine::LayoutCause` | `MotionLayoutCause` | engine |
| lib.rs | `NamedTimeline ← engine::NamedTimeline` | `MotionNamedTimeline` | engine |
| lib.rs | `PlayedCurve ← engine::PlayedCurve` | `MotionPlayedCurve` | engine |
| lib.rs | `PlayedTransition ← engine::PlayedTransition` | `MotionPlayedTransition` | engine |
| lib.rs | `Presentation ← engine::Presentation` | `MotionPresentation` | engine |
| lib.rs | `SpringDescriptor ← engine::SpringDescriptor` | `MotionSpringDescriptor` | engine |
| lib.rs | `SpringFrames ← engine::SpringFrames` | `MotionSpringFrames` | engine |
| lib.rs | `TransformHold ← engine::TransformHold` | `MotionTransformHold` | engine |
| lib.rs | `TransitionEnds ← engine::TransitionEnds` | `MotionTransitionEnds` | engine |
| lib.rs | `ParseError ← parse::ParseError` | `MotionParseError` | declaration holder |
| lib.rs | `PathCommand ← path::PathCommand` | `MotionPathCommand` | path holder |
| lib.rs | `PathValue ← path::PathValue` | `MotionPathValue` | path holder |
| lib.rs | `Property ← property::Property` | `MotionProperty` | value holder |
| lib.rs | `Value ← property::Value` | `MotionValue` | value holder |
| lib.rs | `Keyframe ← spring::Keyframe` | `MotionKeyframe` | spring caller |
| lib.rs | `SpringConfig ← spring::SpringConfig` | `MotionSpringConfig` | spring caller |
| lib.rs | `SpringError ← spring::SpringError` | `MotionSpringError` | spring caller |
| lib.rs | `SpringSample ← spring::SpringSample` | `MotionSpringSample` | spring caller |
| lib.rs | `TimingFunction ← transition::TimingFunction` | `MotionTimingFunction` | declaration holder |
| lib.rs | `Transition ← transition::Transition` | `MotionTransition` | declaration holder |
| lib.rs | `TransitionError ← transition::TransitionError` | `MotionTransitionError` | declaration holder |
| lib.rs | `TransitionProperty ← transition::TransitionProperty` | `MotionTransitionProperty` | declaration holder |
| lib.rs | `Transitions ← transition::Transitions` | `MotionTransitions` | declaration holder |
| lib.rs | `MAX_TRANSITIONS ← transition::MAX_TRANSITIONS` | `MOTION_TRANSITION_MAX_TRANSITIONS` | static |
| lib.rs | `VelocityTracker ← velocity::VelocityTracker` | `MotionVelocityTracker` | tracker |
| math.rs | `math` | `foundation/math.lsrk` | static |
| math.rs | `LIBM_PINNED_VERSION` | `MOTION_MATH_LIBM_PINNED_VERSION` | static |
| math.rs | `exp` | `motion_math_exp` | caller |
| math.rs | `expm1` | `motion_math_expm1` | caller |
| math.rs | `sin` | `motion_math_sin` | caller |
| math.rs | `cos` | `motion_math_cos` | caller |
| math.rs | `ln` | `motion_math_ln` | caller |
| math.rs | `sqrt` | `motion_math_sqrt` | caller |
| parse.rs | `parse` | `transitions/parse.lsrk` | static |
| parse.rs | `ParseError` | `MotionParseError` | declaration holder |
| parse.rs | `ParseError::Empty` | `MotionParseError.Empty` | declaration holder |
| parse.rs | `ParseError::UnknownProperty(0)` | `MotionParseError.UnknownProperty + MotionParseErrorUnknownPropertyData` | declaration holder |
| parse.rs | `ParseError::BadTime(0)` | `MotionParseError.BadTime + MotionParseErrorBadTimeData` | declaration holder |
| parse.rs | `ParseError::BadEasing(0)` | `MotionParseError.BadEasing + MotionParseErrorBadEasingData` | declaration holder |
| parse.rs | `ParseError::BadShape(0)` | `MotionParseError.BadShape + MotionParseErrorBadShapeData` | declaration holder |
| parse.rs | `ParseError::BadArguments(text, function)` | `MotionParseError.BadArguments + MotionParseErrorBadArgumentsData` | declaration holder |
| parse.rs | `ParseError::Invalid(0)` | `MotionParseError.Invalid + MotionParseErrorInvalidData` | declaration holder |
| parse.rs | `ParseError::BadValue(0)` | `MotionParseError.BadValue + MotionParseErrorBadValueData` | declaration holder |
| parse.rs | `ParseError::InvalidAnimation(0)` | `MotionParseError.InvalidAnimation + MotionParseErrorInvalidAnimationData` | declaration holder |
| parse.rs | `ParseError::SpringInAnimation(0)` | `MotionParseError.SpringInAnimation + MotionParseErrorSpringInAnimationData` | declaration holder |
| parse.rs | `ParseError::Display::fmt` | `motion_parse_error_fmt` | declaration holder |
| parse.rs | `Transitions::parse` | `motion_transitions_parse` | declaration holder |
| parse.rs | `EASING_FUNCTIONS` | `MOTION_PARSE_EASING_FUNCTIONS` | static |
| path.rs | `path` | `paint/path.lsrk` | static |
| path.rs | `PathCommand` | `MotionPathCommand` | path holder |
| path.rs | `PathCommand.{verb, args}` | `MotionPathCommand.{verb, args}` | path holder |
| path.rs | `arity` | `motion_path_arity` | path holder |
| path.rs | `PathValue` | `MotionPathValue` | path holder |
| path.rs | `PathValue.{0}` | `MotionPathValue.{item0}` | path holder |
| path.rs | `PathValue::interpolable` | `motion_path_value_interpolable` | path holder |
| path.rs | `PathValue::lerp` | `motion_path_value_lerp` | path holder |
| path.rs | `PathValue::is_finite` | `motion_path_value_is_finite` | path holder |
| path.rs | `PathValue::to_d` | `motion_path_value_to_d` | path holder |
| property.rs | `property` | `paint/property.lsrk` | static |
| property.rs | `Property` | `MotionProperty` | value holder |
| property.rs | `Property::Translate` | `MotionProperty.Translate` | value holder |
| property.rs | `Property::Scale` | `MotionProperty.Scale` | value holder |
| property.rs | `Property::Rotate` | `MotionProperty.Rotate` | value holder |
| property.rs | `Property::Opacity` | `MotionProperty.Opacity` | value holder |
| property.rs | `Property::Height` | `MotionProperty.Height` | value holder |
| property.rs | `Property::StrokeDashoffset` | `MotionProperty.StrokeDashoffset` | value holder |
| property.rs | `Property::R` | `MotionProperty.R` | value holder |
| property.rs | `Property::Color` | `MotionProperty.Color` | value holder |
| property.rs | `Property::BackgroundColor` | `MotionProperty.BackgroundColor` | value holder |
| property.rs | `Property::Fill` | `MotionProperty.Fill` | value holder |
| property.rs | `Property::Stroke` | `MotionProperty.Stroke` | value holder |
| property.rs | `Property::Cx` | `MotionProperty.Cx` | value holder |
| property.rs | `Property::Cy` | `MotionProperty.Cy` | value holder |
| property.rs | `Property::X` | `MotionProperty.X` | value holder |
| property.rs | `Property::Y` | `MotionProperty.Y` | value holder |
| property.rs | `Property::Rx` | `MotionProperty.Rx` | value holder |
| property.rs | `Property::Ry` | `MotionProperty.Ry` | value holder |
| property.rs | `Property::BorderTopColor` | `MotionProperty.BorderTopColor` | value holder |
| property.rs | `Property::BorderRightColor` | `MotionProperty.BorderRightColor` | value holder |
| property.rs | `Property::BorderBottomColor` | `MotionProperty.BorderBottomColor` | value holder |
| property.rs | `Property::BorderLeftColor` | `MotionProperty.BorderLeftColor` | value holder |
| property.rs | `Property::TintColor` | `MotionProperty.TintColor` | value holder |
| property.rs | `Property::BoxShadow` | `MotionProperty.BoxShadow` | value holder |
| property.rs | `Property::ShadowColor` | `MotionProperty.ShadowColor` | value holder |
| property.rs | `Property::FontWeight` | `MotionProperty.FontWeight` | value holder |
| property.rs | `Property::FontStretch` | `MotionProperty.FontStretch` | value holder |
| property.rs | `Property::FontVariationSettings` | `MotionProperty.FontVariationSettings` | value holder |
| property.rs | `Property::Layout` | `MotionProperty.Layout` | value holder |
| property.rs | `Property::D` | `MotionProperty.D` | value holder |
| property.rs | `Property::ALL` | `MOTION_PROPERTY_ALL` | static |
| property.rs | `Property::COUNT` | `MOTION_PROPERTY_COUNT` | static |
| property.rs | `Property::SLOTS` | `MOTION_PROPERTY_SLOTS` | static |
| property.rs | `Property::PAINT` | `MOTION_PROPERTY_PAINT` | static |
| property.rs | `Property::name` | `motion_property_name` | value holder |
| property.rs | `Property::css_name` | `motion_property_css_name` | value holder |
| property.rs | `Property::from_author_name` | `motion_property_from_author_name` | value holder |
| property.rs | `Property::from_name` | `motion_property_from_name` | value holder |
| property.rs | `Property::from_wire` | `motion_property_from_wire` | value holder |
| property.rs | `Property::is_color` | `motion_property_is_color` | value holder |
| property.rs | `Property::springs` | `motion_property_springs` | value holder |
| property.rs | `Property::components` | `motion_property_components` | value holder |
| property.rs | `Property::identity` | `motion_property_identity` | value holder |
| property.rs | `Value` | `MotionValue` | value holder |
| property.rs | `Value.{x, y, z, w, oklab}` | `MotionValue.{x, y, z, w, oklab}` | value holder |
| property.rs | `Value::ZERO` | `motion_value_zero` | static |
| property.rs | `Value::scalar` | `motion_value_scalar` | value holder |
| property.rs | `Value::new` | `motion_value_new` | value holder |
| property.rs | `Value::four` | `motion_value_four` | value holder |
| property.rs | `Value::axis` | `motion_value_axis` | value holder |
| property.rs | `Value::axis_tag` | `motion_value_axis_tag` | value holder |
| property.rs | `Value::oklab` | `motion_value_oklab` | value holder |
| property.rs | `Value::to_oklab` | `motion_value_to_oklab` | value holder |
| property.rs | `Value::same` | `motion_value_same` | value holder |
| property.rs | `Value::linear_srgb` | `motion_value_linear_srgb` | value holder |
| property.rs | `Value::rgba` | `motion_value_rgba` | value holder |
| property.rs | `Value::rgba8` | `motion_value_rgba8` | value holder |
| property.rs | `Value::to_rgba8` | `motion_value_to_rgba8` | value holder |
| property.rs | `Value::straight` | `motion_value_straight` | value holder |
| property.rs | `Value::is_finite` | `motion_value_is_finite` | value holder |
| property.rs | `Value::lerp` | `motion_value_lerp` | value holder |
| property.rs | `Value::fits` | `motion_value_fits` | value holder |
| property.rs | `Value::map` | `motion_value_map` | value holder |
| property.rs | `Value::zip` | `motion_value_zip` | value holder |
| property.rs | `Value::components` | `motion_value_components` | value holder |
| property.rs | `Value::Sub::sub` | `motion_value_sub` | value holder |
| property.rs | `Value::Add::add` | `motion_value_add` | value holder |
| spring.rs | `spring` | `springs/spring.lsrk` | static |
| spring.rs | `SpringConfig` | `MotionSpringConfig` | spring caller |
| spring.rs | `SpringConfig.{stiffness, damping, mass}` | `MotionSpringConfig.{stiffness, damping, mass}` | spring caller |
| spring.rs | `SpringConfig::Default::default` | `motion_spring_config_default` | spring caller |
| spring.rs | `SpringError` | `MotionSpringError` | spring caller |
| spring.rs | `SpringError::NonFinite(0)` | `MotionSpringError.NonFinite + MotionSpringErrorNonFiniteData` | spring caller |
| spring.rs | `SpringError::NonPositiveStiffness` | `MotionSpringError.NonPositiveStiffness` | spring caller |
| spring.rs | `SpringError::NegativeDamping` | `MotionSpringError.NegativeDamping` | spring caller |
| spring.rs | `SpringError::NonPositiveMass` | `MotionSpringError.NonPositiveMass` | spring caller |
| spring.rs | `SpringError::OutOfRange` | `MotionSpringError.OutOfRange` | spring caller |
| spring.rs | `SpringError::Display::fmt` | `motion_spring_error_fmt` | spring caller |
| spring.rs | `REST_THRESHOLD` | `MOTION_SPRING_REST_THRESHOLD` | static |
| spring.rs | `MAX_DURATION` | `MOTION_SPRING_MAX_DURATION` | static |
| spring.rs | `SAMPLE_RATE` | `MOTION_SPRING_SAMPLE_RATE` | static |
| spring.rs | `SpringSample` | `MotionSpringSample` | spring caller |
| spring.rs | `SpringSample.{displacement, velocity}` | `MotionSpringSample.{displacement, velocity}` | spring caller |
| spring.rs | `SpringSample::at_rest` | `motion_spring_sample_at_rest` | spring caller |
| spring.rs | `SpringConfig::validate` | `motion_spring_config_validate` | spring caller |
| spring.rs | `SpringConfig::is_finite` | `motion_spring_config_is_finite` | spring caller |
| spring.rs | `SpringConfig::sample` | `motion_spring_config_sample` | spring caller |
| spring.rs | `SpringConfig::settle_time` | `motion_spring_config_settle_time` | spring caller |
| spring.rs | `SpringConfig::easing` | `motion_spring_config_easing` | spring caller |
| spring.rs | `Keyframe` | `MotionKeyframe` | spring caller |
| spring.rs | `Keyframe.{offset, value}` | `MotionKeyframe.{offset, value}` | spring caller |
| spring.rs | `keyframes` | `motion_spring_keyframes` | spring caller |
| transition.rs | `transition` | `transitions/transition.lsrk` | static |
| transition.rs | `MAX_TRANSITIONS` | `MOTION_TRANSITION_MAX_TRANSITIONS` | static |
| transition.rs | `TransitionProperty` | `MotionTransitionProperty` | declaration holder |
| transition.rs | `TransitionProperty::All` | `MotionTransitionProperty.All` | declaration holder |
| transition.rs | `TransitionProperty::Property(0)` | `MotionTransitionProperty.Property + MotionTransitionPropertyPropertyData` | declaration holder |
| transition.rs | `TransitionProperty::BorderColor` | `MotionTransitionProperty.BorderColor` | declaration holder |
| transition.rs | `TransitionProperty::covers` | `motion_transition_property_covers` | declaration holder |
| transition.rs | `TransitionProperty::from_name` | `motion_transition_property_from_name` | declaration holder |
| transition.rs | `TransitionProperty::css_name` | `motion_transition_property_css_name` | declaration holder |
| transition.rs | `TimingFunction` | `MotionTimingFunction` | declaration holder |
| transition.rs | `TimingFunction::Easing(0)` | `MotionTimingFunction.Easing + MotionTimingFunctionEasingData` | declaration holder |
| transition.rs | `TimingFunction::Spring(0)` | `MotionTimingFunction.Spring + MotionTimingFunctionSpringData` | declaration holder |
| transition.rs | `Transition` | `MotionTransition` | declaration holder |
| transition.rs | `Transition.{property, duration, delay, timing}` | `MotionTransition.{property, duration, delay, timing}` | declaration holder |
| transition.rs | `TransitionError` | `MotionTransitionError` | declaration holder |
| transition.rs | `TransitionError::TooMany` | `MotionTransitionError.TooMany` | declaration holder |
| transition.rs | `TransitionError::NonFinite(0)` | `MotionTransitionError.NonFinite + MotionTransitionErrorNonFiniteData` | declaration holder |
| transition.rs | `TransitionError::NegativeDuration` | `MotionTransitionError.NegativeDuration` | declaration holder |
| transition.rs | `TransitionError::SpringDeclaresDuration` | `MotionTransitionError.SpringDeclaresDuration` | declaration holder |
| transition.rs | `TransitionError::SpringNegativeDelay` | `MotionTransitionError.SpringNegativeDelay` | declaration holder |
| transition.rs | `TransitionError::Easing(0)` | `MotionTransitionError.Easing + MotionTransitionErrorEasingData` | declaration holder |
| transition.rs | `TransitionError::Spring(0)` | `MotionTransitionError.Spring + MotionTransitionErrorSpringData` | declaration holder |
| transition.rs | `TransitionError::Display::fmt` | `motion_transition_error_fmt` | declaration holder |
| transition.rs | `Transition::INITIAL` | `motion_transitions_initial` | static |
| transition.rs | `Transition::new` | `motion_transition_new` | declaration holder |
| transition.rs | `Transition::validate` | `motion_transition_validate` | declaration holder |
| transition.rs | `Transition::is_finite` | `motion_transition_is_finite` | declaration holder |
| transition.rs | `Transition::governing` | `motion_transition_governing` | declaration holder |
| transition.rs | `Transition::starts` | `motion_transition_starts` | declaration holder |
| transition.rs | `Transitions` | `MotionTransitions` | declaration holder |
| transition.rs | `Transitions.{0}` | `MotionTransitions.{item0}` | declaration holder |
| transition.rs | `Transitions::NONE` | `MOTION_TRANSITIONS_NONE` | static |
| transition.rs | `Transitions::initial` | `motion_transitions_initial` | declaration holder |
| transition.rs | `Transitions::matching` | `motion_transitions_matching` | declaration holder |
| transition.rs | `Transitions::validate` | `motion_transitions_validate` | declaration holder |
| transition.rs | `Transitions::is_finite` | `motion_transitions_is_finite` | declaration holder |
| transition.rs | `Running::start` | `motion_running_start` | declaration holder |
| transition.rs | `Running::easing_progress` | `motion_running_easing_progress` | declaration holder |
| transition.rs | `Running::sample` | `motion_running_sample` | declaration holder |
| transition.rs | `Running::spring_frames` | `motion_running_spring_frames` | declaration holder |
| transition.rs | `Running::end_at` | `motion_running_end_at` | declaration holder |
| transition.rs | `Running::start_at` | `motion_running_start_at` | declaration holder |
| transition.rs | `Running::end_time` | `motion_running_end_time` | declaration holder |
| uikit.rs | `uikit` | `springs/uikit.lsrk` | static |
| uikit.rs | `EPSILON` | `MOTION_UIKIT_EPSILON` | static |
| uikit.rs | `MIN_DURATION` | `MOTION_UIKIT_MIN_DURATION` | static |
| uikit.rs | `MAX_END` | `MOTION_UIKIT_MAX_END` | static |
| uikit.rs | `MIN_RATIO` | `MOTION_UIKIT_MIN_RATIO` | static |
| uikit.rs | `Branch` | `MotionBranch` | spring caller |
| uikit.rs | `Branch::Textbook` | `MotionBranch.Textbook` | spring caller |
| uikit.rs | `Branch::Overdamped` | `MotionBranch.Overdamped` | spring caller |
| uikit.rs | `Resolved` | `MotionResolved` | spring caller |
| uikit.rs | `Resolved.{config, velocity, end, branch}` | `MotionResolved.{config, velocity, end, branch}` | spring caller |
| uikit.rs | `UikitError` | `MotionUikitError` | spring caller |
| uikit.rs | `UikitError::NonFinite` | `MotionUikitError.NonFinite` | spring caller |
| uikit.rs | `UikitError::Duration` | `MotionUikitError.Duration` | spring caller |
| uikit.rs | `UikitError::Ratio` | `MotionUikitError.Ratio` | spring caller |
| uikit.rs | `UikitError::Bounce` | `MotionUikitError.Bounce` | spring caller |
| uikit.rs | `UikitError::NoRoot` | `MotionUikitError.NoRoot` | spring caller |
| uikit.rs | `UikitError::EndTooLate` | `MotionUikitError.EndTooLate` | spring caller |
| uikit.rs | `UikitError::Coefficients(0)` | `MotionUikitError.Coefficients + MotionUikitErrorCoefficientsData` | spring caller |
| uikit.rs | `residual` | `motion_uikit_residual` | spring caller |
| uikit.rs | `duration_w` | `motion_uikit_duration_w` | spring caller |
| uikit.rs | `is_root` | `motion_uikit_is_root` | spring caller |
| uikit.rs | `in_band` | `motion_uikit_in_band` | spring caller |
| uikit.rs | `duration` | `motion_uikit_duration` | spring caller |
| uikit.rs | `bounce` | `motion_uikit_bounce` | spring caller |
| uikit.rs | `response` | `motion_uikit_response` | spring caller |
| uikit.rs | `core_animation_settle` | `motion_uikit_core_animation_settle` | spring caller |
| uikit.rs | `critical_settle` | `motion_uikit_critical_settle` | spring caller |
| uikit.rs | `sample` | `motion_uikit_sample` | spring caller |
| velocity.rs | `velocity` | `foundation/velocity.lsrk` | static |
| velocity.rs | `WINDOW` | `MOTION_VELOCITY_WINDOW` | static |
| velocity.rs | `VelocityTracker` | `MotionVelocityTracker` | tracker |
| velocity.rs | `VelocityTracker::new` | `motion_velocity_tracker_new` | tracker |
| velocity.rs | `VelocityTracker::reset` | `motion_velocity_tracker_reset` | tracker |
| velocity.rs | `VelocityTracker::push` | `motion_velocity_tracker_push` | tracker |
| velocity.rs | `VelocityTracker::estimate` | `motion_velocity_tracker_estimate` | tracker |
| word.rs | `word` | `foundation/word.lsrk` | static |
| word.rs | `is_number ← exact_num::is_css_number` | `motion_word_is_number` | input borrow |
| word.rs | `number` | `motion_word_number` | input borrow |
| word.rs | `strip_unit` | `motion_word_strip_unit` | input borrow |
| word.rs | `time` | `motion_word_time` | input borrow |
| word.rs | `time_like` | `motion_word_time_like` | input borrow |
| word.rs | `keyword` | `motion_word_keyword` | input borrow |
| word.rs | `EASING_KEYWORDS` | `MOTION_WORD_EASING_KEYWORDS` | static |
| word.rs | `easing_call` | `motion_word_easing_call` | input borrow |
| word.rs | `is_easing` | `motion_word_is_easing` | input borrow |
