// The test attribute excludes the test bodies from this standalone executable.
// documents, blocks and patterns are the original helpers, compiled unchanged.
#[path = "it/docs.rs"]
mod docs;

fn hex(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let blocks = docs::blocks();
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
