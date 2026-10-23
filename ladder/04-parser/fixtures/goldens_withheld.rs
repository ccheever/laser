// Generated from fixtures/withheld/*.json by the maintainers. Do not edit.
use exact_lexer::dump;

#[test]
fn e09_reserved_value() {
  assert_eq!(dump("fn f(a: number): number = when + 1\n"), "{\"error\":\"syntax-keyword-as-value\",\"message\":\"`when` is reserved in Contract (it shapes an expression), so it is not a value\",\"line\":1,\"col\":27}");
}

#[test]
fn e13_list_missing_comma() {
  assert_eq!(dump("fn f(a: number): number[] = [1 2]\n"), "{\"error\":\"syntax-expected\",\"message\":\"expected `,` or `]` in a list, found number 2\",\"line\":1,\"col\":32}");
}

#[test]
fn e17_depth() {
  assert_eq!(dump("fn f(a: number): number = a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a + a\n"), "{\"error\":\"syntax-expression-depth\",\"message\":\"this expression is more than 100 operations deep: split it into `derive`s\",\"line\":1,\"col\":27}");
}

#[test]
fn e19_missing_ret() {
  assert_eq!(dump("fn f(a: number) = a\n"), "{\"error\":\"syntax-expected\",\"message\":\"expected `:`, found `=`\",\"line\":1,\"col\":17}");
}

