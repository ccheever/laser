use exact_forma::{EditNames, Role, Vocab};
fn word(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes())
}
fn text(b: &mut Vec<u8>, s: &str) {
    word(b, s.len() as u32);
    b.extend(s.as_bytes())
}
fn emit(b: Vec<u8>) {
    for c in b {
        print!("{c:02x}")
    }
    println!()
}
pub fn harvest() {
    let mut vocab = Vocab::default();
    let mut table = vec![];
    for (name, system) in [("label", false), ("Highlight", true), ("éclair", false)] {
        vocab.roles.push(Role {
            name: name.into(),
            system,
            fallback: Default::default(),
            accent: false,
        });
        table.push(system as u8);
        text(&mut table, name);
    }
    let names = EditNames::parse(
        "forma t\n\ntheme\n  label = #101010\n  highlight = #000000\n",
        &vocab,
    )
    .unwrap();
    for q in [
        "Highlight",
        "label",
        "-exact-label",
        "-exact-ink",
        "-exact-highlight",
        "LABEL",
        "-ExAcT-LabEl",
        "",
        "highligh",
        "highlightx",
        "-exact-",
    ] {
        let mut row = vec![0];
        word(&mut row, table.len() as u32);
        row.extend(&table);
        text(&mut row, q);
        word(
            &mut row,
            names.resolve(q).map_or(u32::MAX, |d| d.name.line - 4),
        );
        emit(row);
    }
}
