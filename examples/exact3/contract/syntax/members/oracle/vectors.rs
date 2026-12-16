use contract_syntax::{anatomy::*, idioms::*, params::*, tool::*, *};
use std::collections::BTreeSet;
use std::fmt::Write;

// Evaluate the public body twice on identical inputs. Only the second call
// gets an altered result from the targeted successful K binding.
fn checked<T: PartialEq>(key: &str, call: impl Fn() -> T) -> T {
    let actual = call();
    #[cfg(all(adapted, trace))]
    {
        let changed = members_ffi::challenge(key, call);
        assert!(changed != actual, "adapter ignored K result: {key}");
    }
    #[cfg(not(all(adapted, trace)))]
    let _ = key;
    actual
}

#[cfg(all(adapted, trace))]
fn rejected(key: &str, reason: &str, call: impl FnOnce()) {
    // Opaque handles and empty rows have no other valid representation.
    // Require the matching adapter guard, not just an arbitrary panic.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let result = members_ffi::challenge(key, || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
    });
    std::panic::set_hook(hook);
    let error = result.expect_err(key);
    assert!(
        error
            .downcast_ref::<String>()
            .is_some_and(|s| s.contains(reason)),
        "{key}: expected {reason}"
    );
}

fn hex(s: &str) -> String {
    s.bytes().fold(String::new(), |mut a, b| {
        write!(a, "{b:02x}").unwrap();
        a
    })
}
fn words(xs: &[u32]) -> String {
    xs.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}
fn strings<'a>(xs: impl Iterator<Item = &'a str>) -> (String, String) {
    let mut text = String::new();
    let ends = xs
        .map(|s| {
            text.push_str(s);
            u32::try_from(text.len()).unwrap()
        })
        .collect::<Vec<_>>();
    (hex(&text), words(&ends))
}

fn methods(inputs: &mut BTreeSet<String>) {
    let words = "findIndex sort toSorted reverse toReversed reduce reduceRight flatMap findLast forEach push append unshift localeCompare floor ceil round sin cos random String useEffect useState useMemo watch effect onChange substring substr padStart padEnd pow sqrt abs Number parseInt parseFloat len count size min max contains toLocaleString toPrecision toExponential replace now sortBy length";
    for word in words.split(' ').chain(METHODS).chain([
        "",
        "Trim",
        "TRIM",
        "trm",
        "itrim",
        "trimz",
        "trmi",
        "tmri",
        "tiRm",
        "a",
        "Øt",
        "mÅp",
        "İt",
        "Kt",
        "a\0t",
        "toLowerCaseX",
        "toUpperCaseZz",
        "🧡",
        "Mapx",
        "tiam",
        "mxa",
        "conact",
        "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
    ]) {
        let h = hex(word);
        for op in ["is_method", "method_fix", "refusal"] {
            inputs.insert(format!("{op}\t{h}"));
        }
    }
    for name in ["length", "trim", "α", "x", ""] {
        for i in [0, 1, 12, u32::MAX] {
            inputs.insert(format!("arg\t{}\t{i}", hex(name)));
        }
        for (n, recv) in [(0, "-"), (1, "-"), (1, ""), (2, "c3a9"), (3, "-")] {
            inputs.insert(format!("form\t{}\t{n}\t{recv}", hex(name)));
        }
    }
    for name in ["foo", "trim", "length"] {
        for i in [
            1u64 << 32,
            (1u64 << 32) + 1,
            1u64 << 63,
            u64::MAX - 1,
            u64::MAX,
        ] {
            inputs.insert(format!("arg\t{}\t{i}", hex(name)));
        }
    }
    let mut seed = 73u32;
    for _ in 0..48 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut name = METHODS[seed as usize % 19].to_owned();
        let i = (seed >> 12) as usize % name.len();
        match seed % 3 {
            0 => {
                name.remove(i);
            }
            1 => name.insert(i, 'λ'),
            _ => name.replace_range(i..=i, "x"),
        }
        inputs.insert(format!("method_fix\t{}", hex(&name)));
    }
}

