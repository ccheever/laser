# exact-num in Laser K

Experimental port of Exact3 fa6a2bcc. The Rust crate remains the reference.
Join these sources in dependency order for shared record types. All state is
per call. The caller owns input bytes, piece descriptors and destination storage.
K owns the working arrays, rounding, grammar, cursor and decision to publish.
No host callbacks, heap or retained references are needed.

## Interface and ownership

| Rust public item | K entry or representation | Owner and result |
|---|---|---|
| parse_f64, parse_f32 | num_parse_f64, num_parse_f32 | K reads ASCII, returns NumDecimal with raw bits and status 0 on success. The low 32 bits hold binary32. |
| ParseFloatError, Display, Debug, Error, Clone, Eq | NumDecimal.status and num_error | K returns 1 for empty, 2 for invalid. Copy and compare the tag. K writes the diagnostic. There is no nested cause. |
| roundtrip_basis_points | num_roundtrip_basis_points | K returns NumPoints with present flag and signed value. |
| is_css_number | num_is_css_number | K returns a grammar decision. |
| css_f32, css_f64, css_percent | num_css_f32, num_css_f64, num_css_percent | K returns NumDecimal, status 0 for Some and 2 for None. |
| date, date::MONTHS, date::WEEKDAYS | date.lsrk, num_month, num_weekday | K stores English names and writes a zero-based selection. |
| date::civil | num_civil | K returns NumDate with year, month and day. |
| Shortest(f64), Shortest32(f32), Exponent(f64), Fixed(f64, usize), ShortestDebug(f64) | num_format with modes 0, 1, 2, 3, 4 respectively | Caller passes float bits by value and u32 fractional places. K owns digits and layout. Use mode 4 for both debug forms of ShortestDebug. |
| Derived Debug on the four Display wrappers | num_debug | K formats the named tuple, including alternate pretty printing. |
| js, push_js | num_js, num_push_js | K writes JavaScript text from binary64 bits, starting at zero or appending. |
| Piece, Piece::push_to | num_piece | K dispatches one tag and payload. |
| Piece for str, String, Rc<str>, shared references | tag 0, byte range in borrowed UTF-8 | Caller keeps storage alive. References use the same descriptor as the referent. Custom pieces may supply their rendered bytes. |
| Piece for char, bool | tags 1, 2 | K validates and encodes a scalar or boolean. |
| Piece for u8, u16, u32, u64, usize | tag 3 | Caller widens to u64. K writes digits. |
| Piece for i32, i64, isize | tag 4 | Caller sign extends to i64 and passes its bits. K writes sign and digits. |
| Piece for Shortest, Shortest32 | tags 5, 6 | K formats the payload bits. |
| fill, text! | num_fill | K fills a fresh prefix from template and arguments. |
| fill_into, push_text! | num_fill_into | K appends to an existing prefix. The same calls serve as the K equivalents of the macros. |

Lengths and indices fit u32. Input grammar accepts only ASCII, which
excludes invalid UTF-8. Templates and strings require UTF-8 validation.
Use round-to-nearest even with gradual underflow. Pass NaNs as integer
bits. Writers use an exclusive destination slice. Only consume a new
prefix on success. Discard unpublished output on an unexpected trap.

The Rust files under oracle are test and measurement drivers only.
