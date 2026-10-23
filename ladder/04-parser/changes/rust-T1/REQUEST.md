# Change request

You are maintaining the expression parser in this package. Three inputs disagree with the reference implementation's output; make the parser match, keeping every existing test passing and adding tests for these cases.

**Request.** (a) A reserved word used as a value, e.g. `fn f(a: number): number = when + 1`, must be refused with id `syntax-keyword-as-value` and message `\`when\` is reserved in Contract (it shapes an expression), so it is not a value` (the sixteen reserved words are when if else for in match case as fn and or not true false none some; the literals true/false/none are values and are only refused when called). (b) A list missing a comma, `[1 2]`, must be refused with `syntax-expected` and message `expected \`,\` or \`]\` in a list, found number 2`, where the found token is described as the lexer's token descriptions do (`number 2`, a string, `\`x\`` for an identifier or punctuation, end of line). (c) An expression whose tree is deeper than 100 must be refused with `syntax-expression-depth` and message `this expression is more than 100 operations deep: split it into \`derive\`s`, reported at the span of the node that crossed the limit; depth counts the longest root-to-leaf path where a leaf (number, string, identifier, bool, none) is 1 and every operation node (binary, unary, ternary, call, member, list, some, match, arrow, template) is one more than its deepest child.

**Acceptance.** The dump of each input below must equal the golden exactly:

Input 1: `fn f(a: number): number = when + 1`
Golden 1: `{"error":"syntax-keyword-as-value","message":"`when` is reserved in Contract (it shapes an expression), so it is not a value","line":1,"col":27}`

Input 2: `fn f(a: number): number[] = [1 2]`
Golden 2: `{"error":"syntax-expected","message":"expected `,` or `]` in a list, found number 2","line":1,"col":32}`

Input 3 (106 `a` joined by `+`): `fn f(a: number): number = a + a + a + a + a + a + a + a + a + a + a + a + a + a …`
Golden 3: `{"error":"syntax-expression-depth","message":"this expression is more than 100 operations deep: split it into `derive`s","line":1,"col":27}`
