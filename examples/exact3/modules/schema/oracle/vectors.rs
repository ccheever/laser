use exact_module_schema::*;
use serde_json::json;

fn vector(job: &str, src: impl AsRef<[u8]>, answer: Result<String, String>) {
    let (value, ok) = match answer {
        Ok(v) => (v, true),
        Err(e) => (e, false),
    };
    println!("{}", json!([job, src.as_ref(), ok, value]));
}

include!("fixtures.inc");

fn main() {
    android_cases();
    digest_cases();
    let media = sample_media_schema();
    let pair = two_slice_schema();
    let mut names = vec!["", "alreadyCamel", "123-abc", "__", "a.b/é😄go", "a1", "a-1"];
    for schema in [&media, &pair] {
        names.push(&schema.package_id);
        names.extend(schema.slices.iter().map(|s| s.name.as_str()));
    }
    let mut seed = 314159u32;
    for i in 0..16 {
        let name: String = (0..i).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            char::from((seed >> 25) as u8)
        }).collect();
        vector("pascal_slug", &name, Ok(codegen::pascal_slug(&name)));
    }
    for name in names {
        vector("pascal_slug", name, Ok(codegen::pascal_slug(name)));
    }
}

#[path = "wire.inc"] mod wire;
fn android_cases() {
    use BundleContribution::*;
    let check = |base: &str, c: &[BundleContribution]| {
        vector("assemble_android_manifest", wire::manifest(base, c),
               android::assemble_android_manifest(base, c));
    };
    let perm = |name: &str| AndroidPermission { name: name.into() };
    let frag = |xml: &str| AndroidManifestFragment { path: "broken.xml".into(), xml: xml.into() };
    let a = "android/AndroidManifest.xml";
    let receiver = "        <receiver android:name=\"a.B\" android:exported=\"false\" />\n";
    check(BASE, &[perm("android.permission.INTERNET"), perm("android.permission.POST_NOTIFICATIONS"),
                  fragment(a, receiver), fragment(a, receiver)]);
    check(BASE, &[AndroidManifestFragment {path: "x.xml".into(), xml:"<manifest><application/></manifest>".into()}]);
    check(BASE, &[frag("<manifest><application></manifest>")]);
    check("<manifest/>", &[]);
    let r = fragment(a, "        <receiver android:name=\"a.Receiver\" android:exported=\"false\" />\n");
    let s = fragment(a, "        <service android:name=\"b.Service\" android:exported=\"false\" />\n");
    check(BASE, &[r.clone(), s, r]);
    check("<application>", &[]);
    check(BASE, &[frag(""), frag("<application")]);
    check(BASE, &[frag("<application")]);
    check(BASE, &[perm("z"), perm("a"), perm("z"), perm("é"), AppGroup {group_id:"x".into()},
                  frag("<application>\r\n \u{2003}\n  body\r\nx</application>")]);
    check(BASE, &[fragment("a", receiver), fragment("b", receiver)]);
}

fn digest_cases() {
    use digest::*;
    let mut inputs = TargetImplInputs {
        compiler_sdk_tuple: "swift-6.4:ios-26.0:arm64".into(),
        ..Default::default()
    };
    let check = |v: &TargetImplInputs| {
        vector("target_impl_digest", wire::impl_inputs(v), Ok(target_impl_digest(v)));
    };
    check(&TargetImplInputs::default());
    inputs.impl_files.insert("Audio.swift".into(), b"struct Audio {}".to_vec());
    inputs.generated_bindings.insert("ExactMedia_audio.swift".into(), b"protocol Slice {}".to_vec());
    check(&inputs);
    inputs.generated_bindings.insert("ExactMedia_audio.swift".into(), b"protocol Slice { func f() }".to_vec());
    check(&inputs);
    inputs.rust_core_files.insert("β.rs".into(), vec![0,255,1]);
    inputs.vendor_lockfiles.insert("deps".into(), vec![]);
    inputs.impl_files.insert("0".into(), vec![0;155]);
    check(&inputs);
    for n in [0,1,55,56,63,64,65,130] {
        let v = vec![0xab; n];
        vector("sha256_hex", &v, Ok(sha256_hex(&v)));
    }
}
