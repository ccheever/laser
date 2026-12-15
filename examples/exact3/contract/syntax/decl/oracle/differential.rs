// The same reader runs against the untouched rlib and the scratch adapter.
// Restrict the projection to ordered fields, avoiding HashMap debug order.
use std::io::Read;
fn projection(file: &contract_syntax::File) -> String {
    format!(
        "{:?}",
        (
            &file.components,
            &file.members,
            &file.sources,
            &file.properties,
            &file.routes,
            file.collections(),
            file.names.collection_writes().collect::<Vec<_>>(),
            file.names.collection_reads(),
            &file.names.names,
            &file.names.sources,
            &file.names.extents,
            &file.shapes
        )
    )
}
fn main() {
    let mut bytes = vec![];
    std::io::stdin().read_to_end(&mut bytes).unwrap();
    for data in bytes.split(|&b| b == 0) {
        let src = std::str::from_utf8(data).unwrap();
        let answer = match contract_syntax::parser::parse_source_partial_raw(src, 17) {
            Ok(file) => projection(&file),
            Err(partial) => {
                format!("{:?}", (partial.errors, partial.hidden, partial.file.as_deref().map(projection)))
            }
        };
        println!("{answer:?}");
    }
}
