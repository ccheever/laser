fn limits(wide: &str) -> Value {
    use native::{validate_mime_and_size, NativePhotosHost, PickPolicy};
    let policy = PickPolicy {
        max_count: 100,
        ..Default::default()
    };
    let valid = format!(
        "{}\u{2005}IMAGE/PNG{}",
        " ".repeat(65535),
        "\u{3000}".repeat(24000)
    );
    assert_eq!(
        validate_mime_and_size(&valid, 1, &policy),
        Ok(MediaKind::Image)
    );
    let mime = format!(" Z[{wide}A ");
    assert_eq!(
        validate_mime_and_size(&mime, 1, &policy),
        Err(PhotosError::UnsupportedMime(format!(
            "MIME \x60{}\x60 is not an allowed raster image or video format",
            mime.trim().to_ascii_lowercase()
        )))
    );
    let digits = "9".repeat(131073);
    let uri = format!(
        "content://media/picker/{digits}/com.android.providers.media.photopicker/media/{digits}"
    );
    assert_eq!(validate_android_media_uri(&uri), Ok(MediaKind::Image));
    assert!(validate_android_media_uri(&format!("{uri}:")).is_err());
    let mut host = NativePhotosHost::new(312, 9, std::env::temp_dir(), policy);
    assert_eq!(
        host.stage_picked_bytes(1, wide, "image/jpeg", b"x", None),
        Err(PhotosError::InvalidAssetId(format!(
            "asset id \x60{wide}\x60 must be 1..=256 safe ASCII characters without traversal"
        )))
    );
    for id in 1..=64 {
        host.stage_picked_bytes(id, "a", "image/png", b"x", Some(&uri))
            .unwrap();
    }
    let error = host
        .stage_picked_bytes(65, "a", "image/png", b"x", None)
        .unwrap_err();
    assert_eq!(
        error,
        PhotosError::SelectionLimitExceeded {
            count: 65,
            limit: 64
        }
    );
    let count = host.staged_attachments().len();
    host.destroy();
    json!({"max_count":policy.max_count,"staged":count,"error":format!("{error:?}"),"uri_bytes":uri.len()})
}
