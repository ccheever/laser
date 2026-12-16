// Only linked into the differential test binary. The two reference
// modules come verbatim from the pinned tree, never the adapter overlay.
use crate::{
    LowerError, original_scroll as rust_scroll, original_tables as rust_table,
    scroll_bounds as k_scroll, tables as k_table,
};
use contract_syntax::{Attr, Expr, Node, Span, TemplatePart, UnOp};
use exact_kernel_style::StyleId;

const COUNT: u32 = 1_000_000;
const WORDS: &[&str] = &[
    "",
    " ",
    "\0",
    "列",
    "row",
    "col",
    "Col",
    "row ",
    "ROW",
    "grid",
    "inline-grid",
    "block",
    "flex",
    "inline-flex",
    "column",
    "column-reverse",
    "column\0",
    "\u{3000}FlEx\u{2002}",
    "\u{85}COLUMN\u{a0}",
    "\u{1680}auto\u{2028}",
    " AUTO\u{2029}",
    "\u{feff}auto",
    "grid\u{200b}",
    "\u{fffe}",
    "\u{10ffff}",
    "absolute",
    "relative",
    "fixed",
    "static",
    "sticky",
    "hidden",
    "visible",
    "auto",
    "none",
    "unset",
    "initial",
    "content",
    "min-content",
    "max-content",
    "fit-content",
    "0%",
    "-0%",
    "0px",
    "1e-400%",
    "1e999",
    "0 0 0",
    "0 0 0 %",
    "0 1 auto",
    "1",
    "nan",
    "inf",
    "0\u{c}0",
    "1\u{b}0",
    "0 0 calc(1 + 2)",
    "(",
    ")",
];
const NUMBERS: &[f64] = &[
    0.,
    -0.,
    0.5,
    1.,
    -1.,
    1e-320,
    999.9999999999999,
    1.0000000000000002,
    1000.,
    1000.5,
    1001.,
    65534.,
    65535.,
    4294967296.,
    -9.3e18,
    9.3e18,
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
];
const TAGS: &[&str] = &[
    "table", "caption", "thead", "tbody", "tfoot", "tr", "th", "td", "dl", "dt", "dd", "view",
    "column", "row", "text", "", "tr\0", "view\0", "TR", "dd ", "列", "\u{fffe}", "div", "scope",
    "table ",
];

