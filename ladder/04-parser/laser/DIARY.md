# Diary — laser arm, Build 1 step 2 (parser)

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

18:41:37 **lookup**: read SPEC.md, docs/laser-guide.md, exact_lexer/*.lsr, all 40 fixtures, and the prelude (std/prelude.lsr) for the JSON
`Value`/`json.print` API and for whether there is a `Box`. Baseline `./bin/laser test exact_lexer` at 18:40:03:
"test: 5 passed, 0 failed, 0 error(s)". The guide never says whether an enum may contain itself, so I wrote a 20-line probe
package (./probe) with `enum Expr { Num(f64), Add(Expr, Expr), Items(List<Expr>) }` and a recursive `eval`; it passed under
Pilot first try. ~4 min.

18:41:37 **pleasure**: recursive enums need no `Box` or arena under Pilot; the AST can be a direct recursive `enum`.

18:41:37 **surprise**: SPEC vs existing tests. SPEC says `main.lsr` "prints `dump` of the file", but the existing test
"native entry point through fake capabilities" in tests.lsr calls `main(caps)` on `x\n` and asserts the *token* lines.
Both cannot hold. Plan: keep the four lexer tests byte-for-byte, and change only that entry-point test's input/expectation to
a function declaration and its `dump` line, since what it tests (main's wiring through fake caps) is what the spec changes.

18:43:00 **friction** [prior-clash]: I wrote parser.lsr with a `try f(x)` prefix for error propagation (a Swift/Zig habit). `laser check`:
"exact_lexer/parser.lsr:247:15: error[E_UNEXPECTED_TOKEN]: expected newline or `}` after statement, found Ident(\"expect\")".
The guide does say "`?` converts an error", and examples/data_module uses `client.get(path)?`. Rewrote to postfix `?`. ~1 min.

18:43:00 **friction** [language]: "error[E_USE_AFTER_MOVE]: c was moved" at `Ok(Node {expr: Expr.Ternary(c, a, b), span: c.span})`, and the
same for `left` in `Node {expr: Expr.Binary(op, left, right), span: left.span}`. I expected reading a `value type` field (`Span`)
in the same record literal to be fine; the checker evaluates left to right, so `c` is already moved into the variant.
Hoisted `let span = c.span` first. ~1 min.

18:43:00 **friction** [language]: "error[E_MOVE_OUT_OF_PLACE]: params is a default-mode view; use .clone() or own" at
`Expr.Arrow(params, body)` inside `fn parse_arrow(inout p: Parser, first: Token, params: List<string>)`. The fix the message suggests
worked: `own params: List<string>`. ~30 s.

18:44:34 **pleasure**: after those 5 errors `laser check` was clean, and the first `laser test` passed 37 of 45. Tuple returns
(`fn binary_op(t: Token) -> (i53, string)` with `let (prec, op) = ...`), nested `match s { "||" => ... }` on strings, and
`match` arms that evaluate to list-of-tuple literals for `Value.Object` all worked without annotations.

18:45:00 **friction** [tooling]: a failing golden assert prints the whole expected string and then a "subexpressions:" dump of every
intermediate value inside `dump(...)` (`tokenize_all`, `[]`, `[0]`, `[true]`...). It gets truncated before it shows the
*actual* result of `dump`, so I could not see what my parser produced. I added a throwaway `zz_debug.lsr` test calling
`trace_value(dump(...))` and grepped `"kind":"value"` from `--json`; that showed the output at once. ~2 min.

18:45:30 **friction** [tooling]: my own perl rewrite `s/try ([a-z_]+\([^()]*\))/$1?/` turned `let _ = try expect(p, ")")` into
`let _ = expect(p, ")?")` (the `)` inside the string literal ended the match). The checker accepted it because `let _ =` is the
explicit discard of a `Result`, so each failed `expect` was dropped silently and 8 goldens failed with "expected the end of the
line after the function body, found `)`". Found with grep; fixed to `expect(p, ")")?`. ~2 min. The discard behaved exactly as
the guide says; the bug was mine.

18:46:00 **friction** [tooling]: zsh, not laser: `[ "$out" == "$exp" ]` in my fixture loop gave "(eval):1: = not found"; switched to `=`. ~30 s.

18:46:30 **friction** [tooling]: `./bin/laser fmt exact_lexer` (whole package) also rewrote the copied `goldens.lsr`, adding 40
`#[id("…")]` lines; `cmp` then said "exact_lexer/goldens.lsr fixtures/goldens.lsr differ: char 75, line 2". I missed it because I
had piped fmt's JSON through `tail -2`. Expected: nothing, since the guide says fmt "assigns #[id] to items", but I hadn't
connected that `test` blocks count as items and that fmt would touch a file I must keep unchanged. Re-copied the file and from then
on formatted only my own files: `./bin/laser fmt exact_lexer/parser.lsr exact_lexer/main.lsr exact_lexer/tests.lsr`. Tests run
fine on the id-less goldens.lsr. ~2 min.

18:47:00 **lookup**: spec prose vs goldens. I read "an arrow's whole span" and "a match's whole span" as the node's span, which SPEC
defines as the first token and the `match` keyword; the goldens agree (p08 `(x, y) =>` resolves to 55-56, p09 to 35-40). I found no
disagreement in the public set. The messages for refusals that have no golden (`!==`, the non-literal keywords, `syntax-expected`
for a list, depth, callback-view, list-type, template-expr, unterminated-template-expr) are my own wording; only their ids and
positions come from the spec. `syntax-unterminated-template-expr` looks unreachable from source, because the lexer's
`template_end` already refuses an unclosed `${` as `syntax-unterminated-template` (golden e14).

18:47:31 **checkpoint** `green`: `./bin/laser test exact_lexer` -> "test: 46 passed, 0 failed, 0 error(s)": the 5 lexer tests
(four unchanged, plus the entry-point test updated as noted above), 40 goldens, and 1 new "parser benchmark". Both benchmarks print
("benchmark: 40 iterations, 1040 tokens", "parser benchmark: 40 iterations, 123160 output bytes"). `./bin/laser check exact_lexer`
-> "check: 0 error(s), 0 warning(s)". End to end, `LEXER_INPUT=$f ./bin/laser run exact_lexer` for every
`fixtures/public/*.exact`, compared with its `.json`: 40/40 identical. `cmp exact_lexer/goldens.lsr fixtures/goldens.lsr` ->
identical. Parser benchmark alone (`./bin/laser test exact_lexer "parser benchmark" --json`, summary elapsed_ms): 3620 / 4855 / 3839.

18:48:00 **lookup**: where the parser benchmark's time goes. No profiler in `laser --help`, so I split it into throwaway tests (40 runs
each of the benchmark line), reading `elapsed_ms` from the `--json` summary: an empty test 138; `tokenize_all` only 869-876;
`parse_fn` 3050-3111; `dump` 3580-3945; `resolve` alone 356, node JSON alone 416. So parsing, not lexing or JSON, was about
two thirds of the cost: roughly 55 ms per parse of a 200-character line.

18:48:30 **surprise**: changing one word, `value type Parser` -> `object type Parser` (the struct holding `tokens: List<Token>`,
`pos`, `depth` that every parse function takes `inout`), cut the `parse_fn` probe from 3050-3111 ms to 1629-2030 ms, with no
other edits and `check` still clean. I take it that `inout` on a value type copies the token list in and out on every call
under Pilot; nothing in the guide told me that, and I found it only by measuring. I kept the object and added a comment saying why.

18:49:30 **surprise**: `laser fmt exact_lexer/parser.lsr` moved my `// An object, not a value…` comment from between `#[id(…)]`
and the item to above the `#[id]`. That's harmless. The lexer's own `template_end` has its comment under the id, so the two styles
now sit side by side.

18:49:30 **pleasure**: the parser could reuse the lexer's private `scan_line`, `template_end`, `at` and `text` directly (package-wide
visibility, no imports), so template holes are lexed by exactly the lexer's rules, and only their columns are shifted.

18:50:02 **checkpoint** `done`: after the pass (`object type Parser` plus its comment; removed the throwaway `exact_lexer/zz_debug.lsr`
and `./probe`): `./bin/laser check exact_lexer` -> "check: 0 error(s), 0 warning(s)"; `./bin/laser test exact_lexer` -> "test: 46
passed, 0 failed, 0 error(s)", printing "benchmark: 40 iterations, 1040 tokens" and "parser benchmark: 40 iterations, 123160 output
bytes"; `./bin/laser fmt exact_lexer/parser.lsr exact_lexer/main.lsr exact_lexer/tests.lsr` applied;
`cmp exact_lexer/goldens.lsr fixtures/goldens.lsr` -> identical; `LEXER_INPUT=$f ./bin/laser run exact_lexer` over all 40
`fixtures/public/*.exact` -> 40/40 equal to their `.json`. Parser benchmark elapsed_ms over 5 runs: 1917 / 2413 / 3580 / 2835 /
1996 (at green: 3620 / 4855 / 3839). Machine noise is large, so read the split-test numbers above for the size of the change. Stopping here.
