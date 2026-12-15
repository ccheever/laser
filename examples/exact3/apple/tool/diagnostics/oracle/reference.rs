use exact_apple_tool::Failure;
use exact_diag::{ids, Class};
use serde_json::json;

fn main() {
    failure_vectors();
    outcome_vectors();
    let error = contract::compile("not a component").unwrap_err();
    for (tag, failure) in [
        Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option"),
        Failure::environment("no iOS runtime"),
        Failure::finding("label has no ink", &["cargo", "test"]),
        Failure::Admission(vec![]),
        Failure::from("unreadable product"),
        Failure::Compile(Box::new(error)),
    ]
    .into_iter()
    .enumerate()
    {
        let rank = match failure.class() {
            Class::Finding => 1,
            Class::Usage => 2,
            Class::Environment => 3,
            Class::Internal => 4,
        };
        println!("{}", json!(["class", tag, rank]));
    }
}
fn vector(mode: u32, input: impl serde::Serialize, output: impl serde::Serialize) {
    println!(
        "{}",
        json!([
            "io",
            mode,
            serde_json::to_string(&input).unwrap(),
            serde_json::to_string(&output).unwrap()
        ])
    );
}

fn failure_vectors() {
    use exact_apple_tool::failure::check_failed;
    use exact_diag::Range;
    let argv = vec!["exact".to_owned(), "a \"quote\"".into(), "".into()];
    let rerun = ["cargo", "test"];
    let make = |tag| match tag {
        0 => Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option"),
        1 => Failure::environment("no iOS runtime"),
        2 => Failure::Findings(vec![
            check_failed("first", &rerun),
            check_failed("second", &rerun),
        ]),
        3 => Failure::Admission(vec![
            check_failed("a\nb", &rerun).range(Range::in_text("路径", "a\néλ", 4, 6)),
            check_failed("next", &rerun),
        ]),
        4 => Failure::from("unreadable product"),
        _ => Failure::Compile(Box::new(contract::compile("not a component").unwrap_err())),
    };
    for tag in 0..6 {
        let f = make(tag);
        let input = match &f {
            Failure::Usage(id, m) => {
                serde_json::to_string(&(m, &argv, id.name, id.class, id.severity))
            }
            Failure::Environment(m) | Failure::Internal(m) => serde_json::to_string(&(m, &argv)),
            Failure::Findings(ds) | Failure::Admission(ds) => serde_json::to_string(&(ds, &argv)),
            Failure::Compile(e) => serde_json::to_string(&(format!("{e:?}"), &argv)),
        }
        .unwrap();
        println!(
            "{}",
            json!([
                "io",
                tag + 10,
                input,
                serde_json::to_string(&f.to_string()).unwrap()
            ])
        );
        println!(
            "{}",
            json!([
                "io",
                tag,
                input,
                serde_json::to_string(&f.outcome_of(argv.clone()).findings).unwrap()
            ])
        );
    }
    for d in [vec![], vec![check_failed("label has no ink", &rerun)]] {
        vector(2, (&d, &argv), &d);
        vector(13, (&d, &argv), Failure::Admission(d.clone()).to_string());
    }
    for message in ["label has no ink","","α\0🍏\n\t\r\\\"","session id needs 1..40 ASCII letters, digits or hyphens",
        "UIKit cannot present [(0, \"overflow_wrap\")]; remove those styles or add their scene and applier translation"] {
        vector(6,(message,&rerun),check_failed(message,&rerun));
        vector(4,(message,&argv),Failure::from(message).outcome_of(argv.clone()).findings);
    }
    let errors = vec![
        contract::compile("broken").unwrap_err(),
        contract::compile("!").unwrap_err(),
    ];
    let texts = errors.iter().map(ToString::to_string).collect::<Vec<_>>();
    vector(
        7,
        (texts, rerun),
        Failure::compilation_refusals(errors, &rerun)
            .outcome()
            .findings,
    );
    vector(
        7,
        (Vec::<String>::new(), rerun),
        Failure::compilation_refusals(vec![], &rerun)
            .outcome()
            .findings,
    );
    let mut seed = 729381u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let text = format!("report {seed} 🧭");
        vector(
            1,
            (&text, &argv),
            Failure::environment(&text)
                .outcome_of(argv.clone())
                .findings,
        );
    }
}

fn outcome_vectors() {
    use exact_apple_tool::{qualification_outcome,envelope_of, SUITE};
    use exact_op::Artifact;
    use std::time::Instant;
    vector(20,[0],SUITE);
    for evidence in [
        json!({"cases":[{"name":"url","pass":false,"error":"no delivery"}]}),
        json!({"cases":[null,{"pass":1},{"pass":false},{"pass":true},{"pass":false,"name":0,"error":"x\t🍏"}],"unqualified":[1,2,3]}),
        json!({"unqualified":[0,1,2,3,4,5,6,7,8,9,10],"cases":"bad"}),
        json!({"cases":[],"unqualified":false}), json!(null),
    ] {
        let artifact=Artifact {path:"tree.json".into(),revision:"sha256:test".into(),bytes:19};
        let o=qualification_outcome(evidence.clone(),vec![artifact.clone()]);
        vector(21,(evidence,[artifact]),(&o.result,&o.text,&o.findings,&o.next,&o.artifacts));
        let argv=vec!["tool".to_owned(),"test".to_owned()];
        let input=serde_json::to_value((&o.result,&o.text)).unwrap();
        let f=o.findings.clone();
        let n=o.next.clone();
        let a=o.artifacts.clone();
        let mut e=envelope_of("test",argv.clone(),Instant::now(),Ok(o));
        e.receipt.elapsed_ms=1032;
        vector(22,("test",&input[0],&input[1],f,n,a,(argv,&e.receipt.version,e.receipt.elapsed_ms)),&e);
    }
}
