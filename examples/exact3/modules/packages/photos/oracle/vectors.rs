use exact_pkg_photos::*;
include!("common.rs");
fn main() {
    reducers();
    policies();
    stages();
    let tests = include_str!("../src/tests.rs");
    let mut paths: Vec<_> = tests
        .split('"')
        .filter(|s| s.starts_with("content://") || s.starts_with("file://"))
        .map(String::from)
        .collect();
    let mut seed = 101u32;
    for i in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        paths.push(format!("content://media/external/video/media/{seed}"));
        paths.push(format!("content://media/external/images/media/{i}x"));
    }
    paths.extend(
        [
            "",
            "content://media/external/images/media/",
            "content://media/picker//com.android.providers.media.photopicker/media/42",
        ]
        .map(String::from),
    );
    for (i, path) in paths.iter().enumerate() {
        let k = match validate_android_media_uri(path) {
            Ok(MediaKind::Image) => 1,
            Ok(MediaKind::Video) => 2,
            Err(PhotosError::UnsafeMediaUri(s)) if s == *path => 0,
            _ => panic!(),
        };
        println!(
            "pub fn test_uri{i}() -> bool:\n\treturn ph_validate_android_media_uri(b{path:?})=={k}"
        );
    }
}
fn policies() {
    use native::*;
    for (i, s) in ALLOWED_IMAGE_MIMES
        .iter()
        .chain(ALLOWED_VIDEO_MIMES)
        .copied()
        .chain([
            " IMAGE/JPEG ",
            "image/svg+xml",
            "text/html",
            "application/javascript",
            "",
        ])
        .enumerate()
    {
        for (j, (size, images, videos)) in [
            (1024, true, true),
            (0, true, true),
            (1025, true, true),
            (1, false, false),
        ]
        .into_iter()
        .enumerate()
        {
            let p = PickPolicy {
                max_bytes_per_item: 1024,
                allow_images: images,
                allow_videos: videos,
                ..Default::default()
            };
            let (tag, text) = match validate_mime_and_size(s, size, &p) {
                Ok(k) => (k as u64 + 1, s.trim().to_ascii_lowercase()),
                Err(PhotosError::UnsupportedMime(e)) => (3, e),
                Err(PhotosError::FileTooLarge { .. }) => (4, String::new()),
                _ => panic!(),
            };
            let n = text.len();
            let code = (tag << 32) + n as u64;
            println!("pub fn test_mime{i}_{j}() -> bool:\n\tvar dst: FixedArray[u8,128]=fixed_new()\n\tif ph_mime(s: b{s:?}, size: {size}, limit: 1024, images: {images}, videos: {videos}, edit dst: dst.as_mut_slice())!={code}: return false\n\tlet data=dst.as_slice()\n\treturn base_compare(a: data.take({n}), b: b{text:?})==0");
        }
    }
    let mut sess = PhotosSession::default();
    println!("pub fn test_load() -> bool:\n\tvar s: FixedArray[u64,10]=fixed_new()");
    for id in [3, 1, 3, 2] {
        sess.begin_load(id, None).unwrap();
        println!("\tif ph_load(edit q: s.as_mut_slice(), op: 1, id: {id}, given: false, uri: b\"\")!=0: return false\n\tif s[1]!={}: return false",sess.in_flight_count())
    }
    for id in [1, 1, 2] {
        println!("\tif ph_load(edit q: s.as_mut_slice(), op: 2, id: {id}, given: false, uri: b\"\")!={}: return false",sess.cancel_load(id)as u32)
    }
    sess.destroy();
    assert_eq!(sess.begin_load(2, None), Err(PhotosError::Destroyed));
    println!("\tif ph_load(edit q: s.as_mut_slice(), op: 4, id: 0, given: false, uri: b\"\")!=0: return false\n\treturn ph_load(edit q: s.as_mut_slice(), op: 1, id: 2, given: false, uri: b\"\")==2");
}
fn stages() {
    use native::{NativePhotosHost, PickPolicy};
    let root = std::env::temp_dir().join(format!("photos-oracle-{}", std::process::id()));
    let mut host = NativePhotosHost::new(
        2,
        1,
        &root,
        PickPolicy {
            max_count: 2,
            ..Default::default()
        },
    );
    println!("pub fn test_stage() -> bool:\n\tvar state: FixedArray[u64,6]=fixed_new()\n\tvar buf: FixedArray[u8,300]=fixed_new()\n\tstate[0]=2\n\tstate[1]=1\n\tstate[2]=2");
    let name = host.staging_dir().file_name().unwrap().to_str().unwrap();
    let call = |op: u32, id: &str, uri: &str, k: u32, n: usize| {
        println!("\tif ph_stage(edit s: state.as_mut_slice(), op: {op}, id: b{id:?}, uri: b{uri:?}, kind: {k}, edit dst: buf.as_mut_slice())!={n}: return false")
    };
    let check = |v: &str| println!("\tif not buf.as_slice().eq_at(0,b{v:?}): return false");
    call(0, "", "", 0, name.len());
    check(name);
    for id in ["../escape", "", "x..y", "x/y", &"z".repeat(257)] {
        assert!(matches!(
            host.stage_picked_bytes(1, id, "image/png", b"x", None),
            Err(PhotosError::InvalidAssetId(_))
        ));
        call(1, id, "", 0, 2);
    }
    let u = "content://media/external/video/media/42";
    assert!(matches!(
        host.stage_picked_bytes(2, "item", "image/png", b"x", Some(u)),
        Err(PhotosError::UnsupportedMime(_))
    ));
    call(2, "", u, 1, 4);
    for id in ["asset-1", "asset-1", "third"] {
        match host.stage_picked_bytes(3, id, "image/png", b"png", None) {
            Ok(a) => {
                let f = a.staged_path.file_name().unwrap().to_str().unwrap();
                call(1, id, "", 0, 0);
                call(3, id, "", 0, f.len());
                check(f);
                call(4, "", "", 0, 0);
            }
            Err(PhotosError::SelectionLimitExceeded { .. }) => call(1, id, "", 0, 3),
            _ => panic!(),
        }
    }
    host.destroy();
    call(5, "", "", 0, 0);
    assert_eq!(
        host.stage_picked_bytes(4, "after", "image/png", b"x", None),
        Err(PhotosError::Destroyed)
    );
    call(1, "after", "", 0, 1);
    println!("\treturn state[3]==0");
    std::fs::remove_dir_all(root).unwrap();
}
