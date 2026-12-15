use std::io::Write;
#[test]
fn ordered() {
    let mut keys = std::collections::BTreeMap::new();
    for (slot, key) in ["b", "a", "az"].into_iter().enumerate() {
        keys.insert(key, slot);
    }
    let mut f = std::fs::File::create(std::env::var("IBX_NAMES").unwrap()).unwrap();
    writeln!(f, "@export_abi\npub fn test_ibx_name_order() -> bool:\n\tfacets no_gc, fuel\n\tvar rows: FixedArray[IbxName,3]=fixed_new()").unwrap();
    let bytes = "baaz";
    for (i, (&key, &slot)) in keys.iter().enumerate() {
        let at = bytes.find(key).unwrap();
        writeln!(
            f,
            "\trows[{i}]=IbxName(at: {at},size: {},slot: {slot})",
            key.len()
        )
        .unwrap();
    }
    for key in ["", "a", "aa", "az", "b", "z"] {
        let answer = keys.get(key).map_or_else(
            || keys.keys().filter(|&&k| k < key).count() as u64,
            |&slot| (1u64 << 32) + slot as u64,
        );
        writeln!(f, "\tif ibx_name_find(rows: rows.as_slice(),pool: b\"{bytes}\",key: b\"{key}\")!={answer}: return false").unwrap();
    }
    writeln!(f, "\treturn true").unwrap();
}
