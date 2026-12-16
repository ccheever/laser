// The test attribute excludes the test bodies from this standalone executable.
// documents, blocks and patterns are the original helpers, compiled unchanged.
#[path = "it/docs.rs"]
mod docs;

fn hex(data: &[u8]) -> String {
    if data.is_empty() {
        return "-".into();
    }
    data.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let blocks = docs::blocks();
    if std::env::args().nth(1).as_deref() == Some("assemble") {
        let parts: Vec<_> = blocks
            .iter()
            .filter(|b| b.doc.ends_with("navigation-stack.md") && b.info == "contract")
            .filter_map(|b| Some((b.check.as_deref()?, b.body.as_str())))
            .collect();
        let routes = parts
            .iter()
            .filter(|(marker, _)| marker.starts_with("route "))
            .count();
        let (app, wrong) = docs::assemble(&parts);
        assert!(wrong.is_empty() && routes > 0, "{wrong:?}");
        println!("{routes}\t{}", hex(app.as_bytes()));
        return;
    }
    for path in docs::documents() {
        let mut wire = Vec::new();
        let mut count = 0;
        for b in blocks.iter().filter(|b| b.doc == path) {
            count += 1;
            wire.extend_from_slice(&(b.line as u32).to_le_bytes());
            for field in [
                Some(&b.info),
                Some(&b.body),
                b.check.as_ref(),
                b.contract.as_ref(),
                b.design.as_ref(),
            ] {
                if let Some(value) = field {
                    wire.push(1);
                    wire.extend_from_slice(value.as_bytes());
                }
                wire.push(0);
            }
        }
        let kind = if path.parent().unwrap().ends_with("recipes") {
            "recipe"
        } else {
            "doc"
        };
        println!(
            "{kind}\t{}\t{count}\t{}",
            path.file_name().unwrap().to_str().unwrap(),
            hex(&wire)
        );
        if kind == "recipe" {
            let text = std::fs::read_to_string(&path).unwrap();
            let terms = include!("terms.rs");
            let mut flags = 0u32;
            for (i, term) in terms.iter().enumerate() {
                if text.contains(term) {
                    flags |= 1 << i;
                }
            }
            println!(
                "retired\t{}\t{flags}\t-",
                path.file_name().unwrap().to_str().unwrap()
            );
        }
    }
    for dir in docs::patterns() {
        let bytes = std::fs::read(dir.join("app.contract")).unwrap();
        println!(
            "pattern\t{}\t0\t{}",
            dir.file_name().unwrap().to_str().unwrap(),
            hex(&bytes)
        );
    }
}
