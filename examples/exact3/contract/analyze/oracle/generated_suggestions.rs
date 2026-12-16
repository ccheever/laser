// Generate typed public calls. The two binaries share only the seed and
// the stock answer stream. No analysis or expansion is used as an oracle
// for a substep in the K call.
use super::ca::{check_suggestions, SuggestionCheck};
use super::suggestions::prop;
use contract_syntax::*;
use std::fs::File as Stream;
use std::io::{BufRead, BufReader, BufWriter, Write};

pub fn run(compare: bool, count: usize) {
    let path =
        std::path::PathBuf::from(std::env::var_os("TMPDIR").unwrap()).join("suggestions.txt");
    let mut input = compare.then(|| BufReader::new(Stream::open(&path).unwrap()));
    let mut output = (!compare).then(|| BufWriter::new(Stream::create(&path).unwrap()));
    let mut f =
        parse("component App\n  state n = true\n  action go\n    n = false\n  view\n    text n\n")
            .unwrap();
    let mut e = expand(&f).unwrap();
    f.components.clear();
    e.root.view.clear();
    let span = e.root.span;
    let mut seed = 0x5eeda335u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let specials = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::NAN,
        f64::from_bits(1),
        f64::MAX,
        f64::MIN_POSITIVE,
        0.0001,
        1e-5,
        1e16,
        1e15,
    ];
    let mut totals = [0usize; 3];
    let mut expected = String::new();
    for i in 0..count {
        let r = next();
        let name = match r % 16 {
            0 => "".into(),
            1 => "1a".into(),
            2 => "a-b".into(),
            3 => "𝛌".into(),
            4 => "n\0".into(),
            5 => "_".into(),
            6 => "A123".into(),
            7 => "z9".into(),
            _ => format!("v_{r}"),
        };
        let n = if i < specials.len() * 4 {
            specials[i / 4]
        } else {
            f64::from_bits((r as u64) << 32 | next() as u64)
        };
        let numeric = i < specials.len() * 4 || i % 128 == 0;
        let expr = if numeric {
            Expr::Number(n, span)
        } else {
            Expr::Bool(r & 1 != 0, span)
        };
        e.root.states[0].name = name.clone();
        e.root.states[0].expr = expr.clone();
        e.owners = match next() % 8 {
            0 => vec![],
            1 => vec![Owner::Arm { tag: 1, arm: 0 }],
            2 => vec![Owner::Instance],
            _ => vec![Owner::Root],
        };
        let assign = Stmt::Assign {
            target: name.clone(),
            expr,
            span,
        };
        let command = |s: &str| Stmt::Command {
            name: s.into(),
            args: vec![],
            span,
        };
        let body = match next() % 11 {
            0 => vec![],
            1 => vec![command("go")],
            2 => vec![command("unknown")],
            3 => vec![command("blur")],
            4 => vec![Stmt::If {
                cond: Expr::Bool(true, span),
                then: vec![assign],
                otherwise: vec![command("focus")],
                span,
            }],
            5 => vec![Stmt::Match {
                subject: Expr::None(span),
                some: ("it".into(), vec![]),
                none: vec![assign],
                span,
            }],
            _ => vec![assign],
        };
        e.root.actions[0].body = body;
        let kind = match next() % 10 {
            0 => PropertyKind::Clock,
            1 => PropertyKind::Always,
            2 => PropertyKind::After(format!("absent{r}")),
            _ => PropertyKind::After("go".into()),
        };
        let form = if numeric {
            let test = match i % 4 {
                0 => PropertyTest::In(vec![PropertyValue::Number(n)]),
                1 => PropertyTest::In(vec![PropertyValue::Number(-n)]),
                2 => PropertyTest::Stays(PropertyValue::Number(n)),
                _ => PropertyTest::Whole,
            };
            PropertyForm::Hold { name, test }
        } else {
            match next() % 18 {
                0 => PropertyForm::Expr(Expr::Bool(true, span)),
                1 => PropertyForm::Command { name, args: vec![] },
                2 => PropertyForm::Hold {
                    name,
                    test: PropertyTest::Old,
                },
                3 => PropertyForm::OnlyWrites(vec![name.clone(), name]),
                4..=6 => PropertyForm::OnlyWrites(vec![name]),
                7 => PropertyForm::OnlyWrites(vec!["other".into()]),
                _ => PropertyForm::OnlyWrites(vec![]),
            }
        };
        let mut p = prop(kind, form);
        if i % 97 == 0 {
            p.lines.clear()
        }
        if i % 7 == 0 {
            p.lines.push(PropertyLine {
                form: PropertyForm::OnlyWrites(vec![]),
                span,
            })
        }
        if i % 23 == 0 {
            e.unexpanded.insert("unused".into());
        } else {
            e.unexpanded.clear()
        }
        let ans = check_suggestions(&e, &f, std::slice::from_ref(&p));
        assert_eq!(ans.len(), 1);
        totals[match ans[0] {
            SuggestionCheck::Keep => 0,
            SuggestionCheck::Widen(_) => 1,
            SuggestionCheck::Drop { .. } => 2,
        }] += 1;
        let line = format!("{ans:?}\n");
        if let Some(reader) = &mut input {
            expected.clear();
            reader.read_line(&mut expected).unwrap();
            assert_eq!(
                line,
                expected,
                "case {i}, bits {:016x}, {p:?}, {e:?}",
                n.to_bits()
            );
        } else {
            output.as_mut().unwrap().write_all(line.as_bytes()).unwrap()
        }
    }
    println!(
        "{} {} {} {}",
        totals.iter().sum::<usize>(),
        totals[0],
        totals[1],
        totals[2]
    )
}
