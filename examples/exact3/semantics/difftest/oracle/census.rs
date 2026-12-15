use crate::{census::Census, dt_columns::lines, dt_ffi as k, refusal_class, rng::Rng};
use serde_json::json;
const CLASS: [&str; 7] = [
    "unclassified",
    "world",
    "limit",
    "cycle",
    "value",
    "app",
    "type",
];
fn category(s: &str) -> u32 {
    CLASS.iter().position(|&x| x == s).unwrap() as u32
}

fn observations() -> Vec<Vec<String>> {
    let inputs = [
        vec![
            "== tap \"absent\"",
            "outcome refused",
            "# UnknownView(0)",
            "== tap \"go\"",
            "outcome refused",
            "ran handler go refused",
            "# Trap(UnwrapNone { pc: 0 })",
        ],
        vec!["ignored", "ran task earlier ok"],
        vec![
            "== boot",
            "outcome refused",
            "# SlotType",
            "== next",
            "ran task A ok",
            "ran queue B ok",
            "ran handler A refused",
            "# UnwrapNone",
            "ran task A ok",
            "ran  task  α  ok",
            " ran\tthen\u{2003}ø\u{a0}ok ",
            "ran too many words here",
        ],
        vec![
            "== boot",
            "outcome refused",
            "# UnwrapNone",
            "ran handler a refused",
            "# SlotType",
            "ran handler a ok",
            "ran task a refused",
            "# Cycle",
            "== x",
            "outcome refused",
            "# QueueFull",
            "ran queue x refused",
            "# Data",
            "ran handler z refused",
        ],
        vec![
            "== a",
            "ran task single ok",
            "# a commit the semantics has no branch for",
            "# a commit the semantics has no branch for",
            "== ",
            "",
            "outcome refused",
            "# Router",
        ],
        vec![
            "== a",
            "outcome refused",
            "# UnwrapNone",
            "== b",
            "ran handler h refused",
            "# UnwrapNone",
        ],
        vec![
            "== a",
            "outcome refused",
            "# Arity",
            "ran handler h refused",
            "# Arity",
            "== b",
            "ran task h ok",
            "ran task h ok",
            "ran task B ok",
            "ran handler Z ok",
            "ran handler a ok",
        ],
        vec![
            "== ",
            "ran task a ok",
            "ran task b ok",
            "== ",
            "ran task abc ok",
            "ran task ab ok",
        ],
        vec![
            "== land",
            "outcome refused",
            "# SlotType",
            "ran task x refused",
            "# BadField",
        ],
        vec![],
    ];
    inputs
        .into_iter()
        .map(|v| v.into_iter().map(String::from).collect())
        .collect()
}

fn words(c: &Census, f: &[crate::census::Finding], input: &[String]) -> serde_json::Value {
    let mut keys = vec![];
    let mut data = vec![];
    for name in &c.attempted {
        let mut flags = 1;
        if c.committed.contains(name) {
            flags |= 2;
        }
        if c.tasks.contains(name) {
            flags |= 4;
        }
        keys.push(json!([name, flags]));
    }
    for found in f {
        data.push(json!([
            category(found.class),
            found.at,
            found.line,
            found.reason
        ]));
    }
    let mut totals: Vec<_> = CLASS
        .iter()
        .map(|x| c.classes.get(x).copied().unwrap_or(0))
        .collect();
    totals.extend([
        c.steps,
        c.multiple,
        c.omitted,
        c.attempted.len(),
        c.attempted.iter().map(String::len).sum(),
    ]);
    json!({"lines":input,"totals":totals,"passed":c.passed(),"names":keys,"findings":data})
}

pub fn vectors() -> serde_json::Value {
    let (mut reasons, mut steps) = crate::dt_refusals::inputs();
    println!("DT_CAPTURE reasons {}", reasons.len());
    println!("DT_CAPTURE steps {}", steps.len());
    steps.extend(observations());
    for tag in "Data Shape UnknownView NoHandler InvalidEvent InvalidValue InvalidViewport InvalidTime InvalidPlace InvalidCollectionFeedback IterationLimit CallLimit CallDepth StringTooLong ValueTooLarge ValueTooDeep TimerFireLimit QueueFull Cycle NonFiniteValue NonFiniteClock ClockOutOfRange ClockDidNotAdvance TaskKey ResourceKey PathParameter KeyKind Router UnwrapNone List Collection SlotType DeriveType ArgumentType TypeMismatch StackUnderflow BadField BadScope BadParam WriteNotDeclared BadJump Malformed NoResult SubjectKind UnknownNodeType Arity RangeCount FutureError Instance Trap HandlerArguments Trap0 Trap_".split_whitespace() {
        reasons.push(tag.into());
    }
    reasons.extend(
        [
            "",
            "# Cycle",
            "## Cycle",
            "CycleZ",
            "HandlerArguments { action: \"go\", error: Trap(Arity { pc: 2 }) }",
            "Trap(# Instance(Trap(SlotType)))",
            "router",
            "router refused: ",
            "RangeCount non_finite: true non_finite: false",
            "Arity { action:",
            "Arity { action",
            "Trap(",
            "HandlerArguments, error: ",
        ]
        .map(str::to_owned),
    );
    let classes: Vec<_> = reasons
        .iter()
        .map(|s| json!([s, category(refusal_class(s))]))
        .collect();
    let cases: Vec<_> = steps
        .into_iter()
        .map(|v| {
            let mut c = Census::default();
            let f = c.observe(&v);
            words(&c, &f, &v)
        })
        .collect();
    json!({"classes":classes,"observations":cases})
}

