
#[test]
fn lower_adapter_media_probe() {
    use crate::values::{prop_syntax, PropSyntax};
    use exact_kernel_style::PropId;
    for name in [
        "preload", "crossorigin", "controlslist", "seekbackwardOffset",
        "seekforwardOffset", "volume", "playbackVisibilityThreshold",
        "playbackRate", "currentTime", "preferredPeakBitRate",
        "preferredForwardBufferDuration",
    ] {
        let PropSyntax::Media(kind) = prop_syntax(name, PropId::Src) else {
            panic!("missing media projection for {name}");
        };
        assert!(Some(kind) == crate::media::literal(name));
    }
    assert!(crate::media::literal("unknown").is_none());
}
