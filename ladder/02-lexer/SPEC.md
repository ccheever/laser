# Rung 2 construction: an indent-aware lexer

You are writing the lexer of a small declarative language, exactly as its
existing implementation behaves. The implementation is the oracle: the
`fixtures/public/*.exact` inputs and their `*.jsonl` goldens were produced by
it, and your lexer must reproduce every golden byte for byte in the output
format below. The rules are stated here in full; where the prose and a
golden disagree, the golden wins and the disagreement is worth a diary entry.

## Input and output

Input is one UTF-8 text. Output is one JSON object per line: for a token,
`{"token":KIND,"line":L,"col":C,"end_col":E}`; when the input is refused,
instead one line per refusal, `{"error":ID,"message":TEXT,"line":L,"col":C}`,
and no tokens. `KIND` is one of `{"ident":"text"}`, `{"number":N}` (N a JSON
number; compare as a 64-bit float), `{"str":"text"}`, `{"template":"raw"}`,
`{"punct":"=="}`, `"newline"`, `"indent"`, `"dedent"`, `"eof"`. Strings in
JSON are escaped the usual way (`\"`, `\\`, `\n`, `\t`). Lines count from 1;
columns count from 1 in bytes; `end_col` is the column just after the token.
A line's refusal is reported at most once; after 20 refusals lexing stops.

## Lines, indentation, comments

