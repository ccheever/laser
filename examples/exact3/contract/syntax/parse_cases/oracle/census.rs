use contract_syntax::{parse, CollectionForm};

fn literal(bytes: &[u8]) -> String {
    let hex: String = bytes.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{hex}\"")
}

fn main() {
    for (i, &form) in CollectionForm::ALL.iter().enumerate() {
        let src = form.example();
        let file = parse(src).unwrap();
        let decl = &file.collections()[0];
        let tags: Vec<_> = decl.forms().iter().map(|f| *f as u8).collect();
        println!("pub fn test_cs_cases_form_{i}() -> bool:");
        println!("  return cs_cases_form(tag: {i}, word: {}, tail: {}, src: {}, second: {}, served: {}, paths: {}, partition: {}, tags: {})",
            literal(form.word().as_bytes()), literal(form.tail().join(" ").as_bytes()), literal(src.as_bytes()),
            decl.second_key.is_some(), decl.order_served, decl.field_paths.len(), decl.partition.is_some(), literal(&tags));
    }
}
