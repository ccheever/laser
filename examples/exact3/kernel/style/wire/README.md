# Wire and row JSON

Run `./check.sh` in this directory for all comparisons. Use
`./check.sh build` to compile without the Rust source. See the
[calling convention](NOTES.md), [findings](research.md) and
[per-file status](coverage.csv).

Use `./check.sh bench` to collect nine rotated triples of optimized
stock, K and stock control timings with peak process RSS. The wire
workload covers a backpatch, alignment, UTF-8, typed dimensions,
a refused number, JSON and release. The position-try workload is
the shared style reference. See [raw samples](baseline.json).

## Integration boundary

The joined library follows the parent [plan](../PLAN.md). The local
runner reuses the lead's production join, locked workspace, bindings,
test-report validation and fault checks. It enables compatible
component overlays and runs the original style and SVG file suites.
SVG file exercises the shared style implementation through paint,
filter and other entries. It has no direct wire calls. The additional
wire example exercises every direct binding and checks that skipping
the call or replacing its result independently changes the outcome.
The group evidence leaves the lead's crate-wide flag unset.

The K call owns the cursor within a borrowed window, reservations,
typed tag selection, byte layout, truncation and validation order,
number formatting and JSON escaping. Motion decoding counts the
whole unpublished result, then validates the staged columns in K.
String or comparison payloads can require a second component call.
The grid, calc, color and CSS producers retain their own tables.

The Rust bridge passes enum fields and converts returned fields
and errors to the public types. It owns Rust allocations, borrows
and their absolute positions, appends to the caller's String or
Vec, and projects the component CSS and registry payloads. The
public const helpers, buffer accessors and live registry handoffs remain
in Rust. K chooses the grid request and decides whether to admit the response. No generated binding or harness line counts as coverage.

## Reproducing evidence

The default run rebuilds the fixed oracle on the pinned toolchain and
checks stock and integrated output, all three K test arms, Node wasm,
two generated comparisons, runtime call faults and seeded changes.
The example also exercises whole grid and comparison values, a moving
color, large text and a noncanonical NaN. The typed generator compares
the full results of a million calls per entry across five component
paths. Temporary answers are streamed to the build directory.

Set `KS_FORCE_FAULTS=1` to force the negative runs. The recorded
controls and input hashes live under oracle. Run `python3 -B
oracle/sweep.py` to use kmutate on the source manifest or set
`KS_SWEEP_UNITS` to the edited file names. It uses two jobs. The
sweep records identify the source and fixture used at the time.
See [counts](oracle/sweeps.tsv) and [equivalent changes](mutation-survivors.tsv).

The Rust bridge includes 201 codec, 19 dimension, 258 JSON and
348 motion lines. The overlay script has 111 lines including inline
replacements. Reference, private access, examples, generators and
benchmark account for 1,300 Rust lines. These figures exclude the
lead's common harness and generated bindings. No scaffold is credited.

Raw scalar words preserve floating-point bits, including signed
zero. Line and dimension validation rejects nonfinite values
where the Rust original does. Row JSON numbers normalize both
zero signs to zero and nonfinite values to zero. A length line
height uses the component's binary32 spelling. No platform
transcendental operations are introduced.

## Public K interface for the joined crate

The following names are the group contract. See coverage.csv for
implemented portions. Each Reader operation borrows immutable storage
and commits complete fields to a KsReader. Each Writer operation borrows
exclusive storage under a KsWriter. The enclosing application owns the
allocation across calls. A failed reservation publishes no bytes.
The final Rust ABI must still return a borrowed str or an owned Vec.
The containing module is represented by SOURCES.txt, with the private
animation methods joined into the public codec surface.

