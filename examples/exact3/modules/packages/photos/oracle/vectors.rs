use exact_pkg_photos::*;
fn main() {
    let tests=include_str!("../src/tests.rs");
    let mut paths:Vec<_>=tests.split('"').filter(|s|s.starts_with("content://")||s.starts_with("file://")).map(String::from).collect();
    let mut seed=101u32;
    for i in 0..16 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        paths.push(format!("content://media/external/video/media/{seed}"));
        paths.push(format!("content://media/external/images/media/{i}x"));
    }
    paths.extend(["","content://media/external/images/media/","content://media/picker//com.android.providers.media.photopicker/media/42"].map(String::from));
    for (i,path) in paths.iter().enumerate(){
        let k=match validate_android_media_uri(path) {
            Ok(MediaKind::Image)=>1,Ok(MediaKind::Video)=>2,
            Err(PhotosError::UnsafeMediaUri(s)) if s==*path=>0,_=>panic!()
        };
        println!("pub fn test_uri{i}() -> bool:\n\treturn ph_validate_android_media_uri(b{path:?})=={k}");
    }
}