struct Random(u64);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn pick<T: Copy>(&mut self, pool: &[T]) -> T {
        pool[self.next() as usize % pool.len()]
    }
    fn span(&mut self) -> Span {
        Span::at(self.next(), self.next(), 1, 3)
    }
    fn shorthand(&mut self) -> String {
        let n = self.next() % 5;
        let mut s = String::new();
        for j in 0..n {
            if j != 0 {
                s.push_str(self.pick(&[" ", "  ", "\t", "\n", "\r", "\u{b}", "\u{c}"]))
            }
            s.push_str(self.pick(&[
                "0",
                "1",
                "-1",
                "-.5",
                "1e-999",
                "0%",
                "0px",
                "auto",
                "none",
                "max-content",
                "calc(2 + (3))",
                "calc(",
                "+0",
                ".5",
                "2e+3",
                "-0%",
                "1%",
                "inf",
                "NaN",
            ]));
        }
        s
    }
    fn attr(&mut self, name: &str) -> Attr {
        let span = self.span();
        let kind = self.next() % 18;
        let value = match kind {
            0..=4 => Expr::Str(self.pick(WORDS).into(), span),
            5..=7 => Expr::Number(self.pick(NUMBERS), span),
            8..=10 => {
                let mut e = Expr::Number(self.pick(NUMBERS), span);
                for _ in 7..kind {
                    e = Expr::Unary(UnOp::Neg, Box::new(e), span)
                }
                e
            }
            11 => Expr::Bool(self.next() % 2 == 1, span),
            12 => Expr::Ident("x".into(), span),
            13 => Expr::None(span),
            14 => Expr::Call("f".into(), vec![], span),
            15 => Expr::Template(vec![TemplatePart::Text("row".into())], span),
            16 => Expr::Unary(UnOp::Neg, Box::new(Expr::Str("1".into(), span)), span),
            _ => Expr::Str(self.shorthand(), span),
        };
        Attr {
            name: name.into(),
            value,
            span,
            written: self.next() % 2 == 0,
        }
    }
    fn forest(&mut self, depth: u32) -> Vec<Node> {
        let mut out = vec![];
        for _ in 0..self.next() % 4 {
            let span = self.span();
            let tag = self.next();
            let cond = Expr::Bool(true, span);
            out.push(match self.next() % if depth == 0 { 10 } else { 14 } {
                0 => Node::Empty(span),
                1 => Node::Hole(span),
                2 => Node::Children { span },
                3 => Node::Use {
                    name: "Part".into(),
                    args: vec![],
                    children: vec![],
                    span,
                },
                10 => Node::When {
                    tag,
                    cond,
                    then: self.forest(depth - 1),
                    otherwise: self.forest(depth - 1),
                    span,
                },
                11 => Node::Match {
                    tag,
                    subject: cond,
                    some: ("x".into(), self.forest(depth - 1)),
                    none: self.forest(depth - 1),
                    span,
                },
                12 => Node::Each {
                    tag,
                    var: "i".into(),
                    index: None,
                    list: cond.clone(),
                    key: cond,
                    body: self.forest(depth - 1),
                    span,
                },
                13 => Node::Let {
                    name: "x".into(),
                    value: cond,
                    body: self.forest(depth - 1),
                    span,
                },
                k => Node::Element {
                    tag: match k {
                        4 | 5 => "tr",
                        6 => "view",
                        7 => "dd",
                        8 => "dt",
                        _ => self.pick(TAGS),
                    }
                    .into(),
                    positional: vec![],
                    attrs: vec![],
                    children: vec![],
                    instance: tag,
                    span,
                },
            });
        }
        out
    }
}
fn outcome(r: Result<(), LowerError>) -> Option<(&'static str, String, Span)> {
    r.err().map(|e| (e.id, e.message, e.span))
}
fn compare<T: std::fmt::Debug>(i: u32, input: T, run: impl FnOnce() + std::panic::UnwindSafe) {
    if let Err(failure) = std::panic::catch_unwind(run) {
        eprintln!("first differing case {i} {input:?}");
        std::panic::resume_unwind(failure)
    }
}
#[test]
fn scroll_differential() {
    let mut random = Random(1153);
    let mut cases = 0;
    let mut refused = 0;
    for i in 0..COUNT {
        let tag = random.pick(&[
            "canvas", "view", "column", "button", "scroll", "row", "", "列", "Column", "scroll\0",
        ]);
        let span = random.span();
        let mut attrs = vec![];
        for _ in 0..random.next() % (if i % 17 == 0 { 34 } else { 6 }) {
            let name = random.pick(&[
                "flex",
                "flex-grow",
                "flex-shrink",
                "flex-basis",
                "height",
                "max-height",
                "min-height",
                "display",
                "flex-direction",
                "position",
                "top",
                "bottom",
                "left",
                "right",
                "inset",
                "inset-block-start",
                "inset-block-end",
                "inset-inline-start",
                "inset-inline-end",
                "aspect-ratio",
                "overflow-y",
                "width",
                "Height",
                "display ",
                "",
            ]);
            attrs.push(random.attr(name));
        }
        if i % 4 == 0 {
            let mut a = random.attr("flex");
            a.value = Expr::Str(random.shorthand(), a.span);
            attrs.push(a);
        }
        if i % 127 == 0 {
            let pad = "0".repeat([65, 802, 4095, 8193][(i % 4) as usize]);
            let (name, s) = match i % 14 {
                0 => ("flex", format!("1{pad}e-{} 0 0%", pad.len())),
                1 => ("flex", format!(".{pad}1 0%")),
                2 => ("flex", format!("0 -1e-{pad}400 0")),
                3 => ("flex", format!("0 0 {pad}%")),
                4 => ("flex", format!("0 {} 0%", " ".repeat(pad.len()))),
                5 => ("display", format!("{}GrId", "　".repeat(pad.len()))),
                6 => ("flex-direction", format!("column-{pad}")),
                7 => ("flex-basis", format!("-{pad}　%")),
                8 => ("flex", format!("{}calc(2 + (3{pad})) 0", " ".repeat(69))),
                9 => ("flex", format!("0 0 0 0{pad}")),
                10 => ("width", format!("{}Auto ", " ".repeat(pad.len()))),
                11 => ("flex", format!("2.4703282292062327{pad}e-324 0")),
                _ => (
                    "flex",
                    format!(
                        "{}{}{}",
                        " ".repeat(65),
                        random.shorthand(),
                        "　".repeat(12)
                    ),
                ),
            };
            let mut a = random.attr(name);
            a.value = Expr::Str(s, a.span);
            attrs.push(a);
        }
        let fixed: Vec<_> = (0..random.next() % (if i % 17 == 0 { 19 } else { 3 }))
            .map(|_| {
                (
                    random.pick(&[StyleId::Display, StyleId::FlexDirection]),
                    random.pick(WORDS),
                )
            })
            .collect();
        let (stacks, bounded, inline) = (
            random.next() % 2 == 0,
            random.next() % 2 == 0,
            random.next() % 2 == 0,
        );
        let expected = outcome(rust_scroll::check(&attrs, stacks, bounded, span));
        refused += u32::from(expected.is_some());
        compare(
            i,
            (tag, &attrs, &fixed, stacks, bounded, inline, span),
            || {
                assert_eq!(
                    outcome(k_scroll::check(&attrs, stacks, bounded, span)),
                    expected
                );
                assert_eq!(
                    k_scroll::stacks(tag, &fixed, &attrs),
                    rust_scroll::stacks(tag, &fixed, &attrs)
                );
                assert_eq!(
                    k_scroll::insets_bound(&attrs, inline),
                    rust_scroll::insets_bound(&attrs, inline)
                );
                assert_eq!(
                    k_scroll::shrinking_scroll(&attrs, bounded, inline),
                    rust_scroll::shrinking_scroll(&attrs, bounded, inline)
                );
                assert_eq!(
                    k_scroll::bounded_column(tag, &attrs, bounded),
                    rust_scroll::bounded_column(tag, &attrs, bounded)
                );
            },
        );
        cases += 1;
    }
    println!("\nATTR_GENERATED scroll {cases} {refused}");
}
#[test]
fn table_differential() {
    let mut random = Random(1154);
    let mut cases = 0;
    let mut refused = 0;
    for i in 0..COUNT {
        let span = random.span();
        let tag = match i % 10 {
            0 => "table",
            1 => "th",
            2 => "td",
            3 => "dl",
            _ => random.pick(TAGS),
        };
        let tag = if i % 101 == 0 {
            "...........................................................................長"
        } else {
            tag
        };
        let parent = match i % 10 {
            1 | 2 => Some("tr"),
            3 => None,
            _ if random.next() % 3 == 0 => None,
            _ => Some(random.pick(TAGS)),
        };
        let group = i % 10 > 3 && random.next() % 2 == 0;
        let mut attrs = vec![];
        for _ in 0..random.next() % (if i % 31 == 0 { 25 } else { 5 }) {
            let key = random.pick(&[
                "colspan", "rowspan", "scope", "scope", "scope ", "Colspan", "",
            ]);
            let mut a = random.attr(key);
            if key == "scope" && i % 3 == 0 {
                a.value = Expr::Str(
                    random
                        .pick(&["row", "col", "Col", "row\0", "列", "", "row "])
                        .into(),
                    a.span,
                )
            }
            attrs.push(a);
        }
        let mut children = random.forest(3);
        if i % 29 == 0 {
            for _ in 0..12 {
                children.extend(random.forest(0));
            }
        }
        let instance = random.next();
        let expected = outcome(rust_table::check(
            tag, parent, group, &attrs, &children, span,
        ));
        refused += u32::from(expected.is_some());
        compare(
            i,
            (tag, parent, group, &attrs, &children, span, instance),
            || {
                assert_eq!(k_table::tag(tag), rust_table::tag(tag));
                assert_eq!(k_table::is_div(tag), rust_table::is_div(tag));
                assert_eq!(
                    outcome(k_table::check(tag, parent, group, &attrs, &children, span)),
                    expected
                );
                assert_eq!(
                    k_table::implied_bodies(tag, &children, span, instance),
                    rust_table::implied_bodies(tag, &children, span, instance)
                );
            },
        );
        cases += 1;
    }
    println!("\nATTR_GENERATED tables {cases} {refused}");
}
