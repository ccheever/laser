fn main() {
    let mut key = [0; 256];
    let n = ast::ast_constant(4, 0, &mut key).unwrap();
    assert_eq!(n, 64);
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
}