fn diagnostic(input: &str) {
    let a = input.split('\t').collect::<Vec<_>>();
    let decode = |s: &str| {
        String::from_utf8(
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect(),
        )
        .unwrap()
    };
    let h = || decode(a[1]);
    let answer = match a[0] {
        "is_method" => checked("cs_is_method", || is_method(&h())).to_string(),
        "method_fix" => hex(&checked("cs_method_fix", || method_fix(&h()))),
        "refusal" => checked("cs_refusal", || refusal(&h()))
            .map(|s| hex(&s))
            .unwrap_or("-".into()),
        "arg" => hex(&checked("cs_argument", || {
            argument(&h(), a[2].parse().unwrap())
        })),
        "form" => {
            let mut args = vec![Expr::None(Span::default()); a[2].parse().unwrap()];
            if a[3] != "-" {
                args[0] = Expr::Ident(decode(a[3]), Span::default());
            }
            hex(&checked("cs_method_form", || method_form(&h(), &args)))
        }
        "consequence" => hex(checked("cs_consequence_word", || {
            [
                Consequence::Reads,
                Consequence::Writes,
                Consequence::Destroys,
            ][a[1].parse::<usize>().unwrap()]
            .word()
        })),
        "tool" => hex(&checked("cs_tool_derive", || {
            Tool::derive(&h(), &decode(a[2]))
        })),
        "named" => {
            let word = decode(a[2]);
            let id = if a[1] == "CallFailure" {
                checked("cs_failure_named/true", || CallFailure::named(&word)).map(|x| x as u32)
            } else {
                checked("cs_failure_named/false", || FetchFailure::named(&word)).map(|x| x as u32)
            };
            id.unwrap_or(u32::MAX).to_string()
        }
        "view" | "row" => {
            println!("{input}");
            return;
        }
        _ => panic!("{input}"),
    };
    println!("{input}\t{answer}");
}

include!(env!("CS_LAYOUTS"));

fn failures(inputs: &mut BTreeSet<String>) {
    layouts();
    let fetch = [
        FetchFailure::Timeout,
        FetchFailure::Refused,
        FetchFailure::Status,
        FetchFailure::Decode,
    ];
    let call = [
        CallFailure::UnknownSource,
        CallFailure::BadArguments,
        CallFailure::Unavailable,
    ];
    for (family, names) in [
        (
            "FetchFailure",
            fetch
                .map(|x| checked("cs_failure_word/false", || x.word()))
                .to_vec(),
        ),
        (
            "CallFailure",
            call.map(|x| checked("cs_failure_word/true", || x.word()))
                .to_vec(),
        ),
    ] {
        for (i, name) in names.iter().enumerate() {
            println!("word\t{family}\t{i}\t{}", hex(name));
        }
        for name in names
            .into_iter()
            .chain(["", "TIMEOUT", "unknown", "bad", "timeout\0", "é"])
        {
            inputs.insert(format!("named\t{family}\t{}", hex(name)));
        }
    }
    let span = Span::default();
    let controls: String = (0..=32).chain(126..=160).map(char::from).collect();
    for s in ["", "a\\\"\t\n𐀀", controls.as_str()] {
        for kind in fetch.map(Some).into_iter().chain([None]) {
            for times in [None, Some(0), Some(u32::MAX)] {
                let step = Step::FailFetch {
                    prefix: s.into(),
                    kind,
                    times,
                    span,
                };
                println!(
                    "line\t10\t{}\t{}\t{}\t{}\t{}",
                    hex(s),
                    kind.map(|x| x as u32).unwrap_or(u32::MAX),
                    times.is_some(),
                    times.unwrap_or(0),
                    hex(&checked("cs_failure_line", || step.failure_line()).unwrap())
                );
            }
        }
        for kind in call {
            let step = Step::FailCall {
                source: s.into(),
                kind,
                times: 42,
                span,
            };
            println!(
                "line\t11\t{}\t{}\ttrue\t42\t{}",
                hex(s),
                kind as u32,
                hex(&checked("cs_failure_line", || step.failure_line()).unwrap())
            );
        }
    }
    assert!(checked("cs_failure_line", || Step::Back { span }.failure_line()).is_none());
    println!("line\t35\t\t0\tfalse\t0\t-");
}

