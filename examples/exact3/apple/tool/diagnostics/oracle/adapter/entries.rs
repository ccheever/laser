// R9 per adapter entry. Each public entry of the overlaid library runs in
// a thread named after it, under traced bindings. entries.py builds this
// driver once with every entry able to run its unmodified Rust body
// instead (DIAG_RUST_SEED names which), and requires the seeded entry's
// thread to reach K differently from the unseeded run.
use exact_apple_tool::{self as tool, Failure};
use exact_diag::ids;
use std::path::Path;
use std::time::Instant;

fn entry(name: &str, f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .name(format!("entry:{name}"))
        .spawn(f)
        .unwrap()
        .join()
        .unwrap_or_else(|_| panic!("entry {name} panicked"));
}

fn request(host: &'static str) -> exact_op::Request {
    exact_op::Request {
        verb: "build",
        host: Some(host),
        target: Some("hello".into()),
        flags: [("simulator", true), ("development", false), ("reference", false)].into(),
        args: Default::default(),
        argv: Vec::new(),
        cwd: std::path::PathBuf::from("/"),
    }
}

fn main() {
    let fake = std::env::args().nth(1).expect("a directory holding the fake cargo");
    let path = format!("{fake}:{}", std::env::var("PATH").unwrap());
    std::env::set_var("PATH", path);
    entry("root", || drop(tool::root()));
    entry("run", || drop(tool::run("/bin/echo", &[" hello ".into()])));
    entry("sdk_tool", || drop(tool::sdk_tool("/usr/bin/false", &[])));
    entry("terminate", || drop(tool::terminate(1)));
    entry("strings", || drop(tool::strings(&["a", "b"])));
    entry("swift_module_cache", || drop(tool::swift_module_cache(Path::new("d"))));
    entry("run_swift", || drop(tool::run_swift(&["-version".into()], Path::new("d"))));
    entry("artifact", || drop(tool::artifact(&tool::root().join("Cargo.toml"))));
    entry("raise_open_file_limit", tool::diag_hook_raise);
    entry("tool_command", || drop(tool::diag_hook_tool_command("/bin/echo")));
    entry("envelope", || drop(tool::envelope("test", Instant::now(), Err(Failure::from("defect")))));
    entry("envelope_of", || {
        drop(tool::envelope_of("test", vec!["t".into()], Instant::now(), Ok(exact_op::Outcome::new(serde_json::json!(1), "ok"))))
    });
    entry("build_request", || drop(tool::build_request(&request("mac"))));
    entry("test_request", || drop(tool::test_request(&request("mac"))));
    entry("qualify", || drop(tool::qualify()));
    entry("qualification_outcome", || {
        drop(tool::qualification_outcome(
            serde_json::json!({"result": "fail", "cases": [{"name": "n", "pass": false, "error": "e"}]}),
            vec![],
        ))
    });
    entry("usage", || drop(Failure::usage(ids::CLI_UNKNOWN_FLAG, "unknown option")));
    entry("environment", || drop(Failure::environment("no runtime")));
    entry("finding", || drop(Failure::finding("no ink", &["cargo", "test"])));
    entry("compilation_refusals", || {
        let error = contract::compile("not a component").unwrap_err();
        drop(Failure::compilation_refusals(vec![error], &["cargo"]))
    });
    entry("class", || drop(Failure::environment("x").class()));
    entry("outcome", || drop(Failure::environment("x").outcome()));
    entry("outcome_of", || drop(Failure::environment("x").outcome_of(vec!["t".into()])));
    entry("check_failed", || drop(tool::failure::check_failed("no ink", &["cargo"])));
    entry("fmt", || drop(Failure::environment("x").to_string()));
    entry("from#0", || drop(Failure::from(String::from("defect"))));
    entry("from#1", || drop(Failure::from("defect")));
    entry("from#2", || drop(String::from(Failure::environment("x"))));
    println!("entries ran");
}
