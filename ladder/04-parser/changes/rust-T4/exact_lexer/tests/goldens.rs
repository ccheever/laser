// Generated from fixtures/public/*.json by the maintainers. Do not edit.
use exact_lexer::dump;

#[test]
fn e01_nullish() {
    assert_eq!(dump("fn f(o: option<number>): number = o ?? 3\n"), "{\"error\":\"syntax-refused-idiom\",\"message\":\"Contract has no `??`: absence is an option, so `x ?? d` is `match x { case some(v) => v, case none => d }` and `x?.f` is `match x { case some(v) => some(v.f), case none => none }`\",\"line\":1,\"col\":38}");
}

#[test]
fn e02_optional_chain() {
    assert_eq!(dump("fn f(o: option<number>): number = o?.x\n"), "{\"error\":\"syntax-refused-idiom\",\"message\":\"Contract has no `?.`: absence is an option, so `x ?? d` is `match x { case some(v) => v, case none => d }` and `x?.f` is `match x { case some(v) => some(v.f), case none => none }`\",\"line\":1,\"col\":37}");
}

#[test]
fn e03_triple_eq() {
    assert_eq!(dump("fn f(a: number): boolean = a === 3\n"), "{\"error\":\"syntax-refused-idiom\",\"message\":\"Contract has no `===`: write `==`, which compares lists and records by value\",\"line\":1,\"col\":32}");
}

#[test]
fn e04_index() {
    assert_eq!(dump("fn f(xs: number[]): number = xs[0]\n"), "{\"error\":\"syntax-refused-idiom\",\"message\":\"Contract has no `xs[i]`: write `xs.at(i)`, an option (`none` past the end; a negative index counts from the end, unlike `xs[i]`); for text, `s.slice(i, i + 1)`\",\"line\":1,\"col\":32}");
}

#[test]
fn e05_spread() {
    assert_eq!(dump("fn f(xs: number[]): number[] = [...xs, 1]\n"), "{\"error\":\"syntax-refused-idiom\",\"message\":\"Contract has no spread: write `xs.concat([x])` for `[...xs, x]`\",\"line\":1,\"col\":33}");
}

#[test]
fn e06_some_two_args() {
    assert_eq!(dump("fn f(a: number): option<number> = some(a, 2)\n"), "{\"error\":\"syntax-refused-idiom\",\"message\":\"`some(x)` makes an option; `some` is refused (LLP 1017.003: lists have `map`, `filter`, `join`, `concat`, `slice`, `includes` and `indexOf`): write `xs.map(x => …).includes(true)`, or compute it in the data source and hand the view the result\",\"line\":1,\"col\":41}");
}

#[test]
fn e07_unknown_method() {
    assert_eq!(dump("fn f(s: text): text = s.frobnicate()\n"), "{\"error\":\"syntax-method-call\",\"message\":\"`.frobnicate(…)` is a method call: `.` reads a record's field, and `frobnicate` is not one of the methods Contract has (`contract vocab frobnicate` says what is)\",\"line\":1,\"col\":25}");
}

#[test]
fn e08_method_as_fn() {
    assert_eq!(dump("fn f(s: text): text = trim(s)\n"), "{\"error\":\"syntax-method-form\",\"message\":\"write `s.trim()`: `trim` is called on its value, as the web's method is\",\"line\":1,\"col\":23}");
}

#[test]
fn e10_keyword_call() {
    assert_eq!(dump("fn f(a: number): number = true(1)\n"), "{\"error\":\"syntax-keyword-as-value\",\"message\":\"`true` is reserved in Contract (it is a literal), so it names no shape or function\",\"line\":1,\"col\":27}");
}

#[test]
fn e11_brace_expr() {
    assert_eq!(dump("fn f(a: number): number = {a}\n"), "{\"error\":\"syntax-expected-expression\",\"message\":\"expected an expression, found `{`; Contract has no `{…}`: a handler names an action (`press=add`, `press=add(item)`) and a value is written directly (`width=10`)\",\"line\":1,\"col\":27}");
}

#[test]
fn e12_ternary_colon_next_line() {
    assert_eq!(dump("fn f(a: number): text = a > 0 ? \"x\"\n  : \"y\"\n"), "{\"error\":\"syntax-expected\",\"message\":\"the ternary's `:` is on the next line, and a line ends an expression outside brackets: wrap the whole ternary in parentheses, as in `let label = (done\\n      ? \\\"Done\\\"\\n      : \\\"Open\\\")`\",\"line\":1,\"col\":36}");
}

#[test]
fn e14_unterminated_template_expr() {
    assert_eq!(dump("fn f(a: number): text = `x ${a`\n"), "{\"error\":\"syntax-unterminated-template\",\"message\":\"template string never closes\",\"line\":1,\"col\":25}");
}

