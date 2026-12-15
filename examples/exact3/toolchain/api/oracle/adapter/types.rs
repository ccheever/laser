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
