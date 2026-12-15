// Translate K's validated catalog and constant names to the Rust type layout.
include!("src/abi.rs");
use std::{fs, path::Path};
fn tree(dir: &Path, wire: &mut Vec<u8>) -> String {
    let mut paths = vec![];
    let mut work = vec![dir.to_path_buf()];
    while let Some(p) = work.pop() {
        if let Ok(entries) = fs::read_dir(p) {
            for e in entries {
                let f = e.unwrap().path();
                if f.is_dir() {
                    work.push(f)
                } else {
                    paths.push(f)
                }
            }
        }
    }

    let mut files = vec![];
    for path in paths {
        let rel = path.strip_prefix(dir).unwrap().to_str().unwrap();
        part(&mut files, rel.as_bytes());
        part(&mut files, &fs::read(&path).unwrap());
    }
    let packed = run(21, &files, &[]).unwrap();
    part(wire, &packed);
    let mut cursor = packed.as_slice();
    let mut out = String::from("&[");
    while !cursor.is_empty() {
        let rel = text(&mut cursor);
        let _bytes = take(&mut cursor);
        let path = dir.join(&rel);
        out += &format!("FixtureFile{{path:{rel:?},bytes:include_bytes!({path:?})}},");
    }
    out + "]"
}
fn main() {
    let dest = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let fixtures = fs::canonicalize("fixtures").unwrap();
    let mut inventory = vec![];
    for item in fs::read_dir(&fixtures).unwrap() {
        part(&mut inventory, item.unwrap().file_name().as_encoded_bytes());
    }
    run(22, &inventory, &[]).expect("fixture list disagrees with table");
    let data = run(16, &[], &[]).unwrap();
    let mut meta = data.as_slice();
    let budget = text(&mut meta);
    let mut wire = vec![];
    let mut entries = vec![];
    while !meta.is_empty() {
        let [id, class, severity, title, layer, rule] = std::array::from_fn(|_| text(&mut meta));
        let dir = fixtures.join(&id);
        part(&mut wire, id.as_bytes());
        let input = tree(&dir.join("input"), &mut wire);
        let raw = dir.join("record.json");
        part(&mut wire, &fs::read(&raw).unwrap());
        let repaired = tree(&dir.join("repaired"), &mut wire);
        entries.push((
            id, class, severity, title, layer, rule, input, raw, repaired,
        ));
    }
    let constants = string(15, &wire, &[]);
    let mut ids = String::new();
    let mut all = vec![];
    let mut catalog =
        format!("pub const ID_BUDGET:usize={budget};\npub static ENTRIES:&[Entry]=&[\n");
    for (line, (id, class, severity, title, layer, rule, input, raw, repaired)) in
        constants.lines().zip(entries)
    {
        let name = line
            .strip_prefix("const DG_")
            .unwrap()
            .split(':')
            .next()
            .unwrap();
        let variant = |s: &str| s[..1].to_ascii_uppercase() + &s[1..];
        ids+=&format!("pub const {name}:Id=Id{{name:{id:?},class:Class::{},severity:Severity::{},title:{title:?}}};\n",variant(&class),variant(&severity));
        all.push(name);
        catalog+=&format!("Entry{{id:crate::ids::{name},layer:{layer:?},rule:{rule:?},input:{input},record:include_str!({raw:?}),repaired:{repaired}}},\n");
    }
    ids += &format!("pub const ALL:&[Id]=&[{}];", all.join(","));
    fs::write(dest.join("ids.rs"), ids).unwrap();
    fs::write(dest.join("catalog.rs"), catalog + "];").unwrap();
}
