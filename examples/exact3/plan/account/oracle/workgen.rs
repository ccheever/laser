//! Frames for the AccountFrameWork oracle (work.rs).
//!
//! usage: workgen RUST_TREE WORK
//!
//! Compiles the account sources contract/tests/account_work.rs builds
//! (each order, with 0, 1, 32 and 256 write controls) and apps/notebook
//! as that test does: contract::compile_path_collection_mapped with the
//! account fixture's app.json. Writes WORK/frames.bin, each name and
//! envelope with a u32 length.
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
/// The source contract/tests/account_work.rs authors.
fn source(controls: usize, order: &str) -> String {
    let mut source = format!(
        "type Entry = {{\n  id: string,\n  title: string,\n}}\ntype Account = {{\n  state: string,\n}}\ncollection entries: Entry key id origin:\n  order ({order})\n  partition account keep-sealed\ncomponent App:\n  resource account = exactAccount() as shape Account\n",
    );
    for i in 0..controls {
        writeln!(source, "  action edit{i}\n    write entries.put(Entry(id=\"{i}\", title=\"{i}\"))").unwrap();
    }
    source += "  view\n    column\n";
    for i in 0..controls {
        writeln!(source, "      button \"Edit\" press=edit{i}").unwrap();
    }
    source += "      list virtualized=true height=384 estimated-item-height=48\n        for row in entries\n          row height=48\n            text row.title\n";
    source
}

fn main() {
    let tree = std::env::args().nth(1).unwrap();
    let work = std::env::args().nth(2).unwrap();
    let fixture = Path::new(&tree).join("contract/tests/fixtures/account/app.json");
    let mut cases = vec![];
    for order in ["id", "title desc"] {
        for controls in [0, 1, 32, 256] {
            cases.push((format!("{order}/{controls}"), source(controls, order)));
        }
    }
    cases.push(("notebook".into(), fs::read_to_string(Path::new(&tree).join("apps/notebook/app.contract")).unwrap()));
    let mut out = vec![];
    for (name, text) in &cases {
        let app = Path::new(&work).join("work-apps").join(name.replace(['/', ' '], "_"));
        fs::create_dir_all(&app).unwrap();
        fs::write(app.join("app.contract"), text).unwrap();
        fs::copy(&fixture, app.join("app.json")).unwrap();
        let compiled = contract::compile_path_collection_mapped(&app.join("app.contract")).unwrap();
        for part in [name.as_bytes(), &compiled.envelope[..]] {
            out.extend((part.len() as u32).to_le_bytes());
            out.extend(part);
        }
    }
    fs::write(Path::new(&work).join("frames.bin"), out).unwrap();
    println!("{}", cases.len());
}
