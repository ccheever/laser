// Exercise host request boundaries without starting external commands.
fn host_controls() {
    use crate::ffi::*;
    let mut out = [0; 8192];
    assert_eq!(
        at_activity(0, 2, &mut out).unwrap(),
        templates(Product::Hello).2.len() as i64
    );
    assert_eq!(at_class_step(true, 0, 0, true).unwrap(), 1);
    assert_eq!(
        at_class_text(1, &mut out).unwrap(),
        "MainActivity.java".len() as i64
    );
    assert_eq!(
        at_strings_xml(b"Hello", &mut out).unwrap(),
        xml_for("Hello").len() as i64
    );
    assert_eq!(at_output(b"-", false, false, false).unwrap(), 1);
    assert_eq!(at_build_step(true, false, 0, true).unwrap(), 1);
    assert_eq!(
        at_link_args(&mut out).unwrap(),
        hello_link_args().join("\0").len() as i64
    );
    assert!(at_hex(b"a", &mut out).unwrap());
    assert_eq!(&out[..2], hex(b"a").as_bytes());
    assert_eq!(at_command(b"build", 3).unwrap(), 3);
    assert_eq!(at_product(b"reference").unwrap(), Product::Reference as u32);
    assert_eq!(
        at_product_text(1, true, &mut out).unwrap(),
        Product::Reference.apk_name().len() as i64
    );
    assert_eq!(at_check_sizes(&[1; 7], &[0; 7]).unwrap(), 127);
    assert_eq!(at_bound(1, true).unwrap(), bound(Some(1)));
    assert!(at_digest(b"abc", b"", false, &mut out).unwrap());
    assert_eq!(&out[..64], digest(b"abc").as_bytes());
    assert_eq!(at_rust_src(0, true).unwrap(), 1);
    assert_eq!(at_gradle(0, true).unwrap(), 1);
    assert_eq!(at_gradle_step(0, 0, 1).unwrap(), 1);
    assert_eq!(at_gradle_text(0, &mut out).unwrap(), "SDK".len() as i64);
    assert_eq!(at_merge_pin(false, b"", b"", b"", b"").unwrap(), 1);
    assert_eq!(
        at_literal(b"$", &mut out).unwrap(),
        literal("$").unwrap().len() as i64
    );
    assert_eq!(
        at_resource(b"resources.arsc").unwrap(),
        resource_permitted("resources.arsc")
    );
    assert_eq!(
        at_world_stem(b"abc").unwrap(),
        exact_android_tool::world_stem("abc").unwrap().len() as u64
    );
    assert!(at_scheme(b"Verified using v2 scheme: true").unwrap());
    assert_ne!(at_wgsl(b"@vertex").unwrap(), 0);
    assert!(at_std(b"libstd-a.rlib").unwrap());
    assert!(at_jdk(b"JAVA_VERSION=\"17\"").unwrap());
    assert!(cl_plan_uses_vectors(&[7]).unwrap());
    assert!(cl_plan_uses_native_views(&[9]).unwrap());
    let manifest = b"<manifest><application></application></manifest>";
    let packet = [&(manifest.len() as u32).to_le_bytes()[..], manifest].concat();
    assert_eq!(
        ms_assemble_android_manifest(&packet, &mut out).unwrap(),
        manifest.len() as i64
    );
}