#[test]
fn p13_nested_parens() {
  assert_eq!(dump("fn f(a: number): number = (((a + 1) * (a - 1)) / ((a) + (2)))\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"/\",\"l\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":30,\"end_col\":31},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":34,\"end_col\":35},\"line\":1,\"col\":30,\"end_col\":31},\"r\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":40,\"end_col\":41},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":44,\"end_col\":45},\"line\":1,\"col\":40,\"end_col\":41},\"line\":1,\"col\":30,\"end_col\":31},\"r\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":52,\"end_col\":53},\"r\":{\"k\":\"number\",\"v\":2,\"line\":1,\"col\":58,\"end_col\":59},\"line\":1,\"col\":52,\"end_col\":53},\"line\":1,\"col\":30,\"end_col\":31},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":30,\"end_col\":31,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":40,\"end_col\":41,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":52,\"end_col\":53,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p17_shadowing() {
  assert_eq!(dump("fn f(x: number): number = [x].map(x => x + 1).at(0) + x\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"x\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"call\",\"name\":\"at\",\"args\":[{\"k\":\"call\",\"name\":\"map\",\"args\":[{\"k\":\"list\",\"items\":[{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":28,\"end_col\":29}],\"line\":1,\"col\":27,\"end_col\":28},{\"k\":\"arrow\",\"params\":[\"x\"],\"body\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":40,\"end_col\":41},\"r\":{\"k\":\"number\",\"v\":1,\"line\":1,\"col\":44,\"end_col\":45},\"line\":1,\"col\":40,\"end_col\":41},\"line\":1,\"col\":35,\"end_col\":36}],\"line\":1,\"col\":31,\"end_col\":34},{\"k\":\"number\",\"v\":0,\"line\":1,\"col\":50,\"end_col\":51}],\"line\":1,\"col\":47,\"end_col\":49},\"r\":{\"k\":\"ident\",\"name\":\"x\",\"line\":1,\"col\":55,\"end_col\":56},\"line\":1,\"col\":47,\"end_col\":49},\"resolve\":[{\"name\":\"x\",\"line\":1,\"col\":28,\"end_col\":29,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"x\",\"line\":1,\"col\":40,\"end_col\":41,\"to\":{\"line\":1,\"col\":35,\"end_col\":36}},{\"name\":\"x\",\"line\":1,\"col\":55,\"end_col\":56,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p19_template_escapes() {
  assert_eq!(dump("fn f(a: number): text = `a\\$b \\` c \\n ${a}\\\\${a}`\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"text\",\"body\":{\"k\":\"template\",\"parts\":[{\"text\":\"a$b ` c \\n \"},{\"expr\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42}},{\"text\":\"\\\\\"},{\"expr\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":47,\"end_col\":48}}],\"line\":1,\"col\":25,\"end_col\":50},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":41,\"end_col\":42,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"a\",\"line\":1,\"col\":47,\"end_col\":48,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p22_precedence_mix() {
  assert_eq!(dump("fn f(a: number, b: number, c: number): boolean = a + b * c > a * b + c && a - b - c == a - (b - c)\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7},{\"name\":\"b\",\"type\":\"number\",\"line\":1,\"col\":17,\"end_col\":18},{\"name\":\"c\",\"type\":\"number\",\"line\":1,\"col\":28,\"end_col\":29}],\"ret\":\"boolean\",\"body\":{\"k\":\"binary\",\"op\":\"&&\",\"l\":{\"k\":\"binary\",\"op\":\">\",\"l\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":50,\"end_col\":51},\"r\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":54,\"end_col\":55},\"r\":{\"k\":\"ident\",\"name\":\"c\",\"line\":1,\"col\":58,\"end_col\":59},\"line\":1,\"col\":54,\"end_col\":55},\"line\":1,\"col\":50,\"end_col\":51},\"r\":{\"k\":\"binary\",\"op\":\"+\",\"l\":{\"k\":\"binary\",\"op\":\"*\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":62,\"end_col\":63},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":66,\"end_col\":67},\"line\":1,\"col\":62,\"end_col\":63},\"r\":{\"k\":\"ident\",\"name\":\"c\",\"line\":1,\"col\":70,\"end_col\":71},\"line\":1,\"col\":62,\"end_col\":63},\"line\":1,\"col\":50,\"end_col\":51},\"r\":{\"k\":\"binary\",\"op\":\"==\",\"l\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":75,\"end_col\":76},\"r\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":79,\"end_col\":80},\"line\":1,\"col\":75,\"end_col\":76},\"r\":{\"k\":\"ident\",\"name\":\"c\",\"line\":1,\"col\":83,\"end_col\":84},\"line\":1,\"col\":75,\"end_col\":76},\"r\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":88,\"end_col\":89},\"r\":{\"k\":\"binary\",\"op\":\"-\",\"l\":{\"k\":\"ident\",\"name\":\"b\",\"line\":1,\"col\":93,\"end_col\":94},\"r\":{\"k\":\"ident\",\"name\":\"c\",\"line\":1,\"col\":97,\"end_col\":98},\"line\":1,\"col\":93,\"end_col\":94},\"line\":1,\"col\":88,\"end_col\":89},\"line\":1,\"col\":75,\"end_col\":76},\"line\":1,\"col\":50,\"end_col\":51},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":50,\"end_col\":51,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":54,\"end_col\":55,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"c\",\"line\":1,\"col\":58,\"end_col\":59,\"to\":{\"line\":1,\"col\":28,\"end_col\":29}},{\"name\":\"a\",\"line\":1,\"col\":62,\"end_col\":63,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":66,\"end_col\":67,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"c\",\"line\":1,\"col\":70,\"end_col\":71,\"to\":{\"line\":1,\"col\":28,\"end_col\":29}},{\"name\":\"a\",\"line\":1,\"col\":75,\"end_col\":76,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":79,\"end_col\":80,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"c\",\"line\":1,\"col\":83,\"end_col\":84,\"to\":{\"line\":1,\"col\":28,\"end_col\":29}},{\"name\":\"a\",\"line\":1,\"col\":88,\"end_col\":89,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}},{\"name\":\"b\",\"line\":1,\"col\":93,\"end_col\":94,\"to\":{\"line\":1,\"col\":17,\"end_col\":18}},{\"name\":\"c\",\"line\":1,\"col\":97,\"end_col\":98,\"to\":{\"line\":1,\"col\":28,\"end_col\":29}}]}");
}

#[test]
fn p27_deep_nest() {
  assert_eq!(dump("fn f(a: number): number = ((((((((((a))))))))))\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"number\",\"body\":{\"k\":\"ident\",\"name\":\"a\",\"line\":1,\"col\":37,\"end_col\":38},\"resolve\":[{\"name\":\"a\",\"line\":1,\"col\":37,\"end_col\":38,\"to\":{\"line\":1,\"col\":6,\"end_col\":7}}]}");
}

#[test]
fn p29_template_only_text() {
  assert_eq!(dump("fn f(a: number): text = `plain text with no holes`\n"), "{\"fn\":\"f\",\"params\":[{\"name\":\"a\",\"type\":\"number\",\"line\":1,\"col\":6,\"end_col\":7}],\"ret\":\"text\",\"body\":{\"k\":\"template\",\"parts\":[{\"text\":\"plain text with no holes\"}],\"line\":1,\"col\":25,\"end_col\":51},\"resolve\":[]}");
}
