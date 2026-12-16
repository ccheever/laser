fn generate<'a>(
    i: usize,
    x: u64,
    name: &'a str,
    state: &mut ReducerState,
    v: Value,
    _: Target,
) -> (u32, &'a str, Value) {
    use native::{validate_mime_and_size, PickPolicy};
    let mut path = match x % 4 {
        0 => format!("content://media/external/images/media/{x}"),
        1 => format!("content://media/external/video/media/{x}"),
        2 => {
            format!("content://media/picker/{i}/com.android.providers.media.photopicker/media/{x}")
        }
        _ => format!("content://{name}/media/{x}"),
    };
    if i % 3 == 0 && x % 4 != 3 {
        path.insert_str((x as usize) % path.len(), name);
    }
    if i % 17 == 0 {
        path.truncate(path.char_indices().nth(i % 37).map(|a| a.0).unwrap_or(0));
    }
    let expected = match validate_android_media_uri(&path) {
        Ok(kind) => kind as u32 + 1,
        Err(PhotosError::UnsafeMediaUri(s)) => {
            assert_eq!(s, path);
            0
        }
        _ => unreachable!(),
    };
    assert_eq!(
        k::ph_validate_android_media_uri(path.as_bytes()).unwrap(),
        expected,
        "case {i} {path:?}"
    );
    let mut c = k::PhUri::default();
    let mut dst = [0; 128];
    if i == 0 {
        assert!(matches!(
            k::ph_scan(&mut c, &mut dst[..127], b"", false),
            Err(k::LaserError::ContractViolation)
        ));
    }
    let (a, b) = path.as_bytes().split_at(i % (path.len() + 1));
    assert_eq!(k::ph_scan(&mut c, &mut dst, a, false).unwrap(), 0);
    assert_eq!(k::ph_scan(&mut c, &mut dst, b, true).unwrap(), expected);
    assert_eq!(c.kind, expected);
    let mut q = [0; 4];
    let mut session = PhotosSession::default();
    let load = session.begin_load(x, Some(&path));
    let res = k::ph_load(&mut q, 1, x, true, path.as_bytes()).unwrap();
    assert_eq!(res, if load.is_ok() { 0 } else { 3 }, "case {i} {path:?}");
    let mut other = [0; 4];
    assert_eq!(
        k::ph_requests(&mut other, 1, x, true, &dst[..c.used as usize]).unwrap(),
        res
    );
    assert_eq!(q, other);
    let kind = [
        "image/jpeg",
        "IMAGE/PNG",
        "Video/WebM",
        "image/heif",
        "image/heic",
        "image/webp",
        "image/gif",
        "video/mp4",
        "video/quicktime",
        "image/svg+xml",
        name,
    ][(x >> 20) as usize % 11];
    let space = [" ", "\t", "\u{2002}", "\u{a0}", "\u{3000}", ""][i % 6];
    let mime = format!("{space}{kind}{space}");
    let p = PickPolicy {
        max_bytes_per_item: 65535,
        allow_images: x & 4 != 0,
        allow_videos: x & 8 != 0,
        ..Default::default()
    };
    let size = [0, 1, 65534, 65535, 65536, x][(x as usize >> 9) % 6];
    let mut out = [0; 256];
    let a = k::ph_mime(
        mime.as_bytes(),
        size,
        p.max_bytes_per_item,
        p.allow_images,
        p.allow_videos,
        &mut out,
    )
    .unwrap();
    let (tag, msg) = match validate_mime_and_size(&mime, size, &p) {
        Ok(k) => (k as u64 + 1, mime.trim().to_ascii_lowercase()),
        Err(PhotosError::UnsupportedMime(msg)) => (3, msg),
        Err(PhotosError::FileTooLarge { bytes, limit }) => {
            assert_eq!((bytes, limit), (size, p.max_bytes_per_item));
            (4, String::new())
        }
        _ => unreachable!(),
    };
    assert_eq!(
        (
            a >> 32,
            &out[..usize::try_from(a & u64::from(u32::MAX)).unwrap()]
        ),
        (tag, msg.as_bytes()),
        "case {i} {mime:?}"
    );
    state.durable = json!({"a":name,"assets":v,"z":x});
    (1, ["pickMedia", "queryLibrary", name][i % 3], v)
}
