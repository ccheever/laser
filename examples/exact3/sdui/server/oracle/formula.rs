use exact_sdui_server::expr_parser::{parse_formula, parse_interp, ParseCtx};
use exact_sdui_wire::{FormulaExpr, InterpPart, StaticTable};
include!("adapter/formula_tape.rs");
fn formula_cases() {
    let cells = ["loan", "years", "step", "idx", "flipped", "picked"]
        .into_iter()
        .enumerate()
        .map(|(i, n)| (n.into(), i as u16))
        .collect();
    let calcs = [("r".into(), 7)].into_iter().collect();
    let tables = [
        ("qs", ["q", "ans"]),
        ("deck", ["front", "back"]),
        ("slots", ["time", "id"]),
    ]
    .map(|(n, cols)| StaticTable {
        name: n.into(),
        cols: cols.map(String::from).to_vec(),
        rows: vec![],
    });
    let ctx = ParseCtx {
        cells: &cells,
        calcs: &calcs,
        tables: &tables,
        loop_var: Some("y"),
    };
    let mut names = String::new();
    let mut symbols = vec![];
    let mut sym = |k: u64, id: u16, n: &str| {
        symbols.extend([
            k,
            id as u64,
            ((n.len() as u64) << 32) | (names.len() as u64),
        ]);
        names.push_str(n);
    };
    for (n, id) in &cells {
        sym(1, *id, n)
    }
    sym(2, 7, "r");
    sym(3, 0, "y");
    for (i, t) in tables.iter().enumerate() {
        sym(4, i as u16, &t.name);
        for (j, c) in t.cols.iter().enumerate() {
            sym(5 + i as u64, j as u16, c)
        }
    }
    let symbols: Vec<_> = symbols.into_iter().flat_map(u64::to_le_bytes).collect();
    let mut cases: Vec<_> = [
        "1+2*3-4/5",
        "-loan + y",
        "not true or false and !false",
        "loan >= 3 ? years : r ? 4 : 5",
        "fmt(loan,'USD')",
        "count(qs,ans != 'a')",
        "deck[idx+1].back",
        "max(1,min(-r,4))",
        "1.25e-3",
        "true == false != true",
        "abs()",
        "1<2<=3>4",
        "((((1))))",
        "(((((1)))))",
        "1e309",
        "'oops",
        "@",
        "fmt(1,'??')",
        "qs[1].x",
        "count(qs, ans + 1)",
        "2 +",
        "wat(2)",
        "unknown_var",
        "1.2.3",
        "1--2",
        "--------------1",
        "---------------1",
        "'a\\n\\t🌲'",
        "1 && 2 || 3",
    ]
    .into_iter()
    .map(|s| (false, s.to_owned()))
    .collect();
    for s in [
        "plain",
        "{loan} USD {fmt(r,'USD')}!",
        "{\"\\é\"}",
        "{1}{2}",
        "{oops",
        "{}",
    ] {
        cases.push((true, s.into()))
    }
    for line in include_str!(env!("WIDGETS")).lines() {
        if let Ok(obj) = serde_json::from_str::<serde_json::Value>(line) {
            for key in ["expr", "x", "y", "to", "text"] {
                if let Some(v) = obj[key].as_str() {
                    cases.push((key == "text", v.into()))
                }
            }
        }
    }
    for s in [
        "x @",
        "λ",
        "x 1e",
        "qs[1",
        "qs[1]",
        "qs[1].",
        "count(1)",
        "count(x, col == 1)",
        "count(qs 1)",
        "count(qs,2)",
        "count(qs,x>1)",
        "count(qs,ans)",
        "fmt(1)",
        "fmt(1,2)",
        "fmt(1,'no'",
        "1?1",
        "(1",
        "(1 years",
        "zz[0]",
        "1 10000000000000000",
        "1 0.00001",
        "1 0.0001",
        "1 '🙂'",
        "1 'a\n\t'",
        "1 '\u{3}'",
        "1 '\u{301}'",
        "1 'a\u{301}'",
        "1 0",
        "1 not",
        "1 and",
        "1 == )",
        "1 ]",
        "1 .",
        "1 [",
        "1 ,",
        "1 :",
        "1 (",
        "1 !",
        "1 * /",
        "loan == years < 1",
        "loan < years == 1",
        "2.5\u{c}!= \"s\"\u{c}>'\u{200d}😀'",
        "1E5",
        "1e5",
        "1E",
        "\u{c}1",
        "\u{b}1",
        "1+2-3*4/5+6 == 7>=8 != 9 ? 1+2 : 4-3",
        "loan != years <= 1",
        "1E-5",
        "1e+5",
        "1E+5",
        "1e+",
        "1e-",
        "1e-400",
        "0E+0",
        "3.5e+308",
        "1e+5+2",
        "1e+ 5",
        "1e+5 == 100000",
        "1E++5",
        "1E--5",
    ] {
        cases.push((false, s.into()))
    }
    for (i, (interp, input)) in cases.iter().enumerate() {
        let mut t = vec![];
        let mut s = vec![];
        let mut idx = vec![];
        let mut message = String::new();
        let code = match if *interp {
            parse_interp(input, &ctx)
        } else {
            parse_formula(input, &ctx)
        } {
            Ok(x) => {
                tape(&x, &mut t, &mut s, &mut idx);
                0
            }
            Err(e) => {
                message = e.0.clone();
                [
                    "unterminated",
                    "unexpected character",
                    "formula exceeds",
                    "invalid number",
                    "unexpected token",
                    "unknown identifier",
                    "unknown table",
                    "unknown column",
                    "unknown function",
                    "unknown format",
                    "capacity",
                    "unclosed",
                ]
                .iter()
                .position(|v| e.0.starts_with(v))
                .map(|j| j + 1)
                .unwrap_or(if e.0.starts_with("non-finite") { 4 } else { 5 })
            }
        };
        let words: Vec<_> = t.into_iter().flat_map(u64::to_le_bytes).collect();
        test("formula",i,format!("ss_check_formula(input: {},interp: {interp},code: {code},words: {},strings: {},idx: {},message: {})",lit(input),bytes(&words),bytes(&s),bytes(&idx),lit(&message)));
    }
    std::fs::write(std::env::var("CTX").unwrap(),format!("fn ss_fixture(edit b: Slice[u8],size: u32,interp: bool,edit t: Slice[u64]) -> u64:\n\tvar ctx: FixedArray[u64,{}]=fixed_new()\n\tlet data={}\n\tvar c=sw_io()\n\tfor i in 0..<{}:\n\t\tctx[i]=sw_read(b: data,edit c:,n: 8)\n\treturn ss_parse_formula(edit b:,size:,names: {},ctx: ctx.as_slice(),interp:,edit t:)\n",symbols.len()/8,bytes(&symbols),symbols.len()/8,lit(&names))).unwrap();
}
