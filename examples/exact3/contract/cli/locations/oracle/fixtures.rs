use std::fmt::Write;
use std::path::Path;
fn hex(data: &[u8]) -> String {
    let mut s = String::new();
    for b in data {
        write!(&mut s, "{b:02x}").unwrap();
    }
    s
}
fn main() {
    starter();
    let path = Path::new("apps/hello/app.contract").canonicalize().unwrap();
    let (p, map) = contract::compile_path_mapped(&path).unwrap();
    let raw = p.encode();
    let data = std::fs::read(&path).unwrap();
    let table = map.development_table(&raw, path.parent().unwrap()).unwrap();
    let verified = map.verification_table(&raw).unwrap();
    let selection = map.selection_table(&raw, path.parent().unwrap()).unwrap();
    let node = map.node(0).unwrap().1;
    let costs = map.component_code_costs(&p);
    assert_eq!(costs.len(), 1);
    let rows: Vec<_> = map.style_rows(0).map(|r| r as u32).collect();
    let codes: Vec<_> = p
        .bindings
        .iter()
        .map(|r| (r.expr.offset as u64) | ((r.expr.len as u64) << 32))
        .collect();
    println!(
        "hello\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{:?}\t{}",
        hex(&raw),
        hex(&data),
        hex(&table),
        hex(&verified),
        hex(&selection),
        node.0.line,
        node.0.col,
        node.1.line,
        node.1.end_col,
        costs[0].1,
        costs[0].2,
        p.code.len(),
        rows,
        codes,
        hex(map
            .json(&raw)
            .replace(path.to_str().unwrap(), "app.contract")
            .as_bytes())
    );
}

fn starter() {
    let path = Path::new("apps/forma-starter/app.contract")
        .canonicalize()
        .unwrap();
    let (p, map) = contract::compile_path_mapped_with_omissions(&path, true).unwrap();
    let rows = map.style_rows(3).map(|s| s as u32).collect::<Vec<_>>();
    let bytes = map
        .selection_table(&p.encode(), path.parent().unwrap())
        .unwrap();
    let at = 40 + u32::from_le_bytes(bytes[36..40].try_into().unwrap()) as usize;
    println!(
        "starter\t{}\t{}\t{}\t{:?}\t{}",
        hex(&std::fs::read(&path).unwrap()),
        hex(&std::fs::read(path.with_extension("forma")).unwrap()),
        hex(&bytes[at..bytes.len() - 32]),
        rows,
        map.omitted_style_record_count()
    );
}
