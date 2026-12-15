# Properties and text

Run `./check.sh` here in the crate environment to rebuild,
compare and write evidence.json. Use `./check.sh build` for
the K-only production library. See [the ABI](NOTES.md) and
[the file ledger](coverage.csv). All entries below use the
`ks_pt_` prefix.

| Rust surface | K entry | Rust work still present |
|---|---|---|
| PropList get, str, bool, contains, set, remove, heading, link | position, update, heading, link | PropValue variants, typed access, conversions and SmolStr storage. List construction, iteration, len, is_empty and clear. |
| control_kind, default_control_size, is_option_node and option_label | control, size, option, label | Typed property reads, Choice and ControlKind carriers, lookup of the requested current metric and final string allocation |
| Range of, sanitize and shown, Progress of and fraction | range, sanitize, progress, fraction | Carriers, numeric field access and raising the requested clamp panic |
| text_maxlength and limit_text | maxlength, limit | Input type default, conversion to platform index and final borrow |
| decorations Range::clamped, Edit::between and boundary, Decorations::resolve | clamp, edit, boundary, resolve | Span, Decorations and Resolved own the names, text and output vector |
| Monospace::measure | measure | Default font, FromStyleRows from_style and from_rows, the TextStyle and Paragraph projection, TextRun and other schema carriers and scratch allocation |
| TextDecorationLine, ScrollSnapType, ScrollSnapAlign and TouchAction | enum, name, flags | Published enums, SnapAlign, ALL slices, static packed spelling storage and test modules |
| FontFeatures and FontVariations parse, check, get, css and from_axes where applicable | font, lookup, font_text, axes | Fixed typed arrays, returned borrows, feature error strings and public carriers |

The raw bindings take ordinary scalar and slice arguments. The
generated comparison shares the bridge and packer used by the
integrated build, while stock answers come from the original
methods. It records positive and negative outcomes per entry.
For numeric and text functions with no parse failure this means
the two sides of a branch, such as a positive displayed value,
a stepped range, an edit, a baseline or a nonempty label.

All non-NaN results compare by bits, including the sign of
zero. Generated arithmetic compares NaNs by class. The reference
uses libm 0.2.16 for round and floor, with a separate count of
differences from native platform operations. The map comparison
uses a second stream with the same seed. At every step it checks
the previous payload, the key order and every live value. These
state transitions do not inflate the grammar entry count.

The adapter uses 35 added lines in the four style source
modules, one module declaration, 59 added in schema source
and 13 in its private build script. The shared bridge takes
185 Rust lines and the packer 52. The example, reference and
generator take 1,083 lines plus a 33-line math observer.
These counts exclude the generated bindings. No adapter or
oracle lines are counted as ported source.
