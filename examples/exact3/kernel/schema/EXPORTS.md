# Shared schema interfaces

Copy the listed files from [shared](shared/) into one directory beside the importing K file. Preserve their names. Each public record has a single defining file. Import the records used in a signature, including nested types, directly from that file. [The consumer tests](oracle/consumer.lsrk) show the imports. These are K modules with no Rust, ABI shim or host callback. The public names, record layouts, tags and column orders below are fixed.

| File to vendor | Also vendor | Contents |
|---|---|---|
| [sc_support.lsrk](shared/sc_support.lsrk) | none | ScSpan, numeric and UTF-8 support, ordered font pairs |
| [sc_schema.lsrk](shared/sc_schema.lsrk) | sc_support.lsrk | Pinned image, vocabulary, masks, metrics, scale and predicates |
| [sc_reader.lsrk](shared/sc_reader.lsrk) | sc_support.lsrk | JSON indexing and schema diagnostics |
| [sc_text.lsrk](shared/sc_text.lsrk) | sc_support.lsrk and sc_schema.lsrk | Text style, run, paragraph and measurement records |

An absent ID, index or text result is 0xffffffff. A short byte destination returns 0xfffffffe. Discard unpublished bytes on either failure. Successful byte writers return a byte count. ScSpan holds u32 offsets a and b for the half-open range [a,b) in the specified buffer. The immutable schema module owns the ROM. Callers own editable buffers and every other borrowed range.

## Vocabulary and generated fields

All entries in this section come from sc_schema.lsrk.

| Rust item and consumer | Stable K form |
|---|---|
| StyleId for kernel/style | The u32 bit is the ID. sc_style_bit(field) finds the exact field, sc_style_from_bit checks the reverse lookup and sc_style_codec returns codec 0 through 42. sc_style packs the codec and flags. sc_name with family StyleId writes the field. sc_descriptor exposes codec details. |
| StyleMask for kernel/style | Four u64 words in ascending bit order. sc_has, sc_next (inclusive), sc_set, sc_algebra and sc_mask operate directly on caller storage. sc_inherited_mask writes the inherited set. sc_block_mask selects rare (0), cold (1) or ordinary (2). sc_mask modes 0 through 9 select empty, all, layout, text, inherited, reserved, rare, cold, ordinary or singleton. |
| Metric for kernel/style | ScMetric holds tag (u32), number (f64) and text (opaque u32 image reference). sc_metric_value checks the row and column. The tags 0 through 3 mean number, text, em and rem. A missing tag indicates invalid input. sc_metric_text writes resolved text including implicit unset. sc_metric_name returns a ROM span. sc_metric_flags gives the kind in the low two bits and length in bit 2. sc_named checks the style kind. sc_metric, sc_length_in and sc_number_in retain the buffer interfaces. Columns 0 through 5 are Web, iOS, Mac, Neutral, Material and Terminal. |
| PropId and SCHEMA_DIGEST for semantics/difftest and kernel/style | sc_prop_at takes the declaration index. sc_prop_from_wire checks a sparse u32 wire ID. sc_prop_field writes the field, sc_prop returns kind and flags, and sc_find with family PropId looks up a name. The first declaration is decoding at ID 312. ID 18 is absent and 326 is valid. sc_digest returns the exact u64 revision digest and sc_version the schema version. |
| NodeType for kernel/style and apple | sc_node_from_wire checks the tag before use. sc_node gives the predicate bits, sc_control classifies the node with its type, role and value presence. sc_control_field, sc_control_host and sc_fidelity expose the corresponding control metadata. |
| OverflowWrap and WhiteSpace for apple | sc_overflow_wrap accepts 0 normal, 1 break-word, 2 anywhere. sc_white_space accepts 0 normal, 1 pre-wrap, 2 nowrap, 3 pre-line, 4 pre. Invalid tags return the absent ID. These scalars can travel with the caller's plan. |
| vocabulary for kernel/style | sc_count, sc_id, sc_wire, sc_find, sc_name and sc_default cover the generated families. sc_enum_from_name handles style enums. sc_symbol and sc_icon expose symbol operations. sc_bar, sc_facts, sc_rel_has, sc_row_box, sc_tree_flags and sc_header expose bar classification and projection. See [the interface table](README.md) for operation codes. |
| SnapAlign for kernel/style | sc_snap_align takes a ScrollSnapAlign wire tag and the vertical flag. It returns 0 start, 1 center, 2 end or the absent ID for none or invalid input. |

## Fonts and text