| Rust module | Public items | K names | Owner |
|---|---|---|---|
| wire/mod | `codec` | module prefixes as below | defining group |
| wire/animation | `Reader::animations` | `ks_reader_animations` | codec call |
| wire/animation | `Writer::animations` | `ks_writer_animations` | codec call |
| wire/codec | `Reader` | `KsReader` | codec call |
| wire/codec | `Writer` | `KsWriter` | codec call |
| wire/codec | `MAX_STRING_BYTES`, `align8` | `ks_wire_codec_max_string_bytes`, `ks_wire_codec_align8` | codec call |
| wire/codec | `Reader::new`, `Reader::remaining`, `Reader::position`, `Reader::is_empty`, `Reader::bytes` | `ks_reader_new`, `ks_reader_remaining`, `ks_reader_position`, `ks_reader_is_empty`, `ks_reader_bytes` | codec call |
| wire/codec | `Reader::align8`, `Reader::u8`, `Reader::u16`, `Reader::u32`, `Reader::u64` | `ks_reader_align8`, `ks_reader_u8`, `ks_reader_u16`, `ks_reader_u32`, `ks_reader_u64` | codec call |
| wire/codec | `Reader::i16`, `Reader::i32`, `Reader::i64`, `Reader::f32`, `Reader::f64` | `ks_reader_i16`, `ks_reader_i32`, `ks_reader_i64`, `ks_reader_f32`, `ks_reader_f64` | codec call |
| wire/codec | `Reader::string`, `Reader::line_height`, `Reader::dimension`, `Reader::color`, `Reader::vec2` | `ks_reader_string`, `ks_reader_line_height`, `ks_reader_dimension`, `ks_reader_color`, `ks_reader_vec2` | codec call |
| wire/codec | `Reader::color_value`, `Reader::optional_color`, `Reader::auto_i32`, `Reader::tracks`, `Reader::placement` | `ks_reader_color_value`, `ks_reader_optional_color`, `ks_reader_auto_i32`, `ks_reader_tracks`, `ks_reader_placement` | codec call |
| wire/codec | `Reader::transitions`, `Reader::style_mask` | `ks_reader_transitions`, `ks_reader_style_mask` | codec call |
| wire/codec | `Writer::new`, `Writer::len`, `Writer::is_empty`, `Writer::as_slice`, `Writer::clear` | `ks_writer_new`, `ks_writer_len`, `ks_writer_is_empty`, `ks_writer_as_slice`, `ks_writer_clear` | codec call |
| wire/codec | `Writer::into_vec`, `Writer::bytes`, `Writer::pad8`, `Writer::u8`, `Writer::u16` | `ks_writer_into_vec`, `ks_writer_bytes`, `ks_writer_pad8`, `ks_writer_u8`, `ks_writer_u16` | codec call |
| wire/codec | `Writer::u32`, `Writer::u64`, `Writer::i16`, `Writer::i32`, `Writer::i64` | `ks_writer_u32`, `ks_writer_u64`, `ks_writer_i16`, `ks_writer_i32`, `ks_writer_i64` | codec call |
| wire/codec | `Writer::f32`, `Writer::f64`, `Writer::string`, `Writer::put_u32_at`, `Writer::line_height` | `ks_writer_f32`, `ks_writer_f64`, `ks_writer_string`, `ks_writer_put_u32_at`, `ks_writer_line_height` | codec call |
| wire/codec | `Writer::dimension`, `Writer::color`, `Writer::vec2`, `Writer::color_value`, `Writer::optional_color` | `ks_writer_dimension`, `ks_writer_color`, `ks_writer_vec2`, `ks_writer_color_value`, `ks_writer_optional_color` | codec call |
| wire/codec | `Writer::auto_i32`, `Writer::tracks`, `Writer::transitions`, `Writer::placement`, `Writer::style_mask` | `ks_writer_auto_i32`, `ks_writer_tracks`, `ks_writer_transitions`, `ks_writer_placement`, `ks_writer_style_mask` | codec call |
| row_json | `row_json` | `ks_row_json_row_json` | codec call |

Motion readers build indexed lists with name spans, timing
functions, frames, values and optional dark overrides. K owns the
temporary indices, validation order, property widths and byte order.
The Rust bridge packs and unpacks typed records at the boundary.
A row JSON call borrows a row and its referenced component values
until the final write. The row owner supplies CSS from each component
whose spelling is defined outside row_json.rs.
