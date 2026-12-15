use exact_sdui_server::expr_parser::{parse_formula, parse_interp, ParseCtx};
use exact_sdui_wire::{FormulaExpr, InterpPart, StaticTable};
fn tape(x: &FormulaExpr, t: &mut Vec<u64>, s: &mut Vec<u8>, indices: &mut Vec<u8>) {
    use FormulaExpr::*;
    fn string(s: &mut Vec<u8>, t: &mut Vec<u64>, idx: &mut Vec<u8>, value: &str) {
        idx.extend((t.len() as u32).to_le_bytes());
        t.push(((value.len() as u64) << 32) | s.len() as u64);
        s.extend(value.as_bytes());
    }
    match x {
        Lit(ScalarValue::Number(n)) => t.extend([0, 0, n.to_bits()]),
        Lit(ScalarValue::Bool(b)) => t.extend([0, 1, *b as u64]),
        Lit(ScalarValue::Str(v)) => {
            t.extend([0, 2]);
            string(s, t, indices, v)
        }
        Cell(id) => t.extend([1, *id as u64]),
        Calc(id) => t.extend([2, *id as u64]),
        LoopVar => t.push(3),
        Unary(op, v) => {
            t.extend([4, *op as u64]);
            tape(v, t, s, indices)
        }
        Binary(op, l, r) => {
            t.extend([5, *op as u64]);
            tape(l, t, s, indices);
            tape(r, t, s, indices)
        }
        Ternary(c, l, r) => {
            t.push(6);
            tape(c, t, s, indices);
            tape(l, t, s, indices);
            tape(r, t, s, indices)
        }
        Math(op, args) => {
            t.extend([7, *op as u64, args.len() as u64]);
            for a in args {
                tape(a, t, s, indices)
            }
        }
        Format(v, fmt) => {
            t.extend([8, *fmt as u64]);
            tape(v, t, s, indices)
        }
        Interp(parts) => {
            t.extend([9, parts.len() as u64]);
            for p in parts {
                match p {
                    InterpPart::Literal(v) => {
                        t.push(0);
                        string(s, t, indices, v)
                    }
                    InterpPart::Expr(v) => {
                        t.push(1);
                        tape(v, t, s, indices)
                    }
                }
            }
        }
        TableLookup {
            table,
            row_idx,
            col,
        } => {
            t.extend([10, *table as u64, *col as u64]);
            tape(row_idx, t, s, indices)
        }
        TableCount {
            table,
            col,
            op,
            rhs,
        } => {
            t.extend([11, *table as u64, *col as u64, *op as u64]);
            tape(rhs, t, s, indices)
        }
    }
}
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
    for (i, (interp, input)) in cases.iter().enumerate() {
        let mut t = vec![];
        let mut s = vec![];
        let mut idx = vec![];
        let code = match if *interp {
            parse_interp(input, &ctx)
        } else {
            parse_formula(input, &ctx)
        } {
            Ok(x) => {
                tape(&x, &mut t, &mut s, &mut idx);
                0
            }
            Err(e) => [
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
            .unwrap_or(if e.0.starts_with("non-finite") { 4 } else { 5 }),
        };
        let words: Vec<_> = t.into_iter().flat_map(u64::to_le_bytes).collect();
        test("formula",i,format!("ss_check_formula(input: {},interp: {interp},code: {code},words: {},strings: {},idx: {})",lit(input),bytes(&words),bytes(&s),bytes(&idx)));
    }
    std::fs::write(std::env::var("CTX").unwrap(),format!("fn ss_fixture(edit b: Slice[u8],size: u32,interp: bool,edit t: Slice[u64]) -> u64:\n\tvar ctx: FixedArray[u64,{}]=fixed_new()\n\tlet data={}\n\tvar c=sw_io()\n\tfor i in 0..<{}:\n\t\tctx[i]=sw_read(b: data,edit c:,n: 8)\n\treturn ss_parse_formula(edit b:,size:,names: {},ctx: ctx.as_slice(),interp:,edit t:)\n",symbols.len()/8,bytes(&symbols),symbols.len()/8,lit(&names))).unwrap();
}
