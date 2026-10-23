# Diary — rust arm, Build 1 step 2 (parser)

Append entries as you work, each starting with a UTC timestamp from `date -u +%H:%M:%S`
and one of these kinds:

- **friction** `[prior-clash|lookup|language|tooling]`: what you tried, what happened, what you expected, what you did instead,
  and roughly how long it cost. Every diagnostic you hit is a friction entry; quote it.
- **lookup**: something you had to find out, where you looked, whether you found it.
- **surprise**: behavior that differed from what the code appeared to say, for good or ill.
- **pleasure**: something that was easier than you expected.
- **checkpoint**: `green` (all tests pass and the benchmark prints) or `done` (after the
  idiomatic/fast pass), with the exact commands that proved it.

Specificity is the only thing that matters here. The people who build this language
read every entry. Do not propose language changes; describe what happened.

---

18:38:11 **lookup**: read SPEC.md, DIARY.md, exact_lexer/src/{lib,main}.rs, examples/benchmark.rs, and every
fixtures/public/*.exact + *.json pair (40 goldens: 25 accepts, 15 refusals). Many refusal messages the spec
names (`syntax-template-expr`, `syntax-expression-depth`, `syntax-callback-view`, `!==`, the non-literal
`syntax-keyword-as-value` text, list-missing-comma `syntax-expected`) have no public golden, so their
text cannot be looked up anywhere in this directory; I will have to write my own wording for those. ~4 min.

18:39:30 **surprise**: e14 (`\`x ${a\``) is not a parser `syntax-unterminated-template-expr` refusal at all; the
golden is the lexer's `syntax-unterminated-template` at col 25, because the lexer's `template_end` treats the
second backtick inside the hole as a nested template that never closes. e15 (`\q` inside a template) is the
lexer's bad-escape message but at col 28, the backslash, whereas the lexer reports string escapes at the
string's opening quote. So template escapes are decoded by the parser, with a different column rule.

18:40:00 **friction** `[tooling]`: the package says it "already passes its tests", but `cargo test` fails before
running anything: "error: couldn't read `examples/../../fixtures/public/c01_indent.exact`: No such file or
directory (os error 2) --> examples/benchmark.rs:5:18". `cargo test` builds examples, and this fixtures/public
holds the parser fixtures, not the lexer's c01. I expected a green baseline. I will repoint the benchmark at a
fixture that exists (and make it exercise `dump`). ~1 min.

18:40:30 **friction** `[tooling]`: the spec says to copy `goldens.rs` into `tests/` unchanged, but
`exact_lexer/tests/goldens.rs` already exists and holds the lexer's tests, which I must keep passing. Same
file name, two contents. I will move the lexer's file to `tests/lexer_goldens.rs` byte-for-byte and copy
`fixtures/goldens.rs` to `tests/goldens.rs`. ~1 min.

18:43:00 **lookup**: picked messages for the refusals that have no golden by extrapolating from the ones that do:
`!==` mirrors e03 ("Contract has no `!==`: write `!=`, ..."); non-literal keyword-as-value is e10's text without
" (it is a literal)"; `syntax-method-form` for a non-identifier receiver writes `x`, and for `length` writes
`s.length`; `syntax-expected` is "expected WHAT, found TOKEN" shaped like e20. Depth counts parse_expr
entries, prefix operators, and each operator of a left-associative chain, refusing at 101. These are guesses
that only hidden goldens can confirm. Found nothing in the directory to check them against.

18:43:53 **pleasure**: the first `cargo build` of a ~900-line parser.rs compiled with zero errors and zero
warnings, and 33 of 40 goldens passed on the first run, including all templates (nested `${\`nested ${n}\`}`),
the e12 multi-line message, and resolution order.

18:43:53 **friction** `[prior-clash]`: 7 goldens failed (e07, p07, p08, p11, p24, p25, p31), e.g. p31 "assertion
`left == right` failed" with the left side a plain `member` where a `map` call was expected. Cause: my
`call_paren_follows(&name)` helper peeked at `self.pos + 1` for the `(`, which is right for a bare call
`f(` (name at pos) but wrong for `.m(` (name at pos+1, paren at pos+2), so every method call parsed as a
field read. I had written the helper assuming "the name is the current token". Fixed by passing the name's
offset. ~1 min.

18:44:10 **friction** `[tooling]`: my shell loop comparing CLI output to goldens died with "(eval):1: = not found":
the shell is zsh, where `[ "$a" == "$b" ]` makes `==` trigger `=cmd` path expansion. Expected bash
semantics; used `=`. ~30 s.

18:44:49 **checkpoint** `green`: in exact_lexer/, `cargo test` → goldens 40 passed, lexer_goldens 23 passed,
0 failed; `cargo build --release` then a loop running `./target/release/exact_lexer F` on all 40
fixtures/public/*.exact and comparing to the .json → 0 mismatches; `cargo run --release --example benchmark`
prints "lex: 2560000 tokens in 310.603708ms; 22.29 MiB/s" / "dump: 79200000 bytes out in 1.94070675s;
3.57 MiB/s in"; `cargo clippy --all-targets` → no warnings.

18:45:18 **lookup**: started the bounded clarity/speed pass. Targets, from reading my own parser.rs: `advance()`
cloned every `Token` (a `String` allocation for every ident/punct) only to read its position; `parse_primary`,
`parse_type`, `expect_name`, `parse_call` and `.field` each began with `self.peek().clone()`; `hole_end` was a
copy of the lexer's private `template_end` scanner; and the declaration tail was a loop with a condition
written twice.

18:46:30 **pleasure**: changing `advance()` to return a `Copy` `Span` and making `refusal` take `impl Into<Span>`
(with `impl From<&Token> for Span`) let every call site keep passing either a `&Token` or a `Span`. The borrow
checker accepted `match &self.peek().kind { ... => return self.parse_some(), ... }` without restructuring, since
the arms that call `&mut self` methods don't use the borrowed bindings afterwards (the `parse_call` arm clones the
name first). About 30 small replacements compiled clean the first time.

18:46:40 **surprise**: the lexer's `template_end` and the hole scanner differ only in their starting frame stack
(`[None]` at the backtick versus `[Some(1)]` after `${`), so one `pub(crate) fn template_close(bytes, pos, frames)`
in lib.rs now serves both. It returns the index of the byte that closes the outermost frame. The lexer's 23 tests
still pass on the shared version.

18:46:49 **friction** `[tooling]`: I ran `cargo fmt` to format parser.rs. It formats every target in the package,
so it also rewrote tests/goldens.rs and tests/lexer_goldens.rs (2-space generated lines → 4-space and wrapped
vec literals; lexer_goldens grew from 140 to 2007 lines). `cargo fmt --check` had listed "Diff in .../tests/goldens.rs"
first, but I ran both in one command. I had expected it to touch only files I'd changed. tests/goldens.rs I
restored with `cp ../fixtures/goldens.rs` (verified with `cmp`). The lexer's original test file had no other copy in
this directory, so I rebuilt it from the rustfmt output with a string-literal-aware whitespace collapser (drop
rustfmt's trailing commas, no space after `(`/`[` or before `)`/`]`/`.`, restore the original
`use exact_lexer::{tokenize_all, Token, TokenKind, LexError};` order). One iteration produced `...end_col: 1 },];`
because the trailing-comma rule ran after the no-space rule. I checked the result against everything I still had:
the full `c01_indent` let/assert lines from my earlier `diff` output (byte-identical via `cmp`), the two lines
rustfmt had left unwrapped, and the original 140-line count. I can't prove the other 22 tests are byte-identical,
but all 23 pass. From here on I used `rustfmt --check src/parser.rs src/main.rs examples/benchmark.rs` only. ~2 min.

18:48:40 **surprise**: benchmark timings on this machine are noisy. The unchanged lexer loop measured 310 ms at green,
then anywhere from 170 to 390 ms in later runs. So I compare dump against lex in the same run instead of
across runs: at green, dump took 6.2× the lex time (1.94 s vs 0.31 s); after the pass it took 3.8–4.6× (0.65–1.36 s
vs 0.17–0.30 s).

18:49:17 **checkpoint** `done`: in exact_lexer/, `cargo test` → goldens 40 passed, lexer_goldens 23 passed, 0 failed;
`cmp tests/goldens.rs ../fixtures/goldens.rs` → identical; `cargo build --release` plus the CLI loop over all 40
fixtures/public/*.exact against their .json → 0 mismatches; `cargo clippy --all-targets` → no warnings;
`rustfmt --check src/parser.rs src/main.rs examples/benchmark.rs` → clean; `cargo run --release --example benchmark`
→ "lex:  2560000 tokens in 304.845375ms; 22.71 MiB/s" / "dump: 79200000 bytes out in 1.265366292s; 5.47 MiB/s in".
Stopping here.
