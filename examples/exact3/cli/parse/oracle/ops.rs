// Copy the two private bodies intact into the scratch crate. Only the
// platform selection is outside the copied range, so both bodies run.
use exact_cli::parse::{self, CommandLine};
use exact_op::Request;
use serde_json::json;
mod encode;
include!(concat!(env!("XCLI_BUILD"), "/ops_body.rs"));

fn main() {
    let mut targets = vec![];
    let mut sessions = vec![];
    let mut fixes = vec![];
    for (verb, args, target) in [
        (
            "run",
            &["run", "ios", "shop", "shop", "--json"][..],
            Some("shop"),
        ),
        ("run", &["run", "run", "other"], Some("run")),
        ("help", &["help", "tail"], Some("help")),
        ("λ", &["λ", "☃", "", "other"], None),
        ("open web", &["open", "web", "東京", "tail"], Some("東京")),
        ("", &[], None),
    ] {
        let mut argv = vec!["exact".to_string()];
        argv.extend(args.iter().copied().map(String::from));
        let request = Request {
            verb,
            host: None,
            target: target.map(String::from),
            argv,
            flags: Default::default(),
            args: Default::default(),
            cwd: ".".into(),
        };
        let (line, at) = target_at(&request);
        assert_eq!(line.argv, request.argv);
        targets.push(json!([args, target, at]));
        let outcome = session_unavailable(&request);
        assert!(
            outcome.result.is_null()
                && outcome.text.is_empty()
                && outcome.next.is_empty()
                && outcome.artifacts.is_empty()
        );
        let [d] = &outcome.findings[..] else { panic!() };
        assert_eq!(d.id.as_str(), "cli.host-unsupported");
        assert_eq!(
            *d,
            exact_diag::Diagnostic::new(exact_diag::ids::CLI_HOST_UNSUPPORTED, d.message.clone())
        );
        let mut bytes = vec![];
        for k in [1u32, 1, 3, d.message.len() as u32] {
            bytes.extend(k.to_le_bytes())
        }
        bytes.extend(d.message.as_bytes());
        sessions.push(json!([verb, bytes]));
    }
    for verb in [None, Some(""), Some("help"), Some("λ"), Some("open web")] {
        let mut b = encode::Answer(vec![]);
        b.fix(&parse::help_fix(verb));
        fixes.push(json!([verb, b.0]));
    }
    let line = CommandLine::new(&[]);
    let d = parse::refusal(exact_diag::ids::CLI_UNKNOWN_VERB, "x".into(), line.end());
    std::fs::write(
        "ops.json",
        serde_json::to_vec(&json!([targets, sessions, fixes, d.lost.unwrap()])).unwrap(),
    )
    .unwrap()
}
