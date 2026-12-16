// Only the skipped Workspaces field and the inventory host are local fixtures.
// Both policies see identical ready blobs. No filesystem operation is simulated
// in the selected original test suite.
mod hourly {
    pub mod timings {
        pub struct Locations(pub [&'static str; 2]);
    }
    pub mod artifacts {
        pub type Workspaces = ();
    }
}
mod tree {
    pub type Inputs = std::collections::BTreeMap<String, Input>;
    pub struct Input {
        pub link: Option<(std::path::PathBuf, String)>,
        pub data: Result<Vec<u8>, String>,
    }
    impl Input {
        pub fn bytes(&self) -> Result<&[u8], String> {
            self.data.as_deref().map_err(Clone::clone)
        }
    }
    pub fn prefetch<'a>(_: impl IntoIterator<Item = &'a Input>) -> Result<(), String> {
        Ok(())
    }
}
include!(concat!(env!("POLICY_BUILD"), "/stock.rs"));
mod pieces {
    include!(concat!(env!("POLICY_BUILD"), "/pair_pieces.rs"));
}
mod owners {
    include!(concat!(env!("POLICY_BUILD"), "/pair_owners.rs"));
}

const DOC:&str="[[owner]]\npath='leaf'\nowner='one'\n[[owner]]\npath='leaf/n'\nowner='two'\nprose=true\n[[shared]]\nfile='owners.toml'\narray='owner'\nkey='path'\n[[shared]]\nfile='copied/*.toml'\narray='copy'\nkey='path'\n";
const PIECE: &str = "[[piece]]\npath='leaf'\nceiling=1\n";
fn original() -> stock_owners::Owners {
    stock_owners::Owners::parse(DOC).unwrap()
}
fn stock_auth(file: &str) -> Vec<Result<(String, String), String>> {
    original().authorize(
        file,
        [Ok(String::new()), Ok(String::new())],
        None,
        || unreachable!(),
        |_, _| unreachable!(),
    )
}
fn inputs(data: Result<Vec<u8>, String>) -> tree::Inputs {
    [("leaf/f.rs".into(), tree::Input { link: None, data })].into()
}
fn stock_revision() -> Result<(), String> {
    stock_pieces::check_transition_with_changed(
        &PIECE.replace("1", "2"),
        PIECE,
        "",
        &inputs(Ok(vec![97])),
        &[],
    )
}
fn stock_read_error(message: &str) -> Result<(), String> {
    stock_pieces::check_transition_with_changed(
        &PIECE.replace("1", "2"),
        PIECE,
        "",
        &inputs(Err(message.to_owned())),
        &[],
    )
}
fn shift(key: &str) -> bool {
    std::env::var("PAIR_SHIFT").as_deref() == Ok(key)
}
fn witness(key: &str, changed: bool) -> bool {
    let own = owners::Owners::parse(DOC).unwrap();
    let path = if changed { "leaf" } else { "none" };
    let table = if changed { "!" } else { PIECE };
    match key {
        "parse" => {
            owners::Owners::parse("!").map(drop)
                == stock_owners::Owners::parse(if changed { "owner=[]" } else { "!" }).map(drop)
        }
        "page" => {
            let long = "z".repeat(65537);
            own.row(&long).map(|o| o.owner.to_owned())
                == original()
                    .row(if changed { "leaf" } else { &long })
                    .map(|o| o.owner.clone())
        }
        "borrowed" => {
            // Without the returned ID the legacy one-byte span is the first
            // byte of leaf/f.rs. The unchanged call must use the whole loan.
            pieces::check_transition_with_changed(
                &PIECE.replace("1", "2"),
                PIECE,
                "",
                &inputs(Err("read failed".into())),
                &[],
            ) == stock_read_error(if changed { "l" } else { "read failed" })
        }
        "row" => {
            own.row("none").map(|o| o.owner.to_owned())
                == original().row(path).map(|o| o.owner.clone())
        }
        "shared" => {
            own.shared_file("none")
                == original().shared_file(if changed { "owners.toml" } else { "none" })
        }
        "coverage" => {
            own.coverage(["none"])
                == original().coverage(["none"].into_iter().take(usize::from(!changed)))
        }
        "authorize" => {
            own.authorize(
                "none",
                [Ok(String::new()), Ok(String::new())],
                None,
                || unreachable!(),
                |_, _| unreachable!(),
            ) == stock_auth(path)
        }
        "validate" => pieces::validate(PIECE) == stock_pieces::validate(table),
        "public" => pieces::transition(PIECE, PIECE) == stock_pieces::transition(PIECE, table),
        "ceilings" => pieces::ceilings(PIECE) == stock_pieces::ceilings(table),
        "bounds" => {
            pieces::replay_bounds("a", "")
                == stock_pieces::replay_bounds(if changed { "other" } else { "a" }, "")
        }
        "revision" | "observe" => {
            pieces::check_transition_with_changed(
                &PIECE.replace("1", "2"),
                PIECE,
                "",
                &inputs(Ok(vec![97])),
                &[],
            ) == stock_pieces::check_transition_with_changed(
                &PIECE.replace("1", "2"),
                if key == "revision" { table } else { PIECE },
                "",
                &inputs(Ok(vec![if key == "observe" && changed { 255 } else { 97 }])),
                &[],
            )
        }
        _ => unreachable!(),
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args[1] == "review" {
        review();
        return;
    }
    if args[1] == "probe" {
        let key = &args[2];
        assert!(witness(key, false), "stock mismatch {key}");
        std::env::set_var("PAIR_SHIFT", key);
        assert!(witness(key, true), "ignored K result {key}");
        return;
    }
    generate(args[1].parse().unwrap());
}
include!("decisions.rs");
include!("review.rs");
