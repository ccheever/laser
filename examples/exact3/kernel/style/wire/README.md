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
