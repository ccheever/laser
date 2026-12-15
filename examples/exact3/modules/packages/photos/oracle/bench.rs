use std::hint::black_box;
fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "k";
    let t = std::time::Instant::now();
    let mut count = 0u64;
    for _ in 0..200000 {
        for s in [
            "content://media/external/images/media/42",
            "content://media/picker/0/com.android.providers.media.photopicker/media/100001",
            "file:///x",
        ] {
            let uri = black_box(s);
            count += black_box(if use_k {
                k::ph_validate_android_media_uri(uri.as_bytes()).unwrap() != 0
            } else {
                exact_pkg_photos::validate_android_media_uri(uri).is_ok()
            }) as u64;
        }
    }
    println!("{} {}", t.elapsed().as_nanos(), count);
}
