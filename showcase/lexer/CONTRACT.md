# Lexer span contract — S0, phase 1

[confirmed] ccheever's S0/S1 brief, 2026-10-24, fixes caller-supplied
buffers, the record fields (token: kind, start, end, line, col; refusal: id,
line, col), spans into the input, every refusal inside the lexing function,
the decimal overflow threshold, one named projection, and a sound token bound.
[inferred] The orchestrating agent fixed the exact entry, record layouts,
codes, padding, observation and provisional hot step below, without asking
(LLP 0002.003 §11.4), for every arm of [LLP 0002.003 §3.3](../../llp/0002.003-validated-native-backend.rfc.md#33-the-proved-boundary-and-the-timed-boundary).
[inferred] MUST denotes a requirement of this showcase contract. It is not a
claim that an arm or a machine-code theorem has already implemented it.

## Entry and buffers

[inferred] (orchestrator, §11.4) The entry is
`lex(src, n, toks, tok_cap, refs) -> (ntok, nref, consumed)`.
`n <= 16_777_214`. The caller MUST supply `n + 64` readable bytes with
`src[n..n+64] = [0x0A; 64]`, `tok_cap >= token_bound(n)` writable token records,
and room for 20 writable refusal records.
[inferred] `src[0..n]` MUST be immutable valid UTF-8, following
[SPEC, Input and output](../../ladder/02-lexer/SPEC.md#input-and-output).
Buffers MUST be disjoint; output records MUST be aligned to 4 bytes, making
buffer ownership explicit. Counts and lengths are nonnegative machine sizes;
record fields below are fixed-width.

[inferred] (orchestrator, §11.4) Any 16- or 17-byte load beginning at a position `< n + 48`
fits in the source allocation. Padding terminates every in-line run
(identifiers, numbers, spaces, strings, comments). [inferred] Padding is
readable lookahead, never input: no token, line, refusal, or `consumed` count
may include it. Strings/templates MUST stop at the physical line boundary;
newline padding is not a closing quote or backtick.

## Records and codes

[inferred] (orchestrator, §11.4) A token is 16 bytes, little-endian, with C field order/alignment
(`#[repr(C)]`): `start: u32, end: u32, line: u32, col_kind: u32`.
`col_kind = (col << 8) | kind`. `start..end` is its half-open source byte span;
`line` and byte `col` start at 1. The input limit keeps columns within 24 bits.
The span includes string quotes, template backticks, and the whole hex color.
[inferred] Every span MUST satisfy `0 <= start <= end <= n`.

[inferred] (orchestrator, §11.4) Kind codes are:

| Code | Kind | Code | Kind |
|---:|---|---:|---|
| 1 | ident | 2 | number |
| 3 | quoted str | 4 | template |
| 5 | hex color (projected as str) | 6 | newline |
| 7 | indent | 8 | dedent |
| 9 | eof | | |

[inferred] (orchestrator, §11.4) Punctuation codes, in order, are:
`==` 16, `!=` 17, `<=` 18, `>=` 19, `&&` 20, `||` 21, `=>` 22,
`(` 23, `)` 24, `{` 25, `}` 26, `[` 27, `]` 28, `,` 29, `:` 30,
`?` 31, `.` 32, `=` 33, `+` 34, `-` 35, `*` 36, `/` 37, `%` 38,
`<` 39, `>` 40, `!` 41. Other codes MUST NOT be emitted.

[inferred] Structural tokens have `start == end`: ordinary newline at the
end of the trimmed physical line (including comments); bracket-reset newline
at the preceding token's end; recovery newline at the refusal position;
indent/dedent at the current physical line's start; final dedents/eof at `n`.
For every nonstructural token, `end_col = col + end - start`. For structural
tokens `end_col = col`. There is no exception among the frozen kinds.
[observed] Evidence: `public/c01_indent.jsonl`, `c08_strings_escapes.jsonl`,
`c09_templates.jsonl`, `c10_hex_colors.jsonl`, `c04_open_bracket_then_decl.jsonl`,
and `withheld/c15_trailing_comments.jsonl` under
[fixtures](../../ladder/02-lexer/fixtures/); fresh Rust
[`token`](../../ladder/02-lexer/rust/src/lib.rs) at line 35 and lines 330–337, 413–451.

[inferred] (orchestrator, §11.4) A refusal is 12 bytes, little-endian, C layout:
`id: u32, line: u32, col: u32`. Codes are:

| Id | SPEC id |
|---:|---|
| 1 | syntax-tab-indent |
| 2 | syntax-bad-dedent |
| 3 | syntax-bad-number |
| 4 | syntax-bad-escape |
| 5 | syntax-unterminated-string |
| 6 | syntax-unterminated-template |
| 7 | syntax-unexpected-char |

## Frozen lexical behavior and evidence

[inferred] The [ladder SPEC](../../ladder/02-lexer/SPEC.md), overridden by its
32 public/withheld goldens and the fixed decisions above, defines scanning,
indentation, attribute-only reindentation, brackets, comments, vendor names,
string/template boundaries, and refusal order. The fresh Rust arm is the
executable reference for this frozen subset, not a promise of equivalence
to every later exact2 feature. Numbers match
`[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?`; signs outside exponents are punctuation.
Escapes accepted in quoted strings are exactly `` \n \t \" \\ \` \$ ``.
Templates retain raw content and skip escaped bytes rather than validate
quoted-string escapes in template text.

[observed] Details which broad SPEC phrases do not fully pin down:

- Lines use Rust `str::lines`: LF and CRLF delimit lines, a final delimiter
  adds no empty line, and the empty input has zero lines. Each raw line is
  Unicode-whitespace trimmed on the right **before scanning**. Only space
  (`0x20`) and tab (`0x09`) are indentation/intra-line separators in the fresh
  arm. Interior CR is unexpected; trailing CR is trimmed, including a bare
  final CR. Unicode whitespace is trimmed on the right, but is not an
  intra-line separator. Evidence: fresh Rust lines 309–318, 390–393;
  executable assertions in `common/src/tests.rs::frozen_line_and_span_behavior`.
- Ordinary newline has `col == end_col`, after the trimmed physical line,
  **including a trailing comment**, rather than after the last emitted token.
  Evidence: `withheld/c15_trailing_comments.jsonl` reports columns 28 and 17;
  fresh Rust lines 441–442. The SPEC's “after the last content byte” means
  that physical-line endpoint here. Indent/dedent/eof also have zero width.
- Blank and comment-only lines emit nothing and do not change indentation;
  their physical lines still count for eof. Final dedents/eof are at
  `(str::lines().count() + 1, 1, 1)`. Evidence: `public/c12_empty.jsonl`,
  `c13_only_comment.jsonl`, `withheld/c19_blank_lines.jsonl`.
- Reset keywords are exactly `component font shape style fn test`, at zero
  indentation, with the first word delimited by non-ASCII-alphanumeric bytes.
  Evidence: fresh Rust lines 321–338; `public/c04_open_bracket_then_decl.jsonl`.

[observed] Current exact2 HEAD is
`82556569ec314649609cb093cfba68e086e3c852`. In its
`contract/syntax/src/lexer.rs`, lines 120–125 use Unicode `trim_start` for
indentation; lines 217–220 skip **only space** between tokens (interior tab
is unexpected); line 134 additionally resets on `decoration`; lines 491–540
accept Unicode escapes and have expanded escape messages. These differ from
the frozen ladder/fixed hot step; this contract retains the ladder behavior,
including intra-line tabs and its six escapes. The same incumbent's lines
313–316 use `str::parse` with `f64` inferred, filtering nonfinite values only
when an exponent was scanned. The
[dump tool](../../ladder/02-lexer/tools/lexdump.rs) at line 9 calls
`Lexer::tokenize_all(&src, Span::point(1, 1))` and formats the resulting f64;
it does not parse numbers itself. A temporary standalone probe compiled the
pinned lexer read-only and reproduced the whitespace, reset, escape and
overflow behavior above.

## Observation, refusals, and projection

[inferred] (orchestrator, §11.4) If `nref == 0`, observation is `(ntok, toks[0..ntok])`.
Otherwise it is `(nref, refs[0..nref])`; no token buffer contents are observed.
All remaining buffer contents are unspecified. Refusals MUST be in source
order, at most one per physical line, at most 20 total. Every write MUST
remain within supplied capacity, even on refusal. [inferred] An arm may
suppress token writes after its first refusal; this avoids buffering discarded
recovery tokens (the fresh arm's restoration of indentation can otherwise
repeatedly emit the same dedents on successive refused lines).

[inferred] Refusal recovery follows the fresh arm's saved indentation/depth
state (lines 340–342, 413–429): restore indentation; when a line emitted a
nonstructural token, reset depth and insert a recovery newline at its refusal;
otherwise restore depth. Error positions for numbers/strings/templates are
the opening byte; indentation errors use column 1. The entire result is the
refusal list even if preceding lines succeeded.

[confirmed] ccheever's brief, 2026-10-24, asks benchmarks to report bytes consumed. [inferred] `consumed` counts source bytes actually lexed,
bounded by `n`. [inferred] Ordinary completion (including fewer than 20
refusals) consumes `n`. To make early-stop accounting identical across arms, recovery
consumes the refused physical line through its LF delimiter, if present;
on the twentieth refusal, `consumed` is that endpoint, or `n` if unterminated.
No subsequent line is scanned. Thus early stop is `< n` exactly when source
bytes remain. This endpoint convention is a phase-1 clarification; the fresh
arm does not expose a consumed count.

[confirmed] ccheever's brief, 2026-10-24: inside `lex` (both proved and timed): all scanning and state,
span records, every refusal and recovery, the cap, and number finiteness.
A number **with an exponent** is refused iff its decimal value, with the
exponent read as Rust's `f64` parser reads it (below), is
`>= T = 2^1024 - 2^970`; this decision MUST use integers/bytes, no floats.
A number without an exponent is not refused for overflow. Outside `lex`,
one function named `project` performs string unescaping, template delimiter
removal, hex-to-str mapping, f64 conversion, refusal messages, and JSON.
[observed] Overflow without an exponent is accepted by both Rust sources;
`lexdump.rs` prints `inf`, which is not valid JSON. This pre-existing output
edge is preserved as a projection concern, not silently changed to a refusal.

[inferred] (orchestrator, §11.4) S1's provisional hot step skips intra-line spaces/tabs, scans an
ASCII-letter/underscore identifier with the SPEC continuation rule, writes
one record, and advances. Vendor-prefixed names are outside that hot step.

## Token bound

[inferred] **`token_bound(n) = 2*n + 1`**, including eof, for every permitted
input length. Let `K` be the number of nonstructural tokens and `I` the number
of emitted indent tokens on a successful input. Spanned tokens are nonempty
and disjoint. Each indent increase can be charged to a distinct leading
space byte on its own physical line, disjoint from all spanned tokens; hence
`K + I <= n`. An attribute-only reindent replaces a level without emitting
an indent or dedent, so it does not create another charge.

[inferred] There are exactly `I` dedents including final closure: each closes
one emitted indent (reindent replacement preserves that obligation). Every
newline closes a distinct nonempty group of spanned tokens since the last
newline. Bracket-reset newlines close the pending group before the new line;
ordinary newlines close the new group. Blank/comment lines emit neither.
Consequently newlines `<= K`, and total tokens
`<= K + K + I + I + 1 <= 2*n + 1`. Empty input has only eof; `" ."` attains
5 tokens at 2 bytes. This is a combinatorial argument, not a Lean theorem.

[inferred] On refused inputs only the refusal list is observable. Successful
prefix buffering obeys the same charges; an implementation MUST discard or
suppress further token output before recovery can repeat charges. The bound
is a capacity for the specified observable token stream, not permission to
accumulate unbounded, unobservable recovery output. The helper saturates on
usize overflow outside the permitted input domain; within it the result is
exact and at most 33,554,429 records.

## Integer threshold method

[inferred] Ignore leading mantissa zeros and the decimal point. Let `a` be
the number of digits before the point, `z` the leading-zero count, and `e`
the signed exponent (zero if absent) **as the incumbent reads it**: Rust's
`dec2flt` accumulates exponent digits only while the accumulator is below
65,536 and ignores the remaining digits. [observed] This differs from the
exact value only for mantissas of more than about 65,000 digits: `0.` +
65,227 zeros + `1e655360` parses to `1e308` (finite) although its exact value
is 10^590132, and `1` + 66,000 zeros + `e-655360` parses to `inf` (Grok's
review, 2026-10-24, reproduced with rustc 1.99.1). The refusal follows the
incumbent. A nonzero literal has decimal order
`a - z + e`. Compare that order with 309; on equality compare all significant
digits lexicographically with T's 309 decimal digits, zero-extending both.
Thus even a nonzero digit arbitrarily far beyond the 17th changes the answer
when it must. An all-zero mantissa never overflows. The read exponent is
below 655,360, so the order fits any 64-bit integer. The helper uses
constant memory and linear byte work. Tests independently rebuild T as
`(2^54 - 1) * 2^970` with decimal digit arithmetic and compare to Rust parsing.

## Arm (a) stack storage

[inferred] The existing input limit bounds active non-root indentation levels
by 5792: level `d` has indent at least `d`, and each active level was pushed
on a distinct physical line, consuming at least its indentation in spaces.
Attribute-only replacement can lower an indent but cannot add a level;
refusal recovery restores a previously bounded stack. Thus `D*(D+1)/2 <= n`;
5793 levels would require at least 16,782,321 bytes. Arm (a) uses two local
5793-entry arrays (root included), one for levels and one for saved recovery
state, with only initialized prefixes read or copied.

[inferred] A template beginning at byte `p` borrows the unfilled tail of the
caller token buffer as its explicit frame stack. Before this scan, token
writes are bounded by `2*p + 1`, using the token-bound charges above on the
prefix (including its leading indentation). Hence at least `2*(n-p)` records
remain. Each new template/expression frame consumes a distinct byte after
`p`, so at most `n-p` frames are required, even for an unterminated template.
No output record is written until the scan returns; later output overwrites
scratch. After a refusal further output writes are suppressed, so available
scratch cannot shrink faster. No additional caller allocation or stronger
capacity precondition is required.
