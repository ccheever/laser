fn error(out: &str) -> Refusal {
    let (code, reason, remedy, _): (String, String, Option<String>, String) =
        serde_json::from_str(out).unwrap();
    let code = [
        "toolchain.manifest-mismatch",
        "release.unknown-profile",
        "setup.missing-android-sdk",
        "setup.missing-xcode",
        "setup.remote-ios-required",
        "setup.macos-requires-xcode",
        "setup.windows-requires-msvc",
    ]
    .into_iter()
    .find(|s| *s == code)
    .unwrap();
    Refusal {
        code,
        reason,
        remedy,
    }
}
fn target_from_tag(out: &str) -> Result<Target> {
    Target::ALL
        .into_iter()
        .find(|t| t.tag() == out)
        .ok_or_else(|| error(out))
}
fn artifact_from_tag(out: &str) -> Result<ArtifactTarget> {
    use ArtifactTarget::*;
    [IosArm64, IosSimArm64, AndroidArm64, Any]
        .into_iter()
        .find(|t| t.tag() == out)
        .map(Ok)
        .unwrap_or_else(|| target_from_tag(out).map(Host))
}

// Intern only the spelling K already chose. The closed ABI has fifteen
// names. The borrowed view must stay valid for the life of the program.
fn table_name(op: &str, index: usize) -> &'static str {
    use std::collections::BTreeSet;
    use std::sync::Mutex;
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let name = forward(json!({"op":op,"value":index}));
    let mut names = NAMES.lock().unwrap();
    if let Some(&known) = names.get(name.as_str()) {
        return known;
    }
    let fresh = Box::leak(name.into_boxed_str());
    names.insert(fresh);
    fresh
}

// Retain the caller's static borrow for the code that K returned.
fn construct_refusal(code: &'static str, reason: String, remedy: Option<String>) -> Refusal {
    let out = forward(json!({"op":"refuse","code":code,"value":reason,"remedy":remedy}));
    let (returned, reason, remedy, _): (String, String, Option<String>, String) =
        serde_json::from_str(&out).unwrap();
    assert_eq!(returned, code);
    Refusal { code, reason, remedy }
}
