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
}
