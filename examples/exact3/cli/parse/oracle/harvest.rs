use exact_cli::{parse::Grammar, spec, table};
use exact_op::{Outcome, Request};
use serde_json::json;
use spec::{ArgKind, ArgSpec, Cancellation, FlagSpec, OpSpec, Progress, TargetSpec};
use std::{fs, path::Path};
mod encode;
#[path = "../../oracle/adapter/pack.rs"]
mod pack;
fn nothing(_: &Request) -> Outcome {
    Outcome::default()
}
fn op(
    verb: &'static str,
    hosts: &'static [&'static str],
    engine: bool,
    target: Option<TargetSpec>,
) -> OpSpec {
    OpSpec {
        verb,
        summary: "s",
        description: "d",
        handler: nothing,
        hosts,
        engine,
        host_optional: false,
        target,
        flags: &[],
        args: &[],
        side_effects: &[],
        progress: Progress::None,
        cancellation: Cancellation::Instant,
        refusals: &[],
        output: "{}",
        refused: None,
    }
}
fn main() {
    fs::write("existing.txt", b"ok").unwrap();
    let help = || op("help", &[], false, None);
    let session = |verb, hosts| {
        op(
            verb,
            hosts,
            true,
            Some(TargetSpec {
                name: "test-id",
                required: true,
                help: "h",
            }),
        )
    };
    let hosts = Grammar {
        ops: Box::leak(Box::new([
            help(),
            session("show", &["web"]),
            session("press", &[]),
        ])),
        hosts: &["web", "ios"],
        global_flags: &[],
    };
    let unit = Grammar {
        ops: Box::leak(Box::new([
            help(),
            op("version", &[], false, None),
            op(
                "run",
                &["web", "ios"],
                false,
                Some(TargetSpec {
                    name: "app",
                    required: false,
                    help: "h",
                }),
            ),
        ])),
        hosts: &["web", "ios", "watchos"],
        global_flags: &[FlagSpec {
            name: "help",
            help: "h",
        }],
    };
    let custom = Grammar {
        ops: Box::leak(Box::new([
            help(),
            OpSpec {
                args: &[
                    ArgSpec {
                        name: "file",
                        kind: ArgKind::Path,
                        positional: false,
                        required: false,
                        help: "",
                        range: None,
                    },
                    ArgSpec {
                        name: "int",
                        kind: ArgKind::Integer,
                        positional: false,
                        required: false,
                        help: "",
                        range: None,
                    },
                    ArgSpec {
                        name: "id",
                        kind: ArgKind::String,
                        positional: true,
                        required: true,
                        help: "",
                        range: None,
                    },
                ],
                ..op("take", &[], false, None)
            },
        ])),
        hosts: &[],
        global_flags: &[],
    };
    let edge = Grammar {
        ops: Box::leak(Box::new([
            OpSpec {
                args: &[ArgSpec {
                    name: "topic",
                    kind: ArgKind::String,
                    positional: false,
                    required: false,
                    help: "",
                    range: None,
                }],
                ..help()
            },
            OpSpec {
                flags: &[
                    FlagSpec {
                        name: "dog",
                        help: "local",
                    },
                    FlagSpec {
                        name: "dig",
                        help: "local",
                    },
                ],
                ..op("row", &[], false, None)
            },
            op("row add", &[], false, None),
            op("row add", &[], false, None),
            op("row sub", &[], false, None),
            op("rob", &[], false, None),
            op("λ", &[], false, None),
        ])),
        hosts: &[],
        global_flags: &[FlagSpec {
            name: "help",
            help: "h",
        }],
    };
    let mut unknown = vec![];
    for w in ["---help", "--help", "-", "roi", "row", "row add", "λ", ""] {
        let line = exact_cli::parse::CommandLine::new(&[w.to_owned()]);
        let d = exact_cli::parse::unknown_verb(&edge, &line, 1);
        let mut result = encode::Answer(vec![]);
        result.diag(&d);
        unknown.push(json!([w, result.0]))
    }
    fs::write("unknown.json", serde_json::to_vec(&unknown).unwrap()).unwrap();
    let real = exact_cli::grammar();
    let mut rows = Vec::new();
    for (label, g, lines) in [
        (
            "unit",
            &unit,
            vec![
                "run ios shop",
                "run",
                "run shop",
                "run watchos",
                "help ios extra --nope",
                "run --help",
                "--version",
                "run watchos --help",
                "run ios shop extra --help",
                "--help --nope",
                "--help",
                "--help --version",
                "--version --bad",
            ],
        ),
        (
            "hosts",
            &hosts,
            vec![
                "show list",
                "show web list",
                "press row-1",
                "press ios row-1",
                "show ios list",
                "show",
                "press ios",
                "help web",
            ],
        ),
        (
            "custom",
            &custom,
            vec![
                "take foo --file existing.txt",
                "take bar --file missing.txt",
                "take --file=existing.txt",
                "take --int=+42 id",
                "take --int=-9223372036854775808 id",
                "take --int 9223372036854775808 id",
                "take --file=missing.txt --file=existing.txt --id a b",
                "take --int=",
                "take --int --id=ok",
                "take z --file",
                "--version",
            ],
        ),
        (
            "real",
            &real,
            vec![
                "",
                "-",
                "--",
                "--help",
                "-h",
                "--version",
                "--version --json",
                "--version --help",
                "--foo",
                "---help",
                "hepl",
                "--json ops",
                "ops --jsn",
                "type title --text --json --json",
                "type title --text --strict --json",
                "type title --text -h --json",
                "type title --text --text --json",
                "type title --text=--json --json",
                "wait list --shows Ideas --within -1 --json",
                "answer 1 --failed x --status 70000 --json",
                "wait --settled -2 --within 10 --json",
                "build android --profile Preview --json",
                "push --profile Preview --json",
                "build web --plan --json",
                "open web / --json",
                "verify --json",
                "close",
                "record web 2",
                "open web /",
                "set-token web note.ink --value #fff",
                "wait --within=0",
                "wait --within=86400000",
                "wait --within=86400001",
                "wait --settled 9223372036854775807",
                "answer 1 --status=99",
                "answer 1 --status=100",
                "answer 1 --status=599",
                "answer 1 --status=600",
                "answer 1 --status --status 200",
                "version web x --wat y",
                "build ios aa --json bb cc",
                "--strict --help",
                "type --text= --help",
            ],
        ),
        (
            "edge",
            &edge,
            vec![
                "row",
                "row add",
                "row add extra",
                "row sub",
                "row tip",
                "row add --dog",
                "roi",
                "λ",
                "row --dog",
                "row --dog --dig",
                "row --dug",
                "row --help --do",
                "--dog row",
                "--dig row --help",
                "row --",
                "row --dog=true",
                "row ---dig",
                "row --dog --dog",
                "-x row",
                "row -h",
                "row -hello",
                "row -x",
                "row --help",
                "help --topic=down",
                "help --topic",
                "row -",
                "--help -i",
            ],
        ),
    ] {
        let (data, _) = pack::Loan::grammar(g.ops, g.hosts, g.global_flags);
        fs::write(format!("{label}.bin"), data.0).unwrap();
        let mut cmds: Vec<Vec<String>> = lines
            .iter()
            .map(|s| s.split_whitespace().map(String::from).collect())
            .collect();
        if label == "real" {
            for op in g.ops {
                let mut words = op.verb.split(' ').map(String::from).collect::<Vec<_>>();
                cmds.push(words.clone());
                words.push("--help".into());
                cmds.push(words);
            }
            for a in [
                vec!["type", "😀\nx", "--text", ""],
                vec!["ops", "--", "x\ny", "--stric"],
                vec![""],
                vec!["vérsion"],
                vec!["--json", "ops", "a b", ""],
            ] {
                cmds.push(a.into_iter().map(String::from).collect())
            }
        }
        for args in cmds {
            let history = if args
                .iter()
                .any(|s| s.ends_with("existing.txt") || s.ends_with("missing.txt"))
            {
                vec![u8::from(
                    !args
                        .iter()
                        .find(|s| s.ends_with(".txt"))
                        .unwrap()
                        .ends_with("missing.txt"),
                )]
            } else {
                vec![]
            };
            let expected = encode::oracle(g, &args, Path::new("."));
            rows.push(json!([label, args, history, expected]));
        }
    }
    fs::write(
        "cases.jsonl",
        rows.iter().map(|v| format!("{v}\n")).collect::<String>(),
    )
    .unwrap();
}