pub fn generated() -> usize {
    let mut checked = 0;
    let mut rng = Rng::new(1731);
    let mut totals = [0; 12];
    let mut keys = [0; 64];
    let mut data = [0; 256];
    let mut findings = [0; 64];
    let mut c = Census::default();
    for i in 0..1_000_000 {
        checked += 1;
        let tag = rng.pick(&[
            "UnwrapNone",
            "Arity",
            "Arity { action:",
            "Cycle",
            "TypeMismatch",
            "RangeCount",
            "HandlerArguments",
            "NonFiniteValue",
            "router",
            "StringTooLong",
            "Shape",
            "BadJump",
            "List",
            "Data",
            "Future",
            "",
        ]);
        let reason = format!(
            "{}{}{}",
            rng.pick(&[
                "",
                "Trap(",
                "# ",
                "Instance(Trap(",
                "HandlerArguments { x, error: "
            ]),
            tag,
            rng.pick(&[
                "",
                "_",
                "x",
                "0",
                ")",
                " refused: ",
                " non_finite: true",
                " non_finite: false",
                "\0"
            ])
        );
        assert_eq!(
            k::dt_refusal_class(reason.as_bytes()).unwrap(),
            category(refusal_class(&reason)),
            "{i} {reason:?}"
        );
        let mut v = vec![
            "== tap".into(),
            "outcome refused".into(),
            format!("# {reason}"),
            format!(
                "ran {} {} {}",
                rng.pick(&["queue", "handler", "task", "then"]),
                rng.pick(&["x", "X", "y", "Á", "x\u{2003}", "🍎"]),
                rng.pick(&["ok", "refused", "okay", "refused "])
            ),
            format!("# {reason}"),
        ];
        if rng.chance(1, 2) {
            v.push("ran task a ok".into());
        }
        if rng.chance(1, 4) {
            v[2] = "== land".into();
        }
        if rng.chance(1, 4) {
            v[4] = crate::observe::OMITTED_COMMIT.into();
        }
        if rng.chance(1, 4) {
            v.remove(0);
        }
        if i % 5 == 0 {
            totals.fill(0);
            c = Census::default();
        }
        let expected = c.observe(&v);
        let (text, ends) = lines(&v);
        let n = k::dt_census_observe(
            &text,
            &ends,
            &mut totals,
            &mut data,
            &mut keys,
            &mut findings,
        )
        .unwrap();
        assert_eq!(n, expected.len() as i64, "{i} {v:?}");
        for (f, row) in expected.iter().zip(findings.chunks_exact(5)) {
            assert_eq!(
                (row[0], row[1], &v[row[2] as usize]),
                (category(f.class), f.at as u32, &f.line),
                "{i} {v:?}"
            );
            assert_eq!(
                &text[row[3] as usize..(row[3] + row[4]) as usize],
                f.reason.as_bytes(),
                "{i} {v:?}"
            );
        }
        for (j, key) in CLASS.iter().enumerate() {
            assert_eq!(
                totals[j],
                c.classes.get(key).copied().unwrap_or(0) as u64,
                "{i} {v:?}"
            );
        }
        assert_eq!(
            &totals[7..11],
            &[
                c.steps as u64,
                c.multiple as u64,
                c.omitted as u64,
                c.attempted.len() as u64
            ],
            "{i} {v:?}"
        );
        for (name, row) in c.attempted.iter().zip(keys.chunks_exact(3)) {
            assert_eq!(
                name.as_bytes(),
                &data[row[0] as usize..(row[0] + row[1]) as usize],
                "{i} {v:?}"
            );
            assert_eq!(
                row[2],
                1 + 2 * c.committed.contains(name) as u32 + 4 * c.tasks.contains(name) as u32,
                "{i} {v:?}"
            );
        }
        assert_eq!(k::dt_census_passed(&totals).unwrap(), c.passed());
    }
    checked
}
