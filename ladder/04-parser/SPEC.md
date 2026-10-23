# Build 1, step 2: an expression parser with name resolution

You are extending the indent-aware lexer you have (`lexer` in this package,
written earlier against the same oracle) with a parser for one declaration
form and its expression language, and a name-resolution pass over the
result. The existing implementation is the oracle: `fixtures/public/*.exact`
and their `*.json` goldens were produced by it, and your output must match
every golden byte for byte. The prose below states the rules; where prose
and a golden disagree, the golden wins, and the disagreement is worth a
diary entry.

## Input and output

Input is one UTF-8 text holding one function declaration. Output is one
line: on success a JSON object
`{"fn":NAME,"params":[PARAM…],"ret":TYPE,"body":NODE,"resolve":[REF…]}`;
on refusal one object per refusal, `{"error":ID,"message":TEXT,"line":L,"col":C}`
(lex refusals as in the lexer; parse refusals stop at the first). Numbers
print as the lexer prints them. Key order is exactly as shown here.

- `PARAM` = `{"name":N,"type":TYPE,"line":L,"col":C,"end_col":E}` with the
  span of the parameter's name.
- `TYPE` = `"name"` for a named type, `{"option":TYPE}` for `option<T>`,
  `{"list":TYPE}` for `T[]` (one `[]` per list level, applied outside-in),
  `{"enum":["a","b"]}` for `enum<"a", "b">`.
- `NODE`, each with `"line","col","end_col"` last, taken from the node's
  span as defined below:
  `{"k":"number","v":N}`, `{"k":"str","v":S}`, `{"k":"bool","v":true|false}`,
  `{"k":"none"}`, `{"k":"some","e":NODE}`, `{"k":"list","items":[NODE…]}`,
  `{"k":"ident","name":N}`, `{"k":"member","obj":NODE,"field":F}`,
  `{"k":"call","name":N,"args":[NODE…]}`, `{"k":"named","name":N,"e":NODE}`,
  `{"k":"unary","op":"-"|"!","e":NODE}`,
  `{"k":"binary","op":OP,"l":NODE,"r":NODE}`,
  `{"k":"ternary","c":NODE,"a":NODE,"b":NODE}`,
  `{"k":"match","subject":NODE,"var":V,"some":NODE,"none":NODE}`,
  `{"k":"arrow","params":[N…],"body":NODE}`,
  `{"k":"template","parts":[{"text":S}|{"expr":NODE}…]}`.
