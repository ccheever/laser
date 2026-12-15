use super::*;
use std::io::Write;
#[test]
fn key_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_PAYLOADS").unwrap()).unwrap();
    for (i, (a, b)) in [
        ("", ""),
        ("local/m", "send"),
        ("local/#y", "x"),
        ("local/β", "send"),
        ("local/", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let s = format!("{a}#{b}");
        let (left, _) = s.split_once('#').unwrap();
        let literal = |s: &str| s.bytes().map(|v| format!("\\x{v:02x}")).collect::<String>();
        writeln!(f,"@export_abi\npub fn test_ibx_key_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,32]=fixed_new()\n\tif ibx_local_key(package: b\"{}\",operation: b\"{}\",edit dst: dst.as_mut_slice())!={}: return false\n\treturn dst.as_slice().eq_at(0,b\"{}\") and ibx_parts(b\"{}\")=={}",literal(a),literal(b),s.len(),literal(&s),literal(&s),left.len()+1).unwrap();
    }
}
