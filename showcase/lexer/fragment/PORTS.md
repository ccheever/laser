# Original test identity mapping

[observed] These 28 named tests port the 23 public tests in
[`goldens.lsr`](../../../ladder/02-lexer/laser/goldens.lsr) and five in
[`tests.lsr`](../../../ladder/02-lexer/laser/tests.lsr). Each appears once among the 28 ports (five additional `directed:` tests are separate),
with its original name; the five authored tests also retain their original `#[id]` annotations. Golden spans are derived from the checked-in source
bytes and golden line/column/kind records; refusal messages stay in `project`.

| Fragment test identity | Original (under ladder/02-lexer/laser) | Observation |
|---|---|---|
| `c01_indent` | `goldens.lsr`: `c01_indent` / `public/c01_indent` | all raw records, counts and consumed |
| `c02_blank_comment_dedent` | `goldens.lsr`: `c02_blank_comment_dedent` / `public/c02_blank_comment_dedent` | all raw records, counts and consumed |
| `c03_bracket_multiline` | `goldens.lsr`: `c03_bracket_multiline` / `public/c03_bracket_multiline` | all raw records, counts and consumed |
| `c04_open_bracket_then_decl` | `goldens.lsr`: `c04_open_bracket_then_decl` / `public/c04_open_bracket_then_decl` | all raw records, counts and consumed |
| `c05_attributes_only_rule` | `goldens.lsr`: `c05_attributes_only_rule` / `public/c05_attributes_only_rule` | all raw records, counts and consumed |
| `c06_idents_hyphens_vendor` | `goldens.lsr`: `c06_idents_hyphens_vendor` / `public/c06_idents_hyphens_vendor` | all raw records, counts and consumed |
| `c07_numbers` | `goldens.lsr`: `c07_numbers` / `public/c07_numbers` | all raw records, counts and consumed |
| `c08_strings_escapes` | `goldens.lsr`: `c08_strings_escapes` / `public/c08_strings_escapes` | all raw records, counts and consumed |
| `c09_templates` | `goldens.lsr`: `c09_templates` / `public/c09_templates` | all raw records, counts and consumed |
| `c10_hex_colors` | `goldens.lsr`: `c10_hex_colors` / `public/c10_hex_colors` | all raw records, counts and consumed |
| `c11_punct` | `goldens.lsr`: `c11_punct` / `public/c11_punct` | all raw records, counts and consumed |
| `c12_empty` | `goldens.lsr`: `c12_empty` / `public/c12_empty` | all raw records, counts and consumed |
| `c13_only_comment` | `goldens.lsr`: `c13_only_comment` / `public/c13_only_comment` | all raw records, counts and consumed |
| `c17_bracket_block` | `goldens.lsr`: `c17_bracket_block` / `public/c17_bracket_block` | all raw records, counts and consumed |
| `e01_tab_indent` | `goldens.lsr`: `e01_tab_indent` / `public/e01_tab_indent` | all raw records, counts and consumed |
| `e02_bad_dedent` | `goldens.lsr`: `e02_bad_dedent` / `public/e02_bad_dedent` | all raw records, counts and consumed |
| `e03_number_overflow` | `goldens.lsr`: `e03_number_overflow` / `public/e03_number_overflow` | all raw records, counts and consumed |
| `e04_bad_escape` | `goldens.lsr`: `e04_bad_escape` / `public/e04_bad_escape` | all raw records, counts and consumed |
| `e05_unterminated_string` | `goldens.lsr`: `e05_unterminated_string` / `public/e05_unterminated_string` | all raw records, counts and consumed |
| `e07_unterminated_template` | `goldens.lsr`: `e07_unterminated_template` / `public/e07_unterminated_template` | all raw records, counts and consumed |
| `e08_hex_short` | `goldens.lsr`: `e08_hex_short` / `public/e08_hex_short` | all raw records, counts and consumed |
| `e10_unexpected_char` | `goldens.lsr`: `e10_unexpected_char` / `public/e10_unexpected_char` | all raw records, counts and consumed |
| `e11_multiple_errors_recovery` | `goldens.lsr`: `e11_multiple_errors_recovery` / `public/e11_multiple_errors_recovery` | all raw records, counts and consumed |
| `UTF-8 spans and JSON escaping` | `tests.lsr`: `UTF-8 spans and JSON escaping` | lexer assertions; wrapper changes below |
| `refusals stop at twenty and recover bracket depth` | `tests.lsr`: `refusals stop at twenty and recover bracket depth` | lexer assertions; wrapper changes below |
| `trailing slash escape and invalid color boundary` | `tests.lsr`: `trailing slash escape and invalid color boundary` | lexer assertions; wrapper changes below |
| `native entry point through fake capabilities` | `tests.lsr`: `native entry point through fake capabilities` | lexer assertions; wrapper changes below |
| `benchmark` | `tests.lsr`: `benchmark` | lexer assertions; wrapper changes below |

[inferred] Per FRAGMENT.md §6, the mixed UTF-8/JSON test retains UTF-8 and
escaped-string source spans; its JSON value/escaping assertion moves to the Rust
`projection_ports_host_expectations` test, using shared `project`.
[observed] The original constructed an artificial value token with a six-byte
span for four escaped characters. A legal quoted source needs ten bytes;
`project` derives end columns from byte spans, so the synthetic (2,3,9) becomes
(2,3,13), preserving the original string value, line and starting column.
[inferred] This is a wrapper-assertion adaptation, not a change to lexer spans. The trailing
slash test retains refusal id and position; its message moves there too.
The fake-capabilities test supplies the same `x\n` bytes directly and checks
its three raw tokens; the shared harness projection is checked in Rust.
The benchmark retains 40 actual lexer calls and the 1040-token assertion,
omitting `trace_value`. These are projection ports, not unchanged host tests
executing in Lean. Test setup, owned lists and padding are outside the entry's
static call closure. Five directed Laser tests live in `directed.lsr`; Rust directed cases are in
`src/tests.rs`; they are not counted among the 28 ports.