- `REF` = `{"name":N,"line":L,"col":C,"end_col":E,"to":{"line":L,"col":C,"end_col":E}}`
  or `"to":"free"`: one per identifier **reference** in the body, in the
  order the body is printed, resolved to the span of its nearest enclosing
  binder (a function parameter's name span; an arrow's whole span for its
  parameters; a match's whole span for its variable), or `"free"`.

## The declaration

`fn NAME(P1: TYPE, P2: TYPE, …): TYPE = EXPR`, all tokens of the header on
the first line; the body expression may continue onto further lines only
inside brackets (the lexer ignores newlines inside brackets). The
declaration ends at the end of the body's line. NAME and parameter names are
identifiers that are not reserved words. A repeated parameter name is
`syntax-duplicate-declaration` ("function parameter `a` is declared twice;
first declared at …", see the golden for the exact text). `list<T>` is refused
with `syntax-list-type` ("write `T[]`: a list type is `T[]`, as in TypeScript").

## Expressions

Precedence, lowest to highest: ternary `c ? a : b` (right-associative via
the branches; `a` and `b` are full expressions); binary `||`/`or` (1),
`&&`/`and` (2), `==` `!=` (3), `<` `<=` `>` `>=` (4), `+` `-` (5), `*` `/`
`%` (6), all left-associative (the right operand is parsed at precedence
one higher); unary `-` and `!`/`not`, right-associative; postfix member
access `.field`; primary. A binary node's span is its left operand's span;
a unary node's span is the operator token; a ternary's span is the
condition's span.

Primaries: a number, a string, a template, `true`/`false`, `none`,
`some(E)`, a list `[E, …]` (trailing comma allowed; empty allowed), a
parenthesized expression (which prints as the inner expression), an
identifier, a call `name(args)`, a `match`, an arrow function. The hex color
`#1f9d62` lexes as a string and prints as one.

- **Calls.** `name(` with the paren on the same line as the name begins a
  call; arguments are expressions separated by commas, trailing comma
  allowed; `name=E` inside the arguments is a `named` node. A call's span is
  the name's span. A call `m(x, …)` where `m` is one of the seventeen method
  names below (or `length`) and has at least one argument is a
  `syntax-method-form` refusal (see the goldens for the message, which
  names the receiver when it is an identifier).
- **Members and methods.** `E.field` is a `member`; `E.length` is the call
  `{"k":"call","name":"length","args":[E]}`; `E.m(args)` where `m` is one of
  `isEmpty toString includes startsWith endsWith trim toLowerCase slice
  concat indexOf split replaceAll at map filter join toFixed` is the call
  `m` with `E` prepended to the arguments and the span of the method name;
  `E.other(args)` is `syntax-method-call`. `E[i]` with `[` touching the
  expression is `syntax-refused-idiom` (see golden `e04`).
- **Arrows.** `x => E` or `(x, y) => E`, recognized by looking ahead for
  the `=>`; the node's span is the first token's; parameters bind inside
  the body.
- **Match.** `match E { case some(v) => A, case none => B }` with an
  optional trailing comma before `}`; `v` binds inside `A` only; the node's
  span is the `match` keyword's.
- **Templates.** Backtick strings decode the lexer's escapes; `${ … }`
  holds an expression that is lexed and parsed on its own, positioned at
  its column within the template; parts alternate text and expressions
  with no empty text parts. An unclosed hole is `syntax-unterminated-template-expr`;
  a stray token after the hole's expression is `syntax-template-expr`.
- **Refusals** (ids and messages exactly as the goldens show; three that
  the first authors both missed, now stated: a reserved word used as a
  value is `syntax-keyword-as-value` with the message "`when` is reserved
  in Contract (it shapes an expression), so it is not a value" (literals
  say "(it is a literal), so it names no shape or function" when called);
  a list missing a comma is `syntax-expected` "expected `,` or `]` in a
  list, found number 2" using the lexer's token description; an expression
  more than 100 operations deep is `syntax-expression-depth` "this
  expression is more than 100 operations deep: split it into `derive`s",
  counting every operator and call as an operation on the longest path): `x ?? d` and
  `x?.f` (`syntax-refused-idiom`), `===`/`!==`, spread `[...xs]`,
  `some(a, b)`, a reserved word as a value (`syntax-keyword-as-value`, with
  one message for literals `true false none some` and another for the other
  reserved words `when if else for in match case as fn and or not`), `{`
  where an expression is expected (`syntax-expected-expression` with the
  handler hint), a ternary whose `:` is on the next line, a list missing a
  comma (`syntax-expected`), an expression more than 100 operations deep
  (`syntax-expression-depth`), a callback whose body is a bare identifier
  not followed by `,` or `)` (`syntax-callback-view`).

## Deliverables

**Laser arm.** Extend the package in `exact_lexer/` (your lexer) with
`parser.lsr` exporting `pub fn parse_fn(src: string) -> Result<FnDecl, List<SyntaxError>>`
and `pub fn dump(src: string) -> string` (the JSON line above, or the
refusal lines joined by `\n`), the AST types you need, and `main.lsr` that
reads `LEXER_INPUT` as before and prints `dump` of the file. Copy
`fixtures/goldens.lsr` into the package unchanged and make it pass.

**Rust arm.** Extend `exact_lexer/` with `src/parser.rs` exporting
`pub fn parse_fn(src: &str) -> Result<FnDecl, Vec<SyntaxError>>` and
`pub fn dump(src: &str) -> String`; `src/main.rs` prints `dump` of the file
named by its first argument; copy `tests/goldens.rs` unchanged and make it
pass.

Keep the diary as DIARY.md asks, tagging each friction with `prior-clash`,
`lookup`, `language`, or `tooling`. Stop at green (every public golden
matches), then one bounded pass for clarity and speed, then done.
