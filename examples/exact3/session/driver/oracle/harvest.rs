// Cargo example linked twice, once with stock exact-session and once
// with the driver module replaced. No test functions are rewritten.
use contract_syntax::Step;
use exact_session::test_driver::{parse, run, CompileMode};
use serde_json::json;
use std::path::Path;

fn main() {
    let cases: &[(&str, &str, &str)] = include!("driver_inputs.inc");
    let extras: &[(&str, &str, &str)] = include!("driver_extra.inc");
    let dev = CompileMode::Development;
    for &(name, app, source) in cases {
        let dir = tempfile::tempdir().unwrap();
        for &(_, file, value) in extras.iter().filter(|x| x.0 == name) {
            std::fs::write(dir.path().join(file), value).unwrap();
        }
        let component = dir.path().join("Card.contract");
        let root = match app {
            "NOTES" => Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/notes"),
            "BADGE" => {
                std::fs::write(&component, source).unwrap();
                component
            }
            _ => {
                std::fs::write(dir.path().join("app.contract"), app).unwrap();
                dir.path().to_owned()
            }
        };
        let tests = match parse(&root, source, dev) {
            Ok(tests) => tests,
            Err(message) => {
                println!("{}", json!([name, message]));
                continue;
            }
        };
        for test in tests {
            let tags: Vec<_> = test
                .steps
                .iter()
                .map(|s| Step::KINDS.iter().position(|&k| k == s.kind()).unwrap())
                .collect();
            let launch = test
                .steps
                .iter()
                .take_while(|s| contract_syntax::is_launch(s))
                .count();
            let request = test.steps[launch..].iter().any(|s| {
                matches!(
                    s,
                    Step::ExpectRequest { .. } | Step::ExpectNoRequests { .. }
                )
            });
            let result = run(&root, exact_session::built_carrier(), &test, dev, |_, r| {
                let hits: Vec<_> = r
                    .hits
                    .iter()
                    .map(|h| {
                        json!([
                            h.work.method,
                            h.work.url,
                            h.work.body,
                            format!("{:?}", h.reply)
                        ])
                    })
                    .collect();
                Ok(json!([r.assertions, r.failures, hits, r.carrier_asks]))
            });
            println!(
                "{}",
                json!([name, test.name, tags, launch, request, result])
            );
        }
    }
}
