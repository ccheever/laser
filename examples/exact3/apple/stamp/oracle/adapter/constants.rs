fn main() {
    let src = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    for (path, apple) in [
        ("tools/browser/app.schema.json", false),
        ("apple/app.schema.json", true),
    ] {
        let bytes = std::fs::read(src.join(path)).unwrap();
        assert_eq!(ast::ast_schema(&bytes, apple).unwrap(), 0, "{path}");
    }
    let mut hash = [0; 64];
    assert_eq!(
        ast::ast_sha(
            &std::fs::read(src.join("engine/core-plan/tables/admission.in")).unwrap(),
            &mut hash
        )
        .unwrap(),
        64
    );
    let mut key = [0; 256];
    let n = ast::ast_constant(4, 0, &mut key).unwrap();
    assert_eq!(n, 64);
    assert_eq!(&key[..64], hash);
    println!(
        "pub const CORE_ADMISSION_DIGEST: &str = {:?};",
        std::str::from_utf8(&key[..64]).unwrap()
    );
    let tags = [
        "",
        "StampPlist",
        "StampEntitlements",
        "StampPayload",
        "NativeBinary",
        "MetadataOnly",
        "Scoped",
    ];
    for (scope, name) in ["TOP_LEVEL", "APP_KEY", "HOST_PLATFORM", "HOST_IOS_KEY"]
        .iter()
        .enumerate()
    {
        println!("pub const {name}_IMPACT: &[(&str, ManifestImpact)] = &[");
        for i in 0.. {
            let value = ast::ast_constant(scope as u32, i, &mut key).unwrap();
            if value == 0 {
                break;
            }
            let text = std::str::from_utf8(&key[..value as u32 as usize]).unwrap();
            println!(
                "({text:?},ManifestImpact::{}),",
                tags[(value >> 32) as usize]
            );
        }
        println!("];");
    }
    println!("pub(crate) const AST_LABELS:[&str;9]=[");
    for i in 0..9 {
        let n = ast::ast_label(i, &mut key).unwrap();
        println!("{:?},", std::str::from_utf8(&key[..n as usize]).unwrap());
    }
    println!("];");
    println!("const IMPACT_NAMES:[&str;6]=[");
    for tag in 1..=6 {
        let n = ast::ast_impact_encode(tag, &mut key).unwrap() as usize;
        println!("{},", std::str::from_utf8(&key[..n]).unwrap());
    }
    println!("];");
}