| Rust item for kernel/style | File to vendor and stable K form |
|---|---|
| FontVariations | sc_support.lsrk. sc_font_store with axes true writes at most eight distinct pairs starting at the caller's word offset. ScFontList holds status and a borrowed words span. Each ScFontPair has valid, tag and value fields. The tag is four printable ASCII bytes packed big-endian and value is the raw finite f32 word, including negative zero. |
| FontFeatures | sc_support.lsrk. Use axes false for up to 16 pairs with unsigned values through 65535. Duplicates keep first position and last value. sc_font_range validates retained spans, sc_font_at reads a pair, sc_font_error writes the spelling of parse errors 17 through 22. Status 23 denotes invalid input encoding or storage. Only publish a span on status 0. Retain its words unchanged for all borrowers. sc_font_get and sc_font_css take the exact word subslice. |
| text::TextStyle | sc_text.lsrk. ScStyle carries numeric and enum fields and separate features and variations spans into the retained word buffer. sc_initial and sc_scaled construct values. |
| text::TextRun | sc_text.lsrk. ScRun carries a text byte span and its own ScStyle, inline box and edges. sc_run and sc_run_ref construct and project the range. Pass each run's own byte slice and word buffer to sc_run_valid. Runs do not share a cumulative byte limit. |
| text::Paragraph | sc_text.lsrk. sc_paragraph takes the strut style and returns ScParagraph. Its flags and strut travel with ScMeasure through sc_measure, alongside the run range, ScOffer, exclusions and ScAtoms. sc_definite, sc_max_content, sc_offer_valid, sc_ascent, sc_trimmed and sc_metrics_valid cover offers and font metrics. |

## Scale

Vendor sc_schema.lsrk with sc_support.lsrk for all four rows. The five scale columns in order are iOS, Mac, Neutral, Material and Terminal. Use sc_span_bytes for a ROM span. A missing span is [0,0).

| Rust item for kernel/style | Stable K form |
|---|---|
| ScaleRow | Iterate from zero to sc_scale_count exclusive. sc_scale_row returns ScScaleRow with id and name in SCALE order. |
| ScaleCell | sc_scale_cell(id,column) returns ScScaleCell with value and source. Both tags are absent for an invalid index. |
| ScaleValue | ScScaleValue has a u32 tag and f64 number. Tags 0, 1, 2 mean pixels, cells and full. |
| ScaleSource | ScScaleSource has a u32 tag and two ROM spans, name and why. Tags 0 through 5 mean metric, stretch, measured, guideline, full and terminal. Metric names omit the leading equals sign. Only stretch has a reason. |

## Schema reader for kernel/style

Vendor sc_reader.lsrk and sc_support.lsrk. Import ScRead, sc_read and sc_read_field from sc_reader.lsrk and ScSpan from sc_support.lsrk. Pass the original UTF-8 source, typed flag, mutable image and mutable u32 child-reference stack to sc_read. ScRead has u32 size, error and offset, followed by field (ScSpan). The caller owns the source and both writable buffers. A successful image uses the existing sc_compile format. Discard both writable prefixes on failure.

The offset is a zero-based byte position in the original source. The end of input is s.len. A bad token points to its start, an invalid escape to the offending byte, and a missing field to the closing brace. Use sc_read_field with the original input and result to copy the innermost field name. It returns the source spelling without quotes, including any escapes. It supplies the expected name for a missing field and the absent ID when there is no field. Treat the field descriptor as opaque.

| Error | Meaning |
|---:|---|
| 0 | Success, size bytes of image published |
| 1 | Malformed JSON |
| 2 | Malformed UTF-8 |
| 3 | Image capacity exhausted |
| 4 | Child-reference capacity exhausted |
| 5 | Nesting would exceed 64 levels |
| 6 | Field type or integer range |
| 7 | Missing required field |
| 8 | Duplicate declared field |
| 9 | Unknown role field |

Use typed false for general JSON. Typed true additionally checks the schema root, declared object fields and required keys, style and host types, integer widths, enum definitions, and the outer array shapes. Unknown extensions are accepted except in closed role records. The caller still applies table-specific constraints such as tuple widths, codec semantics, measured-source bindings and cross-row validation. This interface reports structured diagnostics. Exact serde_json message formatting is outside it.

## Reproduction

Run bash oracle/shared.sh from the crate with the K-only environment in README.md. The script checks the generated files against the K sources, copies just these four modules and the standalone consumer to scratch, runs optimized native, sanitizer and Pilot, and builds and runs the Wasm consumer. The normal check also compares typed and generic reader output byte for byte on the complete pinned input. After changing a source, regenerate the committed files with python3 publish.py --write.
