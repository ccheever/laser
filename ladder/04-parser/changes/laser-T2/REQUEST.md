# Change request

You are maintaining the expression parser in this package. A user reports that `fn f(a: number): number = a => a` is refused with a message the reference implementation does not produce. In the reference, an arrow function is recognized only where a call argument begins (inside a call's parentheses, by looking ahead for `=>`); anywhere else the body expression ends before the `=>`, and the declaration then fails because its line does not end: id `syntax-expected-newline`, message `expected end of line, found \`=>\``, at the `=>` token. Make the parser match the reference; arrows passed as call arguments must keep working. Keep every existing test passing and add a regression.

**Acceptance.** The dump of `fn f(a: number): number = a => a` must equal exactly:
`{"error":"syntax-expected-newline","message":"expected end of line, found `=>`","line":1,"col":29}`
