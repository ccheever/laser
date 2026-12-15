use super::*;
use std::io::Write;
#[test]
fn receiver_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_BINDINGS").unwrap()).unwrap();
    for (i, k) in [
        0.,
        -0.,
        1.,
        2.,
        -1.,
        3.,
        0.5,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ]
    .into_iter()
    .enumerate()
    {
        writeln!(f, "@export_abi\npub fn test_ibx_receiver_{i}() -> bool:").unwrap();
        for (j, kinds) in [
            &[KIND_TARGET, KIND_SIGNAL][..],
            &[KIND_SIGNAL],
            &[KIND_CONTROLLER],
        ]
        .into_iter()
        .enumerate()
        {
            let expected = kinds.iter().any(|&kind| f64::from(kind) == k);
            writeln!(
                f,
                "\tif ibx_receiver(group: {},bits: {})!={expected}: return false",
                j + 1,
                k.to_bits()
            )
            .unwrap();
        }
        writeln!(f, "\treturn true").unwrap();
    }
    // INSERT_BINDING_TABLES
}

fn write_names(f: &mut std::fs::File, module: &str, names: &[&str], probe: u32) {
    for (i, name) in names.iter().enumerate() {
        writeln!(f,"@export_abi\npub fn test_ibx_{module}_binding_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,32]=fixed_new()").unwrap();
        for (mode, tag) in [(false, i as u32 + 1), (true, probe)] {
            writeln!(f,"\tif ibx_{module}_binding(index: {i},probe: {mode},edit dst: dst.as_mut_slice())!={}: return false\n\tif not dst.as_slice().eq_at(0,b{name:?}): return false",256*name.len()+tag as usize).unwrap();
        }
        writeln!(f, "\treturn true").unwrap();
    }
}
