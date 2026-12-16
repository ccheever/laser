# Types supplied by other crates

Each line lists the full size of its waiting Rust files from
[SEAMS.tsv](SEAMS.tsv). A file can have several dependencies.
The same lines must only be counted once for coverage. Paths are
relative to kernel/style. Existing provider files stay byte-identical
in vendor/. A locally joined private declaration still needs a public
provider interface for a direct import.

For StyleId and StyleMask, use the [style field selector](EXPORTS.md#style-field-ids-and-masks)
for checked ID, mask and iteration operations in the join. The two
requests below concern the provider's public interface and reexports.

| Owner | Rust type | K needed by style | Waiting paths | Lines |
|---|---|---|---|---:|
| exact-schema | `StyleId` | Expose bit and codec queries with a checked reverse lookup for generated fields. | `src/generated.rs`, `src/mono_text.rs`, `src/style/env.rs`, `src/style/grid.rs`, `src/style/relative.rs`, `src/style/wide/marks.rs`, `src/style_tree.rs` | 4,972 |
| exact-schema | `StyleMask` | Export four-word masks with sc_has and sc_next and the inherited and block masks. | `src/generated.rs`, `src/mono_text.rs`, `src/style/env.rs`, `src/style/finite.rs`, `src/style/grid.rs`, `src/style/wide/marks.rs`, `src/style_tree.rs` | 4,027 |
| exact-schema | `Metric` | Publish ScMetric with stable column, text and value accessors from metrics.lsrk. | `src/control.rs`, `src/style/metrics.rs`, `src/style/relative.rs`, `src/style_tree.rs` | 2,703 |
| cssparser (external) | `Parser` | Need decoded tokens, exact source ranges, escaped identifiers and nested-block cursors. No fleet owner assumed. | `src/style/calc/owner.rs`, `src/style/calc/parse.rs`, `src/style/calc/substitute.rs`, `src/style/calc/wire.rs`, `src/style/css.rs`, `src/style/env.rs`, `src/style/grid/parse.rs` | 2,629 |
| exact-motion | `Transitions` | Expose validated transition rows, iteration and finite checks. | `src/row_json.rs`, `src/style.rs`, `src/style/finite.rs`, `src/wire/codec.rs` | 2,414 |
| exact-motion | `Animations` | Expose validated animation rows, list bounds and lifetime transfer to the sampler. | `src/style.rs`, `src/style/finite.rs`, `src/wire/animation.rs`, `src/wire/codec.rs` | 2,371 |
| exact-color | `Wide` | Export the ColorWide components and missing mask from the existing conversion and mix code. | `src/gradient.rs`, `src/style/border.rs`, `src/style/wide.rs` | 1,741 |
| exact-schema | `PropId` | Publish ID-to-field and wire-to-ID mappings, preserving the nonordinal property order. | `src/control.rs`, `src/props.rs`, `src/style_tree.rs`, `src/svg/shape.rs` | 1,670 |
| exact-schema | `NodeType` | Publish checked node kind and control metadata for an incoming wire tag. | `src/control.rs`, `src/style_tree.rs`, `src/svg/shape.rs` | 1,409 |
| exact-color | `Interpolation` | Expose ColorInterpolation and two-endpoint sampling with missing component repair. | `src/gradient.rs`, `src/gradient/placed.rs` | 1,326 |
| exact-motion | `TimingFunction` | Expose curve tags and linear-stop ranges with the easing validator. | `src/wire/animation.rs`, `src/wire/codec.rs` | 1,233 |
| exact-schema | `FontFeatures` | Expose the ordered feature pairs, borrowed ranges and error spelling from fonts.lsrk. | `src/style.rs`, `src/style/features.rs` | 1,091 |
| exact-schema | `FontVariations` | Allow a retained, borrowed list of validated axis pairs with raw f32 payloads from fonts.lsrk. | `src/style.rs`, `src/style/variations.rs` | 1,091 |
| exact-schema | `ScaleCell` | Publish the column-to-cell lookup against the schema image. | `src/style/scale.rs` | 796 |
| exact-schema | `ScaleRow` | Export immutable row and name spans for iteration in SCALE order. | `src/style/scale.rs` | 796 |
| exact-schema | `ScaleSource` | Provide source and guideline text spans for measured cells. | `src/style/scale.rs` | 796 |
| exact-schema | `ScaleValue` | Read the typed scalar, stretch and text payload from a scale cell. | `src/style/scale.rs` | 796 |
| exact-svg-parse | `Path` | Publish SvgPath and command ranges, length, retention and projection from segment storage. | `src/clip.rs`, `src/corner.rs`, `src/svg/shape.rs` | 721 |
| exact-schema | `text::Paragraph` | Project paragraph flags, font metrics and width offers into the schema text API. | `src/mono_text.rs` | 537 |
| exact-schema | `text::TextRun` | Expose borrowed text and per-run style spans without a single concatenated u32 end. | `src/mono_text.rs` | 537 |
| exact-schema | `text::TextStyle` | Make the schema text style row accessible across module calls. | `src/mono_text.rs` | 537 |
| exact-schema | `Schema` | Return the failing field, error class and source offset from the schema image reader. | `build.rs` | 452 |
| serde_json (external) | `Error` | Need the pinned schema deserializer diagnostic including field name, line and column. | `build.rs` | 452 |
| exact-svg-parse | `Affine` | Publish SvgAffine and the existing affine operations as an importable interface. | `src/svg/shape.rs`, `src/svg/transform.rs` | 314 |
| smol_str (external) | `SmolStr` | Need short inline strings and shared immutable long strings with stable borrows. | `src/props.rs` | 261 |
| exact-svg-parse | `TransformList` | Expose retained SvgTransform rows with CSS, projection and finite checks. | `src/style/finite.rs`, `src/svg/transform.rs` | 187 |
| exact-svg-parse | `ViewBox` | Expose the parsed view box and the transform against a destination rectangle. | `src/svg/shape.rs` | 177 |
| exact-motion | `Keyframes` | Publish the frame and ordered value storage owner and retain and release calls. | `src/wire/animation.rs` | 153 |
| exact-motion | `Value` | Expose the typed per-property frame payload and sampler validation. | `src/wire/animation.rs` | 153 |
| exact-schema | `vocabulary` | Continue to supply the generated module and enum tables, including symbols and bar predicates. | `src/generated.rs`, `src/lib.rs` | 99 |
| exact-schema | `SnapAlign` | Expose the snap ordinal and an absent alignment with the schema vocabulary. | `src/style/snap.rs` | 45 |

## Available motion parsers

The copies at [motion_style](vendor/motion/shared/motion_style.lsrk),
[motion_style_core](vendor/motion/shared/motion_style_core.lsrk)
and [motion_slots](vendor/motion/shared/motion_slots.lsrk) form a
sibling module set. Keep the [libm notice](vendor/motion/shared/libm-LICENSE.txt)
with the set. Use motion_style_parse_into for transition, animation,
timing or property text. [motion_slot_edits](vendor/motion/shared/motion_slot_edits.lsrk)
adds typed shorthand updates. The pending rows above concern typed
storage, validation and release across sampler and wire boundaries.
The style linker already calls the provider's full transition and
animation parsers for its linked and unlinked reads.
