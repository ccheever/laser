# Wire and row JSON

Run `./check.sh` in this directory for all comparisons. Use
`./check.sh build` to compile without the Rust source. See the
[calling convention](NOTES.md), [findings](research.md) and
[per-file status](coverage.csv).

| Rust entry | K entry | Retained carrier or work |
|---|---|---|
| align8, Reader::align8 and Writer::pad8 | ks_wire_pad | Rust const helper, skip and storage resize |
| Reader::new, position, remaining, is_empty and bytes | ks_wire_take | Rust holds the borrowed slice and publishes the next position |
| Reader::u8, u16, u32, u64, i16, i32, i64, f32, f64 and color | ks_wire_decode | Signed casts, bit casts and typed Color in Rust |
| Reader::string, line_height, dimension, vec2, color_value, optional_color, auto_i32 and style_mask | ks_wire_decode | Rust borrows UTF-8 text with a second validity check, builds typed values, requests Comparison and color payloads and checks the reserved mask |
| Reader::tracks, tracks_for_style, placement and placement_for_style | ks_wire_decode for the string, then the grid group | Grid conversion and final span validation |
| Reader::timing_function, transitions and animations | ks_wire_sequence and ks_wire_motion | Typed reconstruction and motion evaluator validation |
| Writer::new, clear, len, is_empty, as_slice, into_vec and bytes | Host buffer | Rust allocation, borrowing and release |
| Writer::u8, u16, u32, u64, i16, i32, i64, f32, f64, put_u32_at, color and string | ks_wire_encode | Signed and float projection, byte append and patch location |
| Writer::line_height, dimension, vec2, color_value, optional_color, auto_i32 and style_mask | ks_wire_encode | Typed projection and retrieval of comparison and color payloads |
| Writer::timing_function, animations, transitions, tracks and placement | ks_wire_motion for component arity and dark pairs, ks_wire_encode for fields | Rust walks the declared list and selects fields, requests component CSS and writes suffix bytes |
| row_json, num and quote | ks_wire_json | Rust projects the enum, looks up borrowed component strings and appends UTF-8 |
| wire/mod.rs | None | Only two module declarations |

The integrated workspace adds 216 Rust lines in the codec
including its helper methods, 11 in animation, one in the
module selector and 124 in row JSON. The example, reference,
private access and generator contain 835 Rust lines. Part of
the reference is shared typed projection. None of these lines
or the generated bindings counts as ported code.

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

Motion readers will build indexed lists with name spans, timing
functions, frames, values and optional dark overrides. K owns the
temporary indices, validation order, property widths and byte order.
The Rust bridge packs and unpacks typed records at the boundary.
A row JSON call borrows a row and its referenced component values
until the final write. The row owner supplies CSS from each component
whose spelling is defined outside row_json.rs.