The text is split into lines. A line whose content (after trailing-space
trim) is empty or starts with `//` is skipped entirely. Otherwise the
indentation is the number of leading bytes before the first non-space
character. At bracket depth zero: a tab among the indentation bytes is the
refusal `syntax-tab-indent` ("indent with spaces, not tabs") at (line, 1).
Indentation levels form a stack starting at `[0]`; a deeper indent pushes
and emits `indent`; a shallower one pops and emits one `dedent` per level
closed; after popping, if exactly one level was popped and the indent is
still deeper than the new top and the block just closed held only
attribute lines (every non-empty line of the block, from the last `indent`
to here, is `ident` `=` …, with no `dedent` inside it), the `dedent` is
withdrawn and the indent is pushed instead (an element's continued
`name=` lines may sit deeper than its children). If the indent then
matches no enclosing level: `syntax-bad-dedent` ("indentation does not
match any enclosing level") at (line, 1). `indent` and `dedent` tokens are
reported at (line, 1, 1).

Inside brackets (`(`, `[`, `{` increase depth; `)`, `]`, `}` decrease it, not
below zero) newlines and indentation are ignored: no `newline`, `indent`,
or `dedent` is emitted and indentation is not checked. Exception: a line
with zero indentation whose first word (letters and digits) is one of
`component`, `font`, `shape`, `style`, `fn`, `test` ends an open bracket
run: depth resets to zero and a `newline` is emitted first, positioned at
the end of the last token (its line, and `col = end_col` of that token;
`end_col` the same), or at (line, 1) if there is none.

Within a line, spaces separate tokens; `//` starts a comment that runs to
the end of the line. At depth zero the line ends with a `newline` token at
(line, col after the last content byte).

## Tokens

- **Identifier**: starts with an ASCII letter or `_`, or with one of the
  vendor prefixes `-webkit-`, `-apple-`, `-exact-` when a letter follows the
  prefix and the whole name is followed (after spaces or tabs) by `=` but not
  `==`; continues with letters, digits, `_`, or a `-` that is immediately
  followed by a letter (so `font-size` is one identifier and `x-1` is
  `x`, `-`, `1`).
- **Number**: digits; a `.` followed by a digit continues it (so `rows.0.steps`
  is a number `0` between two `.` puncts, not `0.`); then an optional exponent
  `e`/`E`, optional sign, and at least one digit (without the digit the `e` is
  not part of the number, so `2em` is `2` then `em`). The text is parsed as a
  64-bit float; if it had an exponent and is not finite, the refusal is
  `syntax-bad-number` ("`TEXT` is not a number") at the number's start.
- **String**: `"…"` with escapes `\n \t \" \\ \` \$`; any other escape is
  `syntax-bad-escape` with message "unknown escape `\c`; a string accepts \n
  \t \" \\ \` \$", or, when the `\` is the last byte of the line, "a `\`
  ends the line, escaping nothing; a string accepts \n \t \" \\ \` \$"; a
  string that never closes on its line is `syntax-unterminated-string`
  ("string never closes"). The token text is the unescaped content; the
  span runs from the opening quote to just after the closing one.
- **Template**: `` `…` `` kept raw (escapes preserved), spanning to the
  matching backtick; inside it, `${` opens an expression that runs to the
  matching `}` counting nested braces, skipping `"…"` strings and nested
  templates and `\`-escaped bytes; an unclosed template is
  `syntax-unterminated-template` ("template string never closes").
- **Hex color**: `#` followed by exactly 3, 4, 6, or 8 hex digits and then
  not a letter, digit, `_`, or `-` is a `str` token whose text is the whole
  `#…`; otherwise `syntax-unexpected-char` with message "unexpected `#`: a
  hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment
  starts with `//`".
- **Punctuation**, longest match first: `==` `!=` `<=` `>=` `&&` `||` `=>`
  `(` `)` `{` `}` `[` `]` `,` `:` `?` `.` `=` `+` `-` `*` `/` `%` `<` `>`
  `!`. Any other byte is `syntax-unexpected-char` ("unexpected `c`").

## Refusal and recovery

A refused line ends where it failed: if the line had already produced
tokens, bracket depth resets to zero and a `newline` is emitted at the
refusal's position; the following lines lex as if the refused line were
absent. Refusals are collected (at most 20) and, if there is at least one,
the whole result is the refusal list. At end of input, one `dedent` per
open level and then `eof`, all at (line count + 1, 1, 1).

## Required deliverables

**Laser arm.** A package `laser/` (`package.json` with
`{"name":"exact_lexer","laser":{"edition":"2026","profile":"systems"}}`)
exporting exactly:

```
pub enum TokenKind { Ident(string), Number(f64), Str(string), Template(string), Punct(string), Newline, Indent, Dedent, Eof }
pub value type Token = { kind: TokenKind, line: i53, col: i53, end_col: i53 }
pub value type LexError = { id: string, message: string, line: i53, col: i53 }
pub fn tokenize_all(src: string) -> Result<List<Token>, List<LexError>>
```

(derive `Eq`, `Clone`, `Debug` on all three). `fixtures/goldens.lsr` is a
test file the maintainers generated from the goldens; copy it into your
package unchanged and make it pass (it calls `tokenize_all` and compares
structurally). `fn main(caps: Caps)` reads the path in the environment
variable `LEXER_INPUT` (`caps.env.get`), reads that file through
`caps.fs.read_dir(<its directory>)` and `dir.read(<its name>)`, lexes it, and
prints the JSON lines above to the console, one `print` per line; this is
how the maintainers run the arm natively.

**Rust arm.** A Cargo package `exact_lexer` with no dependencies: `src/lib.rs`
exporting `pub fn tokenize_all(src: &str) -> Result<Vec<Token>, Vec<LexError>>`
with `TokenKind`, `Token { kind, line: u32, col: u32, end_col: u32 }`, and
`LexError { id: String, message: String, line: u32, col: u32 }` deriving
`Debug, Clone, PartialEq`; `tests/goldens.rs` is the maintainers' generated
test over the public fixtures, to be copied unchanged and made to pass;
`src/main.rs` prints the JSON lines for the file named by its first argument.

Keep the diary as DIARY.md asks; tag each friction entry with one of
`prior-clash` (you expected another language's behavior), `lookup` (you had
to find out how), `language` (the language could not express it directly),
`tooling` (the toolchain was slow, wrong, or unclear). Stop at green (all
public goldens match), then one bounded pass for clarity and speed, then
done.
