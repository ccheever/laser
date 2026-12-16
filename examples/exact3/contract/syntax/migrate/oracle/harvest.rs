use contract_syntax::migrate as stock;
use std::io::Write;

fn migrate(src: &str) -> Result<String, Vec<contract_syntax::SyntaxError>> {
    let answer = stock::migrate(src);
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open("calls").unwrap();
    let hex = src.as_bytes().iter().map(|b| format!("{b:02x}")).collect::<String>();
    writeln!(file, "{}\t{hex}\t{answer:?}\t{:?}", std::thread::current().name().unwrap(),
             stock::retired_edits(src)).unwrap();
    answer
}

#[test]
fn predicates() {
    for id in ["", "syntax-list-type", "syntax-method-form", "syntax-view-keyword",
               "syntax-else-keyword", "syntax-match-default", "syntax-legacy-shape",
               "syntax-legacy-enum", "syntax-legacy-fn-return", "syntax-legacy-boolean-op",
               "syntax-legacy-else-if", "syntax-legacy-brace-block", "syntax-migrate-press"] {
        for s in [id.to_string(), format!("{id}x"), id[..id.len().saturating_sub(1)].to_string()] {
            writeln!(std::fs::OpenOptions::new().create(true).append(true).open("ids").unwrap(),
                     "{s}\t{}\t{}",stock::is_retired(&s),stock::is_slate_legacy(&s)).unwrap();
        }
    }
}