#[test]
fn e15_bad_escape_in_template() {
    assert_eq!(dump("fn f(a: number): text = `x \\q y`\n"), "{\"error\":\"syntax-bad-escape\",\"message\":\"unknown escape `\\\\q`; a string accepts \\\\n \\\\t \\\\\\\" \\\\\\\\ \\\\` \\\\$\",\"line\":1,\"col\":28}");
}

#[test]
fn e18_dup_param() {
    assert_eq!(dump("fn f(a: number, a: number): number = a\n"), "{\"error\":\"syntax-duplicate-declaration\",\"message\":\"function parameter `a` is declared twice; first declared at 1:6\",\"line\":1,\"col\":17}");
}

#[test]
fn e20_expected_expression() {
    assert_eq!(dump("fn f(a: number): number = a + )\n"), "{\"error\":\"syntax-expected-expression\",\"message\":\"expected an expression, found `)`\",\"line\":1,\"col\":31}");
}

#[test]
fn p01_arith() {
    assert_eq!(dump("fn f(a: number, b: number): number = a + b * 2 - (a - b) / 3 % 4\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"b\",\"type\":\"number\",\"line\":1,\"col\":17,\"end_col\":18}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":38,\"end_col\":39},\"r\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":42,\"end_col\":43},\"r\":{\"k\":\"number\",\"v\":2,\"line\":1,\"col\":46,\"end_col\":47},\"line\":1,\"col\":42,\"end_col\":43},\"line\":1,\"col\":38,\"end_col\":39},\"r\":{\"k\":\"binary\",\"op\":\"%\",\"l\":{\"k\":\"binary\",\"op\":\"/\",\"l\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":51,\"end_col\":52},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":55,\"end_col\":56},\"line\":1,\"col\":51,\"end_col\":52},\"r\":{\"k\":\"number\",\"v\":3,\"line\":1,\"col\":60,\"end_col\":61},\"line\":1,\"col\":51,\"end_col\":52},\"r\":{\"k\":\"number\",\"v\":4,\"line\":1,\"col\":64,\"end_col\":65},\"line\":1,\"col\":51,\"end_col\":52},\"line\":1,\"col\":38,\"end_col\":39},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":38,\"end_col\":39,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":42,\"end_col\":43,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"a\",\"line\":1,\"col\":51,\"end_col\":52,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":55,\"end_col\":56,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}}]}");
}

#[test]
fn p02_compare_logic() {
    assert_eq!(dump("fn f(a: number, b: number): boolean = a < b && b <= 10 || !(a == b) and a != 3 or not b >= 1\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"b\",\"type\":\"number\",\"line\":1,\"col\":17,\"end_col\":18}],\"ret\":\"boolean\",\"body\":{\"k\":\"binary\",\"op\":\"||\",\"l\":{\"k\":\"binary\",\"op\":\"||\",\"l\":{\"k\":\"binary\",\"op\":\"&&\",\"l\":{\"k\":\"binary\",\"op\":\"<\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":39,\"end_col\":40},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":43,\"end_col\":44},\"line\":1,\"col\":39,\"end_col\":40},\"r\":{\"k\":\"binary\",\"op\":\"<=\",\"l\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":48,\"end_col\":49},\"r\":{\"k\":\"number\",\"v\":10,\"line\":1,\"col\":53,\"end_col\":55},\"line\":1,\"col\":48,\"end_col\":49},\"line\":1,\"col\":39,\"end_col\":40},\"r\":{\"k\":\"binary\",\"op\":\"&&\",\"l\":{\"k\":\"unary\",\"op\":\"!\",\"e\":{\"k\":\"binary\",\"op\":\"==\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":61,\"end_col\":62},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":66,\"end_col\":67},\"line\":1,\"col\":61,\"end_col\":62},\"line\":1,\"col\":59,\"end_col\":60},\"r\":{\"k\":\"binary\",\"op\":\"!=\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":73,\"end_col\":74},\"r\":{\"k\":\"number\",\"v\":3,\"line\":1,\"col\":78,\"end_col\":79},\"line\":1,\"col\":73,\"end_col\":74},\"line\":1,\"col\":59,\"end_col\":60},\"line\":1,\"col\":39,\"end_col\":40},\"r\":{\"k\":\"binary\",\"op\":\">=\",\"l\":{\"k\":\"unary\",\"op\":\"!\",\"e\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":87,\"end_col\":88},\"line\":1,\"col\":83,\"end_col\":86},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":92,\"end_col\":93},\"line\":1,\"col\":83,\"end_col\":86},\"line\":1,\"col\":39,\"end_col\":40},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":39,\"end_col\":40,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":43,\"end_col\":44,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"b\",\"line\":1,\"col\":48,\"end_col\":49,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"a\",\"line\":1,\"col\":61,\"end_col\":62,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":66,\"end_col\":67,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"a\",\"line\":1,\"col\":73,\"end_col\":74,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":87,\"end_col\":88,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}}]}");
}

#[test]
fn p03_unary() {
    assert_eq!(dump("fn f(a: number): number = -a + -(-3) - - 2\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"unary\",\"op\":\"-\",\"e\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":28,\"end_col\":29},\"line\":1,\"col\":27,\"end_col\":28},\"r\":{\"k\":\"unary\",\"op\":\"-\",\"e\":{\"k\":\"unary\",\"op\":\"-\",\"e\":{\"k\":\"number\",\"v\":3,\"line\":1,\"col\":35,\"end_col\":36},\"line\":1,\"col\":34,\"end_col\":35},\"line\":1,\"col\":32,\"end_col\":33},\"line\":1,\"col\":27,\"end_col\":28},\"r\":{\"k\":\"unary\",\"op\":\"-\",\"e\":{\"k\":\"number\",\"v\":2,\"line\":1,\"col\":42,\"end_col\":43},\"line\":1,\"col\":40,\"end_col\":41},\"line\":1,\"col\":27,\"end_col\":28},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":28,\"end_col\":29,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p04_ternary() {
    assert_eq!(dump("fn f(a: number): text = a > 0 ? \"pos\" : a < 0 ? \"neg\" : \"zero\"\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"text\",\"body\":{\"k\":\"ternary\",\"c\":{\"k\":\"binary\",\"op\":\">\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":25,\"end_col\":26},\"r\":{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":29,\"end_col\":30},\"line\":1,\"col\":25,\"end_col\":26},\"a\":{\"k\":\"str\",\"v\":\"pos\",\"line\":1,\"col\":33,\"end_col\":38},\"b\":{\"k\":\"ternary\",\"c\":{\"k\":\"binary\",\"op\":\"<\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42},\"r\":{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":45,\"end_col\":46},\"line\":1,\"col\":41,\"end_col\":42},\"a\":{\"k\":\"str\",\"v\":\"neg\",\"line\":1,\"col\":49,\"end_col\":54},\"b\":{\"k\":\"str\",\"v\":\"zero\",\"line\":1,\"col\":57,\"end_col\":63},\"line\":1,\"col\":41,\"end_col\":42},\"line\":1,\"col\":25,\"end_col\":26},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":25,\"end_col\":26,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p05_strings_templates() {
    assert_eq!(dump("fn f(name: text, n: number): text = `hi ${name}! you have ${n + 1} items, \"quoted\" and ${`nested ${n}`}` \n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"name\",\"type\":\"text\",\"line\":1,\"col\":6,\"end_col\":10},{\"name\":\"n\",\"type\":\"number\",\"line\":1,\"col\":18,\"end_col\":19}],\"ret\":\"text\",\"body\":{\"k\":\"template\",\"parts\":[{\"text\":\"hi \"},{\"expr\":{\"k\":\"ident\",\"name\":\"name\",\"line\":1,\"col\":43,\"end_col\":47}},{\"text\":\"! you have \"},{\"expr\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"n\",\"line\":1,\"col\":61,\"end_col\":62},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":65,\"end_col\":66},\"line\":1,\"col\":61,\"end_col\":62}},{\"text\":\" items, \\\"quoted\\\" and \"},{\"expr\":{\"k\":\"template\",\"parts\":[{\"text\":\"nested \"},{\"expr\":{\"k\":\"ident\",\"name\":\"n\",\"line\":1,\"col\":100,\"end_col\":101}}],\"line\":1,\"col\":90,\"end_col\":103}}],\"line\":1,\"col\":37,\"end_col\":105},\"resolve\":[{\"name\":\"name\",\"line\":1,\"col\":43,\"end_col\":47,\"to\":{\"line\":1,\"col\":6,\"end_col\":10}},{\"name\":\"n\",\"line\":1,\"col\":61,\"end_col\":62,\"to\":{\"line\":1,\"col\":18,\"end_col\":19}},{\"name\":\"n\",\"line\":1,\"col\":100,\"end_col\":101,\"to\":{\"line\":1,\"col\":18,\"end_col\":19}}]}");
}

#[test]
fn p06_list_some_none() {
    assert_eq!(dump("fn f(a: number): number[] = [1, 2.5, \"x\", true, false, none, some(a), [a, [a]]]\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":{\"list\":\"number\"},\"body\":{\"k\":\"list\",\"items\":[{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":30,\"end_col\":31},{\"k\":\"number\",\"v\":2.5,\"line\":1,\"col\":33,\"end_col\":36},{\"k\":\"str\",\"v\":\"x\",\"line\":1,\"col\":38,\"end_col\":41},{\"k\":\"bool\",\"v\":true,\"line\":1,\"col\":43,\"end_col\":47},{\"k\":\"bool\",\"v\":false,\"line\":1,\"col\":49,\"end_col\":54},{\"k\":\"none\",\"line\":1,\"col\":56,\"end_col\":60},{\"k\":\"some\",\"e\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":67,\"end_col\":68},\"line\":1,\"col\":62,\"end_col\":66},{\"k\":\"list\",\"items\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":72,\"end_col\":73},{\"k\":\"list\",\"items\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":76,\"end_col\":77}],\"line\":1,\"col\":75,\"end_col\":76}],\"line\":1,\"col\":71,\"end_col\":72}],\"line\":1,\"col\":29,\"end_col\":30},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":67,\"end_col\":68,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":72,\"end_col\":73,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":76,\"end_col\":77,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p07_calls_members() {
    assert_eq!(dump("fn f(xs: number[], s: text): number = xs.at(0).length + s.trim().length + max(a, 2) + xs.map(x => x * 2).filter(x => x > 1).length\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"xs\",\"type\":{\"list\":\"number\"},\"line\":1,\"col\":6,\"end_col\":8},{\"name\":\"s\",\"type\":\"text\",\"line\":1,\"col\":20,\"end_col\":21}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"call\",\"name\":\"length\",\"args\":[{\"k\":\"call\",\"name\":\"at\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":39,\"end_col\":41},{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":45,\"end_col\":46}],\"line\":1,\"col\":42,\"end_col\":44}],\"line\":1,\"col\":48,\"end_col\":54},\"r\":{\"k\":\"call\",\"name\":\"length\",\"args\":[{\"k\":\"call\",\"name\":\"trim\",\"args\":[{\"k\":\"ident\",\"name\":\"s\",\"line\":1,\"col\":57,\"end_col\":58}],\"line\":1,\"col\":59,\"end_col\":63}],\"line\":1,\"col\":66,\"end_col\":72},\"line\":1,\"col\":48,\"end_col\":54},\"r\":{\"k\":\"call\",\"name\":\"max\",\"args\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":79,\"end_col\":80},{\"k\":\"number\",\"v\":2,\"line\":1,\"col\":82,\"end_col\":83}],\"line\":1,\"col\":75,\"end_col\":78},\"line\":1,\"col\":48,\"end_col\":54},\"r\":{\"k\":\"call\",\"name\":\"length\",\"args\":[{\"k\":\"call\",\"name\":\"filter\",\"args\":[{\"k\":\"call\",\"name\":\"map\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":87,\"end_col\":89},{\"k\":\"arrow\",\"params\":[\"x\"],\"body\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":99,\"end_col\":100},\"r\":{\"k\":\"number\",\"v\":2,\"line\":1,\"col\":103,\"end_col\":104},\"line\":1,\"col\":99,\"end_col\":100},\"line\":1,\"col\":94,\"end_col\":95}],\"line\":1,\"col\":90,\"end_col\":93},{\"k\":\"arrow\",\"params\":[\"x\"],\"body\":{\"k\":\"binary\",\"op\":\">\",\"l\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":118,\"end_col\":119},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":122,\"end_col\":123},\"line\":1,\"col\":118,\"end_col\":119},\"line\":1,\"col\":113,\"end_col\":114}],\"line\":1,\"col\":106,\"end_col\":112}],\"line\":1,\"col\":125,\"end_col\":131},\"line\":1,\"col\":48,\"end_col\":54},\"resolve\":[{\"name\":\"xs\",\"line\":1,\"col\":39,\"end_col\":41,\"to\":{\"line\":1,\"col\":6,\"end_col\":8}},{\"name\":\"s\",\"line\":1,\"col\":57,\"end_col\":58,\"to\":{\"line\":1,\"col\":20,\"end_col\":21}},{\"name\":\"a\",\"line\":1,\"col\":79,\"end_col\":80,\"to\":\"free\"},{\"name\":\"xs\",\"line\":1,\"col\":87,\"end_col\":89,\"to\":{\"line\":1,\"col\":6,\"end_col\":8}},{\"name\":\"x\",\"line\":1,\"col\":99,\"end_col\":100,\"to\":{\"line\":1,\"col\":94,\"end_col\":95}},{\"name\":\"x\",\"line\":1,\"col\":118,\"end_col\":119,\"to\":{\"line\":1,\"col\":113,\"end_col\":114}}]}");
}

#[test]
fn p08_arrows() {
    assert_eq!(dump("fn f(xs: number[]): number[] = xs.map(x => x + 1).map((x, y) => x * y).filter(z => z > 0)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"xs\",\"type\":{\"list\":\"number\"},\"line\":1,\"col\":6,\"end_col\":8}],\"ret\":{\"list\":\"number\"},\"body\":{\"k\":\"call\",\"name\":\"filter\",\"args\":[{\"k\":\"call\",\"name\":\"map\",\"args\":[{\"k\":\"call\",\"name\":\"map\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":32,\"end_col\":34},{\"k\":\"arrow\",\"params\":[\"x\"],\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":44,\"end_col\":45},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":48,\"end_col\":49},\"line\":1,\"col\":44,\"end_col\":45},\"line\":1,\"col\":39,\"end_col\":40}],\"line\":1,\"col\":35,\"end_col\":38},{\"k\":\"arrow\",\"params\":[\"x\",\"y\"],\"body\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":65,\"end_col\":66},\"r\":{\"k\":\"ident\",\"name\":\"y\",\"line\":1,\"col\":69,\"end_col\":70},\"line\":1,\"col\":65,\"end_col\":66},\"line\":1,\"col\":55,\"end_col\":56}],\"line\":1,\"col\":51,\"end_col\":54},{\"k\":\"arrow\",\"params\":[\"z\"],\"body\":{\"k\":\"binary\",\"op\":\">\",\"l\":{\"k\":\"ident\",\"name\":\"z\",\"line\":1,\"col\":84,\"end_col\":85},\"r\":{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":88,\"end_col\":89},\"line\":1,\"col\":84,\"end_col\":85},\"line\":1,\"col\":79,\"end_col\":80}],\"line\":1,\"col\":72,\"end_col\":78},\"resolve\":[{\"name\":\"xs\",\"line\":1,\"col\":32,\"end_col\":34,\"to\":{\"line\":1,\"col\":6,\"end_col\":8}},{\"name\":\"x\",\"line\":1,\"col\":44,\"end_col\":45,\"to\":{\"line\":1,\"col\":39,\"end_col\":40}},{\"name\":\"x\",\"line\":1,\"col\":65,\"end_col\":66,\"to\":{\"line\":1,\"col\":55,\"end_col\":56}},{\"name\":\"y\",\"line\":1,\"col\":69,\"end_col\":70,\"to\":{\"line\":1,\"col\":55,\"end_col\":56}},{\"name\":\"z\",\"line\":1,\"col\":84,\"end_col\":85,\"to\":{\"line\":1,\"col\":79,\"end_col\":80}}]}");
}

#[test]
fn p09_match() {
    assert_eq!(dump("fn f(o: option<number>): number = match o { case some(v) => v * 2, case none => 0 }\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"o\",\"type\":{\"option\":\"number\"},\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"match\",\"subject\":{\"k\":\"ident\",\"name\":\"o\",\"line\":1,\"col\":41,\"end_col\":42},\"var\":\"v\",\"some\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"v\",\"line\":1,\"col\":61,\"end_col\":62},\"r\":{\"k\":\"number\",\"v\":2,\"line\":1,\"col\":65,\"end_col\":66},\"line\":1,\"col\":61,\"end_col\":62},\"none\":{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":81,\"end_col\":82},\"line\":1,\"col\":35,\"end_col\":40},\"resolve\":[{\"name\":\"o\",\"line\":1,\"col\":41,\"end_col\":42,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"v\",\"line\":1,\"col\":61,\"end_col\":62,\"to\":{\"line\":1,\"col\":35,\"end_col\":40}}]}");
}

#[test]
fn p10_match_trailing_comma() {
    assert_eq!(dump("fn f(o: option<number>): number = match o { case some(v) => match v { case some(w) => w, case none => 1, }, case none => 0, }\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"o\",\"type\":{\"option\":\"number\"},\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"match\",\"subject\":{\"k\":\"ident\",\"name\":\"o\",\"line\":1,\"col\":41,\"end_col\":42},\"var\":\"v\",\"some\":{\"k\":\"match\",\"subject\":{\"k\":\"ident\",\"name\":\"v\",\"line\":1,\"col\":67,\"end_col\":68},\"var\":\"w\",\"some\":{\"k\":\"ident\",\"name\":\"w\",\"line\":1,\"col\":87,\"end_col\":88},\"none\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":103,\"end_col\":104},\"line\":1,\"col\":61,\"end_col\":66},\"none\":{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":122,\"end_col\":123},\"line\":1,\"col\":35,\"end_col\":40},\"resolve\":[{\"name\":\"o\",\"line\":1,\"col\":41,\"end_col\":42,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"v\",\"line\":1,\"col\":67,\"end_col\":68,\"to\":{\"line\":1,\"col\":35,\"end_col\":40}},{\"name\":\"w\",\"line\":1,\"col\":87,\"end_col\":88,\"to\":{\"line\":1,\"col\":61,\"end_col\":66}}]}");
}

#[test]
fn p11_method_length() {
    assert_eq!(dump("fn f(s: text, xs: number[]): number = s.length + xs.length + xs.at(1).length\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"s\",\"type\":\"text\",\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"xs\",\"type\":{\"list\":\"number\"},\"line\":1,\"col\":15,\"end_col\":17}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"call\",\"name\":\"length\",\"args\":[{\"k\":\"ident\",\"name\":\"s\",\"line\":1,\"col\":39,\"end_col\":40}],\"line\":1,\"col\":41,\"end_col\":47},\"r\":{\"k\":\"call\",\"name\":\"length\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":50,\"end_col\":52}],\"line\":1,\"col\":53,\"end_col\":59},\"line\":1,\"col\":41,\"end_col\":47},\"r\":{\"k\":\"call\",\"name\":\"length\",\"args\":[{\"k\":\"call\",\"name\":\"at\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":62,\"end_col\":64},{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":68,\"end_col\":69}],\"line\":1,\"col\":65,\"end_col\":67}],\"line\":1,\"col\":71,\"end_col\":77},\"line\":1,\"col\":41,\"end_col\":47},\"resolve\":[{\"name\":\"s\",\"line\":1,\"col\":39,\"end_col\":40,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"xs\",\"line\":1,\"col\":50,\"end_col\":52,\"to\":{\"line\":1,\"col\":15,\"end_col\":17}},{\"name\":\"xs\",\"line\":1,\"col\":62,\"end_col\":64,\"to\":{\"line\":1,\"col\":15,\"end_col\":17}}]}");
}

#[test]
fn p12_named_args() {
    assert_eq!(dump("fn f(a: number): number = clamp(a, low=0, high=10)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"call\",\"name\":\"clamp\",\"args\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":33,\"end_col\":34},{\"k\":\"named\",\"name\":\"low\",\"e\":{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":40,\"end_col\":41},\"line\":1,\"col\":36,\"end_col\":39},{\"k\":\"named\",\"name\":\"high\",\"e\":{\"k\":\"number\",\"v\":10,\"line\":1,\"col\":48,\"end_col\":50},\"line\":1,\"col\":43,\"end_col\":47}],\"line\":1,\"col\":27,\"end_col\":32},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":33,\"end_col\":34,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p14_multiline_call() {
    assert_eq!(dump("fn f(a: number, b: number): number = total(a,\n  b,\n  a * b)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"b\",\"type\":\"number\",\"line\":1,\"col\":17,\"end_col\":18}],\"ret\":\"number\",\"body\":{\"k\":\"call\",\"name\":\"total\",\"args\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":44,\"end_col\":45},{\"k\":\"ident\",\"name\":\"b\",\"line\":2,\"col\":3,\"end_col\":4},{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":3,\"col\":3,\"end_col\":4},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":3,\"col\":7,\"end_col\":8},\"line\":3,\"col\":3,\"end_col\":4}],\"line\":1,\"col\":38,\"end_col\":43},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":44,\"end_col\":45,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":2,\"col\":3,\"end_col\":4,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"a\",\"line\":3,\"col\":3,\"end_col\":4,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":3,\"col\":7,\"end_col\":8,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}}]}");
}

#[test]
fn p15_multiline_list() {
    assert_eq!(dump("fn f(a: number): number[] = [\n  a,\n  a + 1,\n  [a, a]\n]\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":{\"list\":\"number\"},\"body\":{\"k\":\"list\",\"items\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":2,\"col\":3,\"end_col\":4},{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":3,\"col\":3,\"end_col\":4},\"r\":{\"k\":\"number\",\"v\":1,\"line\":3,\"col\":7,\"end_col\":8},\"line\":3,\"col\":3,\"end_col\":4},{\"k\":\"list\",\"items\":[{\"k\":\"ident\",\"name\":\"a\",\"line\":4,\"col\":4,\"end_col\":5},{\"k\":\"ident\",\"name\":\"a\",\"line\":4,\"col\":7,\"end_col\":8}],\"line\":4,\"col\":3,\"end_col\":4}],\"line\":1,\"col\":29,\"end_col\":30},\"resolve\":[{\"name\":\"a\",\"line\":2,\"col\":3,\"end_col\":4,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":3,\"col\":3,\"end_col\":4,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":4,\"col\":4,\"end_col\":5,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":4,\"col\":7,\"end_col\":8,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p16_free_names() {
    assert_eq!(dump("fn f(a: number): number = a + b + c.d + e(1)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":27,\"end_col\":28},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":31,\"end_col\":32},\"line\":1,\"col\":27,\"end_col\":28},\"r\":{\"k\":\"member\",\"obj\":{\"k\":\"ident\",\"name\":\"c\",\"line\":1,\"col\":35,\"end_col\":36},\"field\":\"d\",\"line\":1,\"col\":37,\"end_col\":38},\"line\":1,\"col\":27,\"end_col\":28},\"r\":{\"k\":\"call\",\"name\":\"e\",\"args\":[{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":43,\"end_col\":44}],\"line\":1,\"col\":41,\"end_col\":42},\"line\":1,\"col\":27,\"end_col\":28},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":27,\"end_col\":28,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":31,\"end_col\":32,\"to\":\"free\"},{\"name\":\"c\",\"line\":1,\"col\":35,\"end_col\":36,\"to\":\"free\"}]}");
}

#[test]
fn p18_match_scope() {
    assert_eq!(dump("fn f(o: option<number>, v: number): number = match o { case some(v) => v + 1, case none => v }\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"o\",\"type\":{\"option\":\"number\"},\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"v\",\"type\":\"number\",\"line\":1,\"col\":25,\"end_col\":26}],\"ret\":\"number\",\"body\":{\"k\":\"match\",\"subject\":{\"k\":\"ident\",\"name\":\"o\",\"line\":1,\"col\":52,\"end_col\":53},\"var\":\"v\",\"some\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"v\",\"line\":1,\"col\":72,\"end_col\":73},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":76,\"end_col\":77},\"line\":1,\"col\":72,\"end_col\":73},\"none\":{\"k\":\"ident\",\"name\":\"v\",\"line\":1,\"col\":92,\"end_col\":93},\"line\":1,\"col\":46,\"end_col\":51},\"resolve\":[{\"name\":\"o\",\"line\":1,\"col\":52,\"end_col\":53,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"v\",\"line\":1,\"col\":72,\"end_col\":73,\"to\":{\"line\":1,\"col\":46,\"end_col\":51}},{\"name\":\"v\",\"line\":1,\"col\":92,\"end_col\":93,\"to\":{\"line\":1,\"col\":25,\"end_col\":26}}]}");
}

#[test]
fn p20_keywords_as_values() {
    assert_eq!(dump("fn f(a: number): boolean = a == true || a == false || a == none\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"boolean\",\"body\":{\"k\":\"binary\",\"op\":\"||\",\"l\":{\"k\":\"binary\",\"op\":\"||\",\"l\":{\"k\":\"binary\",\"op\":\"==\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":28,\"end_col\":29},\"r\":{\"k\":\"bool\",\"v\":true,\"line\":1,\"col\":33,\"end_col\":37},\"line\":1,\"col\":28,\"end_col\":29},\"r\":{\"k\":\"binary\",\"op\":\"==\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42},\"r\":{\"k\":\"bool\",\"v\":false,\"line\":1,\"col\":46,\"end_col\":51},\"line\":1,\"col\":41,\"end_col\":42},\"line\":1,\"col\":28,\"end_col\":29},\"r\":{\"k\":\"binary\",\"op\":\"==\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":55,\"end_col\":56},\"r\":{\"k\":\"none\",\"line\":1,\"col\":60,\"end_col\":64},\"line\":1,\"col\":55,\"end_col\":56},\"line\":1,\"col\":28,\"end_col\":29},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":28,\"end_col\":29,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":55,\"end_col\":56,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p21_or_and_words() {
    assert_eq!(dump("fn f(a: boolean, b: boolean): boolean = a or b and not a\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"boolean\",\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"b\",\"type\":\"boolean\",\"line\":1,\"col\":18,\"end_col\":19}],\"ret\":\"boolean\",\"body\":{\"k\":\"binary\",\"op\":\"||\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42},\"r\":{\"k\":\"binary\",\"op\":\"&&\",\"l\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":46,\"end_col\":47},\"r\":{\"k\":\"unary\",\"op\":\"!\",\"e\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":56,\"end_col\":57},\"line\":1,\"col\":52,\"end_col\":55},\"line\":1,\"col\":46,\"end_col\":47},\"line\":1,\"col\":41,\"end_col\":42},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":46,\"end_col\":47,\"to\":{\"line\":1,\"col\":18,\"end_col\":19}},{\"name\":\"a\",\"line\":1,\"col\":56,\"end_col\":57,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p23_numbers() {
    assert_eq!(dump("fn f(a: number): number = 1e3 + 2.5E-2 + 0.5 + 10\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"number\",\"v\":1000,\"line\":1,\"col\":27,\"end_col\":30},\"r\":{\"k\":\"number\",\"v\":0.025,\"line\":1,\"col\":33,\"end_col\":39},\"line\":1,\"col\":27,\"end_col\":30},\"r\":{\"k\":\"number\",\"v\":0.5,\"line\":1,\"col\":42,\"end_col\":45},\"line\":1,\"col\":27,\"end_col\":30},\"r\":{\"k\":\"number\",\"v\":10,\"line\":1,\"col\":48,\"end_col\":50},\"line\":1,\"col\":27,\"end_col\":30},\"resolve\":[]}");
}

#[test]
fn p24_member_chain() {
    assert_eq!(dump("fn f(u: user): text = u.profile.name.first.toLowerCase()\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"u\",\"type\":\"user\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"text\",\"body\":{\"k\":\"call\",\"name\":\"toLowerCase\",\"args\":[{\"k\":\"member\",\"obj\":{\"k\":\"member\",\"obj\":{\"k\":\"member\",\"obj\":{\"k\":\"ident\",\"name\":\"u\",\"line\":1,\"col\":23,\"end_col\":24},\"field\":\"profile\",\"line\":1,\"col\":25,\"end_col\":32},\"field\":\"name\",\"line\":1,\"col\":33,\"end_col\":37},\"field\":\"first\",\"line\":1,\"col\":38,\"end_col\":43}],\"line\":1,\"col\":44,\"end_col\":55},\"resolve\":[{\"name\":\"u\",\"line\":1,\"col\":23,\"end_col\":24,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p25_some_member() {
    assert_eq!(dump("fn f(o: option<number>): option<number> = some(o.x).toString()\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"o\",\"type\":{\"option\":\"number\"},\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":{\"option\":\"number\"},\"body\":{\"k\":\"call\",\"name\":\"toString\",\"args\":[{\"k\":\"some\",\"e\":{\"k\":\"member\",\"obj\":{\"k\":\"ident\",\"name\":\"o\",\"line\":1,\"col\":48,\"end_col\":49},\"field\":\"x\",\"line\":1,\"col\":50,\"end_col\":51},\"line\":1,\"col\":43,\"end_col\":47}],\"line\":1,\"col\":53,\"end_col\":61},\"resolve\":[{\"name\":\"o\",\"line\":1,\"col\":48,\"end_col\":49,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p26_hex_color() {
    assert_eq!(dump("fn f(a: number): text = #1f9d62\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"text\",\"body\":{\"k\":\"str\",\"v\":\"#1f9d62\",\"line\":1,\"col\":25,\"end_col\":32},\"resolve\":[]}");
}

#[test]
fn p28_empty_list() {
    assert_eq!(dump("fn f(a: number): number[] = []\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":{\"list\":\"number\"},\"body\":{\"k\":\"list\",\"items\":[],\"line\":1,\"col\":29,\"end_col\":30},\"resolve\":[]}");
}

#[test]
fn p30_arrow_in_call() {
    assert_eq!(dump("fn f(xs: number[]): number = reduce(xs, (acc, x) => acc + x, 0)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"xs\",\"type\":{\"list\":\"number\"},\"line\":1,\"col\":6,\"end_col\":8}],\"ret\":\"number\",\"body\":{\"k\":\"call\",\"name\":\"reduce\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":37,\"end_col\":39},{\"k\":\"arrow\",\"params\":[\"acc\",\"x\"],\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"acc\",\"line\":1,\"col\":53,\"end_col\":56},\"r\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":59,\"end_col\":60},\"line\":1,\"col\":53,\"end_col\":56},\"line\":1,\"col\":41,\"end_col\":42},{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":62,\"end_col\":63}],\"line\":1,\"col\":30,\"end_col\":36},\"resolve\":[{\"name\":\"xs\",\"line\":1,\"col\":37,\"end_col\":39,\"to\":{\"line\":1,\"col\":6,\"end_col\":8}},{\"name\":\"acc\",\"line\":1,\"col\":53,\"end_col\":56,\"to\":{\"line\":1,\"col\":41,\"end_col\":42}},{\"name\":\"x\",\"line\":1,\"col\":59,\"end_col\":60,\"to\":{\"line\":1,\"col\":41,\"end_col\":42}}]}");
}

#[test]
fn p31_callback_ident() {
    assert_eq!(dump("fn f(xs: number[]): number[] = xs.map(x => x)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"xs\",\"type\":{\"list\":\"number\"},\"line\":1,\"col\":6,\"end_col\":8}],\"ret\":{\"list\":\"number\"},\"body\":{\"k\":\"call\",\"name\":\"map\",\"args\":[{\"k\":\"ident\",\"name\":\"xs\",\"line\":1,\"col\":32,\"end_col\":34},{\"k\":\"arrow\",\"params\":[\"x\"],\"body\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":44,\"end_col\":45},\"line\":1,\"col\":39,\"end_col\":40}],\"line\":1,\"col\":35,\"end_col\":38},\"resolve\":[{\"name\":\"xs\",\"line\":1,\"col\":32,\"end_col\":34,\"to\":{\"line\":1,\"col\":6,\"end_col\":8}},{\"name\":\"x\",\"line\":1,\"col\":44,\"end_col\":45,\"to\":{\"line\":1,\"col\":39,\"end_col\":40}}]}");
}
