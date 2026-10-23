# Diary — laser arm, parser change task T1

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

19:39:24 **lookup**: REQUEST.md says the found token is described "as the lexer's token descriptions do". I grepped exact_lexer/lexer.lsr for `describe`, `found`, `end of line`, `"number ` and found nothing: the lexer has no token-description function. The only one is `describe` in parser.lsr (line 139), which prints a number as `` `2` `` and a newline as `the end of the line`. I took the request's examples (`number 2`, `a string`, `` `x` ``, `end of line`) as the spec and changed that function. Grepped goldens.lsr/tests.lsr for every `found …` phrase first: only `found \`)\`` (e20) and the `{` refusal depend on it, so the change cannot move an existing golden. ~3 min.

19:39:24 **surprise**: the existing `syntax-expression-depth` guard in `parse_unary` counts recursion depth (parentheses count, a left-associative `a + a + …` chain does not, because `parse_binary` loops), so input 3 (105 `+`) parses today with no error. The request defines depth over the finished tree instead, so the guard has to be replaced, not reworded.

19:40:06 **pleasure**: routing every `Node {…}` literal through one `fn node(own expr: Expr, span: Span) -> Result<Node, SyntaxError>` that computes `depth` from the children's stored `depth` and refuses past 100 was a mechanical edit (18 sites, mostly `Ok(Node {expr: X, span: S})` → `node(X, S)`, and `?` where the result is assigned). `./bin/laser check` was clean the first time, and `./bin/laser test` passed all 49 tests (46 old + 3 acceptance) the first time. `match expr { … }` inside `depth_of` followed by moving `expr` into the struct in `node` needed no clone.

19:44:00 **friction** [tooling]: I put several probes into one temporary test (`(`×3000 among them) and ran `./bin/laser test exact_lexer probe --human | grep …`. The Bash call hit my 120 s timeout and went to the background. When it finished, the output was `test probe: trap E_STACK_OVERFLOW: Pilot call depth limit reached`. It also printed one `error task 0 (seq N): value=(type="Result", variant=1, …)` trace line for every `?` that propagated an `Err`, four per refusal. I had not expected those; they are noise when grepping for `value=`. Cost ~4 min of waiting.

19:46:00 **surprise**: removing the old `p.depth` recursion guard (which the tree-depth rule seemed to replace) turned "3000 nested `(`" from a refusal into `E_STACK_OVERFLOW`. Parentheses build no node, so the tree-depth rule never sees them, and `-`, `[`, `g(` nest the parser's recursion fully before any node is built and checked. I put back a `nesting` counter in `parse_unary` with a limit of 1000. It only protects the stack: below 1000 the 100-deep tree rule always fires first, at the node the request specifies.

19:47:33 **lookup**: `./bin/laser why E_STACK_OVERFLOW --human` explains the rule ("Execution exhausts the task stack") but gives no number for Pilot's call depth limit. I found a safe bound by probing instead: at a limit of 1000, 1001 nested `(`, `g(`, `[` and `a.map(x => ` are all refused with `syntax-expression-depth`, and 999 `(` parse.

19:48:01 **friction** [language]: my probe wrote `let n = 1001` and then `"(".repeat(n)`, and check refused it: `probe.lsr:3:67: error[E_IMPLICIT_CONVERSION]: expected size, found i53`. I had expected the untyped literal to take `size` from its use, as the guide's B1 note says is planned for operators. Fixed with `let n: size = 1001`. My first look was confusing: I ran `check … | tail -1` in the same command that deleted probe.lsr, so it showed `check: 8 error(s)`, and a re-run showed 0. ~2 min.

20:01:46 **friction** [tooling]: the five ~1000-deep probe inputs took 13 min 26 s under Pilot (`373.01s user`), about 2.7 min per 2 KB input. Ordinary inputs are unaffected (the full suite including both benchmarks runs in ~9 s), so I did not chase it. The cost was waiting: the 600 s Bash timeout expired once and I had to wait on the background task.

20:02:10 **checkpoint** `green`: `./bin/laser fmt exact_lexer` (parser.lsr: 5 identities assigned, tests.lsr: 3), `./bin/laser check exact_lexer --human` → `check: 0 error(s), 0 warning(s)`, `./bin/laser test exact_lexer --human` → `test: 49 passed, 0 failed, 0 error(s)`, benchmark lines `benchmark: 40 iterations, 1040 tokens` and `parser benchmark: 40 iterations, 123160 output bytes`.

20:02:39 **lookup**: for the idiomatic pass I wanted a named constant for the depth message, which two refusals share. Neither docs/laser-guide.md nor std/prelude.lsr mentions one. `grep -rn '^(pub )?const '` found `pub const APP_ID = "com.exact.realworld"` in examples/data_module/data.lsr, so I replaced my `fn too_deep() -> string` with `const TOO_DEEP = "…"`, and `laser fmt` gave it an `#[id]` like any item. In the same pass I built the 106-term input in the acceptance test as `"a + ".repeat(105)` instead of a push loop and `join`, and noted in the comment on `node` that a named argument adds no depth.

20:03:04 **friction** [tooling]: to spot failures I grepped the full test run for `failed|: trap|error`. That matched about 60 `error task 0 (seq N): value=(type="Result", variant=1, …)` trace lines, which Pilot prints for every `?` that propagates an `Err` in a passing refusal test. The only real verdict was `test: 49 passed, 0 failed, 0 error(s)`. ~1 min.

20:03:17 **checkpoint** `done`: `./bin/laser fmt exact_lexer` (parser.lsr: 1 identity assigned, to `TOO_DEEP`), `./bin/laser check exact_lexer --human` → `check: 0 error(s), 0 warning(s)`, `./bin/laser test exact_lexer --human` → `test: 49 passed, 0 failed, 0 error(s)` with `benchmark: 40 iterations, 1040 tokens` and `parser benchmark: 40 iterations, 123160 output bytes`. No existing golden changed. Changes are in parser.lsr: `Node.depth`, `node`/`depth_of`/`deepest`, `keyword_value_error`, `describe` (`number N`, `end of line`), `in a list`, and a 1000-level `nesting` stack guard. tests.lsr has 3 acceptance tests.
