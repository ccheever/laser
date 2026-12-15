use crate as bridge;
use exact_cli::{parse as stock, spec, table};
use exact_diag::ids;
#[path = "../../oracle/adapter/pack.rs"]
mod pack;
mod library {
    include!(concat!(env!("XCLI_BUILD"), "/abi/manual.rs"));
}
#[path = "adapter/parse.rs"]
mod parser;
mod skipped {
    include!(concat!(env!("XCLI_BUILD"), "/skipped.rs"));
}

macro_rules! check {
    ($m:ident) => {{
        let g = exact_cli::grammar();
        let h = $m::Grammar {
            ops: g.ops,
            hosts: g.hosts,
            global_flags: g.global_flags,
        };
        let args = ["hepl", "x", "x"].map(String::from);
        let a = stock::CommandLine::new(&args);
        let b = $m::CommandLine::new(&args);
        let path = std::path::Path::new(".");
        let id = ids::CLI_UNKNOWN_VERB;
        let r = a.span(1, 2);
        [
            b.argv == a.argv && b.text == a.text,
            b.span(1, 2) == r,
            b.without(&[1]) == a.without(&[1]),
            b.with(1, "help") == a.with(1, "help"),
            b.target_at("x") == 3,
            $m::refusal(id, "bad".into(), r.clone()) == stock::refusal(id, "bad".into(), r),
            $m::help_fix(Some("ops")) == stock::help_fix(Some("ops")),
            $m::nearest("ops", ["help", "ops"]) == stock::nearest("ops", ["help", "ops"]),
            $m::unknown_verb(&h, &b, 1) == stock::unknown_verb(&g, &a, 1),
            $m::parse(&h, &args, path).unwrap_err() == stock::parse(&g, &args, path).unwrap_err(),
        ]
    }};
}
fn main() {
    let actual = check!(parser);
    let disabled = check!(skipped);
    assert!(actual.iter().all(|v| *v), "{actual:?}");
    assert!(disabled.iter().all(|v| !*v), "{disabled:?}");
    println!("{}", actual.len());
}