fn params() {
    let span = Span::default();
    for bits in [
        0,
        1,
        0x8000000000000000,
        0x7ff0000000000000,
        0xfff0000000000000,
        0x7ff0000000000001,
        0x7fefffffffffffff,
        0x0010000000000000,
    ]
    .into_iter()
    .chain(
        [
            1.25f64,
            -23.,
            1e14,
            1e15,
            999999999999999.,
            -1e22,
            0.000001,
            0.1,
            1.0000000000000002,
        ]
        .map(f64::to_bits),
    ) {
        println!(
            "number\t{bits}\t{}",
            hex(&checked("cs_param_text", || ParamValue::Number(
                f64::from_bits(bits)
            )
            .text()))
        );
    }
    for s in ["", "☘\0é", "numeric"] {
        println!(
            "string\t{}\t{}",
            hex(s),
            hex(&checked("cs_param_text", || ParamValue::Str(s.into()).text()))
        );
    }
    for names in [vec![], vec!["", "aa", "bb", "aa", "λ", "a\0"]] {
        let p = ComponentParam {
            name: String::new(),
            kind: String::new(),
            default: String::new(),
            default_span: span,
            attrs: names
                .iter()
                .enumerate()
                .map(|(i, n)| ParamAttr {
                    name: n.to_string(),
                    value: ParamValue::Number(i as f64),
                    span,
                })
                .collect(),
            span,
        };
        let seq = Sequence {
            name: String::new(),
            gate: None,
            key: None,
            tracks: Expr::None(span),
            options: names
                .iter()
                .enumerate()
                .map(|(i, n)| (n.to_string(), Expr::Number(i as f64, span), span))
                .collect(),
            ended: None,
            span,
        };
        let (text, ends) = strings(names.into_iter());
        for name in ["", "aa", "bb", "λ", "a\0", "a", "z"] {
            let attr = (if p.attrs.is_empty() {
                p.attr(name)
            } else {
                checked("cs_param_attr", || p.attr(name))
            })
            .map(|v| {
                p.attrs
                    .iter()
                    .position(|a| std::ptr::eq(&a.value, v))
                    .unwrap()
                    .try_into()
                    .unwrap()
            });
            let option = (if seq.options.is_empty() {
                seq.option(name)
            } else {
                checked("cs_sequence_option", || seq.option(name))
            })
            .map(|v| {
                seq.options
                    .iter()
                    .position(|a| std::ptr::eq(&a.1, v))
                    .unwrap()
                    .try_into()
                    .unwrap()
            });
            println!(
                "lookup\t{}\t{text}\t{ends}\t{}\t{}",
                hex(name),
                attr.unwrap_or(u32::MAX),
                option.unwrap_or(u32::MAX)
            );
        }
    }
}

fn main() {
    if let Some(probe) = std::env::args().nth(1) {
        match probe.as_str() {
            "bad-cut" => {
                let cut = members::Splice {
                    states: 1,
                    ..Default::default()
                };
                members::splice(&mut Component::default(), cut, Component::default());
            }
            _ => unreachable!(),
        }
        return;
    }
    #[cfg(trace)]
    members_ffi::begin_trace();
    // Supporting ABI operations have no standalone Rust method. Exercise
    // their loans here and compare the public compositions in limits.rs.
    #[cfg(adapted)]
    {
        assert_eq!(
            checked("cs_mem_window", || members_ffi::cs_mem_window(
                1 << 32,
                0,
                1
            )
            .unwrap()),
            u32::MAX - 1
        );
        assert!(checked("cs_argument_overflows", || {
            members_ffi::cs_argument_overflows(b"foo", u64::MAX, true).unwrap()
        }));
        let escaped = checked("cs_failure_fragment", || {
            let mut d = [0; 16];
            let n = members_ffi::cs_failure_fragment(b"\n", 0, &mut d).unwrap();
            d[..n as usize].to_vec()
        });
        assert_eq!(escaped, b"\\n");
    }
    let mut inputs = std::fs::read_to_string("inputs.tsv")
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    for (i, s) in [
        PART,
        SECTION,
        &(ATTRIBUTES.join("\0") + "\0"),
        &(METHODS.join("\0") + "\0"),
        NOW_REFUSED,
        FetchFailure::WORDS,
        CallFailure::WORDS,
        &(Step::KINDS.join("\0") + "\0"),
    ]
    .into_iter()
    .enumerate()
    {
        println!("constant\t{i}\t{}", hex(s));
    }
    for i in 0..3 {
        inputs.insert(format!("consequence\t{i}"));
    }
    for (name, clause) in [
        ("show", "returns"),
        ("α", "fails"),
        ("edit", "available"),
        ("", ""),
        ("a:\0", "\n"),
    ] {
        inputs.insert(format!("tool\t{}\t{}", hex(name), hex(clause)));
    }
    for name in ["", "é\"", "go"] {
        println!(
            "written\t{}\t{}",
            hex(name),
            hex(&checked("cs_anatomy_written", || written(name)))
        );
        for groups in [vec![], vec!["control"], vec!["", "中", "", "end"]] {
            let (text, ends) = strings(groups.iter().copied());
            println!(
                "declared\t{}\t{text}\t{ends}\t{}",
                hex(name),
                hex(&checked("cs_anatomy_declared", || declared(name, &groups)))
            );
        }
    }
    methods(&mut inputs);
    failures(&mut inputs);
    params();
    edits::examples();
    for s in inputs {
        diagnostic(&s);
    }
    #[cfg(trace)]
    {
        let path = std::env::var("CS_ROUTES").unwrap();
        let (calls, counts) = members_ffi::end_trace();
        std::fs::write(&path, calls.join("\n")).unwrap();
        std::fs::write(format!("{path}.flow"), counts.join("\n")).unwrap();
    }
}
mod edits;
#[path = "adapter/view.rs"]
mod projection;
